//! Order: a test app for revision 28 (keyboard focus). The same screens as the OS repo's
//! Lua example `sdk/examples/order.pda`; tests/order.txt drives it from a Bluetooth
//! keyboard and checks it against the OS's pictures. The focus goes through the controls
//! in the order they are added.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, style, Kind, Rect};
use pda::{App, Event, Font};

const ID_NAME_L: u16 = 1;
const ID_NAME: u16 = 2;
const ID_S: u16 = 3;
const ID_M: u16 = 4;
const ID_L: u16 = 5;
const ID_OAT: u16 = 6;
const ID_COUNT_L: u16 = 7;
const ID_COUNT: u16 = 8;
const ID_DRINK: u16 = 9;
const ID_STRONG_L: u16 = 10;
const ID_STRONG: u16 = 11;
const ID_ORDER: u16 = 12;
const ID_CLEAR: u16 = 13;
const ID_SAID: u16 = 14;

const DRINKS: [&str; 5] = ["Tea", "Coffee", "Hot chocolate", "Chai", "Mint tea"];

/// A label as wide as its text (Lua's default).
fn label(id: u16, x: i32, y: i32, text: &str, f: Font) {
    let _ = ctl::add(id, Kind::Label, Rect::new(x, y, pda::text_width(f, text) + 1, f.height()), text, 0);
    if f != Font::Std {
        let _ = ctl::set_font(id, f);
    }
}

fn line_h() -> i32 {
    Font::Std.height() + 4
}

fn said(text: &str) {
    let _ = ctl::set_text(ID_SAID, text);
    ctl::draw(ID_SAID);
}

fn size() -> &'static str {
    if ctl::value(ID_S) == Ok(1) {
        "small"
    } else if ctl::value(ID_L) == Ok(1) {
        "large"
    } else {
        "medium"
    }
}

struct Order;

impl App for Order {
    fn start() -> Self {
        pda::title("Order");
        let h = line_h();
        label(ID_NAME_L, 4, 22, "Name:", Font::Bold);
        let _ = ctl::field(ID_NAME, Rect::new(60, 22, 170, h), 31, "", 0);
        let _ = ctl::set_style(ID_NAME, style::FIELD_BOXED);
        let _ = ctl::set_words(ID_NAME, false); // a name: no word suggestions (revision 34)
        for (i, (id, t)) in [(ID_S, "S"), (ID_M, "M"), (ID_L, "L")].iter().enumerate() {
            let _ = ctl::add(*id, Kind::Push, Rect::new(60 + 31 * i as i32, 44, 30, h), t, 0);
            let _ = ctl::set_group(*id, 1);
        }
        let _ = ctl::set_value(ID_M, 1);
        let oat = "Oat milk";
        let _ = ctl::add(ID_OAT, Kind::Check, Rect::new(160, 45, pda::text_width(Font::Std, oat) + 20, h), oat, 0);
        let _ = ctl::add(ID_DRINK, Kind::List, Rect::new(60, 68, 170, 70), "", 0);
        let _ = ctl::set_items(ID_DRINK, &DRINKS);
        label(ID_COUNT_L, 4, 146, "How many:", Font::Std);
        let _ = ctl::add(ID_COUNT, Kind::Stepper, Rect::new(80, 144, 50, 18), "", 0);
        let _ = ctl::set_range(ID_COUNT, 1, 9, 1);
        let _ = ctl::set_value(ID_COUNT, 1);
        label(ID_STRONG_L, 4, 170, "Strength:", Font::Std);
        let _ = ctl::add(ID_STRONG, Kind::Slider, Rect::new(80, 170, 150, 15), "", 0);
        let _ = ctl::set_style(ID_STRONG, style::SLIDER_TICKS);
        let _ = ctl::set_range(ID_STRONG, 1, 5, 1);
        let _ = ctl::set_value(ID_STRONG, 3);
        for (id, x, t) in [(ID_ORDER, 4, "Order"), (ID_CLEAR, 60, "Clear")] {
            let _ = ctl::add(id, Kind::Button, Rect::new(x, 196, pda::text_width(Font::Std, t) + 16, h), t, 0);
        }
        let _ = ctl::set_style(ID_ORDER, style::BUTTON_DEFAULT);
        let _ = ctl::add(ID_SAID, Kind::Label, Rect::new(4, 222, 232, Font::Small.height()), "", 0);
        let _ = ctl::set_font(ID_SAID, Font::Small);
        let _ = ctl::focus(ID_NAME);
        pda::form_draw();
        Order
    }

    fn event(&mut self, e: &Event) {
        let Event::Control { id, value, .. } = *e else {
            return;
        };
        match id {
            ID_DRINK => said(&format!("Chose {}.", DRINKS[(value.max(0) as usize).min(4)])),
            ID_OAT => said(if value != 0 { "With oat milk." } else { "No oat milk." }),
            ID_COUNT => said(&format!("{} wanted.", value)),
            ID_STRONG => said(&format!("Strength {}.", value)),
            ID_S | ID_M | ID_L => said(&format!("Size {}.", size())),
            ID_ORDER => {
                let d = ctl::value(ID_DRINK).ok().filter(|v| *v >= 0);
                let name = ctl::field_text(ID_NAME);
                said(&format!(
                    "{} {} {} for {}.",
                    ctl::value(ID_COUNT).unwrap_or(1),
                    size(),
                    d.map(|v| DRINKS[(v as usize).min(4)]).unwrap_or("drink"),
                    if name.is_empty() { "you" } else { name.as_str() }
                ));
            }
            ID_CLEAR => {
                let _ = ctl::set_text(ID_NAME, "");
                let _ = ctl::set_value(ID_DRINK, -1);
                let _ = ctl::focus(ID_NAME);
                pda::form_draw();
                said("Cleared.");
            }
            _ => {}
        }
    }
}

pda::app!(Order);
