//! The screen reader (revision 77). The user may turn it on (Settings ▸ Comfort): it says aloud
//! what is tapped or reached with the keys. The system's controls say what they are by
//! themselves; what an app draws itself (a gadget, a canvas, a game's board) it cannot read, so
//! the app tells it with [`say`].
//!
//! In [`Mode::Touch`] ("touch to hear") a first tap only says what is there and a second tap on
//! the same place acts. After [`describe`]`(true)`, a first tap on the app's own drawing comes
//! as [`crate::Event::Describe`]: answer with [`say`] what is at that place.

use core::ffi::c_int;

use crate::sys::{self, pda_call};
use crate::{api_version, cstr};

fn new_enough() -> bool {
    api_version().1 >= 77
}

/// What the screen reader does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Off (or a system older than revision 77): nothing is said.
    Off,
    /// Taps work as ever; it says what they reach.
    On,
    /// Touch to hear: a first tap says what is there, a second tap on it acts.
    Touch,
}

/// The screen reader's mode. An app may skip building text when it is [`Mode::Off`].
pub fn mode() -> Mode {
    if !new_enough() {
        return Mode::Off;
    }
    match pda_call!(say_mode()) as u32 {
        sys::PDA_SAY_ON => Mode::On,
        sys::PDA_SAY_TOUCH => Mode::Touch,
        _ => Mode::Off,
    }
}

/// Says `text` in place of what waits to be said (the newest wins): the user's selection, the
/// place the keys are on, what a tap changed ("Bishop, e4"). Nothing happens while it is off.
pub fn say(text: &str) {
    if new_enough() {
        cstr::with(text, |t| pda_call!(say(t)));
    }
}

/// Adds `text` to what waits to be said.
pub fn say_more(text: &str) {
    if new_enough() {
        cstr::with(text, |t| pda_call!(say_more(t)));
    }
}

/// In touch to hear, a first tap on the app's own drawing comes as
/// [`crate::Event::Describe`] (`on`), or does nothing. Off at the app's start.
pub fn describe(on: bool) {
    if new_enough() {
        pda_call!(say_describe(on as c_int));
    }
}
