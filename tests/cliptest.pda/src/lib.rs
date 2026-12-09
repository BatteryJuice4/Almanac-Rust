//! Clip Test: a test app for the clipboard (revision 14, `pda::dialog::clipboard`). It
//! writes what it found on the clipboard (copied in Memo Pad by tests/cliptest.txt), sets
//! its own text and reads it back, and the body font (revision 17), into `result.txt`
//! for the simulator's `filehas`.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::{dialog, App, Event};

struct ClipTest;

impl App for ClipTest {
    fn start() -> Self {
        let found = dialog::clipboard();
        dialog::clipboard_set("from rust");
        let body = if pda::body_font() == pda::Font::Large {
            "large"
        } else {
            "std"
        };
        let noted = dialog::notify("Clip Test", "from rust") && !dialog::notify("", "x");
        let out = format!(
            "found={} now={} body={} noted={}",
            found,
            dialog::clipboard(),
            body,
            noted
        );
        let _ = pda::fs::write("result.txt", out.as_bytes());
        ClipTest
    }

    fn event(&mut self, _e: &Event) {}
}

pda::app!(ClipTest);
