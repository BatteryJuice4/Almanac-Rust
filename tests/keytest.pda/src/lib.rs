//! Key Test: borrows the front buttons (pda.h revision 73) and writes each borrowed key it
//! gets, pressed and let go, to log.txt; tests/keytest.txt reads it with filehas.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use pda::keys::{self, Keys};
use pda::{App, Event, Key};

struct KeyTest {
    log: String,
}

fn name(k: Key) -> String {
    match k {
        Key::App(n) => format!("app{}", n),
        Key::Soft(n) => format!("soft{}", n),
        Key::Number(n) => format!("{}", n),
        Key::Star => "*".into(),
        Key::Hash => "#".into(),
        other => format!("{:?}", other),
    }
}

impl KeyTest {
    fn note(&mut self, s: String) {
        self.log.push_str(&s);
        self.log.push('\n');
        let _ = pda::fs::write("log.txt", &self.log);
    }
}

impl App for KeyTest {
    fn start() -> Self {
        pda::title("Key Test");
        let lent = keys::borrow(Keys::APP | Keys::SOFT | Keys::NUMBERS);
        let mut t = KeyTest { log: String::new() };
        let four = lent.has(Key::App(1)) && lent.has(Key::App(4));
        t.note(format!("lent app1-4 {}", four));
        t
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::KeyDown(k) => {
                let held = keys::held().has(k);
                self.note(format!("down {} held {}", name(k), held));
            }
            Event::KeyUp(k) => self.note(format!("up {}", name(k))),
            _ => {}
        }
    }
}

pda::app!(KeyTest);
