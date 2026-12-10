//! Fruit Stand: an app in five languages (revision 33), the OS repo's Lua example
//! `sdk/examples/fruit.pda` in Rust. The manifest lists the languages and the app's name
//! in each; the text is in `lang/<tag>.txt` (copied from the Lua example by tests/run.sh)
//! and comes through `pda::tr`, which also picks the plural for a count. tests/fruit.txt
//! checks the screens against the OS's pictures of the Lua app.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, style, Kind, Rect};
use pda::{App, Event, Font};

const ID_HELLO: u16 = 1;
const ID_COUNT: u16 = 2;
const ID_MINUS: u16 = 3;
const ID_PLUS: u16 = 4;
const ID_YOURS: u16 = 5;
const ID_SHOWN: u16 = 6;

struct Fruit {
    apples: u32,
}

impl Fruit {
    /// "2 Äpfel im Korb": "apples.one", "apples.few"... as the language says.
    fn count_text(&self) -> alloc::string::String {
        pda::tr("apples", &[&format!("{}", self.apples)])
    }
}

fn label(id: u16, r: Rect, text: &str, font: Font, wrap: bool) {
    let _ = ctl::add(id, Kind::Label, r, text, 0);
    let _ = ctl::set_font(id, font);
    if wrap {
        let _ = ctl::set_style(id, style::LABEL_WRAP);
    }
}

impl App for Fruit {
    fn start() -> Self {
        let app = Fruit { apples: 1 };
        pda::title(&pda::tr("title", &[]));
        label(ID_HELLO, Rect::new(8, 24, 224, 40), &pda::tr("hello", &[]), Font::Std, true);
        let h = Font::Bold.height();
        label(ID_COUNT, Rect::new(8, 76, 224, h), &app.count_text(), Font::Bold, false);
        for (id, x, t) in [(ID_MINUS, 20, "-"), (ID_PLUS, 130, "+")] {
            let _ = ctl::add(id, Kind::Button, Rect::new(x, 100, 90, 30), t, 0);
            let _ = ctl::set_font(id, Font::Large);
        }
        let yours = pda::tr("yours", &[&pda::languages().join(", ")]);
        label(ID_YOURS, Rect::new(8, 150, 224, 30), &yours, Font::Small, true);
        let shown = pda::tr("shown", &[&pda::app_language()]);
        let h = Font::Small.height();
        label(ID_SHOWN, Rect::new(8, 182, 224, h), &shown, Font::Small, false);
        app
    }

    fn event(&mut self, e: &Event) {
        if let Event::Control { id, .. } = *e {
            if id == ID_MINUS && self.apples > 0 {
                self.apples -= 1;
            } else if id == ID_PLUS {
                self.apples += 1;
            }
            let _ = ctl::set_text(ID_COUNT, &self.count_text());
            ctl::draw(ID_COUNT);
        }
    }
}

pda::app!(Fruit);
