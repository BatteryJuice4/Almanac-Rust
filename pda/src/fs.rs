//! The app's own files (pda.h "Files").
//!
//! Each app has a private folder; names are plain file names in it (letters, digits,
//! '.', '-', '_', up to 31 bytes; no folders). A write replaces the whole file safely: a
//! power cut leaves the old or the new contents, never a mix. The folder goes with the app.
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_int, c_void};

use crate::sys::{self, pda_call};
use crate::{check, cstr, Result};

/// The file's size in bytes.
pub fn size(name: &str) -> Result<usize> {
    check(cstr::with(name, |n| pda_call!(file_size(n)))).map(|n| n as usize)
}

/// The whole file.
pub fn read(name: &str) -> Result<Vec<u8>> {
    let len = size(name)?;
    let mut buf = alloc::vec![0u8; len];
    let n = check(cstr::with(name, |n| {
        pda_call!(file_read(
            n,
            buf.as_mut_ptr() as *mut c_void,
            len.min(i32::MAX as usize) as c_int
        ))
    }))?;
    buf.truncate(n as usize);
    Ok(buf)
}

/// The whole file as text (invalid UTF-8 shown as U+FFFD).
pub fn read_to_string(name: &str) -> Result<String> {
    read(name).map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// Writes a 1-bit picture (rows of `(w + 7) / 8` bytes, 1 = ink) as a black-and-white PNG
/// in the app's folder (revision 10).
pub fn save_png(name: &str, w: i32, h: i32, bits: &[u8]) -> Result<()> {
    if crate::api_version().1 < 10 || w < 1 || h < 1 || bits.len() < crate::bitmap_len(w, h) {
        return Err(crate::Error::Invalid);
    }
    check(cstr::with(name, |n| {
        pda_call!(bitmap_save_png(n, w, h, bits.as_ptr()))
    }))
    .map(drop)
}

/// Replaces the file with `data`.
pub fn write(name: &str, data: impl AsRef<[u8]>) -> Result<()> {
    let d = data.as_ref();
    if d.len() > i32::MAX as usize {
        return Err(crate::Error::Invalid);
    }
    check(cstr::with(name, |n| {
        pda_call!(file_write(n, d.as_ptr() as *const c_void, d.len() as c_int))
    }))
    .map(drop)
}

pub fn remove(name: &str) -> Result<()> {
    check(cstr::with(name, |n| pda_call!(file_remove(n)))).map(drop)
}

/// The names of the app's files (in no particular order).
pub fn list() -> Vec<String> {
    let mut out = Vec::new();
    let mut buf = [0u8; sys::PDA_FILE_NAME_MAX as usize + 1];
    for i in 0.. {
        let r = pda_call!(file_list(
            i,
            buf.as_mut_ptr() as *mut core::ffi::c_char,
            buf.len() as c_int
        ));
        if r != 1 {
            break;
        }
        out.push(cstr::from_buf(&buf));
    }
    out
}
