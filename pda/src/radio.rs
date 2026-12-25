//! The FM / AM / shortwave / longwave radio (revision 69): a receiver built into the device or
//! on the Radio module ([`crate::Feature::Radio`]). Its sound goes to the speaker or headphones
//! by itself, so it goes on after the app stops and while the screen is off, until an app or
//! the user stops it. One radio for the whole device: the last call wins; music and the radio
//! take turns.
//!
//! Frequencies are in kHz in every band: 101.1 MHz FM is `101_100`, 810 kHz AM is `810`. Each
//! band's limits and step follow the user's region ([`band_limits`]). What changes comes as
//! [`crate::Event::Radio`] once the app has used a call here.

use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_char, c_int};

use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};

fn new_enough() -> bool {
    api_version().1 >= 69
}

/// The most presets the user may keep.
pub const PRESETS_MAX: usize = sys::PDA_RADIO_PRESETS_MAX as usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    Fm,
    /// Medium wave.
    Am,
    /// Shortwave, 2.3-23 MHz.
    Sw,
    /// Longwave, 153-279 kHz.
    Lw,
}

impl Band {
    fn raw(self) -> c_int {
        (match self {
            Band::Fm => sys::PDA_RADIO_FM,
            Band::Am => sys::PDA_RADIO_AM,
            Band::Sw => sys::PDA_RADIO_SW,
            Band::Lw => sys::PDA_RADIO_LW,
        }) as c_int
    }
    fn from_raw(b: i32) -> Band {
        match b as u32 {
            sys::PDA_RADIO_AM => Band::Am,
            sys::PDA_RADIO_SW => Band::Sw,
            sys::PDA_RADIO_LW => Band::Lw,
            _ => Band::Fm,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Off,
    /// The receiver is powering up.
    Starting,
    Tuning,
    /// Finding the next station (seconds, on AM).
    Seeking,
    Playing,
}

impl State {
    fn from_raw(s: i32) -> State {
        match s as u32 {
            sys::PDA_RADIO_STARTING => State::Starting,
            sys::PDA_RADIO_TUNING => State::Tuning,
            sys::PDA_RADIO_SEEKING => State::Seeking,
            sys::PDA_RADIO_PLAYING => State::Playing,
            _ => State::Off,
        }
    }
}

/// What the radio is doing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub state: State,
    /// The band and frequency (the last ones when off).
    pub band: Band,
    pub khz: u32,
    /// Signal strength in dBuV, 0 if not known; signal to noise in dB.
    pub rssi: i32,
    pub snr: i32,
    /// A station there, by the receiver's measure.
    pub station: bool,
    pub stereo: bool,
    pub muted: bool,
    /// Seconds until the sleep timer stops it.
    pub sleep_s: Option<u32>,
    /// RDS (FM): the programme type (0 none), the station's identity (0 none), its name and
    /// text ("" until they come, a few seconds after tuning).
    pub pty: u8,
    pub pi: u16,
    pub name: String,
    pub text: String,
    /// The id of the app that started it ("" for the system).
    pub owner: String,
}

/// One of the user's stations (the Radio app's list).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preset {
    pub band: Band,
    pub khz: u32,
    pub name: String,
}

/// What changed, in a [`crate::Event::Radio`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changed {
    /// Off, starting, tuning, seeking or playing (or muted, or the sleep timer).
    pub state: bool,
    /// The band or frequency.
    pub tuned: bool,
    /// Strength, stereo.
    pub signal: bool,
    /// The station's RDS name or identity.
    pub name: bool,
    /// Its RDS text or programme type.
    pub text: bool,
    /// It stopped: the receiver went away or stopped answering.
    pub error: bool,
}

impl Changed {
    pub(crate) fn from_raw(k: i32) -> Changed {
        let k = k as u32;
        Changed {
            state: k & sys::PDA_RADIO_EV_STATE != 0,
            tuned: k & sys::PDA_RADIO_EV_TUNED != 0,
            signal: k & sys::PDA_RADIO_EV_SIGNAL != 0,
            name: k & sys::PDA_RADIO_EV_NAME != 0,
            text: k & sys::PDA_RADIO_EV_TEXT != 0,
            error: k & sys::PDA_RADIO_EV_ERROR != 0,
        }
    }
}

/// Plays `band` at `khz` (`None`: where that band was last). `Error::NotFound`: no receiver;
/// `Error::Invalid`: the frequency is outside the band.
pub fn play(band: Band, khz: Option<u32>) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(pda_call!(radio_play(band.raw(), khz.unwrap_or(0)))).map(drop)
}

/// Another frequency in the band playing (or starts it).
pub fn tune(khz: u32) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(pda_call!(radio_tune(khz))).map(drop)
}

/// The next station up (`up`) or down, round the band's end.
pub fn seek(up: bool) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(pda_call!(radio_seek(if up { 1 } else { -1 }))).map(drop)
}

/// One step of the band up or down.
pub fn step(up: bool) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(pda_call!(radio_step(if up { 1 } else { -1 }))).map(drop)
}

pub fn stop() {
    if new_enough() {
        pda_call!(radio_stop());
    }
}

pub fn status() -> Status {
    let mut st: sys::pda_radio_status_t = unsafe { core::mem::zeroed() };
    if new_enough() {
        pda_call!(radio_status(&mut st));
    }
    Status {
        state: State::from_raw(st.state),
        band: Band::from_raw(st.band),
        khz: st.khz,
        rssi: st.rssi,
        snr: st.snr,
        station: st.valid != 0,
        stereo: st.stereo != 0,
        muted: st.muted != 0,
        sleep_s: if st.sleep_s >= 0 && new_enough() && st.state != 0 { Some(st.sleep_s as u32) } else { None },
        pty: st.pty.clamp(0, 31) as u8,
        pi: st.pi as u16,
        name: text(&st.name),
        text: text(&st.text),
        owner: text(&st.owner),
    }
}

/// The band's lowest and highest frequency and its step, in kHz, in the user's region.
pub fn band_limits(band: Band) -> Option<(u32, u32, u32)> {
    if !new_enough() {
        return None;
    }
    let (mut lo, mut hi, mut step) = (0u32, 0u32, 0u32);
    (pda_call!(radio_band(band.raw(), &mut lo, &mut hi, &mut step)) == 0).then_some((lo, hi, step))
}

/// The user's stations.
pub fn presets() -> Vec<Preset> {
    let mut out = Vec::new();
    if !new_enough() {
        return out;
    }
    let n = pda_call!(radio_preset_count()).max(0);
    for i in 0..n {
        let mut p: sys::pda_radio_preset_t = unsafe { core::mem::zeroed() };
        if pda_call!(radio_preset(i, &mut p)) != 0 {
            break;
        }
        out.push(Preset { band: Band::from_raw(p.band), khz: p.khz, name: text(&p.name) });
    }
    out
}

/// Adds a station to the user's list (or renames the one at that band and frequency): its
/// place. `Error::NoMemory`: the list is full; `Error::Io`: no card.
pub fn add_preset(band: Band, khz: u32, name: &str) -> Result<usize> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(cstr::with(name, |n| pda_call!(radio_preset_add(band.raw(), khz, n)))).map(|i| i as usize)
}

fn text(b: &[c_char]) -> String {
    let bytes: Vec<u8> = b.iter().map(|&c| c as u8).collect();
    cstr::from_buf(&bytes)
}
