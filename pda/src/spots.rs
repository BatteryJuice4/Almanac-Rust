//! Places the app draws itself, for devices worked with arrow keys and no touch screen (pda.h
//! revision 65). Controls work there by themselves; what you draw and the pen could tap you name
//! with [`show`] at the end of your drawing. The system moves a frame over the places with the
//! arrows and on to the controls, and OK gives [`Event::PenDown`](crate::Event::PenDown) and, let
//! go, [`Event::PenUp`](crate::Event::PenUp) at the frame's middle, so an app that takes the pen
//! needs nothing more. [`Event::Spot`](crate::Event::Spot) says where the frame went.
//!
//! ```ignore
//! spots::show(&[Spot::new(x, y, 8 * n, 8 * n).grid(8, 8)]);
//! ```
use crate::sys::{self, pda_call};
use crate::{api_version, check, Error, Result};

/// The most places [`show`] takes.
pub const MAX: usize = sys::PDA_KEY_SPOTS_MAX as usize;

/// One place, or a grid of equal ones, in app-area pixels.
#[derive(Clone, Copy)]
pub struct Spot(sys::pda_key_spot_t);

/// Sides of a place past which an arrow comes to the app ([`Event::KeyDown`](crate::Event::KeyDown))
/// because there is more to scroll to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Edges {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

impl Edges {
    /// Every arrow is the app's (a map); Back goes on to the controls.
    pub const ALL: Edges = Edges { up: true, down: true, left: true, right: true };
}

impl Spot {
    /// A single place. Sizes under a pixel become one pixel.
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Spot {
        Spot(sys::pda_key_spot_t { x: x as i16, y: y as i16, w: w.max(1) as i16, h: h.max(1) as i16, cols: 1, rows: 1, flags: 0 })
    }

    /// Makes it a grid: cells are numbered from 0 along the rows.
    pub fn grid(mut self, cols: usize, rows: usize) -> Spot {
        self.0.cols = (cols.max(1) as u16).min(self.0.w as u16);
        self.0.rows = (rows.max(1) as u16).min(self.0.h as u16);
        self
    }

    /// Sides with more to scroll to.
    pub fn edges(mut self, e: Edges) -> Spot {
        self.0.flags = (if e.up { sys::PDA_SPOT_F_UP } else { 0 }
            | if e.down { sys::PDA_SPOT_F_DOWN } else { 0 }
            | if e.left { sys::PDA_SPOT_F_LEFT } else { 0 }
            | if e.right { sys::PDA_SPOT_F_RIGHT } else { 0 }) as u16;
        self
    }
}

/// The places on the screen now, in place of the last ones (the frame stays on the same numbers);
/// an empty list takes them away, and so does [`ctl::clear`](crate::ctl::clear). `true` on a device
/// worked with keys; `false` with a touch screen or an older system, where it does nothing. Past
/// [`MAX`] the rest are left out.
pub fn show(places: &[Spot]) -> bool {
    if api_version().1 < 65 {
        return false;
    }
    let n = places.len().min(MAX);
    let mut raw = [sys::pda_key_spot_t { x: 0, y: 0, w: 1, h: 1, cols: 1, rows: 1, flags: 0 }; MAX];
    for (r, p) in raw.iter_mut().zip(places) {
        *r = p.0;
    }
    pda_call!(key_spots(raw.as_ptr(), n as i32)) > 0
}

/// The place and cell the frame is on; `None` when it is on a control or there is none.
pub fn at() -> Option<(usize, usize)> {
    if api_version().1 < 65 {
        return None;
    }
    let mut cell = 0;
    let i = pda_call!(key_spot_get(&mut cell));
    (i >= 0).then_some((i as usize, cell.max(0) as usize))
}

/// Puts the frame on a place.
pub fn go(place: usize, cell: usize) -> Result<()> {
    if api_version().1 < 65 {
        return Err(Error::Invalid);
    }
    check(pda_call!(key_spot_go(place as i32, cell as i32))).map(|_| ())
}
