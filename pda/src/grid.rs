//! Editable grids (pda.h revision 55): a table whose text cells the system keeps and the user
//! types into in place. A tap makes a cell current, a tap on it again or a letter written edits
//! it; Return goes down, Tab across, Backspace empties it. News comes as
//! [`Event::Grid`](crate::Event::Grid). Column titles ([`crate::ctl::set_heads`]) sort the rows,
//! and [`Event::Sort`](crate::Event::Sort) follows.
use crate::ctl::{self, Rect};
use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};
use alloc::boxed::Box;
use alloc::string::String;
use core::ffi::{c_char, c_int};

/// Bytes of UTF-8 a cell holds.
pub const CELL_MAX: usize = sys::PDA_GRID_CELL_MAX as usize;
/// Rows (room) times columns, at most.
pub const MAX_CELLS: usize = sys::PDA_GRID_MAX_CELLS as usize;
/// Columns, at most.
pub const MAX_COLS: usize = sys::PDA_GRID_MAX_COLS as usize;

fn rev55() -> Result<()> {
    if api_version().1 >= 55 {
        Ok(())
    } else {
        Err(Error::Invalid)
    }
}

/// Adds grid `id`: `rows` rows (room for `max_rows`, 0: `rows`) of `widths.len()` columns (a 0
/// width takes what is left), all empty.
pub fn add(id: u16, r: Rect, rows: i32, max_rows: i32, widths: &[u8]) -> Result<()> {
    rev55()?;
    let widths: Box<[u8]> = widths.into();
    let cols = widths.len().max(1) as c_int;
    let wp = if widths.is_empty() {
        core::ptr::null()
    } else {
        widths.as_ptr()
    };
    check(pda_call!(ctl_grid(id, r.x, r.y, r.w, r.h, rows, cols, max_rows, wp)))?;
    ctl::keep_grid(id, widths);
    Ok(())
}

/// Sets a cell's text (one line, at most [`CELL_MAX`] bytes).
pub fn set(id: u16, row: i32, col: i32, text: &str) -> Result<()> {
    check(cstr::with(text, |t| pda_call!(grid_set(id, row, col, t)))).map(drop)
}

/// A cell's text.
pub fn get(id: u16, row: i32, col: i32) -> Result<String> {
    let mut buf = [0u8; CELL_MAX + 1];
    let n = check(pda_call!(grid_get(id, row, col, buf.as_mut_ptr() as *mut c_char,
                                     buf.len() as c_int)))?;
    Ok(String::from_utf8_lossy(&buf[..(n as usize).min(CELL_MAX)]).into())
}

/// How many rows it has.
pub fn rows(id: u16) -> Result<i32> {
    check(pda_call!(grid_rows(id)))
}

/// A new row count (new rows empty); returns it.
pub fn set_rows(id: u16, rows: i32) -> Result<i32> {
    check(pda_call!(grid_set_rows(id, rows)))
}

/// Puts an empty row in before `row`; returns the new count.
pub fn insert_row(id: u16, row: i32) -> Result<i32> {
    check(pda_call!(grid_insert_row(id, row)))
}

/// Takes row `row` out; returns the new count.
pub fn delete_row(id: u16, row: i32) -> Result<i32> {
    check(pda_call!(grid_delete_row(id, row)))
}

/// Makes (`row`, `col`) the current cell, scrolled into sight; `None` for none.
pub fn set_cursor(id: u16, cell: Option<(i32, i32)>) -> Result<()> {
    let (r, c) = cell.unwrap_or((-1, -1));
    check(pda_call!(grid_set_cursor(id, r, c))).map(drop)
}

/// The current cell, if there is one.
pub fn cursor(id: u16) -> Result<Option<(i32, i32)>> {
    let (mut r, mut c): (c_int, c_int) = (-1, -1);
    check(pda_call!(grid_get_cursor(id, &mut r, &mut c)))?;
    Ok(if r < 0 { None } else { Some((r, c)) })
}

/// A locked column is only shown, not typed into.
pub fn lock_column(id: u16, col: i32, locked: bool) -> Result<()> {
    check(pda_call!(grid_lock_column(id, col, locked))).map(drop)
}
