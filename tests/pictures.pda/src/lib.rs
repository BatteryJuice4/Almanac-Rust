//! Pictures: a test app for revision 24 (picture views, PNG and JPEG, `pkg:` names). The
//! same screens as the OS repo's Lua example `sdk/examples/pictures.pda` (its pictures
//! are copied into this package by tests/run.sh); tests/pictures.txt checks them against
//! the OS's pictures.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, flags, style, Kind, Rect};
use pda::{App, Event, Font};

const PIC: u16 = 1;
const WHICH: u16 = 2;
const INFO: u16 = 3;
const FILES: [&str; 2] = ["pkg:images/hills.png", "pkg:images/still_life.jpg"];

fn info() {
    let file = FILES[ctl::value(WHICH).unwrap_or(0).clamp(0, 1) as usize];
    let (w, h) = ctl::picture_size(file).unwrap_or((0, 0));
    let zoom = ctl::value(PIC).unwrap_or(0);
    let t = if zoom == 0 {
        format!("{w} x {h}, fitted")
    } else {
        format!("{w} x {h}, {zoom} %")
    };
    let _ = ctl::set_text(INFO, &t);
    ctl::draw(INFO);
}

fn show(n: usize) {
    if ctl::set_picture(PIC, FILES[n]).is_err() {
        pda::dialog::status(Some("This picture cannot be shown"), 0);
    }
    ctl::draw(PIC);
    info();
}

struct Pictures;

impl App for Pictures {
    fn start() -> Self {
        pda::title("Pictures");
        let _ = ctl::add(PIC, Kind::Picture, Rect::new(0, 18, 240, 198), "", 0);
        let _ = ctl::set_style(PIC, style::PICTURE_FRAME);
        let fh = Font::Std.height();
        let _ = ctl::add(WHICH, Kind::Popup, Rect::new(4, 222, 100, fh + 4), "", 0);
        let _ = ctl::set_items(WHICH, &["Hills", "Still life"]);
        let _ = ctl::set_value(WHICH, 0);
        let r = Rect::new(108, 224, 128, Font::Small.height());
        let _ = ctl::add(INFO, Kind::Label, r, "", flags::RIGHT);
        let _ = ctl::set_font(INFO, Font::Small);
        let _ = ctl::set_picture(PIC, FILES[0]);
        Pictures
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Redraw => info(),
            Event::Control {
                id: WHICH, value, ..
            } => show(value.clamp(0, 1) as usize),
            Event::Control { id: PIC, .. } => info(), // a zoom button: the new zoom
            _ => {}
        }
    }
}

pda::app!(Pictures);
