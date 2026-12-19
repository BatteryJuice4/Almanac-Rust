//! Cryptography (pda.h revision 21), for apps that keep secrets: random bytes, SHA-256,
//! HMAC-SHA-256, PBKDF2 to make a key from a password, and AES-256-GCM, which both hides
//! data and detects any change to it. The system's own code, the same on the device and in
//! the simulator, and the same box format as Lua's `pda.encrypt`, so a file sealed by one
//! opens in the others.
//!
//! ```ignore
//! let mut salt = [0u8; 16];
//! pda::crypto::random_bytes(&mut salt)?;             // once, stored with the data
//! let mut key = [0u8; 32];
//! pda::crypto::pbkdf2(password.as_bytes(), &salt, 20_000, &mut key)?;
//! let sealed = pda::crypto::encrypt(&key, text.as_bytes(), b"vault v1")?;
//! let text = pda::crypto::decrypt(&key, &sealed, b"vault v1")?; // Err(Error::Auth) if wrong
//! pda::crypto::wipe(&mut key);
//! ```
//!
//! PBKDF2 runs on the CPU and blocks the app: measure it on the device before choosing a
//! count. On a system older than revision 21 every call gives `Err(Error::Invalid)`.
use alloc::vec;
use alloc::vec::Vec;
use core::ffi::c_void;
use core::ptr;

use crate::sys::{self, pda_call};
use crate::{api_version, check, Error, Result};

/// The most PBKDF2 iterations the system takes.
pub const PBKDF2_MAX_ITERATIONS: u32 = sys::PDA_PBKDF2_MAX_ITERATIONS;
/// IV (12 bytes) and tag (16) around the ciphertext in [`encrypt`]'s box.
pub const BOX_OVERHEAD: usize = 28;

fn ready() -> Result<()> {
    if api_version().1 >= 21 {
        Ok(())
    } else {
        Err(Error::Invalid)
    }
}

fn opt(p: &[u8]) -> *const c_void {
    if p.is_empty() {
        ptr::null()
    } else {
        p.as_ptr().cast()
    }
}

/// Fills `out` with random bytes, for salts, keys and IVs.
pub fn random_bytes(out: &mut [u8]) -> Result<()> {
    ready()?;
    for chunk in out.chunks_mut(sys::PDA_RANDOM_MAX as usize) {
        check(pda_call!(random_bytes(
            chunk.as_mut_ptr().cast(),
            chunk.len()
        )))?;
    }
    Ok(())
}

/// 32 bytes that are this app's own on this device, the same each time (revision 64): a key
/// for what should not be read off the card (a token), with nothing to type. Made from a
/// secret in the device's internal memory, so what it sealed gives `Err(Error::Auth)` on
/// another device, or once that memory was erased: keep only what can be had again. Somebody
/// holding the device itself isn't kept out; mix in a password of the user's for that.
/// `Err(Error::Invalid)` on an older system.
pub fn app_key() -> Result<[u8; 32]> {
    if api_version().1 < 64 {
        return Err(Error::Invalid);
    }
    let mut out = [0u8; 32];
    check(pda_call!(app_key(out.as_mut_ptr())))?;
    Ok(out)
}

/// SHA-256 of `data`.
pub fn sha256(data: &[u8]) -> Result<[u8; 32]> {
    ready()?;
    let mut out = [0u8; 32];
    check(pda_call!(sha256(opt(data), data.len(), out.as_mut_ptr())))?;
    Ok(out)
}

/// HMAC-SHA-256 of `data` with `key`.
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> Result<[u8; 32]> {
    ready()?;
    let mut out = [0u8; 32];
    check(pda_call!(hmac_sha256(
        opt(key),
        key.len(),
        opt(data),
        data.len(),
        out.as_mut_ptr()
    )))?;
    Ok(out)
}

/// PBKDF2-HMAC-SHA-256: fills `out` (1 to 1024 bytes) from the password and salt with
/// 1..=[`PBKDF2_MAX_ITERATIONS`] iterations.
pub fn pbkdf2(password: &[u8], salt: &[u8], iterations: u32, out: &mut [u8]) -> Result<()> {
    ready()?;
    check(pda_call!(pbkdf2_sha256(
        opt(password),
        password.len(),
        opt(salt),
        salt.len(),
        iterations,
        out.as_mut_ptr(),
        out.len()
    )))?;
    Ok(())
}

/// AES-256-GCM in place: encrypts `data` and returns the tag. Never use an IV twice with
/// the same key ([`encrypt`] makes a new one each time).
pub fn seal(key: &[u8; 32], iv: &[u8; 12], aad: &[u8], data: &mut [u8]) -> Result<[u8; 16]> {
    ready()?;
    let mut tag = [0u8; 16];
    let p = data.as_mut_ptr();
    check(pda_call!(aes_gcm_seal(
        key.as_ptr(),
        iv.as_ptr(),
        opt(aad),
        aad.len(),
        p.cast_const().cast(),
        data.len(),
        p.cast(),
        tag.as_mut_ptr()
    )))?;
    Ok(tag)
}

/// AES-256-GCM in place: decrypts `data`, or gives `Err(Error::Auth)` (and clears it) when
/// it, the IV, `aad` or the tag were changed, or the key is wrong.
pub fn open(
    key: &[u8; 32],
    iv: &[u8; 12],
    aad: &[u8],
    data: &mut [u8],
    tag: &[u8; 16],
) -> Result<()> {
    ready()?;
    let p = data.as_mut_ptr();
    check(pda_call!(aes_gcm_open(
        key.as_ptr(),
        iv.as_ptr(),
        opt(aad),
        aad.len(),
        p.cast_const().cast(),
        data.len(),
        p.cast(),
        tag.as_ptr()
    )))?;
    Ok(())
}

/// Seals `text` with a new random IV: IV (12 bytes), ciphertext, tag (16), like Lua's
/// `pda.encrypt`. `aad` (a version, a record name) is checked on opening but not hidden.
pub fn encrypt(key: &[u8; 32], text: &[u8], aad: &[u8]) -> Result<Vec<u8>> {
    let mut out = vec![0u8; text.len() + BOX_OVERHEAD];
    let (iv, rest) = out.split_at_mut(12);
    random_bytes(iv)?;
    let iv: [u8; 12] = (&*iv).try_into().unwrap();
    let (body, tag_out) = rest.split_at_mut(text.len());
    body.copy_from_slice(text);
    let tag = seal(key, &iv, aad, body)?;
    tag_out.copy_from_slice(&tag);
    Ok(out)
}

/// Opens a box made by [`encrypt`] (or Lua's `pda.encrypt`): the text, `Err(Error::Auth)`
/// when it was changed or the key is wrong, `Err(Error::Invalid)` when it is too short.
pub fn decrypt(key: &[u8; 32], sealed: &[u8], aad: &[u8]) -> Result<Vec<u8>> {
    if sealed.len() < BOX_OVERHEAD {
        return Err(Error::Invalid);
    }
    let n = sealed.len() - BOX_OVERHEAD;
    let iv: [u8; 12] = sealed[..12].try_into().unwrap();
    let tag: [u8; 16] = sealed[12 + n..].try_into().unwrap();
    let mut text = sealed[12..12 + n].to_vec();
    open(key, &iv, aad, &mut text, &tag)?;
    Ok(text)
}

/// Clears `buf` in a way the compiler keeps (keys and passwords after use).
pub fn wipe(buf: &mut [u8]) {
    if api_version().1 >= 21 {
        pda_call!(wipe(buf.as_mut_ptr().cast(), buf.len()));
    } else {
        for b in buf.iter_mut() {
            // SAFETY: a valid, aligned &mut u8.
            unsafe { ptr::write_volatile(b, 0) };
        }
    }
}
