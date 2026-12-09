//! Timers: a test app for revision 26 (duration selectors and the duration picker,
//! countdowns and stopwatches, week strips). The same screens as the OS repo's Lua
//! example `sdk/examples/timers.pda`; tests/timers.txt checks them against the OS's
//! pictures.
#![no_std]

extern crate alloc;

use alloc::collections::BTreeSet;
use alloc::format;
use pda::ctl::{self, flags, style, Kind, Rect};
use pda::{App, Event, Font};

const ID_WEEK: u16 = 1;
const ID_LEN_L: u16 = 2;
const ID_LEN: u16 = 3;
const ID_TIME: u16 = 4;
const ID_GO: u16 = 5;
const ID_RESET: u16 = 6;
const ID_CHOOSE: u16 = 7;
const ID_SPENT_L: u16 = 8;
const ID_SPENT: u16 = 9;
const ID_SAID: u16 = 10;

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];

/// Days since 1970-01-01 (proleptic Gregorian).
fn days(y: i32, m: i32, d: i32) -> i32 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

fn said(s: &str) {
    let _ = ctl::set_text(ID_SAID, s);
    ctl::draw(ID_SAID);
}

fn label(id: u16, x: i32, y: i32, text: &str, font: Font) {
    let r = Rect::new(x, y, pda::text_width(font, text) + 1, font.height());
    let _ = ctl::add(id, Kind::Label, r, text, 0);
    let _ = ctl::set_font(id, font);
}

fn button(id: u16, x: i32, text: &str) {
    let r = Rect::new(x, 148, 56, Font::Std.height() + 4);
    let _ = ctl::add(id, Kind::Button, r, text, 0);
}

struct Timers {
    len: i32,
    /// Days (since 1970) that had a finished session.
    done: BTreeSet<i32>,
}

impl Timers {
    /// Marks the days of the week shown that had a finished session (0 = Sunday).
    fn mark_week(&self) {
        let (y, m, d) = ctl::date(ID_WEEK).unwrap_or((2026, 12, 9));
        let n = days(y, m, d);
        let sunday = n - (n + 4).rem_euclid(7); // 1970-01-01 was a Thursday
        for i in 0..7 {
            let _ = ctl::set_checked(ID_WEEK, i, self.done.contains(&(sunday + i as i32)));
        }
    }

    fn go_text(&self) {
        let run = ctl::running(ID_TIME).unwrap_or(false);
        let _ = ctl::set_text(ID_GO, if run { "Pause" } else { "Start" });
        ctl::draw(ID_GO);
    }

    fn reset(&mut self, secs: i32) {
        self.len = secs;
        let _ = ctl::set_running(ID_TIME, false);
        let _ = ctl::set_running(ID_SPENT, false);
        let _ = ctl::set_value(ID_TIME, secs);
        let _ = ctl::set_value(ID_SPENT, 0);
        self.go_text();
        pda::form_draw();
    }
}

impl App for Timers {
    fn start() -> Self {
        pda::title("Timers");
        let _ = ctl::add(ID_WEEK, Kind::Month, Rect::new(4, 18, 232, 46), "", 0);
        let _ = ctl::set_style(ID_WEEK, style::MONTH_WEEK);
        let _ = ctl::set_date(ID_WEEK, 2026, 12, 9);
        let mut t = Timers {
            len: 25 * 60,
            done: BTreeSet::new(),
        };
        t.done.insert(days(2026, 12, 7));
        t.done.insert(days(2026, 12, 8));
        t.mark_week();

        label(ID_LEN_L, 8, 73, "Work for:", Font::Bold);
        let _ = ctl::add(ID_LEN, Kind::Duration, Rect::new(84, 70, 100, 16), "", 0);
        let _ = ctl::set_value(ID_LEN, t.len);
        let r = Rect::new(4, 92, 232, 48);
        let _ = ctl::add(ID_TIME, Kind::Countdown, r, "", flags::CENTER);
        let _ = ctl::set_style(ID_TIME, style::COUNTDOWN_DIGITS);
        let _ = ctl::set_value(ID_TIME, t.len);
        button(ID_GO, 30, "Start");
        button(ID_RESET, 92, "Reset");
        button(ID_CHOOSE, 154, "Choose...");
        label(ID_SPENT_L, 8, 180, "This session:", Font::Std);
        let r = Rect::new(120, 180, 112, Font::Std.height());
        let _ = ctl::add(ID_SPENT, Kind::Countdown, r, "", flags::RIGHT);
        let _ = ctl::set_style(ID_SPENT, style::COUNTDOWN_UP);
        let r = Rect::new(4, 222, 232, Font::Small.height());
        let _ = ctl::add(ID_SAID, Kind::Label, r, "", 0);
        let _ = ctl::set_font(ID_SAID, Font::Small);
        pda::form_draw();
        t
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Control { id: ID_LEN, .. } => {
                // the length chosen in its picker, in seconds
                let secs = ctl::value(ID_LEN).unwrap_or(self.len);
                self.reset(secs);
                said(&format!("Sessions of {} min.", secs / 60));
            }
            Event::Control { id: ID_GO, .. } => {
                let on = !ctl::running(ID_TIME).unwrap_or(false);
                let _ = ctl::set_running(ID_TIME, on);
                let _ = ctl::set_running(ID_SPENT, on);
                self.go_text();
                said(if on { "Working." } else { "Paused." });
            }
            Event::Control { id: ID_RESET, .. } => {
                self.reset(self.len);
                said("");
            }
            Event::Control { id: ID_CHOOSE, .. } => {
                if let Some(secs) = pda::dialog::prompt_duration("Session Length", self.len, true)
                {
                    let _ = ctl::set_value(ID_LEN, secs);
                    self.reset(secs);
                }
            }
            Event::Control {
                id: ID_TIME,
                value: 0,
                ..
            } => {
                let _ = ctl::set_running(ID_SPENT, false);
                self.go_text();
                let (y, m, d) = ctl::date(ID_WEEK).unwrap_or((2026, 12, 9));
                self.done.insert(days(y, m, d)); // the day chosen in the strip
                self.mark_week();
                pda::form_draw();
                said("Time's up: a session done.");
            }
            Event::Control { id: ID_WEEK, .. } => {
                self.mark_week();
                pda::form_draw();
                let (_, m, d) = ctl::date(ID_WEEK).unwrap_or((2026, 12, 9));
                said(&format!("{d} {}.", MONTHS[(m - 1).clamp(0, 11) as usize]));
            }
            _ => {}
        }
    }
}

pda::app!(Timers);
