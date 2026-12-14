//! Noise in Rust: the OS's Lua `sdk/examples/noise.pda` (pda.h revision 39), drawing the same
//! pictures: how loud it is and the pitch of a steady tone, a place chosen by typing part of
//! its name, and the device kept on while it listens.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use pda::ctl::{self, flags, Kind, Rect};
use pda::dialog::{self, Found};
use pda::{mic, AlertKind, App, Error, Event};

const PLACE: u16 = 1;
const GO: u16 = 2;
const METER: u16 = 3;
const LOUD: u16 = 4;
const PITCH: u16 = 5;

const PLACES: [&str; 15] = [
    "Kitchen", "Living room", "Bedroom", "Workshop", "Garden", "Street", "Café", "Library", "Train", "Bus", "Office",
    "Garage", "Cellar", "Attic", "Bathroom",
];

struct Noise {
    places: Vec<String>,
    listening: bool,
    loudest: u32,
}

fn why(e: Error) -> &'static str {
    match e {
        Error::Denied => "not allowed",
        Error::NotFound => "no microphone",
        Error::NoMemory => "out of memory",
        _ => "microphone error",
    }
}

/// The pitch: how often the wave comes up through zero, counted only after it was well below
/// (so the overtones' small wiggles don't count).
fn pitch(s: &[i16]) -> Option<f32> {
    let (mut low, mut first, mut last, mut n) = (false, None, 0.0f32, 0);
    for i in 1..s.len() {
        let (before, v) = (s[i - 1] as f32, s[i] as f32);
        if v < -800.0 {
            low = true;
        } else if low && v >= 0.0 {
            low = false;
            let at = i as f32 - v / (v - before); // between the two samples
            match first {
                None => first = Some(at),
                Some(_) => n += 1,
            }
            last = at;
        }
    }
    (n > 3).then(|| mic::RATE as f32 * n as f32 / (last - first.unwrap_or(0.0)))
}

impl Noise {
    fn show(&self, hz: Option<f32>) {
        let _ = ctl::set_value(METER, mic::level() as i32);
        let _ = ctl::set_text(LOUD, &format!("Loudest: {}", self.loudest));
        let _ = ctl::set_text(PITCH, &hz.map_or("-".to_string(), |h| format!("{:.0} Hz", h)));
        for id in [METER, LOUD, PITCH] {
            ctl::draw(id);
        }
    }

    fn listen(&mut self, mut on: bool) {
        if on {
            if let Err(e) = mic::open() {
                pda::alert(AlertKind::Info, "Noise", &format!("Can't listen: {}.", why(e)), "OK");
                on = false;
            }
        } else {
            mic::close();
        }
        self.listening = on;
        self.loudest = 0;
        pda::stay_awake(on); // nobody taps while it listens
        let _ = ctl::set_text(GO, if on { "Stop" } else { "Listen" });
        ctl::draw(GO);
        self.show(None);
    }
}

impl App for Noise {
    fn start() -> Self {
        pda::title("Noise");
        let _ = ctl::add(10, Kind::Label, Rect::new(8, 26, 40, 16), "Place:", 0);
        let _ = ctl::add(PLACE, Kind::Button, Rect::new(50, 24, 130, 20), PLACES[0], 0);
        let _ = ctl::add(METER, Kind::Progress, Rect::new(8, 56, 224, 16), "", 0);
        let _ = ctl::add(LOUD, Kind::Label, Rect::new(8, 80, 120, 16), "Loudest: 0", 0);
        let _ = ctl::add(PITCH, Kind::Label, Rect::new(130, 80, 102, 16), "-", flags::RIGHT);
        let _ = ctl::add(GO, Kind::Button, Rect::new(8, 216, 70, 20), "Listen", 0);
        pda::form_draw();
        Noise { places: PLACES.iter().map(|p| p.to_string()).collect(), listening: false, loudest: 0 }
    }

    fn event(&mut self, e: &Event) {
        match e {
            Event::Control { id: PLACE, .. } => {
                let place = match dialog::choose_find("Place", "Place", &self.places, Some("New")) {
                    Some(Found::Item(n)) => self.places[n].clone(),
                    Some(Found::Other(typed)) if !typed.is_empty() => {
                        self.places.push(typed.clone());
                        typed
                    }
                    _ => return,
                };
                let _ = ctl::set_text(PLACE, &place);
                ctl::draw(PLACE);
            }
            Event::Control { id: GO, .. } => self.listen(!self.listening),
            Event::Mic(Ok(waiting)) if *waiting >= 2048 => {
                let mut s = [0i16; 2048];
                let n = mic::read(&mut s);
                self.loudest = self.loudest.max(mic::level());
                self.show(pitch(&s[..n]));
            }
            Event::Mic(Err(e)) => {
                self.listen(false);
                pda::alert(AlertKind::Info, "Noise", &format!("It stopped: {}.", why(*e)), "OK");
            }
            _ => {}
        }
    }
}

pda::app!(Noise);
