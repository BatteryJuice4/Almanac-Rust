//! Folding sections (pda.h revision 59): a heading row (a triangle, the title in bold, a note at
//! the right) that opens and closes the part of the form under it. Lay the form out as if every
//! section were open: a section's height is [`head_height`] plus its body's, and its controls go
//! in the body and join it with [`crate::ctl::set_tab`]`(control, section_id, Some(0))`. While it
//! is closed its controls are hidden and the controls under it (in the same pane, or outside
//! panes) move up by the body's height. News comes as
//! [`Event::Section`](crate::Event::Section).
use crate::ctl::{self, Rect};
use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::ffi::c_char;

/// The longest note, in bytes.
pub const NOTE_MAX: usize = sys::PDA_SECTION_NOTE_MAX as usize;

/// Adds section `id` with this title (copied): `open` to start open, `alone` to close the other
/// `alone` sections when it opens (one open at a time).
pub fn add(id: u16, r: Rect, title: &str, open: bool, alone: bool) -> Result<()> {
    if api_version().1 < 59 {
        return Err(Error::Invalid);
    }
    let text: Box<Vec<u8>> = Box::new(cstr::owned(title));
    let flags = if open { sys::PDA_SECTION_OPEN } else { 0 }
        | if alone { sys::PDA_SECTION_ALONE } else { 0 };
    check(pda_call!(ctl_section(id, r.x, r.y, r.w, r.h, text.as_ptr() as *const c_char,
                                flags)))?;
    ctl::keep_section(id, text);
    Ok(())
}

/// Opens or closes it (no event).
pub fn open(id: u16, open: bool) -> Result<()> {
    check(pda_call!(section_open(id, open))).map(drop)
}

/// Whether it is open.
pub fn is_open(id: u16) -> Result<bool> {
    check(pda_call!(section_is_open(id))).map(|v| v == 1)
}

/// The note at the heading's right ("" for none).
pub fn set_note(id: u16, note: &str) -> Result<()> {
    check(cstr::with(note, |t| pda_call!(section_set_note(id, t)))).map(drop)
}

/// The heading's height.
pub fn head_height() -> i32 {
    pda_call!(section_head_height())
}
