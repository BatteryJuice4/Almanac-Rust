//! Languages (revision 33): the user's list, the app's language and its translated text.
//!
//! The manifest lists the languages the app's text comes in, its default first
//! (`"languages": ["en", "de"]`; without the key, English only), and may give its name in
//! others (`"names": {"de": "Obststand"}`). The system picks the app's language when the
//! app starts: the user's first language (Settings ▸ Language) the app has, also as a
//! shorter or regional form, else the app's default. The text comes from string files in
//! the package, `lang/<tag>.txt`, one per listed language:
//!
//! ```text
//! # comment
//! greeting = Hello, {1}!
//! items.one = {1} item
//! items.other = {1} items
//! ```
use crate::cstr;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::ffi::c_char;
use core::ptr;

use crate::sys::{pda_call, PDA_LANG_TAG_MAX};

const TAG_BUF: usize = PDA_LANG_TAG_MAX as usize + 1;

/// The user's languages in order as BCP 47 tags (`"de-CH"`, `"es-419"`); never empty.
pub fn languages() -> Vec<String> {
    let mut out = Vec::new();
    for i in 0..8 {
        let mut buf = [0u8; TAG_BUF];
        let n = pda_call!(language(i, buf.as_mut_ptr() as *mut c_char, TAG_BUF as i32));
        if n <= 0 {
            break;
        }
        out.push(cstr::from_buf(&buf));
    }
    out
}

/// The language this app shows: one of its manifest's `"languages"`.
pub fn app_language() -> String {
    let mut buf = [0u8; TAG_BUF];
    pda_call!(app_language(buf.as_mut_ptr() as *mut c_char, TAG_BUF as i32));
    cstr::from_buf(&buf)
}

/// `key`'s text in the app's language, falling back to its default language's string file
/// and then to `key` itself. `{1}`..`{9}` are replaced by `args`. When `args[0]` is a
/// whole number, `"key.one"`, `"key.few"`... is looked up first as the language's plural
/// rules say, then `"key.other"`:
///
/// ```ignore
/// let n = 2;
/// pda::tr("apples", &[&format!("{n}")]); // "2 Äpfel im Korb" in German
/// ```
pub fn tr(key: &str, args: &[&str]) -> String {
    let owned: Vec<Vec<u8>> = args.iter().take(9).map(|a| cstr::owned(a)).collect();
    let mut ptrs: Vec<*const c_char> = owned.iter().map(|a| a.as_ptr() as *const c_char).collect();
    ptrs.push(ptr::null());
    // A string file holds up to 32 KB; most texts fit the first try.
    for cap in [1024usize, 32 * 1024 + 1] {
        let mut buf = vec![0u8; cap];
        let n = cstr::with(key, |k| {
            pda_call!(tr(k, buf.as_mut_ptr() as *mut c_char, cap as i32, ptrs.as_ptr()))
        });
        if (n as usize) + 4 < cap - 1 || cap > 1024 {
            return cstr::from_buf(&buf);
        }
    }
    String::new()
}
