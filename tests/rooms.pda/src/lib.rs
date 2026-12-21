//! Rooms in Rust: the OS's Lua Rooms example (`sdk/examples/rooms.pda`, pda.h revision 67),
//! drawing the same pictures. Tiles ([`tiles`], [`Event::Tile`]): a pretend house's lights
//! and switches; a tap turns one on or off, a hold tells its details, the porch light is dim.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use pda::ctl::{self, icon, Kind, Rect};
use pda::tiles::{self, Tile};
use pda::{text_width, App, Event, Font};

const GRID: u16 = 1;
const ALL_OFF: u16 = 2;
const SAID: u16 = 3;

struct Thing {
    name: &'static str,
    icon: i32,
    on: bool,
    dim: bool,
    temp: Option<i32>, // tenths of a degree
}

const fn thing(name: &'static str, icon: i32, on: bool) -> Thing {
    Thing { name, icon, on, dim: false, temp: None }
}

struct Rooms {
    things: [Thing; 10],
}

fn said(text: &str) {
    let _ = ctl::set_text(SAID, text);
    ctl::draw(SAID);
}

fn state_of(t: &Thing) -> String {
    if let Some(c) = t.temp {
        format!("{}.{} °C{}", c / 10, c % 10, if t.on { "" } else { " off" })
    } else if t.icon == icon::BLINDS {
        (if t.on { "Open" } else { "Closed" }).into()
    } else if t.icon == icon::DOOR {
        (if t.on { "Locked" } else { "Unlocked" }).into()
    } else if t.dim {
        "Daytime".into()
    } else {
        (if t.on { "On" } else { "Off" }).into()
    }
}

fn tile_of(t: &Thing) -> Tile {
    Tile { name: t.name.into(), state: state_of(t), icon: Some(t.icon), on: t.on, dim: t.dim }
}

impl App for Rooms {
    fn start() -> Self {
        pda::title("Rooms");
        let mut porch = thing("Porch light", icon::BULB, false);
        porch.dim = true;
        let mut heating = thing("Heating", icon::THERMOMETER, true);
        heating.temp = Some(205);
        let rooms = Rooms {
            things: [
                thing("Kitchen", icon::BULB, true),
                thing("Living room", icon::BULB, false),
                thing("Kettle", icon::PLUG, false),
                heating,
                thing("Blinds", icon::BLINDS, false),
                thing("Fan", icon::FAN, false),
                thing("Front door", icon::DOOR, true),
                porch,
                thing("Music", icon::PLAY, false),
                thing("Everything", icon::POWER, false),
            ],
        };
        let _ = tiles::add(GRID, Rect::new(0, 18, 240, 174), 2);
        for t in &rooms.things {
            let _ = tiles::push(GRID, &tile_of(t));
        }
        let text = "All off";
        let r = Rect::new(4, 198, text_width(Font::Std, text) + 16, Font::Std.height() + 4);
        let _ = ctl::add(ALL_OFF, Kind::Button, r, text, 0);
        let r = Rect::new(4, 222, 232, Font::Std.height());
        let _ = ctl::add(SAID, Kind::Label, r, "Tap to switch; hold for details.", 0);
        rooms
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Tile { id: GRID, tile, held } => {
                let Some(t) = self.things.get_mut(tile as usize) else { return };
                if held {
                    said(&format!("{}: {}.", t.name, state_of(t)));
                    return;
                }
                t.on = !t.on;
                let _ = tiles::set(GRID, tile, &tile_of(t));
                said(&format!("{} {}.", t.name, state_of(t).to_lowercase()));
            }
            Event::Control { id: ALL_OFF, .. } => {
                for (i, t) in self.things.iter_mut().enumerate() {
                    if t.icon != icon::DOOR && t.on {
                        t.on = false;
                        let _ = tiles::set(GRID, i as i32, &tile_of(t));
                    }
                }
                said("All off.");
            }
            _ => {}
        }
    }
}

pda::app!(Rooms);
