//! Getaway in Rust: the OS's Lua Getaway example (`sdk/examples/getaway.pda`, pda.h revision 62),
//! drawing the same pictures. A cabin's stay chosen with a date range control (at most 14 days),
//! the nights and price from [`dates::between`], "Week later" with [`dates::add`].
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, Kind, Rect};
use pda::dates;
use pda::{text_width, App, Event, Font};

const STAY: u16 = 1;
const NIGHTS: u16 = 2;
const LATER: u16 = 3;
const PER_NIGHT: i32 = 85;

struct Getaway;

fn label(id: u16, x: i32, y: i32, w: Option<i32>, text: &str) {
    let w = w.unwrap_or(text_width(Font::Std, text) + 1);
    let _ = ctl::add(id, Kind::Label, Rect::new(x, y, w, Font::Std.height()), text, 0);
}

fn show() {
    let (first, last) = dates::get(STAY).unwrap_or((0, 0));
    let nights = dates::between(first, last).unwrap_or(0);
    let s = if nights == 0 {
        format!("A day visit: no night")
    } else {
        format!("{} nights, {} days: ${}", nights, nights + 1, nights * PER_NIGHT)
    };
    let _ = ctl::set_text(NIGHTS, &s);
    ctl::draw(NIGHTS);
}

impl App for Getaway {
    fn start() -> Self {
        pda::title("Getaway");
        label(10, 4, 26, None, &format!("Lake cabin, ${} a night", PER_NIGHT));
        label(11, 4, 52, None, "Stay");
        let _ = ctl::add(STAY, Kind::DateRange, Rect::new(44, 50, 150, 16), "", 0);
        let _ = dates::set(STAY, 20270612, 20270615, 14);
        label(NIGHTS, 4, 78, Some(232), "");
        let w = text_width(Font::Std, "Week later") + 16;
        let _ = ctl::add(LATER, Kind::Button, Rect::new(4, 104, w, Font::Std.height() + 4),
                         "Week later", 0);
        show();
        Getaway
    }

    fn event(&mut self, e: &Event) {
        if let Event::Control { id, .. } = *e {
            if id == LATER {
                if let Ok((a, b)) = dates::get(STAY) {
                    if let (Ok(a), Ok(b)) = (dates::add(a, 7), dates::add(b, 7)) {
                        let _ = dates::set(STAY, a, b, 14);
                    }
                }
            }
            if id == STAY || id == LATER {
                show();
            }
        }
    }
}

pda::app!(Getaway);
