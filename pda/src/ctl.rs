//! Controls: system-drawn widgets on the app's form (pda.h "Controls").
//!
//! Each control has an id (1..=65535) the app chooses. The system handles the pen on
//! them and sends [`Event::Control`](crate::Event::Control) with the new value. What the
//! system keeps pointers to (list items, field text, bitmaps, drawing closures) is owned
//! here until the control is removed, the form is [`clear`]ed or the app stops.
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::Any;
use core::cell::UnsafeCell;
use core::ffi::{c_char, c_int, c_void};

use crate::sys::{self, pda_call};
use crate::{check, cstr, Font, Result};

/// The kinds of control (pda.h `pda_ctl_kind_t`). The value each sends is in brackets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Static text.
    Label,
    /// A tap (1).
    Button,
    /// Push button, one per group on (1).
    Push,
    /// Check box (0 or 1).
    Check,
    /// List: [`set_items`] (the row tapped, from 0).
    List,
    /// Popup trigger with a list: [`set_items`] (the item chosen, from 0).
    Popup,
    /// Button that repeats while held (1, again and again).
    Repeat,
    /// Vertical scroll bar: [`set_range`] (the position).
    Scroll,
    /// Date selector: [`set_date`], [`date`] (1 when chosen).
    Date,
    /// Time selector: [`set_value`] with minutes after midnight, -1 for none (the time).
    Time,
    /// Horizontal slider: [`set_range`] (the value).
    Slider,
    /// Progress bar: [`set_range`] (display only).
    Progress,
    /// Number with arrows: [`set_range`] (the value).
    Stepper,
    /// Row of tabs: [`set_items`], [`set_tab`] (the tab, from 0).
    Tabs,
    /// 1-bit image: [`set_bitmap`] (display only).
    Bitmap,
}

impl Kind {
    fn raw(self) -> sys::pda_ctl_kind_t {
        match self {
            Kind::Label => sys::PDA_CTL_LABEL,
            Kind::Button => sys::PDA_CTL_BUTTON,
            Kind::Push => sys::PDA_CTL_PUSH,
            Kind::Check => sys::PDA_CTL_CHECK,
            Kind::List => sys::PDA_CTL_LIST,
            Kind::Popup => sys::PDA_CTL_POPUP,
            Kind::Repeat => sys::PDA_CTL_REPEAT,
            Kind::Scroll => sys::PDA_CTL_SCROLL,
            Kind::Date => sys::PDA_CTL_DATE,
            Kind::Time => sys::PDA_CTL_TIME,
            Kind::Slider => sys::PDA_CTL_SLIDER,
            Kind::Progress => sys::PDA_CTL_PROGRESS,
            Kind::Stepper => sys::PDA_CTL_STEPPER,
            Kind::Tabs => sys::PDA_CTL_TABS,
            Kind::Bitmap => sys::PDA_CTL_BITMAP,
        }
    }
}

/// Flags for [`add`] and [`field`].
pub mod flags {
    /// Label: centred in its rectangle.
    pub const CENTER: u32 = crate::sys::PDA_CTL_F_CENTER;
    /// Label: right-aligned.
    pub const RIGHT: u32 = crate::sys::PDA_CTL_F_RIGHT;
    /// Button without its frame.
    pub const NO_FRAME: u32 = crate::sys::PDA_CTL_F_NOFRAME;
    /// Field: wraps and accepts return.
    pub const MULTILINE: u32 = crate::sys::PDA_CTL_F_MULTILINE;
    /// Field: display only.
    pub const READ_ONLY: u32 = crate::sys::PDA_CTL_F_READONLY;
    /// Time selector: the picker offers No Time.
    pub const NO_TIME: u32 = crate::sys::PDA_CTL_F_NO_TIME;
    /// Field: one line shown as `*`s (revision 8).
    pub const PASSWORD: u32 = crate::sys::PDA_CTL_F_PASSWORD;
    /// Field: digits, a leading `-` and one `.` (revision 8).
    pub const NUMBER: u32 = crate::sys::PDA_CTL_F_NUMBER;
}

/// Looks for [`set_style`] (revision 8): each kind has its own; 0 is the classic look.
/// The label, list and slider styles are bits and combine with `|`.
pub mod style {
    use crate::sys;
    pub const CLASSIC: u32 = sys::PDA_STYLE_DEFAULT as u32;
    /// Button: thick frame; Return presses it.
    pub const BUTTON_DEFAULT: u32 = sys::PDA_STYLE_BUTTON_DEFAULT as u32;
    pub const BUTTON_SQUARE: u32 = sys::PDA_STYLE_BUTTON_SQUARE as u32;
    /// Button: small font, tighter corners.
    pub const BUTTON_SMALL: u32 = sys::PDA_STYLE_BUTTON_SMALL as u32;
    /// Button: the picture given with [`set_bitmap`](super::set_bitmap), text under it.
    pub const BUTTON_ICON: u32 = sys::PDA_STYLE_BUTTON_ICON as u32;
    /// Push buttons of a group placed edge to edge (overlapping by 1 pixel): one bar.
    pub const PUSH_SEGMENT: u32 = sys::PDA_STYLE_PUSH_SEGMENT as u32;
    /// Check box: round; with a group, exactly one is on.
    pub const CHECK_RADIO: u32 = sys::PDA_STYLE_CHECK_RADIO as u32;
    /// Check box: an on/off slide switch.
    pub const CHECK_SWITCH: u32 = sys::PDA_STYLE_CHECK_SWITCH as u32;
    /// Repeat button: a bare arrow.
    pub const REPEAT_UP: u32 = sys::PDA_STYLE_REPEAT_UP as u32;
    pub const REPEAT_DOWN: u32 = sys::PDA_STYLE_REPEAT_DOWN as u32;
    pub const REPEAT_LEFT: u32 = sys::PDA_STYLE_REPEAT_LEFT as u32;
    pub const REPEAT_RIGHT: u32 = sys::PDA_STYLE_REPEAT_RIGHT as u32;
    /// Field: a frame instead of dotted lines.
    pub const FIELD_BOXED: u32 = sys::PDA_STYLE_FIELD_BOXED as u32;
    /// List (bit): an item's text after a tab is right-aligned.
    pub const LIST_COLUMNS: u32 = sys::PDA_STYLE_LIST_COLUMNS as u32;
    /// List (bit): a check box per row ([`set_checked`](super::set_checked)).
    pub const LIST_CHECKS: u32 = sys::PDA_STYLE_LIST_CHECKS as u32;
    /// Label (bit): word-wrapped over its height.
    pub const LABEL_WRAP: u32 = sys::PDA_STYLE_LABEL_WRAP as u32;
    /// Label (bit): bold, a rule under it.
    pub const LABEL_HEADING: u32 = sys::PDA_STYLE_LABEL_HEADING as u32;
    /// Label (bit): light text on a dark bar.
    pub const LABEL_REVERSED: u32 = sys::PDA_STYLE_LABEL_REVERSED as u32;
    /// Slider (bit): up and down, the minimum at the bottom.
    pub const SLIDER_VERTICAL: u32 = sys::PDA_STYLE_SLIDER_VERTICAL as u32;
    /// Slider (bit): a mark at each step.
    pub const SLIDER_TICKS: u32 = sys::PDA_STYLE_SLIDER_TICKS as u32;
    /// Slider (bit): the value beside it.
    pub const SLIDER_VALUE: u32 = sys::PDA_STYLE_SLIDER_VALUE as u32;
    /// Progress bar: blocks.
    pub const PROGRESS_SEGMENT: u32 = sys::PDA_STYLE_PROGRESS_SEGMENT as u32;
    /// Progress bar: a mouth eating dots as it fills; give it the font's line plus 3
    /// (19 pixels).
    pub const PROGRESS_CHOMP: u32 = sys::PDA_STYLE_PROGRESS_CHOMP as u32;
}

/// A rectangle on the screen, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }
}

/// One cell of a [`table`] to draw.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub id: u16,
    pub row: i32,
    pub col: i32,
    pub rect: Rect,
    /// The table has painted it inverted: draw in [`Color::SELECT_TEXT`](crate::Color).
    pub selected: bool,
}

// ---- What the system points at ------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Slot {
    Items,
    Field,
    Bitmap,
    Draw,
    Widths,
}

struct Kept(UnsafeCell<Option<BTreeMap<(u16, Slot), Box<dyn Any>>>>);

// SAFETY: an app runs on one thread: the system calls it from its UI task only.
unsafe impl Sync for Kept {}

static KEPT: Kept = Kept(UnsafeCell::new(None));

fn kept() -> &'static mut BTreeMap<(u16, Slot), Box<dyn Any>> {
    // SAFETY: one thread (above); no reference outlives the call that takes it (the boxes
    // inside are what the system points at, and they do not move).
    unsafe { (*KEPT.0.get()).get_or_insert_with(BTreeMap::new) }
}

fn keep(id: u16, slot: Slot, v: Box<dyn Any>) {
    kept().insert((id, slot), v);
}

fn forget(id: u16) {
    kept().retain(|k, _| k.0 != id);
}

/// Everything kept goes (the app stops).
pub(crate) fn forget_all() {
    // SAFETY: as kept().
    unsafe { *KEPT.0.get() = None };
}

// ---- Controls -----------------------------------------------------------------------

/// Adds a control. `text` is the label of labels, buttons, push buttons and check boxes.
pub fn add(id: u16, kind: Kind, r: Rect, text: &str, flags: u32) -> Result<()> {
    cstr::with(text, |t| {
        pda_call!(ctl_add(id, kind.raw(), r.x, r.y, r.w, r.h, t, flags))
    })
    .pipe(check)
    .map(drop)
}

/// A text field holding up to `cap - 1` bytes, starting with `text`. Read it with
/// [`field_text`].
pub fn field(id: u16, r: Rect, cap: usize, text: &str, flags: u32) -> Result<()> {
    let cap = cap.clamp(2, 32 * 1024);
    let mut buf: Box<[u8]> = alloc::vec![0u8; cap].into_boxed_slice();
    let t = text.as_bytes();
    let n = t.len().min(cap - 1);
    buf[..n].copy_from_slice(&t[..n]);
    let p = buf.as_mut_ptr() as *mut c_char;
    check(pda_call!(ctl_field(
        id,
        r.x,
        r.y,
        r.w,
        r.h,
        p,
        cap as c_int,
        flags
    )))?;
    keep(id, Slot::Field, Box::new(buf));
    Ok(())
}

/// The text in field `id` (empty if there is no such field).
pub fn field_text(id: u16) -> String {
    match kept()
        .get(&(id, Slot::Field))
        .and_then(|b| b.downcast_ref::<Box<[u8]>>())
    {
        Some(buf) => cstr::from_buf(buf),
        None => String::new(),
    }
}

/// Removes every control and the title (a new screen).
pub fn clear() {
    pda_call!(ctl_clear());
    kept().clear();
}

pub fn remove(id: u16) -> Result<()> {
    let r = check(pda_call!(ctl_remove(id)));
    forget(id);
    r.map(drop)
}

/// A label's, button's or check box's text, or a field's contents.
pub fn set_text(id: u16, s: &str) -> Result<()> {
    check(cstr::with(s, |t| pda_call!(ctl_set_text(id, t)))).map(drop)
}

/// A check box or push button on (1) or off, a list's or popup's choice, a slider's value...
pub fn set_value(id: u16, value: i32) -> Result<()> {
    check(pda_call!(ctl_set_value(id, value))).map(drop)
}

/// The control's value (see [`Kind`]).
pub fn value(id: u16) -> Result<i32> {
    check(pda_call!(ctl_get_value(id)))
}

struct Items {
    _text: Vec<Vec<u8>>,
    ptrs: Vec<*const c_char>,
}

/// The items of a list, popup or tab row (copied).
pub fn set_items<S: AsRef<str>>(id: u16, items: &[S]) -> Result<()> {
    let text: Vec<Vec<u8>> = items.iter().map(|s| cstr::owned(s.as_ref())).collect();
    let ptrs: Vec<*const c_char> = text.iter().map(|t| t.as_ptr() as *const c_char).collect();
    let n = ptrs.len().min(i32::MAX as usize) as c_int;
    let kept_items = Box::new(Items { _text: text, ptrs });
    // The old items stay valid until the system has the new ones.
    check(pda_call!(ctl_set_items(id, kept_items.ptrs.as_ptr(), n)))?;
    keep(id, Slot::Items, kept_items);
    Ok(())
}

/// Push buttons in the same group: one is on at a time.
pub fn set_group(id: u16, group: i32) -> Result<()> {
    check(pda_call!(ctl_set_group(id, group))).map(drop)
}

pub fn set_font(id: u16, f: Font) -> Result<()> {
    check(pda_call!(ctl_set_font(id, f.raw()))).map(drop)
}

pub fn show(id: u16, show: bool) -> Result<()> {
    check(pda_call!(ctl_show(id, show))).map(drop)
}

/// Text input goes to this field.
pub fn focus(id: u16) -> Result<()> {
    check(pda_call!(ctl_focus(id))).map(drop)
}

/// A slider's, progress bar's or stepper's range and step; a scroll bar's positions and
/// how far a tap in its track moves (a page).
pub fn set_range(id: u16, min: i32, max: i32, step: i32) -> Result<()> {
    check(pda_call!(ctl_set_range(id, min, max, step))).map(drop)
}

/// A date selector's date (year 1970..=2099).
pub fn set_date(id: u16, year: i32, month: i32, day: i32) -> Result<()> {
    check(pda_call!(ctl_set_date(id, year, month, day))).map(drop)
}

/// A date selector's date: (year, month, day).
pub fn date(id: u16) -> Result<(i32, i32, i32)> {
    let (mut y, mut m, mut d) = (0, 0, 0);
    check(pda_call!(ctl_get_date(id, &mut y, &mut m, &mut d)))?;
    Ok((y, m, d))
}

unsafe extern "C" fn gadget_draw(
    id: u16,
    x: c_int,
    y: c_int,
    w: c_int,
    h: c_int,
    ctx: *mut c_void,
) {
    // SAFETY: ctx is the boxed closure kept for this gadget (below).
    let f = unsafe { &mut *(ctx as *mut Box<dyn FnMut(u16, Rect)>) };
    crate::rt::guard(|| f(id, Rect::new(x, y, w, h)));
}

/// An area the app draws: `draw(id, rect)` paints it whenever the system draws the
/// control. Pen events inside it come as usual. Share app state with the closure through
/// `Rc<RefCell<..>>`.
pub fn gadget(id: u16, r: Rect, draw: impl FnMut(u16, Rect) + 'static) -> Result<()> {
    let mut f: Box<Box<dyn FnMut(u16, Rect)>> = Box::new(Box::new(draw));
    let ctx = &mut *f as *mut Box<dyn FnMut(u16, Rect)> as *mut c_void;
    check(pda_call!(ctl_gadget(
        id,
        r.x,
        r.y,
        r.w,
        r.h,
        Some(gadget_draw),
        ctx
    )))?;
    keep(id, Slot::Draw, f);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn cell_draw(
    id: u16,
    row: c_int,
    col: c_int,
    x: c_int,
    y: c_int,
    w: c_int,
    h: c_int,
    selected: bool,
    ctx: *mut c_void,
) {
    // SAFETY: ctx is the boxed closure kept for this table (below).
    let f = unsafe { &mut *(ctx as *mut Box<dyn FnMut(Cell)>) };
    crate::rt::guard(|| {
        f(Cell {
            id,
            row,
            col,
            rect: Rect::new(x, y, w, h),
            selected,
        })
    });
}

/// A table of `rows` x `widths.len()` cells, `row_h` pixels high; a width of 0 takes what
/// is left. `draw` paints one cell over the background the table has painted. A tap sends
/// the row as the value and the column as `x`.
pub fn table(
    id: u16,
    r: Rect,
    rows: i32,
    widths: &[u8],
    row_h: i32,
    draw: impl FnMut(Cell) + 'static,
) -> Result<()> {
    let widths: Box<[u8]> = widths.into();
    let cols = widths.len().max(1) as c_int;
    let wp = if widths.is_empty() {
        core::ptr::null()
    } else {
        widths.as_ptr()
    };
    let mut f: Box<Box<dyn FnMut(Cell)>> = Box::new(Box::new(draw));
    let ctx = &mut *f as *mut Box<dyn FnMut(Cell)> as *mut c_void;
    check(pda_call!(ctl_table(
        id,
        r.x,
        r.y,
        r.w,
        r.h,
        rows,
        cols,
        row_h,
        wp,
        Some(cell_draw),
        ctx
    )))?;
    keep(id, Slot::Draw, f);
    keep(id, Slot::Widths, Box::new(widths));
    Ok(())
}

/// The table's row count changed.
pub fn set_rows(id: u16, rows: i32) -> Result<()> {
    check(pda_call!(ctl_set_rows(id, rows))).map(drop)
}

/// Keeps scroll bar `scroll_id` in step with field or table `id`.
pub fn link_scroll(id: u16, scroll_id: u16) -> Result<()> {
    check(pda_call!(ctl_link_scroll(id, scroll_id))).map(drop)
}

/// How control `id` looks: a [`style`] constant for its kind (revision 8; on an older
/// system only [`style::CLASSIC`] is accepted). Redraw it after.
pub fn set_style(id: u16, style: u32) -> Result<()> {
    if crate::api_version().1 < 8 {
        return if style == 0 {
            Ok(())
        } else {
            Err(crate::Error::Invalid)
        };
    }
    let s = c_int::try_from(style).map_err(|_| crate::Error::Invalid)?;
    check(pda_call!(ctl_set_style(id, s))).map(drop)
}

/// Marks or clears `row` (from 0) of a check list ([`style::LIST_CHECKS`]).
pub fn set_checked(id: u16, row: u32, on: bool) -> Result<()> {
    if crate::api_version().1 < 8 {
        return Err(crate::Error::Invalid);
    }
    let r = c_int::try_from(row).map_err(|_| crate::Error::Invalid)?;
    check(pda_call!(ctl_set_checked(id, r, on))).map(drop)
}

/// Whether `row` (from 0) of a check list is marked.
pub fn checked(id: u16, row: u32) -> Result<bool> {
    if crate::api_version().1 < 8 {
        return Err(crate::Error::Invalid);
    }
    let r = c_int::try_from(row).map_err(|_| crate::Error::Invalid)?;
    check(pda_call!(ctl_get_checked(id, r))).map(|v| v == 1)
}

/// A bitmap control's (or, revision 8, an icon button's) image: rows of `(w + 7) / 8`
/// bytes, most significant bit leftmost, 1 = ink (copied).
pub fn set_bitmap(id: u16, w: i32, h: i32, bits: &[u8]) -> Result<()> {
    let need = crate::bitmap_len(w, h);
    if need == 0 || bits.len() < need {
        return Err(crate::Error::Invalid);
    }
    let bits: Box<[u8]> = bits[..need].into();
    check(pda_call!(ctl_set_bitmap(id, w, h, bits.as_ptr())))?;
    keep(id, Slot::Bitmap, Box::new(bits));
    Ok(())
}

/// Puts control `id` on tab `tab` (from 0) of tab row `tabs_id`; `None` takes it off.
pub fn set_tab(id: u16, tabs_id: u16, tab: Option<u32>) -> Result<()> {
    let t = tab.map_or(-1, |t| t.min(i32::MAX as u32) as c_int);
    check(pda_call!(ctl_set_tab(id, tabs_id, t))).map(drop)
}

/// Redraws one control.
pub fn draw(id: u16) {
    pda_call!(ctl_draw(id))
}

trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl<T> Pipe for T {}
