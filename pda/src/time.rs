//! Time (pda.h "Time").
use crate::sys::{self, pda_call};

/// Local wall-clock time (the user's time zone) as seconds since 1970-01-01 00:00.
pub fn now() -> i64 {
    pda_call!(time())
}

/// Milliseconds since boot (wraps after 49 days).
pub fn millis() -> u32 {
    pda_call!(millis())
}

/// A time broken into its parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateTime {
    pub year: i32,
    /// 1..=12
    pub month: u8,
    /// 1..=31
    pub day: u8,
    pub hour: u8,
    pub min: u8,
    pub sec: u8,
    /// 0 = Sunday
    pub weekday: u8,
}

/// The parts of `t` (seconds since 1970, as [`now`] gives).
pub fn datetime(t: i64) -> DateTime {
    let mut d = sys::pda_datetime_t {
        year: 0,
        month: 0,
        day: 0,
        hour: 0,
        min: 0,
        sec: 0,
        wday: 0,
    };
    pda_call!(datetime(t, &mut d));
    DateTime {
        year: d.year as i32,
        month: d.month as u8,
        day: d.day as u8,
        hour: d.hour as u8,
        min: d.min as u8,
        sec: d.sec as u8,
        weekday: d.wday as u8,
    }
}
