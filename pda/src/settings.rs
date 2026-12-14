//! The app's settings page (pda.h revision 19). Describe the page in `manifest.json` as
//! `"settings"` (headings, switches, choices, numbers and text; see the OS SDK's
//! `sdk/README.md`), and Settings ▸ App Settings shows it without starting the app. These read
//! and set its values; [`open`] shows the same page from inside the app. On an older
//! system the values read as 0 / `None` and nothing is saved.
use alloc::string::String;
use core::ffi::c_int;

use crate::cstr;
use crate::sys::pda_call;
use crate::{check, Error, Result};

fn new_enough() -> bool {
    crate::api_version().1 >= 19
}

/// A switch (0 or 1), a choice (its index from 0) or a number; 0 for a key the page
/// doesn't have.
pub fn int(key: &str) -> i32 {
    if !new_enough() {
        return 0;
    }
    cstr::with(key, |k| pda_call!(setting_int(k)))
}

/// A switch as a bool.
pub fn switch(key: &str) -> bool {
    int(key) != 0
}

/// A text's value, or a choice's name; `None` for a key the page doesn't have (or a
/// switch or number).
pub fn text(key: &str) -> Option<String> {
    if !new_enough() {
        return None;
    }
    let mut buf = [0u8; 64];
    let n = cstr::with(key, |k| {
        pda_call!(setting_text(
            k,
            buf.as_mut_ptr() as *mut _,
            buf.len() as c_int
        ))
    });
    if n < 0 {
        return None;
    }
    Some(String::from_utf8_lossy(&buf[..(n as usize).min(buf.len() - 1)]).into_owned())
}

/// Sets a switch (0/1), a choice's index or a number, and saves it. `Err(Invalid)` if the
/// page doesn't allow the value.
pub fn set_int(key: &str, value: i32) -> Result<()> {
    if !new_enough() {
        return Err(Error::Invalid);
    }
    check(cstr::with(key, |k| pda_call!(setting_set_int(k, value)))).map(|_| ())
}

/// Sets a text value (up to the page's `max` characters) and saves it.
pub fn set_text(key: &str, value: &str) -> Result<()> {
    if !new_enough() {
        return Err(Error::Invalid);
    }
    check(cstr::with2(key, value, |k, v| {
        pda_call!(setting_set_text(k, v))
    }))
    .map(|_| ())
}

/// Shows the app's settings page (the same one Settings ▸ App Settings shows), so the app can
/// keep a copy in its menu. True if the user changed something.
pub fn open() -> bool {
    new_enough() && pda_call!(settings_open())
}
