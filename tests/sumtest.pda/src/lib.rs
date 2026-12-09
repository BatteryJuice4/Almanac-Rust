//! Sum Test: a test app for the summaries (revision 20, `pda::summary`). tests/sumtest.txt
//! sets up the OS's test data (tests/ui/summary/ in the os submodule); this writes what it
//! reads into `result.txt` for `filehas`, one fact a line.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use pda::summary::{self, Condition, PowerKind};
use pda::{App, Event};

struct SumTest;

impl App for SumTest {
    fn start() -> Self {
        let now = pda::time::now();
        let mut out = String::new();
        if let Ok(events) = summary::agenda(now, 2) {
            for e in events {
                let d = pda::time::datetime(e.start);
                out += &format!(
                    "event {:02}:{:02} {} {}{}\n",
                    d.hour,
                    d.min,
                    e.minutes
                        .map(|m| format!("{m}m"))
                        .unwrap_or(String::from("all-day")),
                    e.title,
                    if e.alarm { " (alarm)" } else { "" }
                );
            }
        }
        if let Ok(todos) = summary::todos(now, true) {
            for t in todos {
                out += &format!("todo p{} {} {}\n", t.priority, t.due.is_some(), t.text);
            }
        }
        let u = summary::unread();
        out += &format!(
            "unread mail={} texts={} mesh={} notes={}\n",
            u.mail, u.texts, u.mesh, u.notifications
        );
        match summary::forecast() {
            Some(f) => {
                out += &format!(
                    "weather {} {:.1} partly={} days={} alert={}\n",
                    f.place,
                    f.temp.unwrap_or(-99.0),
                    f.cond == Condition::PartlyCloudy,
                    f.days.len(),
                    f.alert.map(|(n, s)| format!("{n}/{s}")).unwrap_or_default()
                );
            }
            None => out += "weather none\n",
        }
        if let Some(h) = summary::home() {
            out += &format!("home {} {:.2} {:.2} {}\n", h.city, h.lat, h.lon, h.zone);
        }
        let s = summary::power_source();
        out += &format!("power usb={} charging={}\n", s.usb, s.charging);
        let kinds: alloc::vec::Vec<&str> = summary::power_history(8)
            .iter()
            .map(|e| match e.kind {
                PowerKind::Start => "start",
                PowerKind::Plug => "plug",
                PowerKind::Unplug => "unplug",
                PowerKind::On => "on",
                PowerKind::Off => "off",
                _ => "other",
            })
            .collect();
        out += &format!("history {}\n", kinds.join(" "));
        let _ = pda::fs::write("result.txt", out.as_bytes());
        SumTest
    }

    fn event(&mut self, _e: &Event) {}
}

pda::app!(SumTest);
