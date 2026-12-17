//! Fern in Rust: the OS's Lua `sdk/examples/fern.pda` (pda.h revision 51), drawing the same
//! pictures: when to water a plant, said on the app's glance card, and every app's cards.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use pda::ctl::{self, Kind, Rect};
use pda::time::{self, Form};
use pda::{fs, glance, text_width, App, Event, Font};

const WATERED: u16 = 1;
const EVERY: u16 = 2;
const NEXT: u16 = 3;
const LAST: u16 = 4;
const CARDS: u16 = 5;
const DAYS: [i64; 4] = [2, 3, 5, 7];
const ITEMS: [&str; 4] = ["Every 2 days", "Every 3 days", "Every 5 days", "Every 7 days"];
const DAY: i64 = 86400;

struct Fern {
    last: Option<i64>,
    every: usize, // DAYS[every]
}

fn set(id: u16, text: &str) {
    let _ = ctl::set_text(id, text);
    ctl::draw(id);
}

fn label(id: u16, y: i32, font: Font) {
    let _ = ctl::add(id, Kind::Label, Rect::new(8, y, 224, font.height()), "", 0);
    if font != Font::Std {
        let _ = ctl::set_font(id, font);
    }
}

impl Fern {
    fn load() -> Fern {
        let mut f = Fern { last: None, every: 1 };
        if let Ok(b) = fs::read("fern.txt") {
            let s = String::from_utf8_lossy(&b);
            let mut it = s.split_whitespace();
            if let (Some(t), Some(e)) = (it.next(), it.next()) {
                f.last = t.parse().ok();
                f.every = e.parse::<usize>().unwrap_or(2).clamp(1, 4) - 1;
            }
        }
        f
    }

    fn save(&self) {
        let _ = fs::write("fern.txt", format!("{} {}\n", self.last.unwrap_or(0), self.every + 1));
    }

    fn update(&self) {
        let text = match self.last {
            None => {
                set(NEXT, "Not watered yet.");
                set(LAST, "");
                String::from("Water it, then tap Watered")
            }
            Some(last) => {
                let due = last + DAYS[self.every] * DAY;
                let d = due.div_euclid(DAY) - time::now().div_euclid(DAY);
                let when = match d {
                    d if d <= 0 => String::from("Water it today!"),
                    1 => String::from("Water it tomorrow"),
                    d => format!("Water it in {} days", d),
                };
                let day = time::format(Form::MonthDay, last);
                set(NEXT, &when);
                set(LAST, &format!("Last watered {}", day));
                format!("{}\nWatered {}", when, day)
            }
        };
        let _ = glance::set(&text); // the card; the same text again changes nothing
    }

    fn list_cards(&self) {
        match glance::all() {
            Err(_) => set(CARDS, "Glance cards are off in Settings."),
            Ok(cards) => {
                let names: Vec<&str> = cards.iter().map(|c| c.name.as_str()).collect();
                set(CARDS, &format!("{} card(s): {}", cards.len(), names.join(", ")));
            }
        }
    }
}

impl App for Fern {
    fn start() -> Self {
        pda::title("Fern");
        let f = Fern::load();
        label(NEXT, 26, Font::Large);
        label(LAST, 54, Font::Std);
        let t = "Watered Today";
        let r = Rect::new(8, 80, text_width(Font::Std, t) + 16, Font::Std.height() + 4);
        let _ = ctl::add(WATERED, Kind::Button, r, t, 0);
        let _ = ctl::add(EVERY, Kind::Popup, Rect::new(120, 82, 112, Font::Std.height() + 4), "", 0);
        let _ = ctl::set_items(EVERY, &ITEMS);
        let _ = ctl::set_value(EVERY, f.every as i32);
        label(CARDS, 216, Font::Std);
        f.update();
        f.list_cards();
        f
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Control { id: WATERED, .. } => self.last = Some(time::now()),
            Event::Control { id: EVERY, value, .. } => self.every = (value.max(0) as usize).min(3),
            _ => return,
        }
        self.save();
        self.update();
        self.list_cards();
    }
}

pda::app!(Fern);
