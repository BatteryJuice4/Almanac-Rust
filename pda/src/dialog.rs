//! Dialogs beyond [`alert`](crate::alert) (pda.h revision 8): a line of text, a list to
//! choose from, a progress box and a passing status line. On an older system they return
//! `None` / `false` at once (or do nothing).
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_char, c_int};

use crate::cstr;
use crate::sys::{self, pda_call};

fn new_enough() -> bool {
    crate::api_version().1 >= 8
}

/// What a [`prompt`] accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Text,
    /// Shown as `*`s.
    Password,
    /// Digits, a leading `-` and one `.`.
    Number,
}

/// A one-line question with OK and Cancel, starting with `text`, taking up to `max` bytes.
/// The answer, or `None` for Cancel.
pub fn prompt(title: &str, label: &str, text: &str, input: Input, max: usize) -> Option<String> {
    if !new_enough() {
        return None;
    }
    let cap = max.clamp(1, 1024) + 1;
    let mut buf = alloc::vec![0u8; cap];
    let t = cstr::owned(text);
    let n = (t.len() - 1).min(cap - 1);
    buf[..n].copy_from_slice(&t[..n]);
    let flags = match input {
        Input::Text => 0,
        Input::Password => sys::PDA_CTL_F_PASSWORD,
        Input::Number => sys::PDA_CTL_F_NUMBER,
    };
    let p = buf.as_mut_ptr() as *mut c_char;
    let r = cstr::with(title, |tp| {
        if label.is_empty() {
            pda_call!(prompt(tp, core::ptr::null(), p, cap as c_int, flags))
        } else {
            cstr::with(label, |lp| {
                pda_call!(prompt(tp, lp, p, cap as c_int, flags))
            })
        }
    });
    (r == 1).then(|| cstr::from_buf(&buf))
}

/// A whole number from `min` to `max` (revision 13), typed or tapped on a keypad, starting
/// at `value`. A number out of range is not taken. The number, or `None` for Cancel (and
/// on a system older than revision 13).
pub fn prompt_number(title: &str, label: &str, value: i32, min: i32, max: i32) -> Option<i32> {
    if crate::api_version().1 < 13 {
        return None;
    }
    let mut v = value.clamp(min.min(max), max.max(min));
    let p = &mut v as *mut i32;
    let r = cstr::with(title, |tp| {
        if label.is_empty() {
            pda_call!(prompt_number(tp, core::ptr::null(), p, min, max))
        } else {
            cstr::with(label, |lp| pda_call!(prompt_number(tp, lp, p, min, max)))
        }
    });
    (r == 1).then_some(v)
}

/// The duration picker (revision 26): hours, minutes and, with `seconds`, seconds on
/// wheels, with quick choices from 1 minute to 2 hours. The seconds chosen, or `None`.
pub fn prompt_duration(title: &str, value: i32, seconds: bool) -> Option<i32> {
    if crate::api_version().1 < 26 {
        return None;
    }
    let mut v = value.clamp(0, crate::ctl::DURATION_MAX);
    let p = &mut v as *mut i32;
    let r = cstr::with(title, |tp| pda_call!(prompt_duration(tp, p, seconds)));
    (r == 1).then_some(v)
}

/// A list to choose from (8 rows show, more scroll), `sel` chosen at first. The item
/// chosen (from 0), or `None`.
pub fn choose<S: AsRef<str>>(title: &str, items: &[S], sel: Option<usize>) -> Option<usize> {
    if !new_enough() || items.is_empty() {
        return None;
    }
    let text: Vec<Vec<u8>> = items.iter().map(|s| cstr::owned(s.as_ref())).collect();
    let ptrs: Vec<*const c_char> = text.iter().map(|t| t.as_ptr() as *const c_char).collect();
    let n = ptrs.len().min(32767) as c_int;
    let s = sel.map_or(-1, |s| s.min(32767) as c_int);
    let r = cstr::with(title, |tp| pda_call!(choose(tp, ptrs.as_ptr(), n, s)));
    usize::try_from(r).ok()
}

/// What [`choose_find`] was answered with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// An item, from 0.
    Item(usize),
    /// The `other` button, and what was typed.
    Other(String),
}

/// A long list with a search line (revision 39): typing leaves the items with every word
/// typed somewhere in them, case and accents ignored. `other`: a button for something that
/// isn't in the list. On an older system it is [`choose`], without the button.
pub fn choose_find<S: AsRef<str>>(title: &str, hint: &str, items: &[S], other: Option<&str>) -> Option<Found> {
    if crate::api_version().1 < 39 {
        return choose(title, items, None).map(Found::Item);
    }
    let text: Vec<Vec<u8>> = items.iter().map(|s| cstr::owned(s.as_ref())).collect();
    let ptrs: Vec<*const c_char> = text.iter().map(|t| t.as_ptr() as *const c_char).collect();
    let n = ptrs.len().min(c_int::MAX as usize) as c_int;
    let mut typed = [0u8; 128];
    let tp = typed.as_mut_ptr() as *mut c_char;
    let cap = typed.len() as c_int;
    let r = cstr::with3(title, hint, other.unwrap_or(""), |t, h, o| {
        pda_call!(choose_find(t, h, ptrs.as_ptr(), n, o, tp, cap))
    });
    if r == sys::PDA_CHOSE_OTHER as c_int {
        let len = typed.iter().position(|&c| c == 0).unwrap_or(typed.len());
        return Some(Found::Other(String::from_utf8_lossy(&typed[..len]).into_owned()));
    }
    usize::try_from(r).ok().map(Found::Item)
}

/// Opens the progress box (one at a time). While it is open the pen goes to it: the app
/// gets no pen events. Work may run in one go or a step at a time from a timer.
pub fn progress_open(title: &str, message: &str) -> bool {
    new_enough() && cstr::with2(title, message, |t, m| pda_call!(progress_open(t, m))) == 1
}

/// Moves the bar (0..=100) and, if given, changes the line. `false` once the user has
/// tapped Cancel (or the app is being stopped): stop then, and [`progress_close`].
pub fn progress_set(percent: u32, message: Option<&str>) -> bool {
    if !new_enough() {
        return false;
    }
    let p = percent.min(100) as c_int;
    match message {
        Some(m) => cstr::with(m, |mp| pda_call!(progress_set(p, mp))) == 1,
        None => pda_call!(progress_set(p, core::ptr::null())) == 1,
    }
}

/// Takes the progress box away.
pub fn progress_close() {
    if new_enough() {
        pda_call!(progress_close())
    }
}

/// A line along the bottom of the app area for `ms` milliseconds (0: 2000, at most
/// 10000), then [`Event::Redraw`](crate::Event::Redraw) to paint that part again. `None`
/// takes it away now.
pub fn status(message: Option<&str>, ms: u32) {
    if !new_enough() {
        return;
    }
    let ms = ms.min(10_000) as c_int;
    match message {
        Some(m) => cstr::with(m, |mp| pda_call!(status(mp, ms))),
        None => pda_call!(status(core::ptr::null(), 0)),
    }
}

/// A short message just above the bottom of the app area (revision 54), over the app, with an
/// action word at its right such as `"Undo"` (`None`: none), for `ms` milliseconds (0: 4000
/// with an action, 2500 without; at most 10000). Returns its id, or `None` on an older system.
/// Then [`Event::Toast`](crate::Event::Toast) says whether the action was tapped, and
/// [`Event::Redraw`](crate::Event::Redraw) follows. The way to delete: at once, keeping what
/// an undo needs, with `toast("Note deleted", Some("Undo"), 0)`.
pub fn toast(message: &str, action: Option<&str>, ms: u32) -> Option<u16> {
    if crate::api_version().1 < 54 {
        return None;
    }
    let ms = ms.min(10_000) as c_int;
    let id = cstr::with(message, |mp| match action {
        Some(a) => cstr::with(a, |ap| pda_call!(toast(mp, ap, ms))),
        None => pda_call!(toast(mp, core::ptr::null(), ms)),
    });
    if id > 0 {
        Some(id as u16)
    } else {
        None
    }
}

/// Adds a notification to the system's list (revision 18): the bell on the silkscreen,
/// under this app's name. Tapping it opens the app; opening the app clears its
/// notifications. `title` up to 39 bytes (not empty), `text` up to 99, one line. For news
/// the user would want later, such as a finished timer. False on an older system or with
/// an empty title.
pub fn notify(title: &str, text: &str) -> bool {
    if crate::api_version().1 < 18 || title.is_empty() {
        return false;
    }
    cstr::with(title, |tp| cstr::with(text, |xp| pda_call!(notify(tp, xp)))) == 0
}

/// A notification as [`notify`], with the app's notification sound (revision 71): `sound` is
/// `""` for the app's default (its manifest's `"notify_sound"`), a name from its manifest's
/// `"sounds"`, a built-in one (`"chime"`, `"ping"`, `"chirp"`, `"drop"`, `"knock"`, `"trill"`,
/// ...) or `"none"`. The sound the user chose for the app in Settings wins, except over
/// `"none"`. On a system before revision 71 it adds the notification without a sound.
pub fn notify_sound(title: &str, text: &str, sound: &str) -> bool {
    if crate::api_version().1 < 71 {
        return notify(title, text);
    }
    if title.is_empty() {
        return false;
    }
    cstr::with3(title, text, sound, |tp, xp, sp| pda_call!(notify_sound(tp, xp, sp))) == 0
}

/// The symbol picker (revision 23): a grid of the punctuation and symbols that are hard to
/// write. The one tapped, or `None` for Cancel (and on an older system). Fields have it
/// in the system's Edit menu already.
pub fn pick_symbol() -> Option<char> {
    if crate::api_version().1 < 23 {
        return None;
    }
    let c = pda_call!(pick_symbol());
    if c > 0 {
        char::from_u32(c as u32)
    } else {
        None
    }
}

/// Puts `text` on the clipboard every app's Cut, Copy and Paste share (revision 14; at
/// most 16,383 bytes, longer is cut). Fields need none of this: their Edit menu and
/// shortcut letters work by themselves. Does nothing on an older system.
pub fn clipboard_set(text: &str) {
    if crate::api_version().1 >= 14 {
        pda_call!(clipboard_set(
            text.as_ptr() as *const _,
            text.len().min(16_383) as c_int
        ))
    }
}

/// The clipboard's text (revision 14; empty on an older system or if nothing is there).
pub fn clipboard() -> alloc::string::String {
    if crate::api_version().1 < 14 {
        return alloc::string::String::new();
    }
    let n = pda_call!(clipboard_get(core::ptr::null_mut(), 0)).max(0) as usize;
    let mut buf = alloc::vec![0u8; n + 1];
    let got =
        pda_call!(clipboard_get(buf.as_mut_ptr() as *mut _, (n + 1) as c_int)).max(0) as usize;
    alloc::string::String::from_utf8_lossy(&buf[..got.min(n)]).into_owned()
}
