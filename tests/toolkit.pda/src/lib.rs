//! Toolkit: a test app for revision 10 (the ink pad, `pda::save_png`, and the hold, gauge,
//! page-dot, star, grid, outline, combo, toolbar and swatch styles). The same screens as
//! the OS repo's Lua example `sdk/examples/toolkit.pda`; tests/toolkit.txt checks them
//! against the OS's pictures.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use pda::ctl::{self, style, Kind, Rect};
use pda::{App, Event, Font};

const ID_TABS: u16 = 1;
const ID_SAID: u16 = 2;
const ID_RATE_L: u16 = 10;
const ID_RATE: u16 = 11;
const ID_FRUIT_L: u16 = 12;
const ID_FRUIT: u16 = 13;
const ID_SIGN: u16 = 14;
const ID_SAVE: u16 = 15;
const ID_ERASE: u16 = 16;
const ID_GAUGE: u16 = 20;
const ID_SPEED: u16 = 21;
const ID_PREV: u16 = 22;
const ID_DOTS: u16 = 23;
const ID_NEXT: u16 = 24;
const ID_SWATCH: u16 = 25;
const ID_TOOLS: u16 = 26;
const ID_GRID: u16 = 30;
const ID_TREE: u16 = 31;

const FRUIT: [&str; 5] = ["Apples", "Pears", "Plums", "Figs", "Quinces"];
const TOOLS: [&str; 5] = ["plus", "minus", "trash", "star", "gear"];
const COLOURS: [&str; 8] = [
    "black", "blue", "green", "cyan", "red", "magenta", "yellow", "white",
];
const APPS: [&str; 10] = [
    "mail\tMail",
    "calendar\tDates",
    "person\tPeople",
    "note\tMemos",
    "clock\tClock",
    "gear\tSetup",
    "star\tFaves",
    "folder\tFiles",
    "flag\tTasks",
    "home\tHome",
];
const TREE: [&str; 9] = [
    "Garden",
    "  Vegetables",
    "    Beans",
    "    Kale",
    "  Fruit",
    "    Apples",
    "Kitchen",
    "  Shelves",
    "  Paint",
];
/// The ink pad's inside: 224 x 80 less its frame.
const INK_W: i32 = 222;
const INK_H: i32 = 78;

struct Toolkit {
    rate: i32,
    fruit: String,
    speed: i32,
    page: i32,
    colour: i32,
    ink: Option<Vec<u8>>,
    shown: Vec<u16>,
}

fn add(shown: &mut Vec<u16>, id: u16, kind: Kind, r: Rect, text: &str, s: u32) {
    let r = if r.w < 0 {
        Rect::new(
            r.x,
            r.y,
            pda::text_width(Font::Std, text) + 1,
            Font::Std.height(),
        )
    } else {
        r
    };
    let _ = ctl::add(id, kind, r, text, 0);
    if s != 0 {
        let _ = ctl::set_style(id, s);
    }
    shown.push(id);
}

fn ranged(
    shown: &mut Vec<u16>,
    id: u16,
    kind: Kind,
    r: Rect,
    rng: (i32, i32, i32),
    v: i32,
    s: u32,
) {
    add(shown, id, kind, r, "", s);
    let _ = ctl::set_range(id, rng.0, rng.1, rng.2);
    let _ = ctl::set_value(id, v);
}

impl Toolkit {
    fn said(&self, s: &str) {
        let _ = ctl::set_text(ID_SAID, s);
        ctl::draw(ID_SAID);
    }

    fn input(&mut self) {
        let sh = &mut self.shown;
        add(
            sh,
            ID_RATE_L,
            Kind::Label,
            Rect::new(8, 44, -1, -1),
            "Rating:",
            0,
        );
        let r = Rect::new(70, 41, 120, 18);
        ranged(
            sh,
            ID_RATE,
            Kind::Slider,
            r,
            (0, 5, 1),
            self.rate,
            style::SLIDER_STARS,
        );
        add(
            sh,
            ID_FRUIT_L,
            Kind::Label,
            Rect::new(8, 68, -1, -1),
            "Fruit:",
            0,
        );
        let _ = ctl::field(ID_FRUIT, Rect::new(70, 65, 150, 18), 21, &self.fruit, 0);
        let _ = ctl::set_style(ID_FRUIT, style::FIELD_COMBO);
        let _ = ctl::set_items(ID_FRUIT, &FRUIT);
        sh.push(ID_FRUIT);
        add(
            sh,
            ID_SIGN,
            Kind::Sketch,
            Rect::new(8, 90, 224, 80),
            "",
            style::SKETCH_SIGN,
        );
        add(
            sh,
            ID_SAVE,
            Kind::Button,
            Rect::new(8, 178, 60, 22),
            "Save",
            0,
        );
        let r = Rect::new(120, 178, 112, 22);
        add(
            sh,
            ID_ERASE,
            Kind::Button,
            r,
            "Hold to clear",
            style::BUTTON_HOLD,
        );
        if let Some(ink) = &self.ink {
            let _ = ctl::set_bitmap(ID_SIGN, INK_W, INK_H, ink);
        }
    }

    fn show(&mut self) {
        let sh = &mut self.shown;
        let r = Rect::new(8, 40, 110, 72);
        ranged(
            sh,
            ID_GAUGE,
            Kind::Progress,
            r,
            (0, 100, 1),
            self.speed,
            style::PROGRESS_GAUGE,
        );
        let r = Rect::new(126, 70, 106, 15);
        ranged(sh, ID_SPEED, Kind::Slider, r, (0, 100, 5), self.speed, 0);
        let r = Rect::new(70, 118, 16, 14);
        add(sh, ID_PREV, Kind::Repeat, r, "", style::REPEAT_LEFT);
        let r = Rect::new(90, 120, 60, 10);
        ranged(
            sh,
            ID_DOTS,
            Kind::Progress,
            r,
            (1, 5, 1),
            self.page,
            style::PROGRESS_DOTS,
        );
        let r = Rect::new(154, 118, 16, 14);
        add(sh, ID_NEXT, Kind::Repeat, r, "", style::REPEAT_RIGHT);
        add(
            sh,
            ID_SWATCH,
            Kind::Tabs,
            Rect::new(8, 142, 224, 26),
            "",
            style::TABS_SWATCH,
        );
        let _ = ctl::set_value(ID_SWATCH, self.colour);
        add(sh, ID_TOOLS, Kind::Tabs, Rect::new(8, 176, 224, 24), "", 0);
        let _ = ctl::set_items(ID_TOOLS, &TOOLS);
        let _ = ctl::set_style(ID_TOOLS, style::TABS_TOOLBAR);
    }

    fn lists(&mut self) {
        let sh = &mut self.shown;
        add(
            sh,
            ID_GRID,
            Kind::List,
            Rect::new(4, 40, 232, 98),
            "",
            style::LIST_GRID,
        );
        let _ = ctl::set_items(ID_GRID, &APPS);
        add(
            sh,
            ID_TREE,
            Kind::List,
            Rect::new(4, 142, 232, 74),
            "",
            style::LIST_OUTLINE,
        );
        let _ = ctl::set_items(ID_TREE, &TREE);
    }

    fn open_tab(&mut self, t: i32) {
        for id in core::mem::take(&mut self.shown) {
            match id {
                ID_FRUIT => self.fruit = ctl::field_text(id),
                ID_SIGN => self.ink = ctl::sketch_bits(id).ok(),
                _ => {}
            }
            let _ = ctl::remove(id);
        }
        pda::fill_rect(0, 37, 240, 180, pda::Color::BG);
        match t {
            0 => self.input(),
            1 => self.show(),
            _ => self.lists(),
        }
        pda::form_draw();
    }

    fn page(&mut self, d: i32) {
        self.page = (self.page + d).clamp(1, 5);
        let _ = ctl::set_value(ID_DOTS, self.page);
        ctl::draw(ID_DOTS);
        self.said(&format!("Page {} of 5.", self.page));
    }

    fn control(&mut self, id: u16, value: i32) {
        match id {
            ID_TABS => self.open_tab(value),
            ID_RATE => {
                self.rate = value;
                if value == 0 {
                    self.said("No stars.");
                } else {
                    self.said(&format!("Rated {value} of 5."));
                }
            }
            ID_FRUIT => self.said(&format!("Fruit: {}", ctl::field_text(ID_FRUIT))),
            ID_SIGN => self.said("Signed."),
            ID_SAVE => {
                let ok = ctl::sketch_bits(ID_SIGN)
                    .and_then(|b| pda::fs::save_png("signature.png", INK_W, INK_H, &b))
                    .is_ok();
                self.said(if ok {
                    "Saved signature.png."
                } else {
                    "Not saved."
                });
            }
            ID_ERASE => {
                let _ = ctl::clear_sketch(ID_SIGN);
                ctl::draw(ID_SIGN);
                self.ink = None;
                self.said("Cleared.");
            }
            ID_SPEED => {
                self.speed = value;
                let _ = ctl::set_value(ID_GAUGE, value);
                ctl::draw(ID_GAUGE);
            }
            ID_PREV => self.page(-1),
            ID_NEXT => self.page(1),
            ID_SWATCH => {
                self.colour = value;
                let name = COLOURS.get(value as usize).copied().unwrap_or("?");
                self.said(&format!("Colour {value}: {name}."));
            }
            ID_TOOLS => {
                let t = TOOLS.get(value as usize).copied().unwrap_or("?");
                self.said(&format!("Tool: {t}."));
            }
            ID_GRID => {
                let label = APPS.get(value as usize).and_then(|s| s.split('\t').nth(1));
                self.said(&format!("Open {}.", label.unwrap_or("?")));
            }
            ID_TREE => {
                let t = TREE.get(value as usize).map_or("?", |s| s.trim_start());
                self.said(&format!("Chose {t}."));
            }
            _ => {}
        }
    }
}

impl App for Toolkit {
    fn start() -> Self {
        pda::title("Toolkit");
        let _ = ctl::add(ID_TABS, Kind::Tabs, Rect::new(4, 18, 232, 18), "", 0);
        let _ = ctl::set_items(ID_TABS, &["Input", "Show", "Lists"]);
        let _ = ctl::add(
            ID_SAID,
            Kind::Label,
            Rect::new(4, 218, 232, 18),
            "Tap a control.",
            0,
        );
        let _ = ctl::set_style(ID_SAID, style::LABEL_REVERSED);
        let mut t = Toolkit {
            rate: 3,
            fruit: String::from("Plums"),
            speed: 60,
            page: 1,
            colour: 4,
            ink: None,
            shown: Vec::new(),
        };
        t.input();
        t
    }

    fn event(&mut self, e: &Event) {
        if let Event::Control { id, value, .. } = *e {
            self.control(id, value);
        }
    }
}

pda::app!(Toolkit);
