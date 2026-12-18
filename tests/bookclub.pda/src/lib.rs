//! Book Club in Rust: the OS's Lua Book Club example (`sdk/examples/bookclub.pda`, pda.h revision
//! 60), drawing the same pictures. Field checks ([`checks`]): each field says what it needs; Join
//! checks them all, then the club's own rule (a code already taken) with
//! [`checks::set_problem`].
#![no_std]

extern crate alloc;

use alloc::format;
use pda::checks;
use pda::ctl::{self, flags, Kind, Rect};
use pda::{text_width, App, Event, Font};

const NAME: u16 = 1;
const AGE: u16 = 2;
const EMAIL: u16 = 3;
const CODE: u16 = 4;
const JOIN: u16 = 5;
const SAID: u16 = 6;
const TAKEN: [&str; 2] = ["BOOK", "READ"];

struct BookClub;

fn field(id: u16, y: i32, w: i32, flags: u32) {
    let _ = ctl::field(id, Rect::new(52, y, w, Font::Std.height() + 4), 100, "", flags);
}

impl App for BookClub {
    fn start() -> Self {
        pda::title("Book Club");
        for (i, text) in ["Name", "Age", "Email", "Code"].iter().enumerate() {
            let r = Rect::new(4, 24 + i as i32 * 34, text_width(Font::Std, text) + 1,
                              Font::Std.height());
            let _ = ctl::add(11 + i as u16, Kind::Label, r, text, 0);
        }
        field(NAME, 24, 184, 0);
        let _ = checks::set(NAME, checks::REQUIRED | checks::LENGTH, 2, 30);
        field(AGE, 58, 50, flags::NUMBER);
        let _ = checks::set(AGE, checks::NUMBER, 12, 120);
        field(EMAIL, 92, 184, 0);
        let _ = checks::set(EMAIL, checks::REQUIRED | checks::EMAIL, 0, 0);
        field(CODE, 126, 90, 0);
        let _ = checks::set(CODE, checks::LENGTH, 4, 8);
        let _ = ctl::set_hint(CODE, "4 to 8 letters");
        let _ = ctl::add(JOIN, Kind::Button, Rect::new(4, 166, 50, Font::Std.height() + 4),
                         "Join", 0);
        let _ = ctl::add(SAID, Kind::Label, Rect::new(4, 192, 232, Font::Std.height()), "", 0);
        let _ = ctl::focus(NAME);
        BookClub
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Control { id: CODE, .. } => {
                let _ = checks::set_problem(CODE, None);
            }
            Event::Control { id: JOIN, .. } => {
                let mut n = checks::form();
                let code = ctl::field_text(CODE).to_uppercase();
                if n == 0 && TAKEN.contains(&code.as_str()) {
                    let _ = checks::set_problem(CODE, Some("That code is taken"));
                    n = 1;
                }
                let said = match n {
                    0 => format!("Welcome, {}!", ctl::field_text(NAME)),
                    1 => format!("1 thing to fix."),
                    _ => format!("{n} things to fix."),
                };
                let _ = ctl::set_text(SAID, &said);
                ctl::draw(SAID);
            }
            _ => {}
        }
    }
}

pda::app!(BookClub);
