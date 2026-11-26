//! Tally in Rust: the SDK tutorial's app (the OS repo's sdk/examples/tally.pda) as a native
//! app. It draws the same screens as the Lua and C versions; tests/tally.txt checks them
//! against the same pictures.
#![no_std]

use alloc::format;
use pda::ctl::{self, Kind, Rect};
use pda::{AlertKind, App, Color, Event, Font, Key};

extern crate alloc;

const ID_PLUS: u16 = 1;
const ID_MINUS: u16 = 2;
const ID_WHAT: u16 = 3;
const MENU_RESET: u16 = 10;
const MENU_ABOUT: u16 = 11;
const THINGS: [&str; 4] = ["People", "Laps", "Birds", "Cups of tea"];

struct Tally {
    count: i32,
}

impl Tally {
    /// The saved count and choice ("12 3": the count, then the item, from 1).
    fn load() -> (i32, usize) {
        let Ok(saved) = pda::fs::read_to_string("tally.txt") else {
            return (0, 0);
        };
        let mut parts = saved.split_whitespace();
        let count = parts.next().and_then(|n| n.parse().ok()).unwrap_or(0);
        let what = parts
            .next()
            .and_then(|n| n.parse::<usize>().ok())
            .unwrap_or(1);
        (count, what.clamp(1, THINGS.len()) - 1)
    }

    /// The count, big and centred, with what is counted under it.
    fn draw(&self) {
        let w = pda::screen().width;
        pda::fill_rect(0, 40, w, 110, Color::BG);
        let num = format!("{}", self.count);
        pda::text(
            Font::Large,
            (w - pda::text_width(Font::Large, &num)) / 2,
            80,
            &num,
            Color::TEXT,
        );
        let what = ctl::value(ID_WHAT).unwrap_or(0) as usize;
        let label = THINGS.get(what).copied().unwrap_or("");
        pda::text(
            Font::Bold,
            (w - pda::text_width(Font::Bold, label)) / 2,
            120,
            label,
            Color::TEXT,
        );
    }

    fn control(&mut self, id: u16) {
        if id == ID_PLUS {
            self.count += 1;
        } else if id == ID_MINUS && self.count > 0 {
            self.count -= 1;
        }
        self.draw();
    }
}

impl App for Tally {
    fn start() -> Self {
        let (count, what) = Tally::load();
        pda::title("Tally");
        let popup_h = Font::Std.height() + 4;
        let _ = ctl::add(ID_WHAT, Kind::Popup, Rect::new(150, 0, 90, popup_h), "", 0);
        let _ = ctl::set_items(ID_WHAT, &THINGS);
        let _ = ctl::set_value(ID_WHAT, what as i32);
        let _ = ctl::add(ID_MINUS, Kind::Button, Rect::new(20, 170, 90, 40), "-", 0);
        let _ = ctl::set_font(ID_MINUS, Font::Large);
        let _ = ctl::add(ID_PLUS, Kind::Button, Rect::new(130, 170, 90, 40), "+", 0);
        let _ = ctl::set_font(ID_PLUS, Font::Large);
        let _ = pda::menu::add("Options", MENU_RESET, "Reset", Some('R'));
        let _ = pda::menu::add("Options", MENU_ABOUT, "About Tally", None);
        Tally { count }
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Redraw => self.draw(), // the system has drawn the form
            Event::Control { id, .. } => self.control(id),
            // The hardware up and down buttons count too.
            Event::KeyDown(Key::Up) => self.control(ID_PLUS),
            Event::KeyDown(Key::Down) => self.control(ID_MINUS),
            Event::Menu(MENU_RESET) => {
                if pda::alert(
                    AlertKind::Confirm,
                    "Reset",
                    "Set the count back to 0?",
                    "Reset|Cancel",
                ) == Some(0)
                {
                    self.count = 0;
                    self.draw();
                }
            }
            Event::Menu(MENU_ABOUT) => {
                pda::alert(
                    AlertKind::Info,
                    "About Tally",
                    "Counts things. An example app for the Almanac SDK.",
                    "OK",
                );
            }
            _ => {}
        }
    }

    fn stop(&mut self) {
        let what = ctl::value(ID_WHAT).unwrap_or(0) + 1;
        let _ = pda::fs::write("tally.txt", format!("{} {}", self.count, what));
    }
}

pda::app!(Tally);
