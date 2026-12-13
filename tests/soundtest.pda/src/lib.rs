//! Sound Test in Rust: the OS's Lua `tests/ui/sounds/soundtest.pda` (pda.h revision 38),
//! drawing the same picture: a button for each of the system's sounds and one for a tone.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, Kind, Rect};
use pda::{App, Color, Event, Feature, Font, Sound, Source};

const SOUNDS: [(&str, Sound); 4] = [
    ("key", Sound::Key),
    ("message", Sound::Message),
    ("alarm", Sound::Alarm),
    ("none", Sound::None),
];
const BEEP: u16 = 5;

struct SoundTest;

fn here(f: Feature) -> &'static str {
    match pda::feature(f) {
        Some(Source::BuiltIn) => "built-in",
        Some(Source::Module) => "module",
        None => "nil",
    }
}

impl App for SoundTest {
    fn start() -> Self {
        pda::title("Sound Test");
        for (i, (name, _)) in SOUNDS.iter().enumerate() {
            let r = Rect::new(10, 34 + 24 * i as i32, 90, 20);
            let _ = ctl::add(i as u16 + 1, Kind::Button, r, name, 0);
        }
        let _ = ctl::add(BEEP, Kind::Button, Rect::new(10, 130, 90, 20), "beep", 0);
        SoundTest
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Redraw => {
                let sound = format!("sound: {}", here(Feature::Sound));
                let vibrate = format!("vibrate: {}", here(Feature::Vibrate));
                pda::text(Font::Std, 120, 36, &sound, Color::TEXT);
                pda::text(Font::Std, 120, 56, &vibrate, Color::TEXT);
            }
            Event::Control { id: BEEP, .. } => pda::beep(1000, 50),
            Event::Control { id, .. } => {
                if let Some((_, s)) = SOUNDS.get(id as usize - 1) {
                    pda::sound(*s);
                }
            }
            _ => {}
        }
    }
}

pda::app!(SoundTest);
