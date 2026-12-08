//! Clip Test: a test app for the clipboard (revision 14, `pda::dialog::clipboard`). It
//! writes what it found on the clipboard (copied in Memo Pad by tests/cliptest.txt), sets
//! its own text and reads it back, into `result.txt` for the simulator's `filehas`.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::{dialog, App, Event};

struct ClipTest;

impl App for ClipTest {
    fn start() -> Self {
        let found = dialog::clipboard();
        dialog::clipboard_set("from rust");
        let out = format!("found={} now={}", found, dialog::clipboard());
        let _ = pda::fs::write("result.txt", out.as_bytes());
        ClipTest
    }

    fn event(&mut self, _e: &Event) {}
}

pda::app!(ClipTest);
