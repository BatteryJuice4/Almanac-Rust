//! Music and podcasts (revision 53): the system's player plays a list of MP3, Opus or WAV
//! files in the background, on the speaker, headphones or Bluetooth, and it goes on when the
//! app stops or the screen goes off. The note in the launcher's title row opens Now Playing.
//!
//! What it does comes to the app that started it as [`crate::Event::Media`]. Any app may
//! pause, skip or stop it. Podcasts ([`Kind::Podcast`]) and audiobooks ([`Kind::Audiobook`],
//! revision 74) keep their place: [`saved_position`]. [`set_speed`] plays faster or slower
//! with the pitch kept (revision 74).

use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_char, c_int};

use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};

fn new_enough() -> bool {
    api_version().1 >= 53
}

/// The most names in one list.
pub const QUEUE_MAX: usize = sys::PDA_MEDIA_QUEUE_MAX as usize;

/// Where the names are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The app's own folder (plain names).
    App,
    /// The card's `PDA/music/`, names with up to three folders ("Album/01 Song.mp3").
    Music,
    /// The card's `PDA/podcasts/`, likewise.
    Podcast,
    /// The card's `PDA/audiobooks/` (revision 74): a folder a book, its files the chapters.
    Audiobook,
}

impl Kind {
    pub(crate) fn raw(self) -> c_int {
        (match self {
            Kind::App => 0,
            Kind::Music => sys::PDA_DOC_MUSIC,
            Kind::Podcast => sys::PDA_DOC_PODCAST,
            Kind::Audiobook => sys::PDA_DOC_AUDIOBOOK,
        }) as c_int
    }
    fn from_raw(k: i32) -> Kind {
        match k as u32 {
            sys::PDA_DOC_MUSIC => Kind::Music,
            sys::PDA_DOC_PODCAST => Kind::Podcast,
            sys::PDA_DOC_AUDIOBOOK => Kind::Audiobook,
            _ => Kind::App,
        }
    }
}

/// What the player is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Stopped,
    Playing,
    Paused,
}

impl State {
    fn from_raw(s: i32) -> State {
        match s as u32 {
            sys::PDA_MEDIA_PLAYING => State::Playing,
            sys::PDA_MEDIA_PAUSED => State::Paused,
            _ => State::Stopped,
        }
    }
}

/// A file's kind of sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Unknown,
    Mp3,
    Opus,
    Wav,
}

/// A file's tags (ID3 or Opus), empty where it has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tags {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// The track number, 0 if none.
    pub track: u32,
    /// Its length in ms, 0 if not known.
    pub length_ms: u32,
    pub format: Format,
}

impl Tags {
    fn from_raw(t: &sys::pda_media_tags_t) -> Tags {
        Tags {
            title: text(&t.title),
            artist: text(&t.artist),
            album: text(&t.album),
            track: t.track.max(0) as u32,
            length_ms: t.length_ms.max(0) as u32,
            format: match t.format as u32 {
                sys::PDA_MEDIA_FMT_MP3 => Format::Mp3,
                sys::PDA_MEDIA_FMT_OPUS => Format::Opus,
                sys::PDA_MEDIA_FMT_WAV => Format::Wav,
                _ => Format::Unknown,
            },
        }
    }
}

/// What [`status`] says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub state: State,
    /// The song's place in the list, from 0.
    pub index: usize,
    pub count: usize,
    pub position_ms: u32,
    pub length_ms: u32,
    pub kind: Kind,
    /// Its name, as it was given.
    pub name: String,
    /// The id of the app that started it.
    pub owner: String,
    pub tags: Tags,
}

/// What [`crate::Event::Media`] says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// Playing, paused or stopped.
    State(State),
    /// Another song started: its place in the list, from 0.
    Track(usize),
    /// The list played to its end.
    Ended,
    /// This song can't be played; it was skipped.
    Error(usize),
    Other(u16),
}

impl News {
    pub(crate) fn from_raw(key: u16, value: i16) -> News {
        match key as u32 {
            sys::PDA_MEDIA_EV_STATE => News::State(State::from_raw(value as i32)),
            sys::PDA_MEDIA_EV_TRACK => News::Track(value.max(0) as usize),
            sys::PDA_MEDIA_EV_ENDED => News::Ended,
            sys::PDA_MEDIA_EV_ERROR => News::Error(value.max(0) as usize),
            k => News::Other(k as u16),
        }
    }
}

/// Plays `names` (up to [`QUEUE_MAX`]) from `index`, `from_ms` into it. `Error::NotFound`,
/// `Error::Format` (it can't be played), `Error::Denied` (in a background run),
/// `Error::Invalid` (a bad name).
pub fn play<S: AsRef<str>>(kind: Kind, names: &[S], index: usize, from_ms: u32) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    if names.is_empty() || names.len() > QUEUE_MAX || index >= names.len() {
        return Err(Error::Invalid);
    }
    let owned: Vec<Vec<u8>> = names.iter().map(|n| cstr::owned(n.as_ref())).collect();
    let ptrs: Vec<*const c_char> = owned.iter().map(|o| o.as_ptr().cast()).collect();
    check(pda_call!(media_play(
        kind.raw(),
        ptrs.as_ptr(),
        ptrs.len() as c_int,
        index as c_int,
        from_ms.min(i32::MAX as u32) as i32
    )))
    .map(drop)
}

pub fn pause() {
    if new_enough() {
        pda_call!(media_pause());
    }
}

/// Goes on after [`pause`]; `false` if nothing was paused or it could not start.
pub fn resume() -> bool {
    new_enough() && pda_call!(media_resume()) == 0
}

pub fn stop() {
    if new_enough() {
        pda_call!(media_stop());
    }
}

/// `n` songs on (-1: back, which restarts a song past its first 3 s).
pub fn skip(n: i32) -> bool {
    new_enough() && pda_call!(media_skip(n as c_int)) == 0
}

pub fn seek(ms: u32) -> bool {
    new_enough() && pda_call!(media_seek(ms.min(i32::MAX as u32) as i32)) == 0
}

/// The speed of the list playing in percent, 50 to 200, the pitch kept (revision 74), from
/// where it is. A new list starts at 100. `false` on an older OS.
pub fn set_speed(percent: u32) -> bool {
    api_version().1 >= 74 && pda_call!(media_speed(percent.clamp(50, 200) as c_int)) > 0
}

/// The speed now, in percent (100 on an older OS).
pub fn speed() -> u32 {
    if api_version().1 >= 74 {
        pda_call!(media_speed(0)).max(0) as u32
    } else {
        100
    }
}

/// What plays now.
pub fn status() -> Status {
    let mut st: sys::pda_media_status_t = unsafe { core::mem::zeroed() };
    if new_enough() {
        pda_call!(media_status(&mut st));
    }
    Status {
        state: State::from_raw(st.state),
        index: st.index.max(0) as usize,
        count: st.count.max(0) as usize,
        position_ms: st.position_ms.max(0) as u32,
        length_ms: st.length_ms.max(0) as u32,
        kind: Kind::from_raw(st.kind),
        name: text(&st.name),
        owner: text(&st.owner),
        tags: Tags::from_raw(&st.tags),
    }
}

/// A file's tags.
pub fn tags(kind: Kind, name: &str) -> Result<Tags> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    let mut t: sys::pda_media_tags_t = unsafe { core::mem::zeroed() };
    check(cstr::with(name, |n| pda_call!(media_tags(kind.raw(), n, &mut t))))?;
    Ok(Tags::from_raw(&t))
}

/// Where a podcast or an audiobook's chapter was left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saved {
    Never,
    At(u32),
    Finished,
}

pub fn saved_position(kind: Kind, name: &str) -> Saved {
    if !new_enough() {
        return Saved::Never;
    }
    let r = cstr::with(name, |n| pda_call!(media_saved_position(kind.raw(), n)));
    if r == sys::PDA_MEDIA_FINISHED as c_int {
        Saved::Finished
    } else if r < 0 {
        Saved::Never
    } else {
        Saved::At(r as u32)
    }
}

fn text(b: &[c_char]) -> String {
    let bytes: Vec<u8> = b.iter().map(|&c| c as u8).collect();
    cstr::from_buf(&bytes)
}
