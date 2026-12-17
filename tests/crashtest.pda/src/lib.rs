//! Crash Test: logs and crash reports (revision 48) for a Rust app, checked through files: a
//! panic writes PDA/logs/crashtest.crash.txt with the panic and the last log lines, and the
//! next start reads it once with pda::last_crash.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, Kind, Rect};
use pda::{App, Event, Font};

const BOOM: u16 = 1;

struct CrashTest;

impl App for CrashTest {
    fn start() -> Self {
        let last = pda::last_crash();
        let again = pda::last_crash(); // once only
        let text = match &last {
            Some(r) => format!("had={} panic={} again={}", true, r.contains("panic:"), again.is_some()),
            None => format!("had=false again={}", again.is_some()),
        };
        let _ = pda::fs::write("result.txt", text);
        pda::log("started");
        let _ = ctl::add(BOOM, Kind::Button, Rect::new(8, 28, 60, Font::Std.height() + 4), "Boom", 0);
        CrashTest
    }

    fn event(&mut self, e: &Event) {
        if let Event::Control { id: BOOM, .. } = *e {
            pda::log("about to panic");
            panic!("the Boom button");
        }
    }
}

pda::app!(CrashTest);
