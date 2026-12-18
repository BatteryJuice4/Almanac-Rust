//! Day timelines (pda.h revision 56): a day's hours down the left and items as blocks at their
//! times, side by side where they overlap. Dragging an empty part scrolls the day; taps and
//! drags round to the timeline's step. News comes as
//! [`Event::Timeline`](crate::Event::Timeline). Times are minutes from midnight, 0..=1440.
use crate::ctl::{self, Rect};
use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};
use alloc::string::String;
use core::ffi::{c_char, c_int};

/// Items a timeline holds.
pub const MAX_ITEMS: usize = sys::PDA_TIMELINE_MAX as usize;
/// Bytes of UTF-8 in an item's title.
pub const TITLE_MAX: usize = sys::PDA_TIMELINE_TITLE_MAX as usize;

/// A line at the time now, moved each minute (for a timeline of today).
pub const NOW: i32 = sys::PDA_TL_NOW as i32;
/// The user may drag items to another time, or their bottom edge to another end.
pub const MOVE: i32 = sys::PDA_TL_MOVE as i32;
/// Item flag: a bar at its left, for what matters most.
pub const MARK: i32 = sys::PDA_TL_MARK as i32;
/// Item flag: never dragged, even with [`MOVE`].
pub const FIXED: i32 = sys::PDA_TL_FIXED as i32;

/// What the user did ([`Event::Timeline`](crate::Event::Timeline)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// Tapped an empty time (the minute, rounded down to the step).
    Tapped,
    /// Chose an item (the minute is its start).
    Chosen,
    /// Dragged an item to a new start (its end moved with it).
    Moved,
    /// Dragged an item's end (the minute is the new end).
    Resized,
}

impl What {
    pub(crate) fn from_raw(k: u16) -> What {
        match k as u32 {
            sys::PDA_TL_CHOSEN => What::Chosen,
            sys::PDA_TL_MOVED => What::Moved,
            sys::PDA_TL_RESIZED => What::Resized,
            _ => What::Tapped,
        }
    }
}

/// An item's times, title and flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub start: i32,
    pub end: i32,
    pub title: String,
    pub flags: i32,
}

fn rev56() -> Result<()> {
    if api_version().1 >= 56 {
        Ok(())
    } else {
        Err(Error::Invalid)
    }
}

/// Adds timeline `id` showing `first_hour`:00 to `last_hour`:00 (0..=24), taps and drags
/// rounded to `step` minutes (1..=120); `flags` [`NOW`], [`MOVE`].
pub fn add(id: u16, r: Rect, first_hour: i32, last_hour: i32, step: i32, flags: i32) -> Result<()> {
    rev56()?;
    check(pda_call!(ctl_timeline(id, r.x, r.y, r.w, r.h, first_hour, last_hour, step, flags)))?;
    ctl::keep_timeline(id);
    Ok(())
}

/// Adds an item; returns its index (from 0), its own until one before it is removed.
/// [`Error::Limit`] when it holds [`MAX_ITEMS`].
pub fn add_item(id: u16, start: i32, end: i32, title: &str, flags: i32) -> Result<i32> {
    check(cstr::with(title, |t| pda_call!(timeline_add(id, start, end, t, flags))))
}

/// Changes an item.
pub fn set_item(id: u16, item: i32, start: i32, end: i32, title: &str, flags: i32) -> Result<()> {
    check(cstr::with(title, |t| pda_call!(timeline_set(id, item, start, end, t, flags)))).map(drop)
}

/// An item.
pub fn item(id: u16, item: i32) -> Result<Item> {
    let (mut start, mut end) = (0 as c_int, 0 as c_int);
    let mut buf = [0u8; TITLE_MAX + 1];
    let flags = check(pda_call!(timeline_get(id, item, &mut start, &mut end,
                                             buf.as_mut_ptr() as *mut c_char,
                                             buf.len() as c_int)))?;
    Ok(Item { start, end, title: cstr::from_buf(&buf), flags })
}

/// Takes an item out (those after it move down one).
pub fn remove(id: u16, item: i32) -> Result<()> {
    check(pda_call!(timeline_remove(id, item))).map(drop)
}

/// Takes every item out.
pub fn clear(id: u16) -> Result<()> {
    check(pda_call!(timeline_clear(id))).map(drop)
}

/// How many items it has.
pub fn count(id: u16) -> Result<i32> {
    check(pda_call!(timeline_count(id)))
}

/// Chooses an item (drawn dark, scrolled into view), or none.
pub fn choose(id: u16, item: Option<i32>) -> Result<()> {
    check(pda_call!(timeline_choose(id, item.unwrap_or(-1)))).map(drop)
}

/// The chosen item.
pub fn chosen(id: u16) -> Result<Option<i32>> {
    match pda_call!(timeline_chosen(id)) {
        -1 => Ok(None), // none (not PDA_E_IO here)
        c => check(c).map(Some),
    }
}

/// Scrolls so that `minute` is at the top, as far as the day goes.
pub fn scroll(id: u16, minute: i32) -> Result<()> {
    check(pda_call!(timeline_scroll(id, minute))).map(drop)
}
