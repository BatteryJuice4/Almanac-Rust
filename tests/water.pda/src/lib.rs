//! Water in Rust: the same screens as the OS repo's Lua example `sdk/examples/water.pda`
//! (revision 42): glasses drunk today, and two icons in the launcher's title row.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::ToString;
use pda::ctl::{self, Kind, Rect};
use pda::title_icon::{self, TitleIcon};
use pda::{time, App, Color, Event, Font};

const ID_PLUS: u16 = 1;
const ID_MINUS: u16 = 2;
const GOAL: i32 = 8;
const GLASS: &str = "00007ffe4002400220042ff42ff42ff417e817e817e817e808100ff000000000";
const TICK: &str = "0000000000020006000c00180030606030c019800f0006000000000000000000";

struct Water {
    count: i32,
    day: alloc::string::String,
    opened_from: Option<&'static str>,
}

fn today() -> alloc::string::String {
    let d = time::datetime(time::now());
    format!("{:04}-{:02}-{:02}", d.year, d.month, d.day)
}

impl Water {
    fn save(&self) {
        let _ = pda::fs::write("water.txt", format!("{} {}", self.day, self.count));
    }

    /// Both icons, each time the count changes; the second only if the user allowed them.
    fn show_icons(&self) {
        let n = self.count.to_string();
        let glass = TitleIcon { bits: title_icon::bits_from_hex(GLASS).unwrap_or_default(), label: "Glasses today", text: &n, on: false };
        if title_icon::set(0, &glass) {
            let tick = TitleIcon { bits: title_icon::bits_from_hex(TICK).unwrap_or_default(), label: "Day's goal", text: "", on: self.count >= GOAL };
            title_icon::set(1, &tick);
        }
    }

    fn draw(&self) {
        let w = pda::screen().width;
        pda::fill_rect(0, 20, w, 140, Color::BG);
        let s = format!("{} / {}", self.count, GOAL);
        pda::text(Font::Large, (w - pda::text_width(Font::Large, &s)) / 2, 70, &s, Color::TEXT);
        let label = if self.count >= GOAL { "Enough for today" } else { "glasses today" };
        pda::text(Font::Bold, (w - pda::text_width(Font::Bold, label)) / 2, 110, label, Color::TEXT);
        if let Some(from) = self.opened_from {
            let t = format!("Opened from {} in the title row", from);
            pda::text(Font::Small, (w - pda::text_width(Font::Small, &t)) / 2, 140, &t, Color::TEXT);
        }
    }
}

impl App for Water {
    fn start() -> Self {
        let saved = pda::fs::read_to_string("water.txt").unwrap_or_default();
        let mut parts = saved.split_whitespace();
        let day = today();
        let count = match (parts.next(), parts.next()) {
            (Some(d), Some(n)) if d == day => n.parse().unwrap_or(0),
            _ => 0,
        };
        let opened_from = title_icon::tapped().map(|id| if id == 0 { "its glass" } else { "its tick" });
        pda::title("Water");
        let _ = ctl::add(ID_MINUS, Kind::Button, Rect::new(20, 170, 90, 40), "-", 0);
        let _ = ctl::set_font(ID_MINUS, Font::Large);
        let _ = ctl::add(ID_PLUS, Kind::Button, Rect::new(130, 170, 90, 40), "+", 0);
        let _ = ctl::set_font(ID_PLUS, Font::Large);
        let app = Water { count, day, opened_from };
        app.show_icons();
        app
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Redraw => self.draw(),
            Event::Control { id, .. } => {
                if id == ID_PLUS {
                    self.count += 1;
                } else if id == ID_MINUS && self.count > 0 {
                    self.count -= 1;
                }
                self.save();
                self.show_icons();
                self.draw();
            }
            _ => {}
        }
    }
}

pda::app!(Water);
