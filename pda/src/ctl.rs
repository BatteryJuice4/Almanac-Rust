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
    /// Chart of numbers (revision 9): [`set_data`], [`set_range`] (display only).
    Chart,
    /// System icon (revision 9): [`set_value`] with an [`icon`] (display only).
    Icon,
    /// Month calendar (revision 9): [`set_date`], [`date`], marked days by
    /// [`set_checked`]`(id, day - 1, on)` (the day tapped; 0 when the month changed).
    Month,
    /// Keypad (revision 9): types into the field with the cursor (sends nothing).
    Keypad,
    /// Ink pad (revision 10): the pen draws in it (1 after each stroke); [`sketch_bits`],
    /// [`set_bitmap`] to set its ink, [`clear_sketch`].
    Sketch,
    /// Scroll pane (revision 11): controls put in it with [`set_pane`] scroll inside it.
    /// Its value is how far it is scrolled, in pixels.
    Pane,
    /// Styled text (revision 22): light Markdown from [`set_long_text`], wrapped, scrolled,
    /// with links (a tap sends the link's number, from 1: [`link`] gives its target). Its
    /// value is how far it is scrolled, in pixels. [`find`] and [`find_bar`] search it.
    TextView,
    /// QR code (revision 23) of [`set_long_text`]'s text, black on white; error correction
    /// by style (default medium). Its value is its size in modules, 0 if none.
    Qr,
    /// Picture view (revision 24): a PNG or JPEG from [`set_picture`], fitted or zoomed.
    /// Its value is the zoom, a percent of the picture's pixels (0 = fitted); its zoom
    /// buttons send the new zoom.
    Picture,
    /// Duration selector (revision 26): a length of time, `"1 h 30 min"`; a tap opens the
    /// duration picker (1 when chosen). [`set_value`] / [`value`]: seconds, up to
    /// [`DURATION_MAX`]; whole minutes unless [`style::DURATION_SECONDS`].
    Duration,
    /// Countdown (revision 26): `m:ss` / `h:mm:ss` counting down by the clock, or up with
    /// [`style::COUNTDOWN_UP`]; [`set_value`] / [`value`]: seconds, [`set_running`]. It
    /// redraws itself each second while it runs; reaching 0 stops it and sends 0.
    Countdown,
    /// Two sides, a list (0) and its details (1), for controls put on them with
    /// [`set_side`] (revision 27). Side by side from 320 pixels wide, else one side at a
    /// time with a Back bar over the details (its label is the text, `""` for "Back"):
    /// Back shows the list and sends 0. [`set_value`] chooses the side shown; [`value`]
    /// is that side, or 2 when side by side.
    Split,
    /// A first and last day (revision 62); a tap opens the range picker and a new range sends
    /// [`crate::Event::Control`] (value 1). [`crate::dates`] sets and reads it.
    DateRange,
}

/// The longest duration or countdown in seconds, 99:59:59 (revision 26).
pub const DURATION_MAX: i32 = sys::PDA_DURATION_MAX as i32;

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
            Kind::Chart => sys::PDA_CTL_CHART,
            Kind::Icon => sys::PDA_CTL_ICON,
            Kind::Month => sys::PDA_CTL_MONTH,
            Kind::Keypad => sys::PDA_CTL_KEYPAD,
            Kind::Sketch => sys::PDA_CTL_SKETCH,
            Kind::Pane => sys::PDA_CTL_PANE,
            Kind::TextView => sys::PDA_CTL_TEXTVIEW,
            Kind::Qr => sys::PDA_CTL_QR,
            Kind::Picture => sys::PDA_CTL_PICTURE,
            Kind::Duration => sys::PDA_CTL_DURATION,
            Kind::Countdown => sys::PDA_CTL_COUNTDOWN,
            Kind::Split => sys::PDA_CTL_SPLIT,
            Kind::DateRange => sys::PDA_CTL_DATE_RANGE,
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
    /// Field: Markdown drawn as it reads, a Format menu (revision 61, [`crate::rich`]).
    pub const RICH: u32 = crate::sys::PDA_CTL_F_RICH;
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

    // Revision 9.
    /// Label shape: the text in a dark rounded box; no text: a dot.
    pub const LABEL_BADGE: u32 = sys::PDA_STYLE_LABEL_BADGE as u32;
    /// Label shape: a line across, the text (if any) in a gap.
    pub const LABEL_RULE: u32 = sys::PDA_STYLE_LABEL_RULE as u32;
    /// Label shape: the same, dotted.
    pub const LABEL_RULE_DOTTED: u32 = sys::PDA_STYLE_LABEL_RULE_DOTTED as u32;
    /// Label shape: a frame round the label, the text its caption; add it before the
    /// controls inside it.
    pub const LABEL_GROUP: u32 = sys::PDA_STYLE_LABEL_GROUP as u32;
    /// Label shape: seven-segment digits as tall as the label.
    pub const LABEL_DIGITS: u32 = sys::PDA_STYLE_LABEL_DIGITS as u32;
    /// Field: a magnifier, a frame and a clear button.
    pub const FIELD_SEARCH: u32 = sys::PDA_STYLE_FIELD_SEARCH as u32;
    /// List (bit): items `"label\tvalue"`, the labels bold in a column.
    pub const LIST_DETAILS: u32 = sys::PDA_STYLE_LIST_DETAILS as u32;
    pub const CHART_LINE: u32 = sys::PDA_STYLE_CHART_LINE as u32;
    pub const CHART_BAR: u32 = sys::PDA_STYLE_CHART_BAR as u32;
    /// Chart: a thin line, no axes.
    pub const CHART_SPARK: u32 = sys::PDA_STYLE_CHART_SPARK as u32;
    pub const CHART_DOTS: u32 = sys::PDA_STYLE_CHART_DOTS as u32;
    /// Keypad: 7 8 9 / 4 5 6 / 1 2 3 / . 0 delete.
    pub const KEYPAD_DIGITS: u32 = sys::PDA_STYLE_KEYPAD_DIGITS as u32;
    /// Keypad: 1 2 3 / 4 5 6 / 7 8 9 / * 0 #.
    pub const KEYPAD_PHONE: u32 = sys::PDA_STYLE_KEYPAD_PHONE as u32;
    /// Keypad: 0-9 A-F and delete.
    pub const KEYPAD_HEX: u32 = sys::PDA_STYLE_KEYPAD_HEX as u32;

    // Revision 10.
    /// Button: fires after being held a second, filling as it is held.
    pub const BUTTON_HOLD: u32 = sys::PDA_STYLE_BUTTON_HOLD as u32;
    /// Progress bar: a dial with a needle.
    pub const PROGRESS_GAUGE: u32 = sys::PDA_STYLE_PROGRESS_GAUGE as u32;
    /// Progress bar: page dots, one per value from min to max.
    pub const PROGRESS_DOTS: u32 = sys::PDA_STYLE_PROGRESS_DOTS as u32;
    /// Slider (bit): `max - min` stars to rate with.
    pub const SLIDER_STARS: u32 = sys::PDA_STYLE_SLIDER_STARS as u32;
    /// List (bit): items `"icon\tLabel"` as a grid of system icons.
    pub const LIST_GRID: u32 = sys::PDA_STYLE_LIST_GRID as u32;
    /// List (bit): two leading spaces a level; parents fold ([`set_checked`](super::set_checked)
    /// folds). Not with [`LIST_CHECKS`].
    pub const LIST_OUTLINE: u32 = sys::PDA_STYLE_LIST_OUTLINE as u32;
    /// Field: an arrow offers the choices given with [`set_items`](super::set_items).
    pub const FIELD_COMBO: u32 = sys::PDA_STYLE_FIELD_COMBO as u32;
    /// Tab row: items are icon names, a row of buttons (the value: which one).
    pub const TABS_TOOLBAR: u32 = sys::PDA_STYLE_TABS_TOOLBAR as u32;
    /// Tab row: eight colours (patterns in mono) to choose from; no items.
    pub const TABS_SWATCH: u32 = sys::PDA_STYLE_TABS_SWATCH as u32;
    /// Ink pad: a signature line.
    pub const SKETCH_SIGN: u32 = sys::PDA_STYLE_SKETCH_SIGN as u32;

    // Revision 11.
    /// Pane: a frame around it.
    pub const PANE_FRAME: u32 = sys::PDA_STYLE_PANE_FRAME as u32;

    // Revision 13.
    /// Label (bit): one line too long is cut in the middle, `"Start...end"`.
    pub const LABEL_MIDDLE: u32 = sys::PDA_STYLE_LABEL_MIDDLE as u32;
    /// List (bit): items `"icon\tText"`, a system icon before each row. Not with grid,
    /// outline or details.
    pub const LIST_ICONS: u32 = sys::PDA_STYLE_LIST_ICONS as u32;
    /// Revision 16: a grip at each row's right; dragging it moves the row
    /// ([`Event::RowMoved`](crate::Event::RowMoved)). Not with grid or outline.
    pub const LIST_REORDER: u32 = sys::PDA_STYLE_LIST_REORDER as u32;
    /// Popup trigger: a rounded button, its arrow at the right.
    pub const POPUP_BUTTON: u32 = sys::PDA_STYLE_POPUP_BUTTON as u32;
    /// Field: boxed; as you type, the rest of the first matching choice (given with
    /// [`set_items`](super::set_items)) is shown chosen: Return or a tap takes it.
    pub const FIELD_SUGGEST: u32 = sys::PDA_STYLE_FIELD_SUGGEST as u32;
    /// Field: read-only wrapped text in a frame with its own scroll bar.
    pub const FIELD_VIEW: u32 = sys::PDA_STYLE_FIELD_VIEW as u32;
    /// Stepper: `[-] value [+]`.
    pub const STEPPER_INLINE: u32 = sys::PDA_STYLE_STEPPER_INLINE as u32;
    /// Stepper: the value, the ones before and after it above and below (tap them).
    pub const STEPPER_WHEEL: u32 = sys::PDA_STYLE_STEPPER_WHEEL as u32;
    /// Stepper: `< 2 of 5 >`.
    pub const STEPPER_PAGES: u32 = sys::PDA_STYLE_STEPPER_PAGES as u32;
    /// Progress bar: a vertical bar filling upwards.
    pub const PROGRESS_METER: u32 = sys::PDA_STYLE_PROGRESS_METER as u32;
    /// Progress bar: stripes that move a step with each new value (no timer).
    pub const PROGRESS_BUSY: u32 = sys::PDA_STYLE_PROGRESS_BUSY as u32;
    /// Slider: a rating with hearts (includes [`SLIDER_STARS`]).
    pub const SLIDER_HEARTS: u32 = sys::PDA_STYLE_SLIDER_HEARTS as u32;
    /// Slider: a rating with dots (includes [`SLIDER_STARS`]).
    pub const SLIDER_ROUND: u32 = sys::PDA_STYLE_SLIDER_ROUND as u32;
    /// Tab row: a joined bar, the chosen one dark.
    pub const TABS_SEGMENT: u32 = sys::PDA_STYLE_TABS_SEGMENT as u32;
    /// Tab row: folder tabs hanging under the page.
    pub const TABS_BOTTOM: u32 = sys::PDA_STYLE_TABS_BOTTOM as u32;
    /// Scroll bar: only the up and down arrows.
    pub const SCROLL_ARROWS: u32 = sys::PDA_STYLE_SCROLL_ARROWS as u32;

    // Revision 25.
    /// List (bit): several rows chosen at once; a tap marks or unmarks a row. Read the
    /// marks with [`chosen`](super::chosen). Not with checks, grid, outline, details or
    /// reorder.
    pub const LIST_MULTI: u32 = sys::PDA_STYLE_LIST_MULTI as u32;
    /// List: a tree view, an outline whose items are `"icon\tText"`, with dotted guide
    /// lines ([`LIST_OUTLINE`] and [`LIST_ICONS`] together).
    pub const LIST_TREE: u32 = LIST_OUTLINE | LIST_ICONS;
    /// Tab row: a path bar, `Card > PDA > photos`; a tap sends the part, nothing stays
    /// chosen; leading parts fold into `...` when it is too narrow.
    pub const TABS_PATH: u32 = sys::PDA_STYLE_TABS_PATH as u32;

    // Revision 26.
    /// Duration selector: seconds too (`"2 min 30 s"`, a seconds wheel in the picker).
    pub const DURATION_SECONDS: u32 = sys::PDA_STYLE_DURATION_SECONDS as u32;
    /// Countdown (bit): counts up from its value, a stopwatch.
    pub const COUNTDOWN_UP: u32 = sys::PDA_STYLE_COUNTDOWN_UP as u32;
    /// Countdown (bit): seven-segment digits as tall as the control.
    pub const COUNTDOWN_DIGITS: u32 = sys::PDA_STYLE_COUNTDOWN_DIGITS as u32;
    /// Month calendar: one week as a strip; the arrows move a week (0 sent, marks
    /// cleared); marks by place in the week, [`set_checked`](super::set_checked)`(id, 0..6,
    /// on)`, 0 = Sunday.
    pub const MONTH_WEEK: u32 = sys::PDA_STYLE_MONTH_WEEK as u32;

    // Revision 27.
    /// Split: always one side at a time.
    pub const SPLIT_ONE: u32 = sys::PDA_STYLE_SPLIT_ONE as u32;
    /// Split: always side by side.
    pub const SPLIT_BOTH: u32 = sys::PDA_STYLE_SPLIT_BOTH as u32;

    // Revision 22.
    /// Text view: a frame around it.
    pub const TEXTVIEW_FRAME: u32 = sys::PDA_STYLE_TEXTVIEW_FRAME as u32;

    // Revision 23. QR code error correction (0, the default, is medium: ~15 %).
    /// ~7 %: the most text in the smallest code.
    pub const QR_LOW: u32 = sys::PDA_STYLE_QR_LOW as u32;
    /// ~25 %.
    pub const QR_QUARTILE: u32 = sys::PDA_STYLE_QR_QUARTILE as u32;
    /// ~30 %.
    pub const QR_HIGH: u32 = sys::PDA_STYLE_QR_HIGH as u32;

    // Revision 24.
    /// Picture view (bit): no zoom buttons and no dragging (the app zooms).
    pub const PICTURE_PLAIN: u32 = sys::PDA_STYLE_PICTURE_PLAIN as u32;
    /// Picture view (bit): a frame around it.
    pub const PICTURE_FRAME: u32 = sys::PDA_STYLE_PICTURE_FRAME as u32;
}

/// Which way [`find`] goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Find {
    /// Keep the match shown if it still matches, else the next.
    Here,
    Next,
    Previous,
}

/// A text view's or QR code's text (revisions 22 and 23; copied, up to 32,767 bytes for a
/// text view, 2,953 for a code). A text view goes back to its top. Draw it again after.
pub fn set_long_text(id: u16, text: &str) -> Result<()> {
    check(cstr::with(text, |t| pda_call!(ctl_set_long_text(id, t)))).map(drop)
}

/// A QR code's contents as any bytes, zeros too (revision 70): a binary code, such as a Matrix
/// verification code ([`set_long_text`] stops at the first zero). Made at once (about 4 KB of
/// the app heap); draw it again after. Empty clears it; past 2,953 bytes it shows "Too long".
/// [`crate::Error::Invalid`] if `id` is not a QR code, or on a system before revision 70 (check
/// [`crate::api_version`] to offer something else there).
pub fn set_qr_bytes(id: u16, data: &[u8]) -> Result<()> {
    if crate::api_version().1 < 70 || data.len() > i32::MAX as usize {
        return Err(crate::Error::Invalid);
    }
    check(pda_call!(ctl_set_qr_bytes(id, data.as_ptr() as *const c_void, data.len() as i32))).map(drop)
}

/// The target of a text view's link `n` (from 1, as its control event gives it; up to 255
/// bytes), or `None` if there is no link `n`.
pub fn link(id: u16, n: i32) -> Option<String> {
    let mut buf = [0u8; 256];
    let got = pda_call!(ctl_get_link(
        id,
        n,
        buf.as_mut_ptr() as *mut c_char,
        buf.len() as c_int
    ));
    if got < 0 {
        return None;
    }
    Some(String::from_utf8_lossy(&buf[..got as usize]).into_owned())
}

/// Finds `text` (case ignored) in a text view or a field (a field selects the match), and
/// shows it. The match's number (from 1) and how many there are; `None` if none.
pub fn find(id: u16, text: &str, dir: Find) -> Option<(u32, u32)> {
    let d = match dir {
        Find::Here => 0,
        Find::Next => 1,
        Find::Previous => -1,
    };
    let mut count: c_int = 0;
    let n = cstr::with(text, |t| pda_call!(ctl_find(id, t, d, &mut count)));
    if n > 0 {
        Some((n as u32, count.max(0) as u32))
    } else {
        None
    }
}

/// Opens the system's find bar on a text view or field until the user closes it.
/// Highlights the `nth` match (1..) of `text` in a text view, scrolled into view and drawn
/// (revision 76). False if there are fewer matches (or an older system): the highlight goes.
/// Matches are counted as [`find`] finds them: in the text as shown, case and accents
/// ignored, one able to start inside the one before.
pub fn find_nth(id: u16, text: &str, nth: u32) -> bool {
    if crate::api_version().1 < 76 || nth == 0 {
        return false;
    }
    cstr::with(text, |t| pda_call!(ctl_find_nth(id, t, nth.min(i32::MAX as u32) as c_int))) > 0
}

pub fn find_bar(id: u16) -> Result<()> {
    check(pda_call!(find_bar(id))).map(drop)
}

/// Loads a picture into a picture view (revision 24): a file in the app's folder, or
/// `"pkg:path"` in its own package. PNG or baseline JPEG. On an error the view says why.
/// Draw it again after.
pub fn set_picture(id: u16, name: &str) -> Result<()> {
    check(cstr::with(name, |t| pda_call!(ctl_set_picture(id, t)))).map(drop)
}

/// Empties a picture view.
pub fn clear_picture(id: u16) -> Result<()> {
    check(pda_call!(ctl_set_picture(id, core::ptr::null()))).map(drop)
}

/// A picture's size from its file (the same names as [`set_picture`]).
pub fn picture_size(name: &str) -> Result<(i32, i32)> {
    let (mut w, mut h): (c_int, c_int) = (0, 0);
    check(cstr::with(name, |t| {
        pda_call!(picture_size(t, &mut w, &mut h))
    }))?;
    Ok((w, h))
}

/// The system icons for [`Kind::Icon`] (revision 9), in pda.h's order.
pub mod icon {
    use crate::sys;
    pub const ALARM: i32 = sys::PDA_ICON_ALARM as i32;
    pub const BATTERY: i32 = sys::PDA_ICON_BATTERY as i32;
    pub const LOCK: i32 = sys::PDA_ICON_LOCK as i32;
    pub const STAR: i32 = sys::PDA_ICON_STAR as i32;
    pub const MAIL: i32 = sys::PDA_ICON_MAIL as i32;
    pub const WARNING: i32 = sys::PDA_ICON_WARNING as i32;
    pub const SIGNAL: i32 = sys::PDA_ICON_SIGNAL as i32;
    pub const WIFI: i32 = sys::PDA_ICON_WIFI as i32;
    pub const INFO: i32 = sys::PDA_ICON_INFO as i32;
    pub const CHECK: i32 = sys::PDA_ICON_CHECK as i32;
    pub const CROSS: i32 = sys::PDA_ICON_CROSS as i32;
    pub const HEART: i32 = sys::PDA_ICON_HEART as i32;
    pub const HOME: i32 = sys::PDA_ICON_HOME as i32;
    pub const SEARCH: i32 = sys::PDA_ICON_SEARCH as i32;
    pub const GEAR: i32 = sys::PDA_ICON_GEAR as i32;
    pub const CALENDAR: i32 = sys::PDA_ICON_CALENDAR as i32;
    pub const CLOCK: i32 = sys::PDA_ICON_CLOCK as i32;
    pub const NOTE: i32 = sys::PDA_ICON_NOTE as i32;
    pub const PERSON: i32 = sys::PDA_ICON_PERSON as i32;
    pub const TRASH: i32 = sys::PDA_ICON_TRASH as i32;
    pub const PLUS: i32 = sys::PDA_ICON_PLUS as i32;
    pub const MINUS: i32 = sys::PDA_ICON_MINUS as i32;
    pub const FOLDER: i32 = sys::PDA_ICON_FOLDER as i32;
    pub const FLAG: i32 = sys::PDA_ICON_FLAG as i32;
    /// Revision 67: things in a home.
    pub const BULB: i32 = sys::PDA_ICON_BULB as i32;
    pub const PLUG: i32 = sys::PDA_ICON_PLUG as i32;
    pub const THERMOMETER: i32 = sys::PDA_ICON_THERMOMETER as i32;
    pub const BLINDS: i32 = sys::PDA_ICON_BLINDS as i32;
    pub const PLAY: i32 = sys::PDA_ICON_PLAY as i32;
    pub const FAN: i32 = sys::PDA_ICON_FAN as i32;
    pub const DOOR: i32 = sys::PDA_ICON_DOOR as i32;
    pub const POWER: i32 = sys::PDA_ICON_POWER as i32;
    /// How many there are (24 before revision 67).
    pub const COUNT: i32 = sys::PDA_ICON_COUNT as i32;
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
    RowMenu,
    Field,
    Bitmap,
    Draw,
    Widths,
    Heads,
    Grid,
    Timeline,
    Tokens,
    Steps,
    Section,
    Tiles,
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

/// Whether control `id` is a grid made by [`crate::grid::add`] (its news is
/// [`Event::Grid`](crate::Event::Grid)).
pub(crate) fn is_grid(id: u16) -> bool {
    kept().contains_key(&(id, Slot::Grid))
}

pub(crate) fn keep_grid(id: u16, widths: Box<[u8]>) {
    keep(id, Slot::Grid, Box::new(()));
    keep(id, Slot::Widths, Box::new(widths));
}

/// Whether control `id` is a timeline made by [`crate::timeline::add`] (its news is
/// [`Event::Timeline`](crate::Event::Timeline)).
pub(crate) fn is_timeline(id: u16) -> bool {
    kept().contains_key(&(id, Slot::Timeline))
}

/// Whether control `id` is tiles made by [`crate::tiles::add`] (its news is
/// [`Event::Tile`](crate::Event::Tile)).
pub(crate) fn is_tiles(id: u16) -> bool {
    kept().contains_key(&(id, Slot::Tiles))
}

pub(crate) fn keep_tiles(id: u16) {
    keep(id, Slot::Tiles, Box::new(()));
}

pub(crate) fn keep_timeline(id: u16) {
    keep(id, Slot::Timeline, Box::new(()));
}

/// Whether control `id` is a token field made by [`crate::tokens::add`] (its news is
/// [`Event::Tokens`](crate::Event::Tokens)).
pub(crate) fn is_tokens(id: u16) -> bool {
    kept().contains_key(&(id, Slot::Tokens))
}

pub(crate) fn keep_tokens(id: u16) {
    keep(id, Slot::Tokens, Box::new(()));
}

/// Whether control `id` is made by [`crate::steps::add`] (its news is
/// [`Event::Steps`](crate::Event::Steps)).
pub(crate) fn is_steps(id: u16) -> bool {
    kept().contains_key(&(id, Slot::Steps))
}

pub(crate) fn keep_steps(id: u16, titles: Box<dyn Any>) {
    keep(id, Slot::Steps, titles);
}

/// Whether control `id` is made by [`crate::section::add`] (its news is
/// [`Event::Section`](crate::Event::Section)).
pub(crate) fn is_section(id: u16) -> bool {
    kept().contains_key(&(id, Slot::Section))
}

pub(crate) fn keep_section(id: u16, title: Box<dyn Any>) {
    keep(id, Slot::Section, title);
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

/// A menu every row of a list or table opens when the pen is held still on it for half a
/// second (revision 15; copied). A choice sends [`Event::RowMenu`](crate::Event::RowMenu).
/// An empty slice takes it away. [`Error::Invalid`](crate::Error::Invalid) on a system
/// older than revision 15.
pub fn set_row_menu<S: AsRef<str>>(id: u16, items: &[S]) -> Result<()> {
    if crate::api_version().1 < 15 {
        return Err(crate::Error::Invalid);
    }
    let text: Vec<Vec<u8>> = items.iter().map(|s| cstr::owned(s.as_ref())).collect();
    let ptrs: Vec<*const c_char> = text.iter().map(|t| t.as_ptr() as *const c_char).collect();
    let n = ptrs.len().min(1000) as c_int;
    let kept_items = Box::new(Items { _text: text, ptrs });
    check(pda_call!(ctl_set_row_menu(id, kept_items.ptrs.as_ptr(), n)))?;
    keep(id, Slot::RowMenu, kept_items);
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

/// Text input goes to this field; from revision 28 also the keyboard focus to any control
/// Tab reaches.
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

/// Puts control `id` in pane `pane` at `x`, `y` of the pane's content (revision 11); `y`
/// may go past the pane's height. Add the control at 0, 0 first, so its height is not cut
/// to the screen's. `pane` 0 takes it out of its pane. Removing a pane removes its controls.
pub fn set_pane(id: u16, pane: u16, x: i32, y: i32) -> Result<()> {
    if crate::api_version().1 < 11 {
        return Err(crate::Error::Invalid);
    }
    check(pda_call!(ctl_set_pane(id, pane, x, y))).map(drop)
}

/// An ink pad's ink (revision 10): rows of `(w + 7) / 8` bytes for its inside, `w - 2`
/// by `h - 2` of the control, 1 = ink.
pub fn sketch_bits(id: u16) -> Result<Vec<u8>> {
    if crate::api_version().1 < 10 {
        return Err(crate::Error::Invalid);
    }
    let need = check(pda_call!(ctl_get_bitmap(id, core::ptr::null_mut(), 0)))?;
    let mut v = alloc::vec![0u8; need as usize];
    check(pda_call!(ctl_get_bitmap(id, v.as_mut_ptr(), need)))?;
    Ok(v)
}

/// Clears an ink pad (revision 10).
pub fn clear_sketch(id: u16) -> Result<()> {
    if crate::api_version().1 < 10 {
        return Err(crate::Error::Invalid);
    }
    check(pda_call!(ctl_set_bitmap(id, 0, 0, core::ptr::null()))).map(drop)
}

/// A chart's numbers (revision 9; copied, at most 1024).
pub fn set_data(id: u16, values: &[i16]) -> Result<()> {
    if crate::api_version().1 < 9 || values.len() > 1024 {
        return Err(crate::Error::Invalid);
    }
    check(pda_call!(ctl_set_data(
        id,
        values.as_ptr(),
        values.len() as c_int
    )))
    .map(drop)
}

/// Marks or clears `row` (from 0) of a check list ([`style::LIST_CHECKS`]), or (revision
/// 9) day `row + 1` of a month calendar.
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

// ---- Revision 25 -----------------------------------------------------------------------

fn rev25() -> Result<()> {
    if crate::api_version().1 < 25 {
        Err(crate::Error::Invalid)
    } else {
        Ok(())
    }
}

/// Column titles in a header row above a table's rows (revision 25; copied; one per
/// column, missing ones blank). A tap on a title sends [`Event::Sort`](crate::Event::Sort).
pub fn set_heads<S: AsRef<str>>(id: u16, heads: &[S]) -> Result<()> {
    rev25()?;
    // The system reads one title per column (at most 32): pad with blanks.
    let mut text: Vec<Vec<u8>> = heads.iter().take(32).map(|s| cstr::owned(s.as_ref())).collect();
    text.resize_with(32, || cstr::owned(""));
    let ptrs: Vec<*const c_char> = text.iter().map(|t| t.as_ptr() as *const c_char).collect();
    let kept_heads = Box::new(Items { _text: text, ptrs });
    check(pda_call!(ctl_set_heads(id, kept_heads.ptrs.as_ptr())))?;
    keep(id, Slot::Heads, kept_heads);
    Ok(())
}

/// Takes a table's header row away (and its order).
pub fn clear_heads(id: u16) -> Result<()> {
    rev25()?;
    check(pda_call!(ctl_set_heads(id, core::ptr::null())))?;
    kept().remove(&(id, Slot::Heads));
    Ok(())
}

/// Shows the order a table's rows are in: a column (from 0) and whether from the end, or
/// `None`. The app sorts the rows itself.
pub fn set_sort(id: u16, col: Option<u32>, desc: bool) -> Result<()> {
    rev25()?;
    let c = match col {
        Some(c) => c_int::try_from(c).map_err(|_| crate::Error::Invalid)?,
        None => -1,
    };
    check(pda_call!(ctl_set_sort(id, c, desc))).map(drop)
}

/// The column a table shows as sorted and whether from the end, or `None`.
pub fn sort(id: u16) -> Result<Option<(u32, bool)>> {
    rev25()?;
    let mut desc = false;
    let c = pda_call!(ctl_get_sort(id, &mut desc));
    if c < -1 {
        return check(c).map(|_| None);
    }
    Ok(if c < 0 { None } else { Some((c as u32, desc)) })
}

/// The rows (from 0) marked in a [`style::LIST_MULTI`] or check list (revision 25).
pub fn chosen(id: u16) -> Result<Vec<u32>> {
    rev25()?;
    let n = check(pda_call!(ctl_get_checked(id, -1)))? as usize;
    let mut v = Vec::with_capacity(n);
    let mut row = 0;
    while v.len() < n {
        match pda_call!(ctl_get_checked(id, row)) {
            1 => v.push(row as u32),
            0 => {}
            _ => break,
        }
        row += 1;
    }
    Ok(v)
}

/// Marks every row of a [`style::LIST_MULTI`] or check list, or none (revision 25).
pub fn set_all_checked(id: u16, on: bool) -> Result<()> {
    rev25()?;
    check(pda_call!(ctl_set_checked(id, -1, on))).map(drop)
}

/// A field's hint, shown small while it is empty (revision 25; copied, up to 63 bytes;
/// `""` takes it away).
pub fn set_hint(id: u16, hint: &str) -> Result<()> {
    rev25()?;
    check(cstr::with(hint, |t| pda_call!(ctl_set_hint(id, t)))).map(drop)
}

/// Word suggestions and spelling correction in a field (revision 34; Settings > Words): on
/// (the default) or off. Turn them off where words are not words: names, user and host
/// names, addresses, codes. Password and number fields never have them.
pub fn set_words(id: u16, on: bool) -> Result<()> {
    if crate::api_version().1 < 34 {
        return Err(crate::Error::Invalid);
    }
    check(pda_call!(ctl_set_words(id, on))).map(drop)
}

// ---- Revision 26 -----------------------------------------------------------------------

/// Starts a countdown, or stops it where it is (revision 26). One at 0 does not start.
pub fn set_running(id: u16, run: bool) -> Result<()> {
    if crate::api_version().1 < 26 {
        return Err(crate::Error::Invalid);
    }
    check(pda_call!(ctl_set_running(id, run))).map(drop)
}

/// Whether a countdown is running (revision 26).
pub fn running(id: u16) -> Result<bool> {
    if crate::api_version().1 < 26 {
        return Err(crate::Error::Invalid);
    }
    check(pda_call!(ctl_get_running(id))).map(|v| v == 1)
}

// ---- Revision 27 -----------------------------------------------------------------------

/// Puts a control on a side of a [`Kind::Split`] (0 the list, 1 the details; `None` takes
/// it off) at `x`, `y` from the side's corner (revision 27). Its size is cut to the side.
pub fn set_side(id: u16, split: u16, side: Option<u32>, x: i32, y: i32) -> Result<()> {
    if crate::api_version().1 < 27 {
        return Err(crate::Error::Invalid);
    }
    let s = match side {
        Some(s) => c_int::try_from(s).map_err(|_| crate::Error::Invalid)?,
        None => -1,
    };
    check(pda_call!(ctl_set_side(id, split, s, x, y))).map(drop)
}

/// A side's width and height now (below the Back bar when one at a time; revision 27).
pub fn side_size(split: u16, side: u32) -> Result<(i32, i32)> {
    if crate::api_version().1 < 27 {
        return Err(crate::Error::Invalid);
    }
    let s = c_int::try_from(side).map_err(|_| crate::Error::Invalid)?;
    let (mut w, mut h) = (0, 0);
    check(pda_call!(ctl_get_side(split, s, &mut w, &mut h)))?;
    Ok((w, h))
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

// ---- Revision 28 -----------------------------------------------------------------------

/// The control with the keyboard focus (revision 28), or `None`. With a keyboard, Tab and
/// Shift+Tab move the focus through the controls in the order they were added; Enter or
/// Space works the control, arrows choose in lists and change sliders and the like.
/// [`focus`] moves it to any control it can reach (a field also takes the typing).
pub fn focused() -> Option<u16> {
    if crate::api_version().1 < 28 {
        return None;
    }
    let id = pda_call!(ctl_get_focus());
    if id > 0 { u16::try_from(id).ok() } else { None }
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
