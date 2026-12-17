//! Pulse in Rust: the OS's Lua `sdk/examples/pulse.pda` (pda.h revision 50), drawing the same
//! pictures: a heart-rate band found by its service, connected, its battery read, its heart
//! rate subscribed to, its energy count reset, and the band going away.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use pda::ble::{self, News};
use pda::ctl::{self, Kind, Rect};
use pda::{text_width, App, Color, Error, Event, Font};

const LOOK: u16 = 1;
const LIST: u16 = 2;
const STATUS: u16 = 3;
const RATE: u16 = 4;
const BATTERY: u16 = 5;
const RESET: u16 = 6;
const LEAVE: u16 = 7;
const HEART: &str = "180d";
const BATT: &str = "180f";

#[derive(PartialEq)]
enum Doing {
    Nothing,
    Battery,
    Subscribing,
    Resetting,
}

struct Pulse {
    devices: Vec<ble::Device>,
    doing: Doing,
}

fn say(text: &str) {
    let _ = ctl::set_text(STATUS, text);
    ctl::draw(STATUS);
}

fn set(id: u16, text: &str) {
    let _ = ctl::set_text(id, text);
    ctl::draw(id);
}

fn why(e: Error) -> &'static str {
    match e {
        Error::NotFound => "not found",
        Error::Denied => "not allowed",
        Error::Busy => "busy",
        Error::Invalid => "bad uuid",
        Error::Limit => "too long",
        _ => "failed",
    }
}

fn button(id: u16, x: i32, y: i32, text: &str) {
    let r = Rect::new(x, y, text_width(Font::Std, text) + 16, Font::Std.height() + 4);
    let _ = ctl::add(id, Kind::Button, r, text, 0);
}

fn label(id: u16, y: i32, font: Font, text: &str) {
    let _ = ctl::add(id, Kind::Label, Rect::new(8, y, 224, font.height()), text, 0);
    if font != Font::Std {
        let _ = ctl::set_font(id, font);
    }
}

fn connected(on: bool) {
    for (id, show) in [(RESET, on), (LEAVE, on), (LIST, !on), (LOOK, !on)] {
        let _ = ctl::show(id, show);
    }
    pda::fill_rect(0, 17, pda::SCREEN_W, pda::SCREEN_H - 17, Color::BG);
    pda::form_draw();
}

/// Beats a minute from a Heart Rate Measurement: a flags byte, then 8 or 16 bits.
fn bpm(b: &[u8]) -> u32 {
    match b {
        [f, lo, hi, ..] if f & 1 == 1 => u32::from(*lo) | u32::from(*hi) << 8,
        [_, v, ..] => u32::from(*v),
        _ => 0,
    }
}

impl Pulse {
    fn gone(&mut self) {
        connected(false);
        set(RATE, "");
        set(BATTERY, "");
        say("The band went away.");
    }

    fn news(&mut self, n: News) {
        match n {
            News::Scanned(Ok(_)) => {
                self.devices = ble::devices();
                let rows: Vec<String> = self
                    .devices
                    .iter()
                    .map(|d| {
                        let name = if d.name.is_empty() { &d.addr } else { &d.name };
                        format!("{}  {} dBm", name, d.rssi)
                    })
                    .collect();
                let _ = ctl::set_items(LIST, &rows);
                ctl::draw(LIST);
                say(if self.devices.is_empty() { "No bands near." } else { "Tap a band to connect." });
            }
            News::Scanned(Err(e)) => say(&format!("Can't look: {}.", why(e))),
            News::Connected(Err(e)) => say(&format!("Could not connect: {}.", why(e))),
            News::Connected(Ok(())) => {
                connected(true);
                say("Connected.");
                self.doing = Doing::Battery; // one thing at a time: the next when it answers
                let _ = ble::read(BATT, "2a19");
            }
            News::Done(r) => match core::mem::replace(&mut self.doing, Doing::Nothing) {
                Doing::Battery => {
                    if r.is_ok() {
                        if let Some((v, _)) = ble::value() {
                            set(BATTERY, &format!("Battery: {}%", v.first().copied().unwrap_or(0)));
                        }
                    }
                    self.doing = Doing::Subscribing;
                    let _ = ble::subscribe(HEART, "2a37", true);
                }
                Doing::Subscribing => match r {
                    Ok(_) => say("Listening to your heart."),
                    Err(e) => say(&format!("No heart rate: {}.", why(e))),
                },
                Doing::Resetting => match r {
                    Ok(_) => say("Energy count reset."),
                    Err(e) => say(&format!("Not reset: {}.", why(e))),
                },
                Doing::Nothing => {}
            },
            News::Value => {
                while let Some((v, _)) = ble::value() {
                    set(RATE, &format!("{} bpm", bpm(&v)));
                }
            }
            News::Gone => self.gone(),
        }
    }
}

impl App for Pulse {
    fn start() -> Self {
        pda::title("Pulse");
        button(LOOK, 8, 26, "Look for Bands");
        let _ = ctl::add(LIST, Kind::List, Rect::new(8, 52, 224, 70), "", 0);
        label(STATUS, 130, Font::Std, "Tap Look for Bands.");
        label(RATE, 154, Font::Large, "");
        label(BATTERY, 180, Font::Std, "");
        button(RESET, 8, 216, "Reset Energy");
        button(LEAVE, 112, 216, "Disconnect");
        connected(false);
        Pulse { devices: Vec::new(), doing: Doing::Nothing }
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Control { id: LOOK, .. } => match ble::scan(Some(HEART)) {
                Ok(()) => say("Looking..."),
                Err(e) => say(&format!("Can't look: {}.", why(e))),
            },
            Event::Control { id: LIST, value, .. } => {
                if let Some(d) = usize::try_from(value).ok().and_then(|i| self.devices.get(i)) {
                    match ble::connect(&d.addr) {
                        Ok(()) => say("Connecting..."),
                        Err(e) => say(&format!("Can't connect: {}.", why(e))),
                    }
                }
            }
            Event::Control { id: RESET, .. } => {
                self.doing = Doing::Resetting; // the Heart Rate Control Point: 1 resets
                let _ = ble::write(HEART, "2a39", &[1], true);
            }
            Event::Control { id: LEAVE, .. } => {
                ble::disconnect();
                self.gone();
            }
            Event::Ble(n) => self.news(n),
            _ => {}
        }
    }
}

pda::app!(Pulse);
