//! Read-only summaries of the built-in apps' data (pda.h revision 20), for apps such as a
//! "today" screen: Date Book's events, the to-dos that are due, unread counts, Weather's
//! last forecast, the power history and the home city. Your app still never opens
//! another app's files; the system reads them and hands over only these. Each call reads
//! when it is made (from the card), so call them when a screen opens, not in a loop.
//! Private records are left out unless Security shows them. Times are local, like
//! [`crate::time::now`]. On an older system the lists are empty and the rest `None`.
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::c_int;

use crate::sys::{self, pda_call};
use crate::{api_version, check, Result};

fn new_enough() -> bool {
    api_version().1 >= 20
}

fn text(field: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = field
        .iter()
        .map(|&c| c as u8)
        .take_while(|&b| b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// A Date Book event on one day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// Local time; an all-day event: midnight of the day.
    pub start: i64,
    /// How long, in minutes; `None` for an all-day event.
    pub minutes: Option<i32>,
    pub alarm: bool,
    pub title: String,
}

/// Date Book's events on `days` days (1 to 31) from the day of local time `from`: each
/// day's all-day events first, then by start time; a repeating event once for each day it
/// happens. `Err(NotFound)` without a memory card.
pub fn agenda(from: i64, days: i32) -> Result<Vec<Event>> {
    if !new_enough() {
        return Ok(Vec::new());
    }
    const MAX: usize = 200;
    // SAFETY: all-zero items are valid (integers and character arrays).
    let mut raw: Vec<sys::pda_agenda_item_t> =
        (0..MAX).map(|_| unsafe { core::mem::zeroed() }).collect();
    let n = check(pda_call!(agenda(
        from,
        days,
        raw.as_mut_ptr(),
        MAX as c_int
    )))? as usize;
    Ok(raw[..n.min(MAX)]
        .iter()
        .map(|e| Event {
            start: e.start,
            minutes: if e.minutes >= 0 {
                Some(e.minutes)
            } else {
                None
            },
            alarm: e.alarm != 0,
            title: text(&e.title),
        })
        .collect())
}

/// An unfinished to-do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Todo {
    /// Local midnight of the day it is due; `None` for no date.
    pub due: Option<i64>,
    /// 1 (highest) to 5.
    pub priority: u8,
    /// Its first line.
    pub text: String,
}

/// Unfinished to-dos due on or before the day of `by` (late ones too) and, if `undated`,
/// those with no date; by due date (undated last), then priority.
pub fn todos(by: i64, undated: bool) -> Result<Vec<Todo>> {
    if !new_enough() {
        return Ok(Vec::new());
    }
    const MAX: usize = 200;
    // SAFETY: as above.
    let mut raw: Vec<sys::pda_todo_item_t> =
        (0..MAX).map(|_| unsafe { core::mem::zeroed() }).collect();
    let n = check(pda_call!(todos(
        by,
        undated,
        raw.as_mut_ptr(),
        MAX as c_int
    )))? as usize;
    Ok(raw[..n.min(MAX)]
        .iter()
        .map(|t| Todo {
            due: if t.due >= 0 { Some(t.due) } else { None },
            priority: t.priority,
            text: text(&t.text),
        })
        .collect())
}

/// Unread counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unread {
    /// Unread messages in Mail's inboxes.
    pub mail: i32,
    /// Unread text messages (Messages).
    pub texts: i32,
    /// Mesh messages since Mesh was last opened.
    pub mesh: i32,
    /// Entries in the notification list.
    pub notifications: i32,
}

pub fn unread() -> Unread {
    if !new_enough() {
        return Unread::default();
    }
    let mut u = sys::pda_unread_t {
        mail: 0,
        texts: 0,
        mesh: 0,
        notifications: 0,
    };
    pda_call!(unread(&mut u));
    Unread {
        mail: u.mail as i32,
        texts: u.texts as i32,
        mesh: u.mesh as i32,
        notifications: u.notifications as i32,
    }
}

/// The weather, in the service's own categories.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    Unknown,
    Clear,
    PartlyCloudy,
    Cloudy,
    Fog,
    Drizzle,
    Rain,
    HeavyRain,
    Showers,
    Sleet,
    Snow,
    Thunder,
    Wind,
}

impl Condition {
    fn from_raw(c: u8) -> Self {
        use Condition::*;
        const ALL: [Condition; 13] = [
            Unknown,
            Clear,
            PartlyCloudy,
            Cloudy,
            Fog,
            Drizzle,
            Rain,
            HeavyRain,
            Showers,
            Sleet,
            Snow,
            Thunder,
            Wind,
        ];
        ALL.get(c as usize).copied().unwrap_or(Unknown)
    }
}

/// Tenths of a degree C (or a %) to a value; `None` when the service gave none.
fn tenths(v: i16) -> Option<f32> {
    if v as i32 == sys::PDA_WX_NONE {
        None
    } else {
        Some(v as f32 / 10.0)
    }
}

fn whole(v: i16) -> Option<i32> {
    if v as i32 == sys::PDA_WX_NONE {
        None
    } else {
        Some(v as i32)
    }
}

/// One day of the forecast. Temperatures in degrees C.
#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    /// Local midnight.
    pub date: i64,
    pub hi: Option<f32>,
    pub lo: Option<f32>,
    /// Chance of rain or snow, %.
    pub pop: Option<i32>,
    pub cond: Condition,
}

/// Weather's last forecast. Temperatures in degrees C (convert when `fahrenheit`).
#[derive(Clone, Debug, PartialEq)]
pub struct Forecast {
    /// Local time Weather fetched it.
    pub fetched: i64,
    pub place: String,
    /// The service's words for now.
    pub text: String,
    pub temp: Option<f32>,
    pub humidity: Option<i32>,
    pub cond: Condition,
    pub night: bool,
    /// The user has Weather show degrees F.
    pub fahrenheit: bool,
    /// Today first.
    pub days: Vec<Day>,
    /// Alerts in force.
    pub alerts: u8,
    /// The most severe one's name and severity (1 minor to 4 extreme).
    pub alert: Option<(String, u8)>,
}

/// Weather's last forecast, as it was fetched (nothing is fetched here), or `None`.
pub fn forecast() -> Option<Forecast> {
    if !new_enough() {
        return None;
    }
    // SAFETY: as above.
    let mut f: sys::pda_forecast_t = unsafe { core::mem::zeroed() };
    if pda_call!(forecast(&mut f)) != 1 {
        return None;
    }
    Some(Forecast {
        fetched: f.fetched,
        place: text(&f.place),
        text: text(&f.text),
        temp: tenths(f.temp),
        humidity: whole(f.humidity),
        cond: Condition::from_raw(f.cond),
        night: f.night != 0,
        fahrenheit: f.fahrenheit != 0,
        days: f.days[..(f.ndays as usize).min(f.days.len())]
            .iter()
            .map(|d| Day {
                date: d.date,
                hi: tenths(d.hi),
                lo: tenths(d.lo),
                pop: whole(d.pop),
                cond: Condition::from_raw(d.cond),
            })
            .collect(),
        alerts: f.nalerts,
        alert: if f.nalerts > 0 {
            Some((text(&f.alert), f.severity))
        } else {
            None
        },
    })
}

/// What happened, in the power history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerKind {
    /// A cold start: battery in, reset, new firmware.
    Start,
    On,
    /// Woken by an alarm.
    Alarm,
    /// Woken for background work (mail, weather alerts).
    Background,
    Off,
    /// Outside power came (USB or a charging pad).
    Plug,
    Unplug,
    /// A battery reading while on (every 30 minutes).
    Sample,
    Other(u8),
}

/// One event of the power history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerEvent {
    /// Local time.
    pub time: i64,
    pub kind: PowerKind,
    pub percent: Option<u8>,
    pub millivolts: Option<u16>,
}

/// The newest `max` power events (the system keeps at least the last 1,024), oldest
/// first. Works without a card.
pub fn power_history(max: usize) -> Vec<PowerEvent> {
    if !new_enough() || max == 0 {
        return Vec::new();
    }
    let max = max.min(4096);
    // SAFETY: as above.
    let mut raw: Vec<sys::pda_power_event_t> =
        (0..max).map(|_| unsafe { core::mem::zeroed() }).collect();
    let n = pda_call!(power_history(raw.as_mut_ptr(), max as c_int));
    if n <= 0 {
        return Vec::new();
    }
    raw[..(n as usize).min(max)]
        .iter()
        .map(|e| PowerEvent {
            time: e.time,
            kind: match e.kind as u32 {
                sys::PDA_PWR_START => PowerKind::Start,
                sys::PDA_PWR_ON => PowerKind::On,
                sys::PDA_PWR_ALARM => PowerKind::Alarm,
                sys::PDA_PWR_BACKGROUND => PowerKind::Background,
                sys::PDA_PWR_OFF => PowerKind::Off,
                sys::PDA_PWR_PLUG => PowerKind::Plug,
                sys::PDA_PWR_UNPLUG => PowerKind::Unplug,
                sys::PDA_PWR_SAMPLE => PowerKind::Sample,
                k => PowerKind::Other(k as u8),
            },
            percent: if e.percent >= 0 {
                Some(e.percent as u8)
            } else {
                None
            },
            millivolts: if e.mv > 0 { Some(e.mv) } else { None },
        })
        .collect()
}

/// Where power comes from now; all false on battery.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PowerSource {
    pub usb: bool,
    /// A wireless charging pad.
    pub pad: bool,
    pub charging: bool,
    /// Charged, still on outside power.
    pub full: bool,
    /// On outside power but not charging (too hot or cold).
    pub fault: bool,
}

pub fn power_source() -> PowerSource {
    if !new_enough() {
        return PowerSource::default();
    }
    let p = pda_call!(power_source());
    PowerSource {
        usb: p & sys::PDA_POWER_USB != 0,
        pad: p & sys::PDA_POWER_PAD != 0,
        charging: p & sys::PDA_POWER_CHARGING != 0,
        full: p & sys::PDA_POWER_FULL != 0,
        fault: p & sys::PDA_POWER_FAULT != 0,
    }
}

/// A city and where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// Degrees, north positive.
    pub lat: f64,
    /// Degrees, east positive.
    pub lon: f64,
    pub city: String,
    /// Its time zone, `"America/New_York"`.
    pub zone: String,
}

/// The home city (Settings ▸ Date & Time), or `None` when it has no position (UTC).
pub fn home() -> Option<Place> {
    if !new_enough() {
        return None;
    }
    // SAFETY: as above.
    let mut p: sys::pda_place_t = unsafe { core::mem::zeroed() };
    if pda_call!(home_place(&mut p)) != 1 {
        return None;
    }
    Some(Place {
        lat: p.lat as f64 / 10000.0,
        lon: p.lon as f64 / 10000.0,
        city: text(&p.city),
        zone: text(&p.zone),
    })
}
