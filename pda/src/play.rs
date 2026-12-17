//! Playing sounds on the speaker, built in or a module's (revision 49). Not the system's
//! sounds: for an alert use [`crate::sound`], which follows the user's choices.
//!
//! [`play`] starts a WAV file (IMA ADPCM or 16-bit PCM, one channel) and returns at once;
//! [`crate::Event::Played`] comes when it ends. One sound at a time: playing another stops
//! the first. It stops when the app stops.

use crate::sys::pda_call;
use crate::{api_version, check, cstr, Error, Result};

fn new_enough() -> bool {
    api_version().1 >= 49
}

/// How loud.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Volume {
    /// The speaker volume the user set in Settings ▸ Sounds.
    User,
    /// 0..=100.
    Level(u8),
}

/// Plays the WAV file `name`: a file in the app's folder, `"pkg:"` and a path in its package,
/// or the file the app was opened with. `Error::NotFound` (no speaker, or no such file),
/// `Error::Format`, `Error::Busy` (the microphone is open: they share the link),
/// `Error::NoMemory`, `Error::Denied` (while the device is off).
pub fn play(name: &str, volume: Volume) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    let v = match volume {
        Volume::User => -1,
        Volume::Level(l) => l.min(100) as i32,
    };
    check(cstr::with(name, |n| pda_call!(play(n, v)))).map(|_| ())
}

/// Stops the sound (no [`crate::Event::Played`]).
pub fn stop() {
    if new_enough() {
        pda_call!(play_stop());
    }
}

/// How far it has played, in ms, or `None` when nothing plays.
pub fn position() -> Option<u32> {
    if !new_enough() {
        return None;
    }
    let ms = pda_call!(play_position());
    if ms < 0 {
        None
    } else {
        Some(ms as u32)
    }
}
