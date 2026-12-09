//! QR Code: a test app for revision 23 (QR codes, the symbol picker). The same screens as
//! the OS repo's Lua example `sdk/examples/qrcode.pda`; tests/qrcode.txt checks them
//! against the OS's pictures.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use pda::ctl::{self, flags, style, Kind, Rect};
use pda::{App, Event, Font};

const TEXT: u16 = 1;
const CODE: u16 = 2;
const LEVEL: u16 = 3;
const SYMBOL: u16 = 4;
const INFO: u16 = 5;
const START: &str = "https://example.org";
/// The popup's order: medium is the default (0).
const STYLES: [u32; 4] = [0, style::QR_LOW, style::QR_QUARTILE, style::QR_HIGH];

fn info() {
    let size = ctl::value(CODE).unwrap_or(0);
    let t = if size > 0 {
        format!("Version {}, {size} x {size}", (size - 17) / 4)
    } else {
        String::new()
    };
    let _ = ctl::set_text(INFO, &t);
    ctl::draw(INFO);
}

fn code(text: &str) {
    let _ = ctl::set_long_text(CODE, text); // a new code at once
    ctl::draw(CODE);
    info();
}

struct Qr;

impl App for Qr {
    fn start() -> Self {
        pda::title("QR Code");
        let fh = Font::Std.height();
        let _ = ctl::field(TEXT, Rect::new(4, 20, 232, 18), 300, START, 0);
        let _ = ctl::set_style(TEXT, style::FIELD_BOXED);
        let _ = ctl::add(CODE, Kind::Qr, Rect::new(30, 42, 180, 160), "", 0);
        let _ = ctl::set_long_text(CODE, START);
        let r = Rect::new(4, 205, 232, Font::Small.height());
        let _ = ctl::add(INFO, Kind::Label, r, "", flags::CENTER);
        let _ = ctl::set_font(INFO, Font::Small);
        let _ = ctl::add(LEVEL, Kind::Popup, Rect::new(4, 222, 110, fh + 4), "", 0);
        let _ = ctl::set_items(LEVEL, &["Medium", "Low", "Quartile", "High"]);
        let _ = ctl::set_value(LEVEL, 0);
        let w = pda::text_width(Font::Std, "Symbol...") + 16;
        let _ = ctl::add(
            SYMBOL,
            Kind::Button,
            Rect::new(160, 222, w, fh + 4),
            "Symbol...",
            0,
        );
        let _ = ctl::focus(TEXT);
        Qr
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Redraw => info(),
            Event::Control { id: TEXT, .. } => code(&ctl::field_text(TEXT)),
            Event::Control {
                id: LEVEL, value, ..
            } => {
                let _ = ctl::set_style(CODE, STYLES[value.clamp(0, 3) as usize]);
                pda::form_draw();
                info();
            }
            Event::Control { id: SYMBOL, .. } => {
                if let Some(c) = pda::dialog::pick_symbol() {
                    let mut t = ctl::field_text(TEXT);
                    t.push(c);
                    let _ = ctl::set_text(TEXT, &t);
                    ctl::draw(TEXT);
                    code(&t);
                }
            }
            _ => {}
        }
    }
}

pda::app!(Qr);
