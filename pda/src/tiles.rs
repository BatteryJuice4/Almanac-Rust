//! Tiles (pda.h revision 67): a grid of things that are on or off at a glance (lights,
//! switches, scenes, favourites). Each tile has a name, a short state under it and a system
//! icon ([`crate::ctl::icon`]); [`Tile::on`] draws it dark, [`Tile::dim`] marks one that can't be
//! used now. Rows that don't fit scroll with a drag. News comes as
//! [`Event::Tile`](crate::Event::Tile): a tap, or a hold for the tile's details.
use crate::ctl::{self, Rect};
use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};
use alloc::string::String;

/// Tiles a grid holds.
pub const MAX_TILES: usize = sys::PDA_CTL_TILES_MAX as usize;

/// A tile.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Tile {
    /// Up to 23 bytes of UTF-8 (cut short when drawn too wide).
    pub name: String,
    /// What it is doing: "On", "21.5 °C", "Open" (up to 15 bytes).
    pub state: String,
    /// A system icon ([`crate::ctl::icon`]), or `None`.
    pub icon: Option<i32>,
    /// Drawn dark.
    pub on: bool,
    /// Can't be used now: a tap does nothing.
    pub dim: bool,
}

impl Tile {
    pub fn new(name: &str, state: &str, icon: Option<i32>, on: bool) -> Tile {
        Tile { name: name.into(), state: state.into(), icon, on, dim: false }
    }

    fn raw(&self) -> sys::pda_ctl_tile_t {
        let mut t = sys::pda_ctl_tile_t { name: [0; 24], state: [0; 16], icon: -1, flags: 0, pad: [0; 2] };
        put(&mut t.name, &self.name);
        put(&mut t.state, &self.state);
        t.icon = self.icon.map_or(-1, |i| i.clamp(-1, 127) as i8);
        t.flags = (if self.on { sys::PDA_CTL_TILE_ON } else { 0 } | if self.dim { sys::PDA_CTL_TILE_DIM } else { 0 })
            as u8;
        t
    }
}

/// Copies `s` into `buf`, cut at a character boundary, ending with a 0.
fn put(buf: &mut [core::ffi::c_char], s: &str) {
    let mut n = s.len().min(buf.len() - 1);
    while !s.is_char_boundary(n) {
        n -= 1;
    }
    for (d, &b) in buf.iter_mut().zip(s.as_bytes()[..n].iter()) {
        *d = b as core::ffi::c_char;
    }
    buf[n] = 0;
}

fn text(buf: &[core::ffi::c_char]) -> String {
    let b: alloc::vec::Vec<u8> = buf.iter().map(|&c| c as u8).collect();
    cstr::from_buf(&b)
}

fn rev67() -> Result<()> {
    if api_version().1 >= 67 {
        Ok(())
    } else {
        Err(Error::Invalid)
    }
}

/// Adds tiles `id` in `cols` columns (1..=4).
pub fn add(id: u16, r: Rect, cols: i32) -> Result<()> {
    rev67()?;
    check(pda_call!(ctl_tiles(id, r.x, r.y, r.w, r.h, cols)))?;
    ctl::keep_tiles(id);
    Ok(())
}

/// Sets tile `index`, or adds one when `index` is the count ([`Error::Limit`] past
/// [`MAX_TILES`]). Returns the index.
pub fn set(id: u16, index: i32, tile: &Tile) -> Result<i32> {
    let t = tile.raw();
    check(pda_call!(tiles_set(id, index, &t)))
}

/// Adds a tile at the end; returns its index.
pub fn push(id: u16, tile: &Tile) -> Result<i32> {
    set(id, count(id)?, tile)
}

/// Tile `index`.
pub fn get(id: u16, index: i32) -> Result<Tile> {
    let mut t = sys::pda_ctl_tile_t { name: [0; 24], state: [0; 16], icon: -1, flags: 0, pad: [0; 2] };
    check(pda_call!(tiles_get(id, index, &mut t)))?;
    Ok(Tile {
        name: text(&t.name),
        state: text(&t.state),
        icon: if t.icon < 0 { None } else { Some(t.icon as i32) },
        on: t.flags as u32 & sys::PDA_CTL_TILE_ON != 0,
        dim: t.flags as u32 & sys::PDA_CTL_TILE_DIM != 0,
    })
}

/// Takes tile `index` out (those after it move down one).
pub fn remove(id: u16, index: i32) -> Result<()> {
    check(pda_call!(tiles_remove(id, index))).map(drop)
}

/// Takes every tile out.
pub fn clear(id: u16) -> Result<()> {
    check(pda_call!(tiles_remove(id, -1))).map(drop)
}

/// How many tiles it has.
pub fn count(id: u16) -> Result<i32> {
    check(pda_call!(tiles_count(id)))
}
