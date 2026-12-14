//! The microphone, built in or a module's (revision 39): the sound as 16-bit samples, one
//! channel, [`RATE`] a second. The manifest needs `"mic": true`, and the user is asked the
//! first time.
//!
//! [`open`] turns it on; [`crate::Event::Mic`] then comes about 16 times a second, and
//! [`read`] takes what waits. Only the last half second is kept. It closes with the app.

use crate::sys::{self, pda_call};
use crate::{api_version, check, Error, Result};

/// Samples a second.
pub const RATE: u32 = sys::PDA_MIC_RATE as u32;

fn new_enough() -> bool {
    api_version().1 >= 39
}

/// Turns it on. `Error::Denied` (the user, or the manifest, says no), `Error::NotFound` (no
/// microphone), `Error::NoMemory` (it takes about 40 KB while open).
pub fn open() -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(pda_call!(mic_open())).map(|_| ())
}

pub fn close() {
    if new_enough() {
        pda_call!(mic_close());
    }
}

/// Takes the samples waiting, the oldest first; how many were put in `out`.
pub fn read(out: &mut [i16]) -> usize {
    if !new_enough() {
        return 0;
    }
    let max = out.len().min(i32::MAX as usize) as i32;
    pda_call!(mic_read(out.as_mut_ptr(), max)).max(0) as usize
}

/// The loudest of the last moment, 0..=100.
pub fn level() -> u32 {
    if new_enough() {
        pda_call!(mic_level()).max(0) as u32
    } else {
        0
    }
}
