//! Send Note in Rust: the OS's Lua Send Note example (`sdk/examples/sendnote.pda`, pda.h
//! revision 57), drawing the same pictures. Token fields ([`tokens`], [`Event::Tokens`]): names
//! typed in place with suggestions, a tap choosing a token and its x taking it out.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, flags, Kind, Rect};
use pda::tokens::{self, What};
use pda::{text_width, App, Event, Font};

const TO: u16 = 1;
const TAGS: u16 = 2;
const NOTE: u16 = 3;
const SEND: u16 = 4;
const SAID: u16 = 5;

const PEOPLE: [&str; 5] = ["Ada Lovelace", "Ben Okafor", "Bea Martin", "Cy Young", "Dee Novak"];

struct SendNote;

fn said(text: &str) {
    let _ = ctl::set_text(SAID, text);
    ctl::draw(SAID);
}

fn label(id: u16, x: i32, y: i32, text: &str) {
    let r = Rect::new(x, y, text_width(Font::Std, text) + 1, Font::Std.height());
    let _ = ctl::add(id, Kind::Label, r, text, 0);
}

impl App for SendNote {
    fn start() -> Self {
        pda::title("Send Note");
        label(10, 4, 22, "To:");
        let _ = tokens::add(TO, Rect::new(40, 18, 196, 46));
        let _ = tokens::push(TO, "Ada Lovelace");
        let _ = ctl::set_items(TO, &PEOPLE);
        let _ = ctl::set_hint(TO, "Names, then Return");
        label(11, 4, 74, "Tags:");
        let _ = tokens::add(TAGS, Rect::new(40, 70, 196, 24));
        let _ = tokens::push(TAGS, "work");
        let _ = tokens::push(TAGS, "soon");
        let _ = ctl::field(NOTE, Rect::new(4, 102, 232, 64), 101, "", flags::MULTILINE);
        let text = "Send";
        let r = Rect::new(4, 176, text_width(Font::Std, text) + 16, Font::Std.height() + 4);
        let _ = ctl::add(SEND, Kind::Button, r, text, 0);
        let _ = ctl::add(SAID, Kind::Label, Rect::new(4, 202, 232, Font::Std.height()), "", 0);
        SendNote
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Tokens { id, index, what } if id == TO || id == TAGS => {
                let place = if id == TO { "To" } else { "Tags" };
                match (what, tokens::get(id, index)) {
                    (What::Removed, _) => {
                        said(&format!("{place}: took out number {}.", index + 1))
                    }
                    (What::Added, Ok(t)) => said(&format!("{place}: added {t}.")),
                    (What::Chosen, Ok(t)) => said(&format!("{place}: {t} chosen.")),
                    _ => {} // gone since
                }
            }
            Event::Control { id: SEND, .. } => {
                let to = tokens::all(TO);
                if to.is_empty() {
                    said("Who is it for?");
                } else {
                    said(&format!("Sent to {}.", to.join(", ")));
                }
            }
            _ => {}
        }
    }
}

pda::app!(SendNote);
