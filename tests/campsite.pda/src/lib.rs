//! Campsite in Rust: the OS's Lua Campsite example (`sdk/examples/campsite.pda`, pda.h revision
//! 59), drawing the same pictures. Folding sections ([`section`], [`Event::Section`]) in a scroll
//! pane; Gear's and Food's headings count what is ticked.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, Kind, Rect};
use pda::section;
use pda::{text_width, App, Event, Font};

const PANE: u16 = 1;
const WHERE: u16 = 10;
const GEAR: u16 = 20;
const FOOD: u16 = 30;
const NOTES: u16 = 40;
const SITE: u16 = 11;
const DAY: u16 = 12;
const NOTE: u16 = 41;
const GEAR_ITEMS: [&str; 5] = ["Tent", "Sleeping bag", "Stove", "Lamp", "Water filter"];
const FOOD_ITEMS: [&str; 3] = ["Oats", "Rice", "Tea"];

struct Campsite;

/// Puts control `id` in the pane at x, y and in section `sec`.
fn place(id: u16, x: i32, y: i32, sec: u16) {
    let _ = ctl::set_pane(id, PANE, x, y);
    if sec != 0 {
        let _ = ctl::set_tab(id, sec, Some(0));
    }
}

fn add_section(id: u16, y: i32, w: i32, h: i32, title: &str, open: bool) {
    let _ = section::add(id, Rect::new(0, 0, w, h), title, open, false);
    place(id, 0, y, 0);
}

fn checkbox(id: u16, y: i32, text: &str, sec: u16) {
    let r = Rect::new(4, 0, text_width(Font::Std, text) + 20, Font::Std.height() + 4);
    let _ = ctl::add(id, Kind::Check, r, text, 0);
    place(id, 4, y, sec);
}

fn count(sec: u16, n_items: usize) {
    let n = (1..=n_items as u16).filter(|i| ctl::value(sec + i).unwrap_or(0) != 0).count();
    let _ = section::set_note(sec, &format!("{n} of {n_items}"));
}

impl App for Campsite {
    fn start() -> Self {
        pda::title("Campsite");
        let sc = pda::screen();
        let (sw, sh) = (sc.width, sc.height);
        let _ = ctl::add(PANE, Kind::Pane, Rect::new(0, 18, sw, sh - 18), "", 0);
        let hh = section::head_height();
        let w = sw - 12;
        let mut y = 0;
        add_section(WHERE, y, w, hh + 48, "Where", true);
        let site = "Site";
        let _ = ctl::add(13, Kind::Label,
                         Rect::new(4, 0, text_width(Font::Std, site) + 1, Font::Std.height()), site,
                         0);
        place(13, 4, y + hh + 4, WHERE);
        let _ = ctl::field(SITE, Rect::new(40, 0, w - 44, Font::Std.height() + 4), 100, "", 0);
        place(SITE, 40, y + hh + 4, WHERE);
        let _ = ctl::add(DAY, Kind::Date, Rect::new(40, 0, 90, 16), "", 0);
        let _ = ctl::set_date(DAY, 2027, 6, 12);
        place(DAY, 40, y + hh + 26, WHERE);
        y += hh + 48;
        let gh = hh + 4 + 20 * GEAR_ITEMS.len() as i32;
        add_section(GEAR, y, w, gh, "Gear", true);
        for (i, name) in GEAR_ITEMS.iter().enumerate() {
            checkbox(GEAR + 1 + i as u16, y + hh + 2 + i as i32 * 20, name, GEAR);
        }
        y += gh;
        let fh = hh + 4 + 20 * FOOD_ITEMS.len() as i32;
        add_section(FOOD, y, w, fh, "Food", false);
        for (i, name) in FOOD_ITEMS.iter().enumerate() {
            checkbox(FOOD + 1 + i as u16, y + hh + 2 + i as i32 * 20, name, FOOD);
        }
        y += fh;
        add_section(NOTES, y, w, hh + 70, "Notes", true);
        let _ = ctl::field(NOTE, Rect::new(4, 0, w - 8, 60), 100, "", ctl::flags::MULTILINE);
        place(NOTE, 4, y + hh + 4, NOTES);
        count(GEAR, GEAR_ITEMS.len());
        count(FOOD, FOOD_ITEMS.len());
        Campsite
    }

    fn event(&mut self, e: &Event) {
        if let Event::Control { id, .. } = *e {
            if id > GEAR && id <= GEAR + GEAR_ITEMS.len() as u16 {
                count(GEAR, GEAR_ITEMS.len());
            } else if id > FOOD && id <= FOOD + FOOD_ITEMS.len() as u16 {
                count(FOOD, FOOD_ITEMS.len());
            }
        }
    }
}

pda::app!(Campsite);
