//! Party Plan in Rust: the OS's Lua Party Plan example (`sdk/examples/partyplan.pda`, pda.h
//! revision 58), drawing the same pictures. Step-by-step pages ([`steps`], [`Event::Steps`]):
//! Next waits until the party has a name; Done on the last step shows what was planned.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use pda::ctl::{self, style, Kind, Rect};
use pda::steps::{self, What};
use pda::{text_width, App, Event, Font};

const STEPS: u16 = 1;
const NAME: u16 = 2;
const DAY: u16 = 3;
const SAID: u16 = 4;
const GUESTS: [&str; 4] = ["Ada", "Ben", "Cy", "Dee"];
const FIRST_GUEST: u16 = 10;

struct PartyPlan;

fn on_step(id: u16, step: u32) {
    let _ = ctl::set_tab(id, STEPS, Some(step));
}

fn label(id: u16, x: i32, y: i32, text: &str, step: u32) {
    let r = Rect::new(x, y, text_width(Font::Std, text) + 1, Font::Std.height());
    let _ = ctl::add(id, Kind::Label, r, text, 0);
    on_step(id, step);
}

fn summary() -> String {
    let who: Vec<&str> = GUESTS
        .iter()
        .enumerate()
        .filter(|(i, _)| ctl::value(FIRST_GUEST + *i as u16).unwrap_or(0) != 0)
        .map(|(_, n)| *n)
        .collect();
    let (_, m, d) = ctl::date(DAY).unwrap_or((2026, 12, 31));
    let who = if who.is_empty() { String::from("nobody yet") } else { who.join(", ") };
    format!("{} on {m}/{d} with {who}.", ctl::field_text(NAME))
}

fn said(text: &str) {
    let _ = ctl::set_text(SAID, text);
    ctl::draw(SAID);
}

impl App for PartyPlan {
    fn start() -> Self {
        pda::title("Party Plan");
        let sc = pda::screen();
        let (sw, sh) = (sc.width, sc.height);
        let titles = ["Name the party", "Pick a day", "Who is coming", "All set"];
        let _ = steps::add(STEPS, Rect::new(0, 18, sw, sh - 18), &titles);
        let b = steps::body(STEPS).unwrap_or(Rect::new(0, 38, sw, 180));
        let (x, y, w) = (b.x, b.y, b.w);
        label(20, x + 4, y + 8, "What is it called?", 0);
        let _ = ctl::field(NAME, Rect::new(x + 4, y + 28, w - 8, Font::Std.height() + 4), 101, "",
                           0);
        on_step(NAME, 0);
        let _ = steps::set_ready(STEPS, 0, false);
        label(21, x + 4, y + 8, "Which day?", 1);
        let _ = ctl::add(DAY, Kind::Date, Rect::new(x + 4, y + 28, 90, 16), "", 0);
        let _ = ctl::set_date(DAY, 2026, 12, 31);
        on_step(DAY, 1);
        for (i, name) in GUESTS.iter().enumerate() {
            let id = FIRST_GUEST + i as u16;
            let r = Rect::new(x + 4, y + 6 + i as i32 * 22, text_width(Font::Std, name) + 20,
                              Font::Std.height() + 4);
            let _ = ctl::add(id, Kind::Check, r, name, 0);
            on_step(id, 2);
        }
        let _ = ctl::add(SAID, Kind::Label, Rect::new(x + 4, y + 8, w - 8, 60), "", 0);
        let _ = ctl::set_style(SAID, style::LABEL_WRAP);
        on_step(SAID, 3);
        PartyPlan
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Control { id: NAME, .. } => {
                let _ = steps::set_ready(STEPS, 0, !ctl::field_text(NAME).is_empty());
            }
            Event::Steps { id: STEPS, step: 3, what: What::Next } => {
                said(&format!("Ready? {}", summary()));
            }
            Event::Steps { id: STEPS, what: What::Done, .. } => {
                said(&format!("Planned: {}", summary()));
            }
            _ => {}
        }
    }
}

pda::app!(PartyPlan);
