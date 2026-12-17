//! Bluetooth LE devices near the Almanac: sensors, lamps, a board of your own (revision 50).
//! The manifest needs `"bluetooth": true`; the user is asked the first time, and asked to turn
//! Bluetooth on if it is off.
//!
//! Everything answers later in [`crate::Event::Ble`]: [`scan`] looks around for a few seconds,
//! [`devices`] lists what it found, [`connect`] joins one of them, then [`read`], [`write`] and
//! [`subscribe`] work on its characteristics, one at a time. UUIDs are text: `"180d"` for one of
//! Bluetooth's own 16-bit numbers, or a whole UUID. One device at a time, unpaired; it all ends
//! when the app stops.

use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_char, c_int, c_void};

use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};

fn new_enough() -> bool {
    api_version().1 >= 50
}

/// A device the last scan found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// `"C4:11:22:33:44:55"`: give it to [`connect`].
    pub addr: String,
    /// Its name, or `""` when it gave none.
    pub name: String,
    /// Signal strength in dBm (nearer is higher, -40 close by, -90 far).
    pub rssi: i16,
}

/// What happened, in [`crate::Event::Ble`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// The scan ended: how many devices it found ([`devices`]), or why not.
    Scanned(Result<usize>),
    /// [`connect`] worked, or why not (`NotFound`: it went away).
    Connected(Result<()>),
    /// The read, write or subscription ended: for a read, the bytes waiting for [`value`].
    /// `NotFound`: no such service or characteristic, or it can't do that; `Denied`: the device
    /// wants pairing.
    Done(Result<usize>),
    /// A subscribed characteristic sent a value: take it with [`value`].
    Value,
    /// The device left, or Bluetooth went off.
    Gone,
}

impl News {
    pub(crate) fn from_raw(key: u16, value: i16) -> News {
        let v = value as i32;
        match key as u32 {
            sys::PDA_BLE_SCANNED => News::Scanned(check(v).map(|n| n as usize)),
            sys::PDA_BLE_CONNECTED => News::Connected(check(v).map(drop)),
            sys::PDA_BLE_DONE => News::Done(check(v).map(|n| n as usize)),
            sys::PDA_BLE_VALUE => News::Value,
            _ => News::Gone,
        }
    }
}

/// Looks for devices for a few seconds, only those advertising `service` if given.
/// `Error::Denied` (the user said no, or the device is off), `Error::NotFound` (no Bluetooth).
pub fn scan(service: Option<&str>) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(cstr::with(service.unwrap_or(""), |s| pda_call!(ble_scan(s)))).map(drop)
}

/// What the last scan found, strongest first.
pub fn devices() -> Vec<Device> {
    if !new_enough() {
        return Vec::new();
    }
    let mut buf: [sys::pda_ble_device_t; 16] = unsafe { core::mem::zeroed() };
    let n = pda_call!(ble_devices(buf.as_mut_ptr(), buf.len() as c_int));
    let n = (n.max(0) as usize).min(buf.len());
    buf[..n]
        .iter()
        .map(|d| Device {
            addr: text(&d.addr),
            name: text(&d.name),
            rssi: d.rssi,
        })
        .collect()
}

fn text(b: &[c_char]) -> String {
    let bytes: Vec<u8> = b.iter().map(|&c| c as u8).collect();
    cstr::from_buf(&bytes)
}

/// Connects to a device the last scan found, by its address; [`News::Connected`] follows.
pub fn connect(addr: &str) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(cstr::with(addr, |a| pda_call!(ble_connect(a)))).map(drop)
}

/// Disconnects (no [`News::Gone`] for that).
pub fn disconnect() {
    if new_enough() {
        pda_call!(ble_disconnect());
    }
}

/// Reads a characteristic; [`News::Done`] follows with the length, then [`value`].
/// `Error::Busy` while another operation runs, `Error::NotFound` when not connected.
pub fn read(service: &str, characteristic: &str) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(cstr::with2(service, characteristic, |s, c| pda_call!(ble_read(s, c)))).map(drop)
}

/// Writes up to 244 bytes; [`News::Done`] follows. `confirmed: false` writes without a
/// response (faster, but nobody says it arrived).
pub fn write(service: &str, characteristic: &str, data: &[u8], confirmed: bool) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    let flags = if confirmed { 0 } else { sys::PDA_BLE_NO_RESPONSE as c_int };
    check(cstr::with2(service, characteristic, |s, c| {
        pda_call!(ble_write(s, c, data.as_ptr() as *const c_void, data.len() as c_int, flags))
    }))
    .map(drop)
}

/// Turns a characteristic's notifications on or off; [`News::Done`] follows, then a
/// [`News::Value`] for each value it sends.
pub fn subscribe(service: &str, characteristic: &str, on: bool) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(cstr::with2(service, characteristic, |s, c| pda_call!(ble_subscribe(s, c, on as c_int))))
        .map(drop)
}

/// The value read, else the oldest notification waiting (up to 8 are kept), with the
/// characteristic it came from (as the device names it: `"2a37"` or a whole UUID).
pub fn value() -> Option<(Vec<u8>, String)> {
    if !new_enough() {
        return None;
    }
    let mut buf = [0u8; sys::PDA_BLE_MAX as usize];
    let mut chr = [0u8; sys::PDA_BLE_UUID_MAX as usize];
    let n = pda_call!(ble_value(
        buf.as_mut_ptr() as *mut c_void,
        buf.len() as c_int,
        chr.as_mut_ptr() as *mut c_char
    ));
    if n < 0 {
        return None;
    }
    Some((buf[..n as usize].to_vec(), cstr::from_buf(&chr)))
}
