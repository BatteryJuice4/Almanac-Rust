//! Logbook in Rust: the same screens as the OS repo's Lua example `sdk/examples/logbook.pda`
//! (revision 41): the Find button looks in its files, and a match tapped opens it there.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use pda::ctl::{self, Kind, Rect};
use pda::time::{self, Form};
use pda::{fs, App, Event};

const ID_LIST: u16 = 1;
const ID_NEW: u16 = 2;
const ID_TEXT: u16 = 3;

struct Logbook {
    lines: Vec<String>,
}

impl App for Logbook {
    fn start() -> Self {
        let text = fs::read_to_string("log.txt").unwrap_or_default();
        let lines: Vec<String> = text.lines().filter(|l| !l.is_empty()).map(|l| l.to_string()).collect();
        pda::title("Logbook");
        let _ = ctl::add(ID_LIST, Kind::List, Rect::new(4, 20, 232, 176), "", 0);
        let _ = ctl::set_items(ID_LIST, &lines);
        let _ = ctl::field(ID_TEXT, Rect::new(4, 202, 180, 16), 64, "", 0);
        let _ = ctl::set_hint(ID_TEXT, "What happened?");
        let _ = ctl::add(ID_NEW, Kind::Button, Rect::new(190, 202, 46, 20), "Add", 0);
        if let Some(t) = pda::find_target() {
            if t.file == "log.txt" {
                let before = &text.as_bytes()[..(t.offset as usize).min(text.len())];
                let line = before.iter().filter(|&&b| b == b'\n').count();
                let _ = ctl::set_value(ID_LIST, line as i32);
                ctl::draw(ID_LIST);
            } else {
                pda::alert(pda::AlertKind::Info, "Logbook", &format!("\"{}\" is in {}.", t.text, t.file), "OK");
            }
        }
        Logbook { lines }
    }

    fn event(&mut self, e: &Event) {
        if let Event::Control { id: ID_NEW, .. } = e {
            let t = ctl::field_text(ID_TEXT);
            if t.is_empty() {
                return;
            }
            self.lines.insert(0, format!("{}: {t}", time::format(Form::MonthDay, time::now())));
            let _ = fs::write("log.txt", self.lines.join("\n") + "\n");
            let _ = ctl::set_text(ID_TEXT, "");
            let _ = ctl::set_items(ID_LIST, &self.lines);
            let _ = ctl::set_value(ID_LIST, 0);
            ctl::draw(ID_LIST);
            ctl::draw(ID_TEXT);
        }
    }
}

pda::app!(Logbook);
