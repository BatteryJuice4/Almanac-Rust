//! Set Test: a test app for settings pages (revision 19, `pda::settings`). Its manifest
//! has the OS's Greeter page; tests/settest.txt sets values in Settings ▸ App Settings, then this
//! writes what it reads (and what setting does) into `result.txt` for `filehas`.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::{settings, App, Event};

struct SetTest;

impl App for SetTest {
    fn start() -> Self {
        let read = format!(
            "name={} style={}/{} times={} shout={}",
            settings::text("name").unwrap_or_default(),
            settings::int("style"),
            settings::text("style").unwrap_or_default(),
            settings::int("times"),
            settings::switch("shout"),
        );
        let refused = settings::set_int("times", 9).is_err()
            && settings::set_int("nothing", 1).is_err()
            && settings::text("nothing").is_none();
        let set = settings::set_int("times", 2).is_ok()
            && settings::set_text("name", "Bo").is_ok()
            && settings::int("times") == 2;
        let out = format!("{read} refused={refused} set={set}");
        let _ = pda::fs::write("result.txt", out.as_bytes());
        SetTest
    }

    fn event(&mut self, _e: &Event) {}
}

pda::app!(SetTest);
