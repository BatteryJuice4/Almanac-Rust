//! Field checks (pda.h revision 60): what a field's text must be. A field is checked when the
//! cursor leaves it, and from then on as the user types, so a problem goes away as soon as it is
//! mended; [`form`] checks every field at once (for a Save button). A problem shows as a solid
//! underline, a "!" and a short message in the small font under the field: leave
//! `Font::Small.height() + 1` pixels free there. No events.
use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};
use alloc::string::String;
use core::ffi::c_char;

/// Something must be typed.
pub const REQUIRED: u32 = sys::PDA_CHECK_REQUIRED;
/// A whole number from min to max.
pub const NUMBER: u32 = sys::PDA_CHECK_NUMBER;
/// min to max characters (an empty field passes unless [`REQUIRED`]).
pub const LENGTH: u32 = sys::PDA_CHECK_LENGTH;
/// An email address.
pub const EMAIL: u32 = sys::PDA_CHECK_EMAIL;
/// The longest message, in bytes.
pub const PROBLEM_MAX: usize = sys::PDA_PROBLEM_MAX as usize;

/// What field `id` must hold: [`REQUIRED`], [`NUMBER`], [`LENGTH`], [`EMAIL`] (NUMBER and LENGTH
/// share min and max: not both); 0 takes the checks away.
pub fn set(id: u16, flags: u32, min: i32, max: i32) -> Result<()> {
    if api_version().1 < 60 {
        return Err(Error::Invalid);
    }
    check(pda_call!(ctl_set_check(id, flags, min, max))).map(drop)
}

/// The app's own message under field `id`, shown at once and kept until `None`; it goes before
/// the field's checks.
pub fn set_problem(id: u16, message: Option<&str>) -> Result<()> {
    match message {
        Some(m) => check(cstr::with(m, |t| pda_call!(ctl_set_problem(id, t)))).map(drop),
        None => check(pda_call!(ctl_set_problem(id, core::ptr::null()))).map(drop),
    }
}

/// The problem with field `id`'s text now (whether or not it shows yet), or `None`.
pub fn problem(id: u16) -> Option<String> {
    let mut buf = [0u8; PROBLEM_MAX + 1];
    let r = pda_call!(ctl_get_problem(id, buf.as_mut_ptr() as *mut c_char, buf.len() as i32));
    if r <= 0 {
        return None;
    }
    let n = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    Some(String::from_utf8_lossy(&buf[..n]).into_owned())
}

/// Checks every field that has checks, shows their problems, puts the cursor in the first one
/// and returns how many there are.
pub fn form() -> usize {
    let n = pda_call!(form_check());
    if n > 0 { n as usize } else { 0 }
}
