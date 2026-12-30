//! Text read aloud with the system's voices (revision 75): SVOX Pico, as Reader's Read Aloud,
//! in English (US, UK), German, Spanish, French and Italian, clear rather than lifelike. The
//! voices are files on the card (`PDA/voices`); one takes 2 to 2.5 MB of the app's memory while
//! open, so [`open`] works where the app heap is big enough (the 16 MB boards). Only while the
//! app is open: the voice closes when it stops.
//!
//! Text goes in as parts, a sentence or a verse each, with a number of the app's ([`say`]);
//! [`crate::Event::Speech`] says when a part starts being heard ([`News::Now`]), when all is
//! heard ([`News::Done`]) and when the sound stopped by itself ([`News::Stopped`]).
//!
//! Revision 76: after [`set_words`]`(true)`, [`News::Word`] comes as the voice reaches each
//! word, and [`word`] says which: its place in the part's text, to highlight it.

use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::c_int;

use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};

fn new_enough() -> bool {
    api_version().1 >= 75
}

/// The longest part, in bytes.
pub const PART_MAX: usize = sys::PDA_SPEECH_PART as usize;

/// What happened to the speech.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// The part with this tag is being heard now.
    Now(u16),
    /// Everything queued has been heard.
    Done,
    /// The sound stopped by itself (the headphones went, an alarm, a call).
    Stopped,
    /// The voice reached a word of the part with this tag (revision 76, after
    /// [`set_words`]): [`word`] says which.
    Word(u16),
    /// Something newer.
    Other,
}

impl News {
    pub(crate) fn from_raw(key: u16, value: i16) -> News {
        match key as u32 {
            sys::PDA_SPEECH_EV_NOW => News::Now(value.max(0) as u16),
            sys::PDA_SPEECH_EV_DONE => News::Done,
            sys::PDA_SPEECH_EV_STOPPED => News::Stopped,
            sys::PDA_SPEECH_EV_WORD => News::Word(value.max(0) as u16),
            _ => News::Other,
        }
    }
}

/// The voices on the card ("en-US", "de-DE", ...); none on an older system.
pub fn voices() -> Vec<String> {
    let mut out = Vec::new();
    if !new_enough() {
        return out;
    }
    let mut buf = [0u8; 16];
    let mut i = 0;
    while pda_call!(speech_voice(i, buf.as_mut_ptr().cast(), buf.len() as c_int)) == 0 {
        out.push(cstr::from_buf(&buf));
        i += 1;
    }
    out
}

/// Loads a voice: `None` the user's own, `Some("es")` that language's, `Some("en-GB")` that
/// one. `Error::NotFound` (not on the card, or an older system), `Error::NoMemory`,
/// `Error::Format` (damaged files), `Error::Denied` (in a background run).
pub fn open(voice: Option<&str>) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(match voice {
        Some(v) => cstr::with(v, |p| pda_call!(speech_open(p))),
        None => pda_call!(speech_open(core::ptr::null())),
    })
    .map(drop)
}

/// Gives the voice's memory back.
pub fn close() {
    if new_enough() {
        pda_call!(speech_close());
    }
}

/// Queues a part (cut to [`PART_MAX`] bytes, at a character's edge) with `tag`.
/// `Error::Busy`: a few parts wait already (say more at the next [`News::Now`]);
/// `Error::NotFound`: no voice is open.
pub fn say(text: &str, tag: u16) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    let mut end = text.len().min(PART_MAX);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let t = &text[..end];
    check(pda_call!(speech_say(t.as_ptr().cast(), t.len() as c_int, tag.min(32767) as c_int))).map(drop)
}

/// Drops what is queued and stops the sound; the voice stays open.
pub fn stop() {
    if new_enough() {
        pda_call!(speech_stop());
    }
}

/// Parts queued and not yet heard, the one heard now included.
pub fn queued() -> usize {
    if new_enough() {
        pda_call!(speech_queued()).max(0) as usize
    } else {
        0
    }
}

/// Sets the speed, 50 to 200 percent.
pub fn set_speed(percent: u32) {
    if new_enough() {
        pda_call!(speech_speed(percent.clamp(50, 200) as c_int));
    }
}

/// The speed now, in percent.
pub fn speed() -> u32 {
    if new_enough() {
        pda_call!(speech_speed(0)).max(0) as u32
    } else {
        100
    }
}

/// [`News::Word`] wanted (revision 76; off when a voice is opened).
pub fn set_words(on: bool) {
    if api_version().1 >= 76 {
        pda_call!(speech_words(on as c_int));
    }
}

/// The word heard now: its part's tag, and where it is in that part's text (a byte range,
/// without the punctuation around it). None between parts, or on an older system.
pub fn word() -> Option<(u16, core::ops::Range<usize>)> {
    if api_version().1 < 76 {
        return None;
    }
    let (mut at, mut len): (c_int, c_int) = (0, 0);
    let tag = pda_call!(speech_word(&mut at, &mut len));
    if tag < 0 {
        return None;
    }
    let at = at.max(0) as usize;
    Some((tag as u16, at..at + len.max(0) as usize))
}
