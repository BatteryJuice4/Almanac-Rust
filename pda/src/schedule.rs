//! Reminders and background runs (revision 44).
//!
//! A reminder rings at a set time even while the app is closed or the device is off: the
//! system's alarm alert, titled with the app's name, with Snooze. Afterwards the app gets
//! [`Event::Reminder`](crate::Event::Reminder): at once if it is open, else just after its next
//! `start`. An app with `"background": true` in its manifest can also run by itself while the
//! device is off ([`background_every`]); such a run starts with [`launch_reason`] giving
//! [`Launch::Background`]: nothing shows, dialogs return as cancelled, and the app should call
//! [`crate::exit`] when done (it is stopped after 30 seconds anyway).

use crate::sys::{self, pda_call};
use crate::{check, cstr, Error, Result};

/// Reminders each app has on a system before revision 72, numbered from 0.
pub const REMINDERS: i32 = sys::PDA_REMINDERS as i32;
/// Reminders each app has since revision 72 (0 to 63).
pub const REMINDERS_MAX: i32 = sys::PDA_REMINDERS_MAX as i32;

/// How many reminders this system gives the app: [`REMINDERS_MAX`] since revision 72, else
/// [`REMINDERS`].
pub fn reminders() -> i32 {
    if crate::api_version().1 >= 72 {
        REMINDERS_MAX
    } else {
        REMINDERS
    }
}
/// The shortest time between background runs, in minutes.
pub const BACKGROUND_MIN: i32 = sys::PDA_BACKGROUND_MIN as i32;

/// Sets reminder `slot` for `when` (local time, as [`crate::time::now`]) with a short text (up
/// to 39 bytes). `Error::Invalid` for a slot out of range or a time already past,
/// `Error::Limit` when the device's reminders are all in use.
pub fn remind(slot: i32, when: i64, text: &str) -> Result<()> {
    if crate::api_version().1 < 44 {
        return Err(Error::Invalid);
    }
    check(cstr::with(text, |t| pda_call!(reminder_set(slot, when, t)))).map(|_| ())
}

/// Clears reminder `slot`.
pub fn clear(slot: i32) {
    if crate::api_version().1 >= 44 {
        cstr::with("", |t| pda_call!(reminder_set(slot, 0, t)));
    }
}

/// The time reminder `slot` is set for, or `None` (none, or it rang).
pub fn reminder(slot: i32) -> Option<i64> {
    if crate::api_version().1 < 44 {
        return None;
    }
    let t = pda_call!(reminder_get(slot));
    if t >= 0 { Some(t) } else { None }
}

/// Runs the app every `minutes` (at least [`BACKGROUND_MIN`]) while the device is off; 0 stops.
/// The user is asked the first time: `Error::Denied` if they said no, or the manifest lacks
/// `"background": true`.
pub fn background_every(minutes: i32) -> Result<()> {
    if crate::api_version().1 < 44 {
        return Err(Error::Denied);
    }
    check(pda_call!(background_every(minutes))).map(|_| ())
}

/// Why the app was started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Launch {
    /// The user opened it.
    Normal,
    /// A background run: no screen.
    Background,
    /// Revision 45: started to open a link or a file ([`crate::handoff::launch_text`]).
    Open,
    /// Revision 45: started with text sent to it ([`crate::handoff::launch_text`]).
    Share,
}

/// Why the app was started; the same until it stops.
pub fn launch_reason() -> Launch {
    if crate::api_version().1 < 44 {
        return Launch::Normal;
    }
    match pda_call!(launch_reason()) {
        r if r == sys::PDA_LAUNCH_BACKGROUND as i32 => Launch::Background,
        r if r == sys::PDA_LAUNCH_OPEN as i32 => Launch::Open,
        r if r == sys::PDA_LAUNCH_SHARE as i32 => Launch::Share,
        _ => Launch::Normal,
    }
}
