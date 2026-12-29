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

/// Part of the file: up to `buf.len()` bytes from `offset` (revision 32); the number
/// read, 0 at or past the end. For files too big to read whole.
pub fn read_at(name: &str, offset: u32, buf: &mut [u8]) -> Result<usize> {
    if crate::api_version().1 < 32 {
        return Err(crate::Error::Invalid);
    }
    check(cstr::with(name, |n| {
        pda_call!(file_read_at(n, offset, buf.as_mut_ptr() as *mut c_void, buf.len().min(i32::MAX as usize) as c_int))
    }))
    .map(|n| n as usize)
}

/// Adds `data` at the end of a file, making it if missing (revision 36). With
/// [`write_at`] and [`rename`], for files too big to write at once; not power-safe like
/// [`write`]: write under a working name and rename it into place when complete.
pub fn append(name: &str, data: impl AsRef<[u8]>) -> Result<()> {
    if crate::api_version().1 < 36 {
        return Err(crate::Error::Invalid);
    }
    let d = data.as_ref();
    check(cstr::with(name, |n| pda_call!(file_append(n, d.as_ptr() as *const c_void, d.len().min(i32::MAX as usize) as c_int)))).map(drop)
}

/// Writes `data` over an existing file from `offset` (at most its size), growing it past
/// its end (revision 36). Not power-safe.
pub fn write_at(name: &str, offset: u32, data: impl AsRef<[u8]>) -> Result<()> {
    if crate::api_version().1 < 36 {
        return Err(crate::Error::Invalid);
    }
    let d = data.as_ref();
    check(cstr::with(name, |n| {
        pda_call!(file_write_at(n, offset, d.as_ptr() as *const c_void, d.len().min(i32::MAX as usize) as c_int))
    }))
    .map(drop)
}

/// Renames one of the app's files, replacing `to` if it is there (revision 36).
pub fn rename(from: &str, to: &str) -> Result<()> {
    if crate::api_version().1 < 36 {
        return Err(crate::Error::Invalid);
    }
    check(cstr::with(from, |f| cstr::with(to, |t| pda_call!(file_rename(f, t))))).map(drop)
}

/// A card folder of documents: where [`save_document`] puts a copy for another app
/// (revision 30), and the folders [`documents`] and [`read_document`] read (revision 32).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocKind {
    /// The card's `PDA/books/`, where Reader lists it (`".md"` or `".txt"`).
    Book,
    /// `PDA/maps/`: map files made on a computer (read only).
    Map,
    /// `PDA/tracks/`: the GPS app's GPX tracks (read only). The manifest needs
    /// `"tracks": true`, and the user is asked once: `Err(Error::Denied)` otherwise.
    Track,
    /// `PDA/music/` (revision 53): MP3, Opus and WAV files, names with up to three folders,
    /// sorted (read only; play them with [`crate::media`]).
    Music,
    /// `PDA/podcasts/` (revision 53), likewise; [`remove_document`] deletes an episode and
    /// [`crate::net::download`] fetches one.
    Podcast,
    /// `PDA/audiobooks/` (revision 74): a folder a book, its files the chapters (read only).
    Audiobook,
}

impl DocKind {
    fn raw(self) -> c_int {
        (match self {
            DocKind::Book => sys::PDA_DOC_BOOK,
            DocKind::Map => sys::PDA_DOC_MAP,
            DocKind::Track => sys::PDA_DOC_TRACK,
            DocKind::Music => sys::PDA_DOC_MUSIC,
            DocKind::Podcast => sys::PDA_DOC_PODCAST,
            DocKind::Audiobook => sys::PDA_DOC_AUDIOBOOK,
        }) as c_int
    }
}

/// The names of the files in a document folder (revision 32; not hidden files or
/// subfolders), in no particular order. `Err(Error::NotFound)` when there is no card.
pub fn documents(kind: DocKind) -> Result<Vec<String>> {
    if crate::api_version().1 < 32 {
        return Err(crate::Error::Invalid);
    }
    let mut out = Vec::new();
    let mut buf = [0u8; 256];
    for i in 0.. {
        let r = check(pda_call!(doc_list(kind.raw(), i, buf.as_mut_ptr().cast(), buf.len() as c_int)))?;
        if r != 1 {
            break;
        }
        out.push(cstr::from_buf(&buf));
    }
    Ok(out)
}

/// A document's size in bytes (revision 32).
pub fn document_size(kind: DocKind, name: &str) -> Result<usize> {
    if crate::api_version().1 < 32 {
        return Err(crate::Error::Invalid);
    }
    check(cstr::with(name, |n| pda_call!(doc_size(kind.raw(), n)))).map(|n| n as usize)
}

/// Part of a document: up to `buf.len()` bytes from `offset` (revision 32); the number
/// read, 0 at or past the end.
pub fn read_document(kind: DocKind, name: &str, offset: u32, buf: &mut [u8]) -> Result<usize> {
    if crate::api_version().1 < 32 {
        return Err(crate::Error::Invalid);
    }
    check(cstr::with(name, |n| {
        pda_call!(doc_read(kind.raw(), n, offset, buf.as_mut_ptr() as *mut c_void, buf.len().min(i32::MAX as usize) as c_int))
    }))
    .map(|n| n as usize)
}

/// Deletes a podcast episode (revision 53; only [`DocKind::Podcast`]), stopping it if it plays.
pub fn remove_document(kind: DocKind, name: &str) -> Result<()> {
    if crate::api_version().1 < 53 {
        return Err(crate::Error::Invalid);
    }
    check(cstr::with(name, |n| pda_call!(doc_remove(kind.raw(), n)))).map(drop)
}

/// The largest document [`save_document`] takes.
pub const DOC_MAX: usize = sys::PDA_DOC_MAX as usize;

/// Saves `data` as a new file for another app (revision 30): for [`DocKind::Book`], in the
/// card's `PDA/books/` for Reader, `ext` `".md"` or `".txt"`. The system names it from
/// `title` (characters a file name can't hold become '-') and adds " 2", " 3"... when the
/// name is taken: it never replaces a file. Returns the file name used;
/// `Err(Error::NotFound)` when there is no card, `Err(Error::Invalid)` on a system older
/// than revision 30.
pub fn save_document(kind: DocKind, title: &str, ext: &str, data: impl AsRef<[u8]>) -> Result<String> {
    if crate::api_version().1 < 30 {
        return Err(crate::Error::Invalid);
    }
    let data = data.as_ref();
    if kind != DocKind::Book {
        return Err(crate::Error::Invalid);
    }
    let k = kind.raw();
    let mut saved = [0u8; sys::PDA_DOC_TITLE_MAX as usize + 16];
    check(cstr::with2(title, ext, |t, e| {
        pda_call!(save_document(
            k,
            t,
            e,
            data.as_ptr() as *const c_void,
            data.len().min(i32::MAX as usize) as c_int,
            saved.as_mut_ptr().cast(),
            saved.len() as c_int
        ))
    }))?;
    Ok(cstr::from_buf(&saved))
}
