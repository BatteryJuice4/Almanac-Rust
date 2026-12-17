//! Chimes in Rust: the OS's Lua `sdk/examples/chimes.pda` (pda.h revision 49), drawing the same
//! pictures: sounds from the package played on the speaker, the end reported by
//! `Event::Played`, stopped part way with `play::stop` and `play::position`.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, Kind, Rect};
use pda::play::{self, Volume};
use pda::{text_width, App, Error, Event, Feature, Font};

const BELL: u16 = 1;
const HUM: u16 = 2;
const STOP: u16 = 3;
const STATUS: u16 = 4;
const SOFT: u16 = 5;

struct Chimes {
    playing: Option<&'static str>,
}

fn say(text: &str) {
    let _ = ctl::set_text(STATUS, text);
    ctl::draw(STATUS);
}

fn why(e: Error) -> &'static str {
    match e {
        Error::NotFound if pda::feature(Feature::Speaker).is_none() => "no speaker",
        Error::NotFound => "not found",
        Error::Format => "not a sound",
        Error::Busy => "microphone on",
        Error::NoMemory => "out of memory",
        Error::Denied => "not now",
        Error::Invalid => "bad name",
        _ => "speaker error",
    }
}

fn add(id: u16, kind: Kind, x: i32, y: i32, text: &str) {
    let extra = if kind == Kind::Check { 20 } else { 16 };
    let r = Rect::new(x, y, text_width(Font::Std, text) + extra, Font::Std.height() + 4);
    let _ = ctl::add(id, kind, r, text, 0);
}

impl Chimes {
    fn play(&mut self, name: &'static str, file: &str) {
        let soft = ctl::value(SOFT).unwrap_or(0) != 0;
        let volume = if soft { Volume::Level(30) } else { Volume::User };
        match play::play(&format!("pkg:sounds/{}", file), volume) {
            Ok(()) => {
                self.playing = Some(name);
                say(&format!("Playing the {}.", name));
            }
            Err(e) if why(e) == "no speaker" => say("No speaker: plug in the audio module."),
            Err(e) => say(&format!("Could not play the {}: {}.", name, why(e))),
        }
    }
}

impl App for Chimes {
    fn start() -> Self {
        pda::title("Chimes");
        add(BELL, Kind::Button, 8, 28, "Bell");
        add(HUM, Kind::Button, 60, 28, "Hum");
        add(STOP, Kind::Button, 112, 28, "Stop");
        add(SOFT, Kind::Check, 8, 54, "Softly");
        let _ = ctl::add(STATUS, Kind::Label, Rect::new(8, 80, 224, Font::Std.height()), "Tap a sound.", 0);
        Chimes { playing: None }
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Control { id: BELL, .. } => self.play("bell", "bell.wav"),
            Event::Control { id: HUM, .. } => self.play("hum", "hum.wav"),
            Event::Control { id: STOP, .. } => {
                if let Some(name) = self.playing.take() {
                    let ms = play::position().unwrap_or(0);
                    play::stop();
                    say(&format!("The {} stopped after {:.1} s.", name, ms as f32 / 1000.0));
                }
            }
            Event::Played(r) => {
                let name = self.playing.take().unwrap_or("sound");
                match r {
                    Ok(()) => say(&format!("The {} played to the end.", name)),
                    Err(e) => say(&format!("The {} stopped: {}.", name, why(e))),
                }
            }
            _ => {}
        }
    }
}

pda::app!(Chimes);
