//! Glance cards (revision 51): the app's short summary, two lines at most ("Water the fern
//! tomorrow", "3 new stories"), shown above the launcher's icons and by apps such as Today,
//! only when the user has turned glance cards on in Settings (they are off at first).
//! Tapping the card opens the app. It stays after the app stops; a background run may change it.

use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::c_int;

use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};

fn new_enough() -> bool {
    api_version().1 >= 51
}

/// An app's card, as [`all`] gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Glance {
    /// The app's id.
    pub app: String,
    /// Its name, as the launcher shows it.
    pub name: String,
    /// Its text, `'\n'` between the lines.
    pub text: String,
    /// When it was set (local time, as [`crate::time::now`]).
    pub changed: i64,
}

/// Sets the app's card: up to two lines, 80 bytes (`Error::Limit` if longer). Setting the
/// same text again changes nothing.
pub fn set(text: &str) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(cstr::with(text, |t| pda_call!(glance_set(t)))).map(drop)
}

/// Takes the app's card away.
pub fn clear() {
    if new_enough() {
        pda_call!(glance_set(core::ptr::null()));
    }
}

/// Every app's card, the newest first; `Error::Denied` when the user has turned glance cards
/// off in Settings.
pub fn all() -> Result<Vec<Glance>> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    let mut buf: Vec<sys::pda_glance_t> = Vec::with_capacity(32);
    let n = check(pda_call!(glances(buf.as_mut_ptr(), 32 as c_int)))? as usize;
    unsafe { buf.set_len(n.min(32)) };
    Ok(buf
        .iter()
        .map(|g| Glance {
            app: text(&g.app),
            name: text(&g.name),
            text: text(&g.text),
            changed: g.changed,
        })
        .collect())
}

fn text(b: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = b.iter().map(|&c| c as u8).collect();
    cstr::from_buf(&bytes)
}
