//! Postcard in Rust: the same screens as the OS repo's Lua example `sdk/examples/postcard.pda`
//! (revision 45): handing a link to Mail, text to Send To, and being opened with text or a file.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use pda::ctl::{self, flags, style, Kind, Rect};
use pda::handoff;
use pda::schedule::{self, Launch};
use pda::{AlertKind, App, Error, Event, Font};

const TEXT: u16 = 1;
const MAIL: u16 = 2;
const SHARE: u16 = 3;
const FROM: u16 = 4;

struct Postcard;

/// %XX for everything but letters, digits and a few marks, as a link's query wants.
fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// Lua's size for a button given no width: its text's width plus 16, the font's height plus 4.
fn button(id: u16, x: i32, y: i32, text: &str) {
    let w = pda::text_width(Font::Std, text) + 16;
    let _ = ctl::add(id, Kind::Button, Rect::new(x, y, w, Font::Std.height() + 4), text, 0);
}

impl App for Postcard {
    fn start() -> Self {
        pda::title("Postcard");
        let (text, from) = match schedule::launch_reason() {
            // Text sent here with Send To.
            Launch::Share => (handoff::launch_text().unwrap_or_default(), "Sent here from another app.".to_string()),
            // A postcard: link or a .card file (read by its full path).
            Launch::Open => {
                let what = handoff::launch_text().unwrap_or_default();
                let text = match what.strip_prefix("postcard:") {
                    Some(t) => t.to_string(),
                    None => pda::fs::read_to_string(&what).unwrap_or_default(),
                };
                (text, format!("Opened {}", what))
            }
            _ => ("Wish you were here!".to_string(), "Started from the launcher.".to_string()),
        };
        let _ = ctl::field(TEXT, Rect::new(8, 28, 224, 80), 301, &text, flags::MULTILINE);
        button(MAIL, 8, 116, "Mail It");
        button(SHARE, 80, 116, "Send To...");
        let _ = ctl::add(FROM, Kind::Label, Rect::new(8, 144, 224, 40), &from, 0);
        let _ = ctl::set_style(FROM, style::LABEL_WRAP);
        Postcard
    }

    fn event(&mut self, e: &Event) {
        let text = ctl::field_text(TEXT);
        let done = match *e {
            Event::Control { id: MAIL, .. } => {
                handoff::open(&format!("mailto:sam@example.org?subject=Postcard&body={}", encode(&text)))
            }
            Event::Control { id: SHARE, .. } => handoff::share(&text),
            _ => return,
        };
        if let Err(why) = done {
            let why = if why == Error::NotFound { "no app opens it".to_string() } else { format!("{:?}", why) };
            pda::alert(AlertKind::Info, "Postcard", &format!("Can't: {}.", why), "OK");
        }
    }
}

pda::app!(Postcard);
