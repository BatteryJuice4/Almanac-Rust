//! Where: a test app for the location (revision 6, `pda::location`). The same screens as
//! the OS repo's Lua example `sdk/examples/where.pda` before anything is marked (the
//! distance from a mark needs trigonometry, which `no_std` Rust does not have without a
//! maths crate). tests/where.txt checks them against the OS's pictures of the Lua app.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, Kind, Rect};
use pda::{App, Color, Event, Font, Location};

const ID_MARK: u16 = 1;

struct Where {
    here: Location,
}

fn centred(y: i32, s: &str, f: Font) {
    pda::text(
        f,
        (pda::SCREEN_W - pda::text_width(f, s)) / 2,
        y,
        s,
        Color::TEXT,
    );
}

impl Where {
    fn draw(&self) {
        pda::fill_rect(0, 20, pda::SCREEN_W, 175, Color::BG);
        match self.here {
            Location::NoModule => {
                centred(80, "No GPS module", Font::Bold);
                centred(100, "Plug one in to see where you are.", Font::Std);
            }
            Location::Searching { heard } => {
                centred(80, "Searching...", Font::Bold);
                centred(100, &format!("{heard} satellites heard"), Font::Std);
            }
            Location::Fix(f) => {
                centred(40, &format!("{:.5}, {:.5}", f.lat(), f.lon()), Font::Large);
                let alt = f
                    .alt_cm
                    .map(|c| format!(", {} m up", (c + 50).div_euclid(100)))
                    .unwrap_or_default();
                let kind = if f.three_d { "3D" } else { "2D" };
                centred(
                    70,
                    &format!("{kind} fix, {} satellites{alt}", f.sats),
                    Font::Std,
                );
                centred(120, "Tap Mark Here to measure from here.", Font::Std);
            }
        }
    }

    fn tick(&mut self) {
        self.here = pda::location();
        self.draw();
        pda::set_timer(Some(1000));
    }
}

impl App for Where {
    fn start() -> Self {
        pda::title("Where");
        let _ = ctl::add(
            ID_MARK,
            Kind::Button,
            Rect::new(70, 200, 100, 20),
            "Mark Here",
            0,
        );
        let mut w = Where {
            here: Location::NoModule,
        };
        w.tick();
        w
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Timer => self.tick(),
            Event::Redraw => self.draw(),
            _ => {}
        }
    }
}

pda::app!(Where);
