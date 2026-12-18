//! Token fields (pda.h revision 57): short texts (people, tags, places) as rounded chips that
//! wrap from line to line, with room after them to type. A tap on the room types a new one in
//! place; Return, Tab, a comma or a semicolon makes it a token; Backspace with nothing typed
//! chooses the last one, and again takes it out; a tap on a token chooses it, with an x that
//! takes it out. News comes as [`Event::Tokens`](crate::Event::Tokens), one per change.
//! [`crate::ctl::set_items`] gives choices suggested while typing, [`crate::ctl::set_hint`] a
//! hint shown while it is empty.
use crate::ctl::{self, Rect};
use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_char, c_int};

/// Tokens a field holds.
pub const MAX_TOKENS: usize = sys::PDA_TOKENS_MAX as usize;
/// Bytes of UTF-8 in a token.
pub const TOKEN_MAX: usize = sys::PDA_TOKEN_MAX as usize;

/// What the user did ([`Event::Tokens`](crate::Event::Tokens)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// Made a token (it is the last).
    Added,
    /// Took the token at that index out (those after it moved down).
    Removed,
    /// Chose it.
    Chosen,
}

impl What {
    pub(crate) fn from_raw(k: u16) -> What {
        match k as u32 {
            sys::PDA_TOK_REMOVED => What::Removed,
            sys::PDA_TOK_CHOSEN => What::Chosen,
            _ => What::Added,
        }
    }
}

/// Adds token field `id`, empty.
pub fn add(id: u16, r: Rect) -> Result<()> {
    if api_version().1 < 57 {
        return Err(Error::Invalid);
    }
    check(pda_call!(ctl_tokens(id, r.x, r.y, r.w, r.h)))?;
    ctl::keep_tokens(id);
    Ok(())
}

/// Adds a token; returns its index (from 0). [`Error::Exists`] if it is there already (case
/// and accents ignored), [`Error::Limit`] when it holds [`MAX_TOKENS`].
pub fn push(id: u16, text: &str) -> Result<i32> {
    check(cstr::with(text, |t| pda_call!(tokens_add(id, t))))
}

/// Token `i`.
pub fn get(id: u16, i: i32) -> Result<String> {
    let mut buf = [0u8; TOKEN_MAX + 1];
    check(pda_call!(tokens_get(id, i, buf.as_mut_ptr() as *mut c_char, buf.len() as c_int)))?;
    Ok(cstr::from_buf(&buf))
}

/// Every token, in order.
pub fn all(id: u16) -> Vec<String> {
    (0..count(id).unwrap_or(0)).filter_map(|i| get(id, i).ok()).collect()
}

/// Takes token `i` out (those after it move down one).
pub fn remove(id: u16, i: i32) -> Result<()> {
    check(pda_call!(tokens_remove(id, i))).map(drop)
}

/// Takes every token out.
pub fn clear(id: u16) -> Result<()> {
    check(pda_call!(tokens_clear(id))).map(drop)
}

/// How many tokens it holds.
pub fn count(id: u16) -> Result<i32> {
    check(pda_call!(tokens_count(id)))
}
