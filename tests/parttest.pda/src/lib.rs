//! Part Test: what the device can do (revision 37, `pda::feature`) and the news about it. The
//! same screens as the OS repo's Lua test app `tests/ui/parts/parttest.pda`;
//! tests/parttest.txt checks them against the OS's pictures of that app.
#![no_std]

extern crate alloc;

use alloc::{format, string::String};
use pda::{App, Color, Event, Feature, Font, Location, Source};

struct PartTest {
    heard: String,
}

fn place(s: Option<Source>) -> &'static str {
    match s {
        Some(Source::BuiltIn) => "built-in",
        Some(Source::Module) => "module",
        None => "nil",
    }
}

impl PartTest {
    fn draw(&self) {
        pda::fill_rect(0, 20, pda::SCREEN_W, 200, Color::BG);
        let line = |y: i32, s: &str| pda::text(Font::Std, 8, y, s, Color::TEXT);
        for (i, (name, f)) in [
            ("location", Feature::Location),
            ("camera", Feature::Camera),
            ("nfc", Feature::Nfc),
            ("wifi", Feature::Wifi),
            ("telepathy", Feature::Other(999)),
        ]
        .into_iter()
        .enumerate()
        {
            line(
                32 + i as i32 * 18,
                &format!("{name}: {}", place(pda::feature(f))),
            );
        }
        let position = match pda::location() {
            Location::Fix(_) => "yes",
            Location::Searching { .. } => "false",
            Location::NoModule => "nil",
        };
        line(130, &format!("position: {position}"));
        line(150, &format!("heard: {}", self.heard));
    }
}

impl App for PartTest {
    fn start() -> Self {
        pda::title("Part Test");
        PartTest {
            heard: "nothing yet".into(),
        }
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Redraw => self.draw(),
            Event::Feature { feature, source } => {
                let name = match feature {
                    Feature::Location => "location",
                    _ => "something else",
                };
                self.heard = format!("{name} {}", place(source));
                self.draw();
            }
            _ => {}
        }
    }
}

pda::app!(PartTest);
