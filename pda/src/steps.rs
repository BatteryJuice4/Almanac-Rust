//! Step-by-step pages (pda.h revision 58): pages the user goes through in order, with a heading
//! ("2 of 4" and a strip of the steps done) and Back and Next at the bottom (Next is Done on the
//! last step, greyed while a step is not ready). Controls join a step with
//! [`crate::ctl::set_tab`]`(control, steps_id, Some(step))` and show only on it; put them in
//! [`body`]. News comes as [`Event::Steps`](crate::Event::Steps).
use crate::ctl::{self, Rect};
use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::ffi::{c_char, c_int};

/// Steps at most.
pub const MAX_STEPS: usize = sys::PDA_STEPS_MAX as usize;

/// What the user did ([`Event::Steps`](crate::Event::Steps)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// Went on to the step.
    Next,
    /// Went back to it.
    Back,
    /// Tapped Done on the last step (still shown).
    Done,
}

impl What {
    pub(crate) fn from_raw(k: u16) -> What {
        match k as u32 {
            sys::PDA_STEP_BACK => What::Back,
            sys::PDA_STEP_DONE => What::Done,
            _ => What::Next,
        }
    }
}

struct Titles {
    _text: Vec<Vec<u8>>,
    ptrs: Vec<*const c_char>,
}

/// Adds step-by-step pages `id` with these steps' titles (copied).
pub fn add<S: AsRef<str>>(id: u16, r: Rect, titles: &[S]) -> Result<()> {
    if api_version().1 < 58 {
        return Err(Error::Invalid);
    }
    let text: Vec<Vec<u8>> = titles.iter().map(|s| cstr::owned(s.as_ref())).collect();
    let ptrs: Vec<*const c_char> = text.iter().map(|t| t.as_ptr() as *const c_char).collect();
    let kept = Box::new(Titles { _text: text, ptrs });
    let n = kept.ptrs.len().min(MAX_STEPS + 1) as c_int;
    check(pda_call!(ctl_steps(id, r.x, r.y, r.w, r.h, kept.ptrs.as_ptr(), n)))?;
    ctl::keep_steps(id, kept);
    Ok(())
}

/// Shows step `step` (from 0), drawn now; no event.
pub fn go(id: u16, step: i32) -> Result<()> {
    check(pda_call!(steps_go(id, step))).map(drop)
}

/// The step shown (from 0).
pub fn current(id: u16) -> Result<i32> {
    check(pda_call!(steps_current(id)))
}

/// Whether step `step`'s Next (or Done) can be tapped; greyed while not.
pub fn set_ready(id: u16, step: i32, ready: bool) -> Result<()> {
    check(pda_call!(steps_set_ready(id, step, ready))).map(drop)
}

/// Where its steps' controls go: under the heading, over the buttons.
pub fn body(id: u16) -> Result<Rect> {
    let (mut x, mut y, mut w, mut h) = (0 as c_int, 0 as c_int, 0 as c_int, 0 as c_int);
    check(pda_call!(steps_body(id, &mut x, &mut y, &mut w, &mut h)))?;
    Ok(Rect::new(x, y, w, h))
}
