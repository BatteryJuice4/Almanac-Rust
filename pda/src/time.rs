//! Time (pda.h "Time").
use crate::sys::{self, pda_call};
use crate::{api_version, cstr};
use alloc::string::String;

/// Local wall-clock time (the user's time zone) as seconds since 1970-01-01 00:00.
pub fn now() -> i64 {
    pda_call!(time())
}

/// UTC time as seconds since 1970-01-01 00:00 UTC (revision 52), for what must not follow the
/// time zone: login codes, a server's timestamps. `None` on an older system.
pub fn utc() -> Option<i64> {
    if api_version().1 >= 52 {
        Some(pda_call!(time_utc()))
    } else {
        None
    }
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

/// A way to write a time or a date ([`format`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// "4:05 pm", "16:05"
    Time,
    /// For narrow columns: "4:05", "16:05"
    Tight,
    /// "4 pm", "16:00"
    Hour,
    /// "12/13/26", "13/12/26", "13.12.26", "2026-12-13"
    Date,
    /// "Sun 12/13/26"
    Weekday,
    /// "Dec 13, 2026", "13 Dec 2026"
    Long,
    /// "Dec 13", "13 Dec"
    MonthDay,
}

/// `t` (seconds since 1970, as [`now`] gives) as the user writes times and dates (Settings ▸
/// Date and Time; revision 40). For a time of day alone, `t` is its seconds after midnight.
/// An older system gives 24 hours and 2026-12-13; a year outside 1 to 9999 gives nothing.
pub fn format(form: Form, t: i64) -> String {
    if api_version().1 < 40 {
        let d = datetime(t);
        return match form {
            Form::Time | Form::Tight => alloc::format!("{:02}:{:02}", d.hour, d.min),
            Form::Hour => alloc::format!("{:02}:00", d.hour),
            Form::MonthDay => alloc::format!("{:02}-{:02}", d.month, d.day),
            _ => alloc::format!("{:04}-{:02}-{:02}", d.year, d.month, d.day),
        };
    }
    let mut buf = [0u8; sys::PDA_FMT_MAX as usize];
    pda_call!(format_time(buf.as_mut_ptr().cast(), buf.len() as i32, form as i32, t));
    cstr::from_buf(&buf)
}

/// Which way round the user writes a date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// 12/13/26: the month first, also in words (December 13)
    MonthFirst,
    /// 13/12/26; in words 13 December, as in the two below
    DayFirst,
    /// 13.12.26
    Dots,
    /// 2026-12-13
    Iso,
}

/// The user's choices, for text of an app's own ([`style`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    pub h24: bool,
    pub order: Order,
    /// The week's first day, 0 = Sunday.
    pub week_start: u8,
}

/// How the user writes times and dates, for full month names, calendars and the like
/// (revision 40).
pub fn style() -> Style {
    if api_version().1 < 40 {
        return Style { h24: true, order: Order::Iso, week_start: 0 };
    }
    let get = |which: u32| pda_call!(time_style(which as i32));
    Style {
        h24: get(sys::PDA_TS_24H) == 1,
        order: match get(sys::PDA_TS_ORDER) {
            0 => Order::MonthFirst,
            2 => Order::Dots,
            3 => Order::Iso,
            _ => Order::DayFirst,
        },
        week_start: get(sys::PDA_TS_WEEK_START).clamp(0, 6) as u8,
    }
}
