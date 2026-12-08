//! Rust strings to the C strings pda.h takes: copied with a NUL into a stack buffer
//! (longer ones into the heap). A NUL inside the string ends it there.
use alloc::vec::Vec;
use core::ffi::c_char;

const STACK: usize = 128;

pub(crate) fn with<R>(s: &str, f: impl FnOnce(*const c_char) -> R) -> R {
    let b = s.as_bytes();
    let b = &b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())];
    if b.len() < STACK {
        let mut buf = [0u8; STACK];
        buf[..b.len()].copy_from_slice(b);
        f(buf.as_ptr() as *const c_char)
    } else {
        let mut v = Vec::with_capacity(b.len() + 1);
        v.extend_from_slice(b);
        v.push(0);
        f(v.as_ptr() as *const c_char)
    }
}

pub(crate) fn with2<R>(a: &str, b: &str, f: impl FnOnce(*const c_char, *const c_char) -> R) -> R {
    with(a, |pa| with(b, |pb| f(pa, pb)))
}

pub(crate) fn with3<R>(
    a: &str,
    b: &str,
    c: &str,
    f: impl FnOnce(*const c_char, *const c_char, *const c_char) -> R,
) -> R {
    with(a, |pa| with(b, |pb| with(c, |pc| f(pa, pb, pc))))
}

/// An owned C string: `s` up to its first NUL, then a NUL.
pub(crate) fn owned(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let b = &b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())];
    let mut v = Vec::with_capacity(b.len() + 1);
    v.extend_from_slice(b);
    v.push(0);
    v
}

/// The text in a NUL-terminated buffer (invalid UTF-8 shown as U+FFFD).
pub(crate) fn from_buf(buf: &[u8]) -> alloc::string::String {
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    alloc::string::String::from_utf8_lossy(&buf[..n]).into_owned()
}
