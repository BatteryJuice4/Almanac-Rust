//! Long Page: a test app for revision 11 (the scroll pane, `ctl::set_pane`). The same
//! screens as the OS repo's Lua example `sdk/examples/longpage.pda`; tests/longpage.txt
//! checks them against the OS's pictures.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::vec::Vec;
use pda::ctl::{self, style, Kind, Rect};
use pda::{App, Event, Font};

const ID_PANE: u16 = 1;
const ID_SAID: u16 = 2;
const ID_DONE: u16 = 3;
const ID_TOP: u16 = 4;
const ROW: i32 = 22;

enum Row {
    Heading(&'static str),
    Check(&'static str, bool),
    Switch(&'static str, bool),
    Popup(&'static str, &'static [&'static str]),
    Slider(&'static str),
    Field(&'static str, &'static str),
}

const PAGE: [Row; 18] = [
    Row::Heading("Display"),
    Row::Check("Show seconds", false),
    Row::Check("Large digits", true),
    Row::Popup("Theme", &["Paper", "Ink", "Sky"]),
    Row::Slider("Contrast"),
    Row::Heading("Sounds"),
    Row::Switch("Key clicks", true),
    Row::Switch("Alarm sound", false),
    Row::Popup("Volume", &["Off", "Low", "Medium", "High"]),
    Row::Heading("Owner"),
    Row::Field("Name", "Ada"),
    Row::Field("Phone", ""),
    Row::Heading("Power"),
    Row::Popup("Auto-off", &["1 minute", "2 minutes", "3 minutes"]),
    Row::Check("Stay on in cradle", false),
    Row::Heading("Clock"),
    Row::Check("24-hour time", true),
    Row::Popup("Week starts", &["Sunday", "Monday"]),
];

/// What each control in the pane is, for the status line.
enum What {
    Named(&'static str),
    Toggle(&'static str),
    Choices(&'static str, &'static [&'static str]),
    Field(&'static str),
}

struct LongPage {
    what: Vec<(u16, What)>,
}

/// Adds a control at 0, 0 and puts it in the pane at x, y.
fn put(id: u16, kind: Kind, x: i32, y: i32, w: i32, h: i32, text: &str) {
    let _ = ctl::add(id, kind, Rect::new(0, 0, w, h), text, 0);
    let _ = ctl::set_pane(id, ID_PANE, x, y);
}

fn label(id: u16, x: i32, y: i32, text: &str) {
    put(
        id,
        Kind::Label,
        x,
        y,
        pda::text_width(Font::Std, text) + 1,
        Font::Std.height(),
        text,
    );
}

impl LongPage {
    fn said(&self, s: &str) {
        let _ = ctl::set_text(ID_SAID, s);
        ctl::draw(ID_SAID);
    }
}

impl App for LongPage {
    fn start() -> Self {
        pda::title("Long Page");
        let s = pda::screen();
        let (w, h) = (s.width, s.height);
        let _ = ctl::add(ID_PANE, Kind::Pane, Rect::new(0, 18, w, h - 64), "", 0);
        let fh = Font::Std.height();
        let mut what = Vec::new();
        let (mut id, mut y) = (10u16, 4);
        for row in PAGE.iter() {
            match *row {
                Row::Heading(t) => {
                    put(id, Kind::Label, 4, y + 2, 220, fh, t);
                    let _ = ctl::set_style(id, style::LABEL_HEADING);
                }
                Row::Check(t, on) | Row::Switch(t, on) => {
                    let switch = matches!(row, Row::Switch(..));
                    let cw = pda::text_width(Font::Std, t) + if switch { 30 } else { 20 };
                    put(id, Kind::Check, 8, y, cw, fh + 4, t);
                    if switch {
                        let _ = ctl::set_style(id, style::CHECK_SWITCH);
                    }
                    let _ = ctl::set_value(id, on as i32);
                    what.push((id, What::Toggle(t)));
                }
                Row::Popup(t, items) => {
                    label(id, 8, y + 2, &format!("{t}:"));
                    id += 1;
                    put(id, Kind::Popup, 100, y, 110, fh + 4, "");
                    let _ = ctl::set_items(id, items);
                    let _ = ctl::set_value(id, 0);
                    what.push((id, What::Choices(t, items)));
                }
                Row::Slider(t) => {
                    label(id, 8, y + 2, &format!("{t}:"));
                    id += 1;
                    put(id, Kind::Slider, 100, y + 3, 120, 15, "");
                    let _ = ctl::set_range(id, 0, 100, 1);
                    let _ = ctl::set_value(id, 50);
                    what.push((id, What::Named(t)));
                }
                Row::Field(t, text) => {
                    label(id, 8, y + 2, &format!("{t}:"));
                    id += 1;
                    let _ = ctl::field(id, Rect::new(0, 0, 120, 16), 25, text, 0);
                    let _ = ctl::set_style(id, style::FIELD_BOXED);
                    let _ = ctl::set_pane(id, ID_PANE, 100, y + 2);
                    what.push((id, What::Field(t)));
                }
            }
            id += 1;
            y += ROW;
        }
        let bh = fh + 4;
        let _ = ctl::add(ID_TOP, Kind::Button, Rect::new(4, h - 42, 50, bh), "Top", 0);
        let _ = ctl::add(
            ID_DONE,
            Kind::Button,
            Rect::new(w - 54, h - 42, 50, bh),
            "Done",
            0,
        );
        let _ = ctl::set_style(ID_DONE, style::BUTTON_DEFAULT);
        let r = Rect::new(4, h - 18, w - 8, 16);
        let _ = ctl::add(ID_SAID, Kind::Label, r, "Scroll down for more.", 0);
        let _ = ctl::set_style(ID_SAID, style::LABEL_REVERSED);
        LongPage { what }
    }

    fn event(&mut self, e: &Event) {
        let Event::Control { id, value, .. } = *e else {
            return;
        };
        match id {
            ID_DONE => self.said("Saved."),
            ID_TOP => {
                let _ = ctl::set_value(ID_PANE, 0); // a pane's value: how far it is scrolled
            }
            _ => match self.what.iter().find(|(i, _)| *i == id).map(|(_, w)| w) {
                Some(What::Toggle(t)) => {
                    self.said(&format!("{t}: {}.", if value != 0 { "on" } else { "off" }));
                }
                Some(What::Named(t)) => self.said(&format!("{t}: {value}.")),
                Some(What::Choices(t, items)) => {
                    let c = items.get(value as usize).copied().unwrap_or("?");
                    self.said(&format!("{t}: {c}."));
                }
                Some(What::Field(t)) => {
                    self.said(&format!("{t}: {}.", ctl::field_text(id)));
                }
                None => {}
            },
        }
    }
}

pda::app!(LongPage);
