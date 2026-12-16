//! Nudge in Rust: the same screens as the OS repo's Lua example `sdk/examples/nudge.pda`
//! (revision 44): a reminder that rings while the app is closed, and runs in the background
//! while the device is off.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::ToString;
use pda::ctl::{self, flags, Kind, Rect};
use pda::schedule::{self, Launch};
use pda::time::{self, Form};
use pda::{AlertKind, App, Event, Font};

const MINUTES: u16 = 1;
const TEXT: u16 = 2;
const SET: u16 = 3;
const BACKGROUND: u16 = 4;
const STATUS: u16 = 5;
const RUNS: u16 = 6;

struct Nudge;

fn runs() -> i32 {
    pda::fs::read_to_string("runs.txt").ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0)
}

fn say(id: u16, text: &str) {
    let _ = ctl::set_text(id, text);
    ctl::draw(id);
}

fn show() {
    let status = match schedule::reminder(0) {
        Some(at) => format!("Rings at {}.", time::format(Form::Time, at)),
        None => "No reminder set.".to_string(),
    };
    say(STATUS, &status);
    say(RUNS, &format!("Background runs so far: {}", runs()));
}

/// A background run: the screen stays dark and no dialog opens. Do the work, then exit.
fn work_in_background() {
    let n = runs() + 1;
    let _ = pda::fs::write("runs.txt", n.to_string());
    if n % 4 == 0 {
        pda::dialog::notify("Nudge", &format!("Ran {} times while the Almanac was off.", n));
    }
    pda::exit();
}

/// Lua's sizes for a control given no width or height: its text's width plus `extra`, the
/// font's height plus `more`.
fn sized(id: u16, kind: Kind, x: i32, y: i32, w: Option<i32>, text: &str, extra: i32, more: i32) {
    let w = w.unwrap_or(pda::text_width(Font::Std, text) + extra);
    let _ = ctl::add(id, kind, Rect::new(x, y, w, Font::Std.height() + more), text, 0);
}

impl App for Nudge {
    fn start() -> Self {
        if schedule::launch_reason() == Launch::Background {
            work_in_background();
            return Nudge;
        }
        pda::title("Nudge");
        sized(10, Kind::Label, 8, 28, None, "In", 1, 0);
        let fh = Font::Std.height() + 4;
        let _ = ctl::field(MINUTES, Rect::new(30, 28, 30, fh), 5, "10", flags::NUMBER);
        sized(11, Kind::Label, 66, 28, None, "minutes:", 1, 0);
        let _ = ctl::field(TEXT, Rect::new(8, 50, 224, fh), 40, "Take the bread out", 0);
        sized(SET, Kind::Button, 8, 74, Some(90), "Remind Me", 16, 4);
        sized(STATUS, Kind::Label, 8, 100, Some(224), "", 1, 0);
        sized(BACKGROUND, Kind::Check, 8, 140, None, "Run every 15 minutes while off", 20, 4);
        let on = pda::fs::read_to_string("every.txt").map(|s| s == "on").unwrap_or(false);
        let _ = ctl::set_value(BACKGROUND, on as i32);
        sized(RUNS, Kind::Label, 8, 160, Some(224), "", 1, 0);
        show();
        Nudge
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Control { id: SET, .. } => {
                let mins: i64 = ctl::field_text(MINUTES).trim().parse().unwrap_or(10);
                if let Err(why) = schedule::remind(0, time::now() + mins * 60, &ctl::field_text(TEXT)) {
                    pda::alert(AlertKind::Info, "Nudge", &format!("No reminder: {:?}.", why), "OK");
                }
                show();
            }
            Event::Control { id: BACKGROUND, value, .. } => {
                let mut on = value != 0;
                if let Err(why) = schedule::background_every(if on { 15 } else { 0 }) {
                    pda::alert(AlertKind::Info, "Nudge", &format!("Can't run in the background: {:?}.", why), "OK");
                    let _ = ctl::set_value(BACKGROUND, 0);
                    ctl::draw(BACKGROUND);
                    on = false;
                }
                let _ = pda::fs::write("every.txt", if on { "on" } else { "off" });
            }
            // It rang (while open, or before this start): the slot is free again.
            Event::Reminder(_) => say(STATUS, "The reminder rang."),
            _ => {}
        }
    }
}

pda::app!(Nudge);
