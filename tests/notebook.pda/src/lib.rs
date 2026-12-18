//! Notebook in Rust: the OS's Lua Notebook example (`sdk/examples/notebook.pda`, pda.h revision
//! 61), drawing the same pictures. A rich-text field ([`rich`]): the text stays Markdown and
//! reads as it will look; the buttons and the OS's Format menu put marks around the selection,
//! and the line at the bottom says what is at the cursor.
#![no_std]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use pda::ctl::{self, flags, style, Kind, Rect};
use pda::rich;
use pda::{text_width, App, Event, Font};

const NOTE: u16 = 1;
const SAID: u16 = 2;
const BUTTONS: [(u16, &str, u32, &str); 7] = [
    (10, "B", rich::BOLD, "bold"),
    (11, "I", rich::ITALIC, "italic"),
    (12, "S", rich::STRIKE, "strike"),
    (13, "<>", rich::CODE, "code"),
    (14, "H", rich::HEADING, "heading"),
    (15, "List", rich::LIST, "list"),
    (16, "Quote", rich::QUOTE, "quote"),
];
const START: &str = "# Garden plan\nSow **peas** early, and *never* in frost.\n- Beans\n\
                     - ~~Leeks~~ Kale\n> Water at dusk.\nKeep the soil near `pH 6.5`.";

struct Notebook;

fn say() {
    let f = rich::formats(NOTE).unwrap_or(0);
    let names: Vec<&str> = BUTTONS.iter().filter(|b| f & b.2 != 0).map(|b| b.3).collect();
    let mut s = String::from("Here: ");
    s.push_str(&if names.is_empty() { String::from("plain") } else { names.join(", ") });
    let _ = ctl::set_text(SAID, &s);
    ctl::draw(SAID);
}

impl App for Notebook {
    fn start() -> Self {
        pda::title("Notebook");
        let mut x = 4;
        for (id, label, _, _) in BUTTONS {
            let w = text_width(Font::Std, label) + 12;
            let _ = ctl::add(id, Kind::Button, Rect::new(x, 20, w, Font::Std.height() + 4), label,
                             0);
            let _ = ctl::set_style(id, style::BUTTON_SMALL);
            x += w + 3;
        }
        let _ = ctl::field(NOTE, Rect::new(4, 42, 232, 150), 2000, START,
                           flags::MULTILINE | flags::RICH);
        let _ = ctl::add(SAID, Kind::Label, Rect::new(4, 200, 232, Font::Std.height()), "", 0);
        let _ = ctl::focus(NOTE);
        say();
        Notebook
    }

    fn event(&mut self, e: &Event) {
        if let Event::Control { id, .. } = *e {
            if let Some(b) = BUTTONS.iter().find(|b| b.0 == id) {
                let _ = rich::format(NOTE, b.2);
            }
            say();
        }
    }
}

pda::app!(Notebook);
