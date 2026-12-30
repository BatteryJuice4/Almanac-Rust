//! Apps for the Almanac handheld in Rust.
//!
//! An app is a type implementing [`App`], registered with [`app!`]:
//!
//! ```ignore
//! #![no_std]
//! use pda::{App, Event};
//!
//! struct Hello;
//!
//! impl App for Hello {
//!     fn start() -> Self {
//!         pda::title("Hello");
//!         Hello
//!     }
//!     fn event(&mut self, e: &Event) {
//!         if let Event::Redraw = e {
//!             pda::text(pda::Font::Std, 20, 40, "Hello, world", pda::Color::TEXT);
//!         }
//!     }
//! }
//!
//! pda::app!(Hello);
//! ```
//!
//! Everything goes through the system's API (`pda.h`, the same one C and Lua apps use):
//! drawing ([`gfx`] items, re-exported here), controls ([`ctl`]), menus ([`menu`]), the
//! app's files ([`fs`]), time ([`time`]) and the rest. Build with `cargo pda build`:
//! `--sim` makes `app.so` for the simulator, `--device` makes `app.bin` for the device.
//!
//! Apps are `#![no_std]` with `alloc` (`Vec`, `String`, `format!`): on the device memory
//! comes from `pda_malloc` and is all released when the app stops.
#![no_std]

extern crate alloc;
#[cfg(not(target_os = "none"))]
extern crate std;

pub use pda_sys as sys;

pub mod ble;
pub mod crypto;
mod cstr;
pub mod ctl;
pub mod dialog;
mod feature;
pub mod fs;
pub mod game;
pub mod keys;
pub mod glance;
pub mod grid;
pub mod timeline;
pub mod tokens;
pub mod steps;
pub mod section;
pub mod checks;
pub mod rich;
pub mod dates;
pub mod handoff;
mod gfx;
pub mod lang;
pub mod media;
pub mod menu;
pub mod mic;
pub mod play;
pub mod radio;
pub mod module;
pub mod net;
pub mod records;
#[doc(hidden)]
pub mod rt;
pub mod scan;
pub mod schedule;
pub mod say;
pub mod settings;
pub mod speech;
pub mod spots;
pub mod summary;
pub mod time;
pub mod tiles;
pub mod title_icon;

pub use feature::{feature, Feature, Source};
pub use gfx::*;
pub use lang::{app_language, languages, tr};

use sys::pda_call;

/// An app: made by `start`, given every event, told to `stop` (save) at the end.
///
/// After `start` the system draws the form (title and controls) and sends
/// [`Event::Redraw`]; draw your own content then, and whenever another `Redraw` comes.
pub trait App: Sized + 'static {
    fn start() -> Self;
    fn event(&mut self, e: &Event);
    fn stop(&mut self) {}
}

/// Registers the app type: `pda::app!(MyApp);` once, at the top level of the crate.
#[macro_export]
macro_rules! app {
    ($t:ty) => {
        #[no_mangle]
        pub unsafe extern "C" fn pda__entry(
            api: *const $crate::sys::pda_api_table_t,
        ) -> *const $crate::sys::pda_app_t {
            static APP: $crate::sys::pda_app_t = $crate::sys::pda_app_t {
                api_version: $crate::sys::PDA_API_VERSION,
                start: Some($crate::rt::start::<$t>),
                event: Some($crate::rt::event::<$t>),
                stop: Some($crate::rt::stop::<$t>),
            };
            // SAFETY: called once by the system with its table.
            unsafe { $crate::rt::entry(api, &APP) }
        }
    };
}

/// What happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The pen touched the app area (x, y in pixels).
    PenDown {
        x: i32,
        y: i32,
    },
    PenMove {
        x: i32,
        y: i32,
    },
    PenUp {
        x: i32,
        y: i32,
    },
    KeyDown(Key),
    KeyUp(Key),
    /// A character was written or typed ('\u{8}' backspace, '\n' return).
    Char(char),
    /// A control was used: its id and new value (see [`ctl::Kind`]). For a table, `x` is
    /// the column tapped.
    Control {
        id: u16,
        value: i32,
        x: i32,
    },
    /// A menu command was chosen.
    Menu(u16),
    /// The [`set_timer`] deadline passed.
    Timer,
    /// Draw everything (after start, and when the theme changes): the system has drawn
    /// the form.
    Redraw,
    /// News from the expansion module (revision 7, [`module`]).
    Module(ModuleEvent),
    /// An item of a list's or table's row menu was chosen (revision 15,
    /// [`ctl::set_row_menu`]): the control, the row held, the item and, for a table, the
    /// column; all from 0.
    RowMenu {
        id: u16,
        row: i32,
        item: i32,
        col: i32,
    },
    /// A row of a [`ctl::style::LIST_REORDER`] list was dragged from row `from` to row
    /// `to` (revision 16; from 0). Move the item and give the list its items again.
    RowMoved {
        id: u16,
        from: i32,
        to: i32,
    },
    /// A table's column title was tapped (revision 25, [`ctl::set_heads`]): sort the rows
    /// by column `col` (from 0), from the end if `desc`, then draw the table again.
    Sort {
        id: u16,
        col: i32,
        desc: bool,
    },
    /// News of a request or connection (revision 29, [`net`]): its id and what happened.
    Net {
        id: i32,
        news: net::News,
    },
    /// A feature came, went, or comes from somewhere else now (revision 37, [`feature`]).
    Feature {
        feature: Feature,
        source: Option<Source>,
    },
    /// Sound from the microphone (revision 39, [`mic`]): how many samples wait, or why it
    /// stopped (the module was taken out).
    Mic(Result<usize>),
    /// Reminder `slot` rang (revision 44, [`schedule`]), while the app was open or before
    /// this start.
    Reminder(i32),
    /// The sound from [`play::play`] ended (`Ok`), or stopped (revision 49): `Err(NotFound)`
    /// when the speaker was taken out.
    Played(Result<()>),
    /// News from a Bluetooth LE device (revision 50, [`ble`]).
    Ble(ble::News),
    /// What the music player does (revision 53, [`media`]), for the app that started it.
    Media(media::News),
    /// The radio changed (revision 69, [`radio`]), for an app that has used a radio call: read
    /// [`radio::status`] for the parts that changed.
    Radio(radio::Changed),
    /// The speech moved on (revision 75, [`speech`]), for the app that opened a voice.
    Speech(speech::News),
    /// The screen reader's touch to hear asks what the app drew at `x`, `y` (revision 77,
    /// after [`say::describe`]`(true)`): answer with [`say::say`].
    Describe { x: i32, y: i32 },
    /// The short message [`dialog::toast`] returned `id` for is gone (revision 54): `used` if
    /// its action was tapped, else it went unused (its time, a tap beside it, a dialog).
    Toast { id: u16, used: bool },
    /// On a device worked with keys, the arrows moved the frame to this place and cell of
    /// [`spots::show`]'s, or to a control (`None`); revision 65.
    Spot(Option<(usize, usize)>),
    /// The next frame of a game while [`game::frames`] runs (revision 66): `dt` ms since the
    /// last (at most 250), `n` counts frames from 1.
    Frame { dt: u32, n: u32 },
    /// News from a grid (revision 55, [`grid`]): the user typed into cell (`row`, `col`)
    /// (`changed`), or made it the current one. From 0.
    Grid {
        id: u16,
        row: i32,
        col: i32,
        changed: bool,
    },
    /// News from a day timeline (revision 56, [`timeline`]): `item` (from 0; `None` for an
    /// empty time) and a minute: the time tapped, the item's start, its new start or its new end.
    Timeline {
        id: u16,
        item: Option<i32>,
        minute: i32,
        what: timeline::What,
    },
    /// A tile tapped, or held (`held`) for its details (revision 67, [`tiles`]); from 0.
    Tile { id: u16, tile: i32, held: bool },
    /// News from a token field (revision 57, [`tokens`]): what the user did to the token at
    /// `index` (from 0), one event per change.
    Tokens {
        id: u16,
        index: i32,
        what: tokens::What,
    },
    /// News from step-by-step pages (revision 58, [`steps`]): `step` is the one shown now
    /// (from 0).
    Steps {
        id: u16,
        step: i32,
        what: steps::What,
    },
    /// The user opened (`open`) or closed a folding section (revision 59, [`section`]).
    Section { id: u16, open: bool },
    /// An event this version of the crate does not know.
    Other(u16),
}

/// What [`Event::Module`] says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModuleEvent {
    /// A module was identified and is powered.
    Ready,
    /// It was taken out.
    Removed,
    /// It pulled its interrupt line.
    Int,
    /// Bytes arrived on its UART ([`module::uart_read`]).
    Data,
    Other(u16),
}

/// The keys an app gets (power and Home belong to the system; the app buttons and a phone's
/// soft and number keys too, unless borrowed with [`keys::borrow`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    /// Only when the app has no menu.
    Menu,
    Find,
    /// A front button, 1-4 from the left (a phone's shortcut keys 1-3); only when borrowed.
    App(u8),
    /// A phone's left (1) or right (2) soft key; only when borrowed.
    Soft(u8),
    /// A phone's number key 0-9; only when borrowed.
    Number(u8),
    /// A phone's * key; only when borrowed.
    Star,
    /// A phone's # key; only when borrowed.
    Hash,
    Other(u16),
}

impl Key {
    fn from_raw(k: u16) -> Key {
        match k as u32 {
            sys::PDA_KEY_UP => Key::Up,
            sys::PDA_KEY_DOWN => Key::Down,
            sys::PDA_KEY_LEFT => Key::Left,
            sys::PDA_KEY_RIGHT => Key::Right,
            sys::PDA_KEY_MENU => Key::Menu,
            sys::PDA_KEY_FIND => Key::Find,
            sys::PDA_KEY_APP1..=sys::PDA_KEY_APP4 => Key::App((k as u32 - sys::PDA_KEY_APP1 + 1) as u8),
            sys::PDA_KEY_SOFT1 | sys::PDA_KEY_SOFT2 => Key::Soft((k as u32 - sys::PDA_KEY_SOFT1 + 1) as u8),
            sys::PDA_KEY_STAR => Key::Star,
            sys::PDA_KEY_HASH => Key::Hash,
            n if (sys::PDA_KEY_0..sys::PDA_KEY_0 + 10).contains(&n) => Key::Number((n - sys::PDA_KEY_0) as u8),
            _ => Key::Other(k),
        }
    }

    /// The system's code for the key (`PDA_KEY_*`).
    pub fn raw(self) -> u32 {
        match self {
            Key::Up => sys::PDA_KEY_UP,
            Key::Down => sys::PDA_KEY_DOWN,
            Key::Left => sys::PDA_KEY_LEFT,
            Key::Right => sys::PDA_KEY_RIGHT,
            Key::Menu => sys::PDA_KEY_MENU,
            Key::Find => sys::PDA_KEY_FIND,
            Key::App(n) => sys::PDA_KEY_APP1 + (n.clamp(1, 4) as u32 - 1),
            Key::Soft(n) => sys::PDA_KEY_SOFT1 + (n.clamp(1, 2) as u32 - 1),
            Key::Number(n) => sys::PDA_KEY_0 + n.min(9) as u32,
            Key::Star => sys::PDA_KEY_STAR,
            Key::Hash => sys::PDA_KEY_HASH,
            Key::Other(k) => k as u32,
        }
    }
}

impl Event {
    /// The event as the system sent it.
    pub fn from_raw(e: &sys::pda_event_t) -> Event {
        let (x, y) = (e.x as i32, e.y as i32);
        match e.type_ as u32 {
            sys::PDA_EVT_PEN_DOWN => Event::PenDown { x, y },
            sys::PDA_EVT_PEN_MOVE => Event::PenMove { x, y },
            sys::PDA_EVT_PEN_UP => Event::PenUp { x, y },
            sys::PDA_EVT_KEY_DOWN => Event::KeyDown(Key::from_raw(e.key)),
            sys::PDA_EVT_KEY_UP => Event::KeyUp(Key::from_raw(e.key)),
            sys::PDA_EVT_CHAR => Event::Char(char::from_u32(e.key as u32).unwrap_or('?')),
            sys::PDA_EVT_CONTROL if ctl::is_grid(e.id) => Event::Grid {
                id: e.id,
                row: e.value as i32,
                col: x,
                changed: e.key != 0,
            },
            sys::PDA_EVT_CONTROL if ctl::is_section(e.id) => Event::Section {
                id: e.id,
                open: e.value != 0,
            },
            sys::PDA_EVT_CONTROL if ctl::is_steps(e.id) => Event::Steps {
                id: e.id,
                step: e.value as i32,
                what: steps::What::from_raw(e.key),
            },
            sys::PDA_EVT_CONTROL if ctl::is_tokens(e.id) => Event::Tokens {
                id: e.id,
                index: e.value as i32,
                what: tokens::What::from_raw(e.key),
            },
            sys::PDA_EVT_CONTROL if ctl::is_tiles(e.id) => Event::Tile {
                id: e.id,
                tile: e.value as i32,
                held: e.key as u32 == sys::PDA_CTL_TILE_HELD,
            },
            sys::PDA_EVT_CONTROL if ctl::is_timeline(e.id) => Event::Timeline {
                id: e.id,
                item: if e.value >= 0 { Some(e.value as i32) } else { None },
                minute: x,
                what: timeline::What::from_raw(e.key),
            },
            sys::PDA_EVT_CONTROL => Event::Control {
                id: e.id,
                value: e.value as i32,
                x,
            },
            sys::PDA_EVT_MENU => Event::Menu(e.id),
            sys::PDA_EVT_TIMER => Event::Timer,
            sys::PDA_EVT_REDRAW => Event::Redraw,
            sys::PDA_EVT_MODULE => Event::Module(match e.id as u32 {
                sys::PDA_MODULE_READY => ModuleEvent::Ready,
                sys::PDA_MODULE_REMOVED => ModuleEvent::Removed,
                sys::PDA_MODULE_INT => ModuleEvent::Int,
                sys::PDA_MODULE_DATA => ModuleEvent::Data,
                id => ModuleEvent::Other(id as u16),
            }),
            sys::PDA_EVT_ROW_MENU => Event::RowMenu {
                id: e.id,
                row: e.value as i32,
                item: e.key as i32,
                col: x,
            },
            sys::PDA_EVT_ROW_MOVED => Event::RowMoved {
                id: e.id,
                from: e.value as i32,
                to: e.key as i32,
            },
            sys::PDA_EVT_SORT => Event::Sort {
                id: e.id,
                col: e.value as i32,
                desc: e.key != 0,
            },
            sys::PDA_EVT_NET => Event::Net {
                id: e.id as i32,
                news: net::News::from_raw(e.key, e.value),
            },
            sys::PDA_EVT_FEATURE => Event::Feature {
                feature: Feature::from_raw(e.id),
                source: Source::from_raw(e.value as i32),
            },
            sys::PDA_EVT_MIC => Event::Mic(check(e.value as i32).map(|n| n as usize)),
            sys::PDA_EVT_REMINDER => Event::Reminder(e.value as i32),
            sys::PDA_EVT_PLAYED => Event::Played(check(e.value as i32).map(|_| ())),
            sys::PDA_EVT_BLE => Event::Ble(ble::News::from_raw(e.key, e.value)),
            sys::PDA_EVT_MEDIA => Event::Media(media::News::from_raw(e.key, e.value)),
            sys::PDA_EVT_RADIO => Event::Radio(radio::Changed::from_raw(e.key as i32)),
            sys::PDA_EVT_SPEECH => Event::Speech(speech::News::from_raw(e.key, e.value)),
            sys::PDA_EVT_DESCRIBE => Event::Describe { x: e.x as i32, y: e.y as i32 },
            sys::PDA_EVT_TOAST => Event::Toast {
                id: e.id,
                used: e.value != 0,
            },
            sys::PDA_EVT_FRAME => Event::Frame { dt: e.x.max(0) as u32, n: e.value.max(0) as u32 },
            sys::PDA_EVT_SPOT => Event::Spot((e.value >= 0).then_some((e.id as usize, e.value as usize))),
            t => Event::Other(t as u16),
        }
    }
}

/// What went wrong (pda.h's `PDA_E_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Storage error.
    Io,
    /// No such file.
    NotFound,
    Exists,
    /// Storage full.
    NoSpace,
    /// A bad argument (name, id, size).
    Invalid,
    /// A fixed limit was reached (controls, menu items, files).
    Limit,
    NoMemory,
    /// In use by the system (revision 7: a module it drives itself).
    Busy,
    /// Sealed data was changed, or the key is wrong (revision 21, [`crypto`]).
    Auth,
    /// A file is not in a format the call reads (revision 24: a picture that is not a PNG
    /// or baseline JPEG).
    Format,
    /// The network is not allowed for this app (revision 29: no `"net": true` in its
    /// manifest, or the user said no); nor the records (revision 31, [`records`]), or a
    /// private record while private records are hidden.
    Denied,
    Other(i32),
}

pub type Result<T> = core::result::Result<T, Error>;

/// A pda.h result: 0 or more is success, negative a `PDA_E_*`.
pub(crate) fn check(r: i32) -> Result<i32> {
    if r >= 0 {
        return Ok(r);
    }
    Err(match r {
        sys::PDA_E_IO => Error::Io,
        sys::PDA_E_NOENT => Error::NotFound,
        sys::PDA_E_EXIST => Error::Exists,
        sys::PDA_E_NOSPC => Error::NoSpace,
        sys::PDA_E_INVAL => Error::Invalid,
        sys::PDA_E_LIMIT => Error::Limit,
        sys::PDA_E_NOMEM => Error::NoMemory,
        sys::PDA_E_BUSY => Error::Busy,
        sys::PDA_E_AUTH => Error::Auth,
        sys::PDA_E_FORMAT => Error::Format,
        sys::PDA_E_DENIED => Error::Denied,
        e => Error::Other(e),
    })
}

/// The API version and revision of the system the app runs on.
pub fn api_version() -> (u32, u32) {
    (pda_call!(api_version()), pda_call!(api_revision()))
}

/// The kind of alert, which picks its icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertKind {
    Info,
    Confirm,
    Warning,
    Error,
}

/// A modal alert. `buttons` like "OK" or "Delete|Cancel". Returns the button chosen (0 =
/// leftmost), or `None` if the app is being stopped.
pub fn alert(kind: AlertKind, title: &str, message: &str, buttons: &str) -> Option<usize> {
    let k = match kind {
        AlertKind::Info => sys::PDA_ALERT_INFO,
        AlertKind::Confirm => sys::PDA_ALERT_CONFIRM,
        AlertKind::Warning => sys::PDA_ALERT_WARNING,
        AlertKind::Error => sys::PDA_ALERT_ERROR,
    };
    let r = cstr::with3(title, message, buttons, |t, m, b| {
        pda_call!(alert(k, t, m, b))
    });
    usize::try_from(r).ok()
}

/// A one-shot timer: [`Event::Timer`] arrives after `ms` milliseconds; a new call replaces
/// the deadline, `None` cancels it. The device sleeps between events: keep timers rare.
pub fn set_timer(ms: Option<u32>) {
    let ms = ms.map_or(-1, |m| m.min(i32::MAX as u32) as i32);
    pda_call!(set_timer(ms))
}

/// Ends the app and returns to the launcher (after [`App::stop`]).
/// Writes a crash report for the app (revision 48): `PDA/logs/<id>.crash.txt` with `reason`
/// and the last lines it logged. The SDK's panic handling calls it; an app needs it only for
/// errors it gives up on itself.
pub fn crash_report(reason: &str) {
    if api_version().1 >= 48 {
        cstr::with(reason, |r| pda_call!(crash_report(r)));
    }
}

/// The report the system wrote when the app last stopped because of an error (revision 48),
/// once: `None` when there is none or it was read already. Offer to send it to yourself.
pub fn last_crash() -> Option<alloc::string::String> {
    if api_version().1 < 48 {
        return None;
    }
    let mut buf = alloc::vec![0u8; sys::PDA_CRASH_MAX as usize];
    let n = pda_call!(last_crash(buf.as_mut_ptr() as *mut core::ffi::c_char, buf.len() as i32));
    if n < 0 {
        return None;
    }
    buf.truncate(n as usize);
    Some(alloc::string::String::from_utf8_lossy(&buf).into_owned())
}

/// The app's memory, in bytes (revision 46): see [`memory`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Memory {
    /// What the app may use in all.
    pub total: u32,
    /// In use now.
    pub used: u32,
    /// The most in use since the app started.
    pub peak: u32,
    /// The biggest single block one allocation can get now.
    pub largest: u32,
}

/// How much memory the app has, uses, has used at most, and the biggest block it can get
/// now (revision 46): use it to size what you load at once, as devices differ. `None` before
/// revision 46. In the simulator `used` and `peak` count the app's Rust allocations (the PC's
/// allocator), the rest is the app heap's.
pub fn memory() -> Option<Memory> {
    if api_version().1 < 46 {
        return None;
    }
    let mut m = sys::pda_memory_t { total: 0, used: 0, peak: 0, largest: 0 };
    if pda_call!(memory(&mut m)) < 0 {
        return None;
    }
    #[allow(unused_mut)]
    let mut out = Memory { total: m.total, used: m.used, peak: m.peak, largest: m.largest };
    #[cfg(not(target_os = "none"))]
    {
        let (used, peak) = rt::heap::counts();
        out.used = used as u32;
        out.peak = peak as u32;
        out.total = m.total.saturating_sub(m.used).saturating_add(out.used);
    }
    Some(out)
}

pub fn exit() {
    pda_call!(exit())
}

/// A line in the debug log (USB serial, the simulator's console, Studio's console).
pub fn log(msg: &str) {
    cstr::with(msg, |m| pda_call!(log(m)))
}

/// [`log`] with `format!` arguments: `pda::log!("count {}", n)`.
#[macro_export]
macro_rules! log {
    ($($t:tt)*) => { $crate::log(&::alloc::format!($($t)*)) };
}

/// Battery charge 0..=100, or `None` if unknown.
pub fn battery_percent() -> Option<u8> {
    u8::try_from(pda_call!(battery_percent())).ok()
}

/// The body of the scanned code the app was opened with (revision 5): the text after an
/// `ALMANAC:` code's header line (may be empty), or `None` if the app was opened normally
/// or the system is older. Readable until the app stops. The manifest's `"qr"` list says
/// which kinds of code open the app (the OS's `docs/qr.md`). The text comes from a
/// stranger's code: check it before use.
pub fn qr_body() -> Option<alloc::string::String> {
    if api_version().1 < 5 {
        return None;
    }
    let n = pda_call!(qr_body(core::ptr::null_mut(), 0));
    let len = usize::try_from(n).ok()?;
    let mut buf = alloc::vec![0u8; len + 1];
    let got = pda_call!(qr_body(buf.as_mut_ptr() as *mut core::ffi::c_char, n + 1));
    let got = usize::try_from(got).ok()?.min(len);
    Some(alloc::string::String::from_utf8_lossy(&buf[..got]).into_owned())
}

/// What the user tapped in Find ([`find_target`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindTarget {
    /// The app's file the match is in.
    pub file: alloc::string::String,
    /// What was looked for.
    pub text: alloc::string::String,
    /// Where the match is in the file, in bytes.
    pub offset: u32,
}

/// The match the user tapped in Find, when that is how the app was opened (revision 41): ask in
/// `start`. The manifest's `"find": ["*.md", "log.csv"]` names the app's own text files that the
/// Find button looks in, without starting the app. `None` when the app was opened any other way,
/// or the system is older.
pub fn find_target() -> Option<FindTarget> {
    if api_version().1 < 41 {
        return None;
    }
    let mut t = sys::pda_find_target_t { file: [0; 32], text: [0; 32], offset: 0 };
    if pda_call!(find_target(&mut t)) != 1 {
        return None;
    }
    let text = |b: &[core::ffi::c_char]| {
        let bytes: alloc::vec::Vec<u8> = b.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
        alloc::string::String::from_utf8_lossy(&bytes).into_owned()
    };
    Some(FindTarget { file: text(&t.file), text: text(&t.text), offset: t.offset })
}

/// A header field of the scanned code the app was opened with (revision 5), unescaped:
/// `"KIND"`, `"TITLE"`, or the app's own `"X-..."` keys. `None` if it is absent, the app
/// was opened normally, or the system is older.
pub fn qr_field(key: &str) -> Option<alloc::string::String> {
    if api_version().1 < 5 {
        return None;
    }
    let mut buf = alloc::vec![0u8; 128];
    loop {
        let cap = buf.len() as i32;
        let n = cstr::with(key, |k| {
            pda_call!(qr_field(k, buf.as_mut_ptr() as *mut core::ffi::c_char, cap))
        });
        let len = usize::try_from(n).ok()?;
        if len < buf.len() {
            return Some(alloc::string::String::from_utf8_lossy(&buf[..len]).into_owned());
        }
        buf.resize(len + 1, 0); // cut short: again with room for all of it
    }
}

/// A position from the GPS module (revision 6), in the system's whole numbers; the
/// methods give degrees, metres and m/s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fix {
    /// Latitude, degrees × 10^7 (+ north).
    pub lat_e7: i32,
    /// Longitude, degrees × 10^7 (+ east).
    pub lon_e7: i32,
    /// Height above mean sea level, cm (with a 3D fix).
    pub alt_cm: Option<i32>,
    /// Speed over ground, cm/s.
    pub speed_cms: u16,
    /// True course, hundredths of a degree (not while standing still).
    pub course_cdeg: Option<u16>,
    /// A rough horizontal accuracy, decimetres.
    pub accuracy_dm: Option<u16>,
    /// Satellites used.
    pub sats: u8,
    /// A 3D fix (else 2D).
    pub three_d: bool,
    /// When it was measured: UTC seconds since 1970.
    pub time: i64,
}

impl Fix {
    pub fn lat(&self) -> f64 {
        self.lat_e7 as f64 / 1e7
    }
    pub fn lon(&self) -> f64 {
        self.lon_e7 as f64 / 1e7
    }
    pub fn alt_m(&self) -> Option<f64> {
        self.alt_cm.map(|c| c as f64 / 100.0)
    }
    pub fn speed_mps(&self) -> f64 {
        self.speed_cms as f64 / 100.0
    }
    pub fn course_deg(&self) -> Option<f64> {
        self.course_cdeg.map(|c| c as f64 / 100.0)
    }
}

/// What [`location`] knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    /// There is no GPS, built in or from a module (or the system is older than revision 6).
    NoModule,
    /// The module is on but has no fix yet; `heard` satellites so far.
    Searching { heard: u8 },
    /// A current fix.
    Fix(Fix),
}

/// Where the device is, from its GPS or a GPS module (revision 6, the OS's `docs/gps.md`).
/// The first call turns it on for this app until it stops; a receiver needs from
/// seconds to a minute under open sky for its first fix. Ask from a timer, once a second.
pub fn location() -> Location {
    if api_version().1 < 6 {
        return Location::NoModule;
    }
    // SAFETY: an all-zero pda_location_t is valid (plain integers).
    let mut l: sys::pda_location_t = unsafe { core::mem::zeroed() };
    match pda_call!(location(&mut l)) {
        1 => {
            let has = |f: u32| l.flags as u32 & f != 0;
            Location::Fix(Fix {
                lat_e7: l.lat_e7,
                lon_e7: l.lon_e7,
                alt_cm: has(sys::PDA_LOC_ALT as u32).then_some(l.alt_cm),
                speed_cms: l.speed_cms,
                course_cdeg: has(sys::PDA_LOC_COURSE as u32).then_some(l.course_cdeg),
                accuracy_dm: (l.accuracy_dm != 0).then_some(l.accuracy_dm),
                sats: l.sats,
                three_d: has(sys::PDA_LOC_3D as u32),
                time: l.time,
            })
        }
        0 => Location::Searching { heard: l.sats },
        _ => Location::NoModule,
    }
}

/// The system's sounds ([`sound`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// Silence: stops the app's alarm.
    None,
    /// A tick, for users who want one for each tap.
    Key,
    /// News, once.
    Message,
    /// Again and again until the user taps or presses anything, or a minute and a half.
    Alarm,
}

/// While `on`, Auto-off leaves the device on (revision 39): for an app that is watched or
/// heard without being touched. The battery lasts a day or two like that, so turn it off as
/// soon as the work is done. The power button still works, below 5 % of battery Auto-off no
/// longer waits, and it ends with the app.
pub fn stay_awake(on: bool) {
    if api_version().1 >= 39 {
        pda_call!(stay_awake(on as i32));
    }
}

/// One of the system's sounds (revision 38; nothing on an older system). Heard, felt, both
/// or neither, as the user chose in Settings > Sounds; in their quiet hours only
/// [`Sound::Alarm`] plays.
pub fn sound(s: Sound) {
    if api_version().1 < 38 {
        return;
    }
    let which = match s {
        Sound::None => sys::PDA_SOUND_NONE,
        Sound::Key => sys::PDA_SOUND_KEY,
        Sound::Message => sys::PDA_SOUND_MESSAGE,
        Sound::Alarm => sys::PDA_SOUND_ALARM,
    };
    let _ = pda_call!(sound(which as i32));
}

/// A tone on the buzzer, for games and tools. Silent where there is none, when the user has
/// sounds off, and in their quiet hours.
pub fn beep(hz: u32, ms: u32) {
    pda_call!(beep(
        hz.min(i32::MAX as u32) as i32,
        ms.min(i32::MAX as u32) as i32
    ))
}
