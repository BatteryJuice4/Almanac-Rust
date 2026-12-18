//! Scores in Rust: the OS's Lua Scores example (`sdk/examples/scores.pda`, pda.h revision 55),
//! drawing the same pictures. A score sheet in an editable grid ([`grid`], [`Event::Grid`]):
//! Total is worked out by the app in a locked column; titles sort the players.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::ToString;
use pda::ctl::{self, Kind, Rect};
use pda::{grid, text_width, App, Event, Font};

const GRID: u16 = 1;
const ADD: u16 = 2;
const CLEAR: u16 = 3;
const SAID: u16 = 4;
const ROUNDS: i32 = 3;
const TOTAL: i32 = ROUNDS + 1; // the column after the name and the rounds (from 0)
const MAX_ROWS: i32 = 12;

struct Scores;

fn said(text: &str) {
    let _ = ctl::set_text(SAID, text);
    ctl::draw(SAID);
}

fn button(id: u16, x: i32, y: i32, text: &str) {
    let r = Rect::new(x, y, text_width(Font::Std, text) + 16, Font::Std.height() + 4);
    let _ = ctl::add(id, Kind::Button, r, text, 0);
}

fn total(row: i32) {
    let sum: i64 = (1..=ROUNDS)
        .map(|c| grid::get(GRID, row, c).ok().and_then(|s| s.parse().ok()).unwrap_or(0))
        .sum();
    let text = if sum != 0 { sum.to_string() } else { "".to_string() };
    let _ = grid::set(GRID, row, TOTAL, &text);
}

impl App for Scores {
    fn start() -> Self {
        pda::title("Scores");
        let _ = grid::add(GRID, Rect::new(4, 20, 232, 150), 3, MAX_ROWS, &[0, 32, 32, 32, 52]);
        let _ = ctl::set_heads(GRID, &["Player", "1", "2", "3", "Total"]);
        let cells = [["Ada", "12", "7"], ["Ben", "9", "15"], ["Cy", "", "11"]];
        for (r, row) in cells.iter().enumerate() {
            for (c, s) in row.iter().enumerate() {
                let _ = grid::set(GRID, r as i32, c as i32, s);
            }
        }
        let _ = grid::lock_column(GRID, TOTAL, true);
        for row in 0..grid::rows(GRID).unwrap_or(0) {
            total(row);
        }
        button(ADD, 4, 176, "Add Player");
        button(CLEAR, 90, 176, "Clear Round");
        let r = Rect::new(4, 200, 232, Font::Std.height());
        let _ = ctl::add(SAID, Kind::Label, r, "Tap a cell to fill it in.", 0);
        Scores
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Grid {
                id: GRID,
                row,
                col,
                changed: true,
            } => {
                if (1..=ROUNDS).contains(&col) {
                    total(row);
                }
                let name = grid::get(GRID, row, 0).unwrap_or_default();
                if name.is_empty() {
                    said(&format!("Changed row {}.", row + 1));
                } else {
                    said(&format!("Changed {name}."));
                }
            }
            Event::Control { id: ADD, .. } => {
                let rows = grid::rows(GRID).unwrap_or(0);
                if rows < MAX_ROWS {
                    let _ = grid::set_rows(GRID, rows + 1);
                    let _ = grid::set_cursor(GRID, Some((rows, 0))); // write the name now
                    said("Write the new player's name.");
                }
            }
            Event::Control { id: CLEAR, .. } => match grid::cursor(GRID) {
                Ok(Some((_, c))) if (1..=ROUNDS).contains(&c) => {
                    for r in 0..grid::rows(GRID).unwrap_or(0) {
                        let _ = grid::set(GRID, r, c, "");
                        total(r);
                    }
                    said(&format!("Round {c} cleared."));
                }
                _ => said("Choose a cell in a round first."),
            },
            Event::Sort { id: GRID, col, .. } => {
                let what = match col {
                    0 => "name".to_string(),
                    TOTAL => "total".to_string(),
                    c => format!("round {c}"),
                };
                said(&format!("Sorted by {what}."));
            }
            _ => {}
        }
    }
}

pda::app!(Scores);
