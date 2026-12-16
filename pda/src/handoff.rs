//! Opening things in other apps (revision 45). [`open`] hands a link (`"mailto:..."`,
//! `"sms:..."`, `"https://..."`) or a file (a full `/sd/...` path, or a name in the app's own
//! folder) to the app that opens it; [`share`] offers text to the apps that take it (Send To).
//! The other way round, list what your app opens in the manifest (`"opens": ["postcard:",
//! ".card"]`, `"receives": ["text"]`): it then starts with [`crate::schedule::launch_reason`]
//! giving [`crate::schedule::Launch::Open`] or [`crate::schedule::Launch::Share`], and
//! [`launch_text`] says what. A file it was opened with can be read by its full path with
//! [`crate::fs::read`], never written.

use alloc::string::String;
use alloc::vec;

use crate::sys::{self, pda_call};
use crate::{check, cstr, Error, Result};

/// The longest link, path or text, in bytes.
pub const SHARE_MAX: usize = sys::PDA_SHARE_MAX as usize - 1;

fn result(rc: i32) -> Result<bool> {
    check(rc).map(|n| n == 1)
}

/// Hands `what` to the app that opens it; the user chooses when several can. `Ok(true)`: an
/// app was chosen and starts when this one returns; `Ok(false)`: the user cancelled;
/// `Err(Error::NotFound)`: no app opens it.
pub fn open(what: &str) -> Result<bool> {
    if crate::api_version().1 < 45 {
        return Err(Error::Denied);
    }
    result(cstr::with(what, |w| pda_call!(open(w))))
}

/// Offers `text` to the apps that take it (Send To): Memo Pad, To Do, Mail and card apps
/// whose manifest says `"receives": ["text"]`. Returns as [`open`].
pub fn share(text: &str) -> Result<bool> {
    if crate::api_version().1 < 45 {
        return Err(Error::Denied);
    }
    result(cstr::with(text, |t| pda_call!(share(t))))
}

/// The link, the file's full path or the text the app was started with; `None` when it was
/// started otherwise.
pub fn launch_text() -> Option<String> {
    if crate::api_version().1 < 45 {
        return None;
    }
    let mut buf = vec![0u8; sys::PDA_SHARE_MAX as usize];
    let n = pda_call!(launch_text(buf.as_mut_ptr() as *mut core::ffi::c_char, buf.len() as i32));
    if n < 0 {
        return None;
    }
    buf.truncate(n as usize);
    Some(String::from_utf8_lossy(&buf).into_owned())
}
