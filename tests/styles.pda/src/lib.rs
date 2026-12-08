//! Styles: a test app for control styles and dialogs (revision 8: `ctl::set_style`,
//! `ctl::set_checked`, `pda::dialog`). The same screens as the OS repo's Lua example
//! `sdk/examples/styles.pda`; tests/styles.txt checks them against the OS's pictures.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use pda::ctl::{self, flags, style, Kind, Rect};
use pda::dialog::{self, Input};
use pda::{App, Event, Font};

const ID_TABS: u16 = 1;
const ID_SAID: u16 = 2;
const ID_OK: u16 = 10;
const ID_SQUARE: u16 = 11;
const ID_SMALL: u16 = 12;
const ID_SUN: u16 = 13;
const ID_DAY: u16 = 14;
const ID_WEEK: u16 = 15;
const ID_MONTH: u16 = 16;
const ID_S: u16 = 17;
const ID_M: u16 = 18;
const ID_L: u16 = 19;
const ID_WIFI: u16 = 20;
const ID_SOUND: u16 = 21;
const ID_UP: u16 = 22;
const ID_DOWN: u16 = 23;
const ID_LEFT: u16 = 24;
const ID_RIGHT: u16 = 25;
const ID_POS: u16 = 26;
const ID_HEAD: u16 = 30;
const ID_NAME_L: u16 = 31;
const ID_NAME: u16 = 32;
const ID_PASS_L: u16 = 33;
const ID_PASS: u16 = 34;
const ID_AGE_L: u16 = 35;
const ID_AGE: u16 = 36;
const ID_SHOP: u16 = 37;
const ID_WEEKS: u16 = 38;
const ID_VOL: u16 = 40;
const ID_TICKS: u16 = 41;
const ID_VALUE: u16 = 42;
const ID_SEG: u16 = 43;
const ID_CHOMP: u16 = 44;
const ID_PLAIN: u16 = 45;
const ID_CHOMP_L: u16 = 46;
const ID_ABOUT: u16 = 50;
const ID_PROMPT: u16 = 51;
const ID_SECRET: u16 = 52;
const ID_NUMBER: u16 = 53;
const ID_CHOOSE: u16 = 54;
const ID_WORK: u16 = 55;
const ID_STATUS: u16 = 56;

const SUN: [u8; 32] = [
    0x01, 0x80, 0x21, 0x84, 0x10, 0x08, 0x03, 0xC0, 0x0F, 0xF0, 0x0F, 0xF0, 0x1F, 0xF8, 0xDF, 0xFB,
    0xDF, 0xFB, 0x1F, 0xF8, 0x0F, 0xF0, 0x0F, 0xF0, 0x03, 0xC0, 0x10, 0x08, 0x21, 0x84, 0x01, 0x80,
];
const SHOPPING: [&str; 5] = ["Milk", "Bread", "Eggs", "Tea", "Jam"];
const FRUIT: [&str; 9] = [
    "Apples", "Pears", "Plums", "Figs", "Dates", "Quinces", "Medlars", "Sloes", "Damsons",
];
const LEVELS: [u16; 6] = [ID_VOL, ID_TICKS, ID_VALUE, ID_SEG, ID_CHOMP, ID_PLAIN];

/// A form holds at most 32 controls: each tab's are made when it opens, removed when
/// another opens, and what they hold is kept here in between.
struct Styles {
    view: u16,
    size: u16,
    wifi: bool,
    sound: bool,
    x: i32,
    y: i32,
    name: String,
    pass: String,
    age: String,
    got: [bool; 5],
    level: i32,
    shown: Vec<u16>,
    work: Option<u32>,
}

/// A control the Lua app makes with `pda.<kind>{...}`: the same default sizes.
fn add(shown: &mut Vec<u16>, id: u16, kind: Kind, x: i32, y: i32, w: i32, h: i32, text: &str) {
    let fh = Font::Std.height();
    let w = if w >= 0 {
        w
    } else {
        pda::text_width(Font::Std, text)
            + match kind {
                Kind::Label => 1,
                Kind::Check => 20,
                _ => 16,
            }
    };
    let h = if h >= 0 {
        h
    } else {
        fh + if kind == Kind::Label { 0 } else { 4 }
    };
    let _ = ctl::add(id, kind, Rect::new(x, y, w, h), text, 0);
    shown.push(id);
}

fn styled(id: u16, s: u32) {
    let _ = ctl::set_style(id, s);
}

fn ranged(shown: &mut Vec<u16>, id: u16, kind: Kind, r: Rect, step: i32, v: i32, s: u32) {
    let _ = ctl::add(id, kind, r, "", 0);
    let _ = ctl::set_range(id, 0, 100, step);
    let _ = ctl::set_value(id, v);
    styled(id, s);
    shown.push(id);
}

impl Styles {
    fn said(&self, s: &str) {
        let _ = ctl::set_text(ID_SAID, s);
        ctl::draw(ID_SAID);
    }

    fn set_level(&mut self, v: i32) {
        self.level = v;
        for id in LEVELS {
            let _ = ctl::set_value(id, v);
            ctl::draw(id);
        }
    }

    fn buttons(&mut self) {
        let sh = &mut self.shown;
        add(sh, ID_OK, Kind::Button, 8, 46, 40, -1, "OK");
        styled(ID_OK, style::BUTTON_DEFAULT);
        add(sh, ID_SQUARE, Kind::Button, 56, 46, 54, -1, "Square");
        styled(ID_SQUARE, style::BUTTON_SQUARE);
        add(sh, ID_SMALL, Kind::Button, 118, 48, 44, 14, "Small");
        styled(ID_SMALL, style::BUTTON_SMALL);
        add(sh, ID_SUN, Kind::Button, 178, 42, 54, 36, "Sun");
        styled(ID_SUN, style::BUTTON_ICON);
        let _ = ctl::set_bitmap(ID_SUN, 16, 16, &SUN);
        for (i, (id, t)) in [(ID_DAY, "Day"), (ID_WEEK, "Week"), (ID_MONTH, "Month")]
            .into_iter()
            .enumerate()
        {
            add(sh, id, Kind::Push, 8 + i as i32 * 55, 86, 56, -1, t);
            let _ = ctl::set_group(id, 1);
            styled(id, style::PUSH_SEGMENT);
            let _ = ctl::set_value(id, (self.view == id) as i32);
        }
        for (id, x, t) in [
            (ID_S, 8, "Small"),
            (ID_M, 74, "Medium"),
            (ID_L, 154, "Large"),
        ] {
            add(sh, id, Kind::Check, x, 112, -1, -1, t);
            let _ = ctl::set_group(id, 2);
            styled(id, style::CHECK_RADIO);
            let _ = ctl::set_value(id, (self.size == id) as i32);
        }
        for (id, x, t, on) in [
            (ID_WIFI, 8, "Wi-Fi", self.wifi),
            (ID_SOUND, 110, "Sound", self.sound),
        ] {
            // a switch is 10 pixels wider than a box
            add(
                sh,
                id,
                Kind::Check,
                x,
                136,
                pda::text_width(Font::Std, t) + 30,
                -1,
                t,
            );
            styled(id, style::CHECK_SWITCH);
            let _ = ctl::set_value(id, on as i32);
        }
        for (id, x, y, s) in [
            (ID_UP, 30, 162, style::REPEAT_UP),
            (ID_LEFT, 10, 176, style::REPEAT_LEFT),
            (ID_RIGHT, 50, 176, style::REPEAT_RIGHT),
            (ID_DOWN, 30, 190, style::REPEAT_DOWN),
        ] {
            add(sh, id, Kind::Repeat, x, y, 16, 14, "");
            styled(id, s);
        }
        let pos = format!("x {}, y {}", self.x, self.y);
        add(sh, ID_POS, Kind::Label, 80, 176, 100, -1, &pos);
    }

    fn text(&mut self) {
        let sh = &mut self.shown;
        add(sh, ID_HEAD, Kind::Label, 8, 42, 224, -1, "Account");
        styled(ID_HEAD, style::LABEL_HEADING);
        add(sh, ID_NAME_L, Kind::Label, 8, 64, -1, -1, "Name:");
        let _ = ctl::field(ID_NAME, Rect::new(76, 61, 156, 18), 41, &self.name, 0);
        styled(ID_NAME, style::FIELD_BOXED);
        add(sh, ID_PASS_L, Kind::Label, 8, 86, -1, -1, "Password:");
        let _ = ctl::field(
            ID_PASS,
            Rect::new(76, 83, 156, 18),
            31,
            &self.pass,
            flags::PASSWORD,
        );
        styled(ID_PASS, style::FIELD_BOXED);
        add(sh, ID_AGE_L, Kind::Label, 8, 108, -1, -1, "Age:");
        let fh = Font::Std.height() + 4;
        let _ = ctl::field(
            ID_AGE,
            Rect::new(76, 105, 60, fh),
            5,
            &self.age,
            flags::NUMBER,
        );
        sh.extend([ID_NAME, ID_PASS, ID_AGE]);
        add(sh, ID_SHOP, Kind::List, 8, 128, 100, 84, "");
        styled(ID_SHOP, style::LIST_CHECKS);
        let _ = ctl::set_items(ID_SHOP, &SHOPPING);
        add(sh, ID_WEEKS, Kind::List, 116, 128, 116, 84, "");
        styled(ID_WEEKS, style::LIST_COLUMNS);
        let _ = ctl::set_items(
            ID_WEEKS,
            &[
                "Monday\t3",
                "Tuesday\t1",
                "Wednesday\t-",
                "Thursday\t7",
                "Friday\t2",
            ],
        );
        for (i, &on) in self.got.iter().enumerate() {
            if on {
                let _ = ctl::set_checked(ID_SHOP, i as u32, true);
            }
        }
    }

    fn bars(&mut self) {
        let v = self.level;
        let sh = &mut self.shown;
        let vv = style::SLIDER_VERTICAL | style::SLIDER_VALUE;
        ranged(
            sh,
            ID_VOL,
            Kind::Slider,
            Rect::new(8, 44, 24, 150),
            5,
            v,
            vv,
        );
        ranged(
            sh,
            ID_TICKS,
            Kind::Slider,
            Rect::new(44, 44, 188, 15),
            10,
            v,
            style::SLIDER_TICKS,
        );
        ranged(
            sh,
            ID_VALUE,
            Kind::Slider,
            Rect::new(44, 70, 188, 15),
            1,
            v,
            style::SLIDER_VALUE,
        );
        ranged(
            sh,
            ID_SEG,
            Kind::Progress,
            Rect::new(44, 100, 188, 12),
            1,
            v,
            style::PROGRESS_SEGMENT,
        );
        let ch = Font::Std.height() + 3;
        ranged(
            sh,
            ID_CHOMP,
            Kind::Progress,
            Rect::new(44, 122, 188, ch),
            1,
            v,
            style::PROGRESS_CHOMP,
        );
        ranged(
            sh,
            ID_PLAIN,
            Kind::Progress,
            Rect::new(44, 146, 188, 10),
            1,
            v,
            0,
        );
        add(
            sh,
            ID_CHOMP_L,
            Kind::Label,
            44,
            164,
            188,
            50,
            "One value drives every bar. Drag a slider to watch the dots go.",
        );
        styled(ID_CHOMP_L, style::LABEL_WRAP);
    }

    fn dialogs(&mut self) {
        let sh = &mut self.shown;
        add(
            sh,
            ID_ABOUT,
            Kind::Label,
            8,
            42,
            224,
            34,
            "Each button opens a dialog. The answer shows on the bar below.",
        );
        styled(ID_ABOUT, style::LABEL_WRAP);
        for (id, x, y, t) in [
            (ID_PROMPT, 8, 78, "Prompt..."),
            (ID_SECRET, 124, 78, "Password..."),
            (ID_NUMBER, 8, 104, "Number..."),
            (ID_CHOOSE, 124, 104, "Choose..."),
            (ID_WORK, 8, 130, "Progress..."),
            (ID_STATUS, 124, 130, "Status"),
        ] {
            add(sh, id, Kind::Button, x, y, 108, -1, t);
        }
    }

    fn open_tab(&mut self, t: i32) {
        for id in core::mem::take(&mut self.shown) {
            match id {
                ID_NAME => self.name = ctl::field_text(id),
                ID_PASS => self.pass = ctl::field_text(id),
                ID_AGE => self.age = ctl::field_text(id),
                _ => {}
            }
            let _ = ctl::remove(id);
        }
        pda::fill_rect(0, 37, 240, 180, pda::Color::BG);
        match t {
            0 => self.buttons(),
            1 => self.text(),
            2 => self.bars(),
            _ => self.dialogs(),
        }
        pda::form_draw();
    }

    fn nudge(&mut self, dx: i32, dy: i32) {
        self.x += dx;
        self.y += dy;
        let _ = ctl::set_text(ID_POS, &format!("x {}, y {}", self.x, self.y));
        ctl::draw(ID_POS);
    }

    fn control(&mut self, id: u16, value: i32) {
        match id {
            ID_TABS => self.open_tab(value),
            ID_UP => self.nudge(0, -1),
            ID_DOWN => self.nudge(0, 1),
            ID_LEFT => self.nudge(-1, 0),
            ID_RIGHT => self.nudge(1, 0),
            ID_OK => self.said("OK pressed."),
            ID_SQUARE => self.said("Square pressed."),
            ID_SMALL => self.said("Small pressed."),
            ID_SUN => self.said("Sun pressed."),
            ID_DAY | ID_WEEK | ID_MONTH => {
                self.view = id;
                let w = [(ID_DAY, "day"), (ID_WEEK, "week"), (ID_MONTH, "month")];
                let n = w.iter().find(|p| p.0 == id).map_or("", |p| p.1);
                self.said(&format!("Show a {n}."));
            }
            ID_S | ID_M | ID_L => {
                self.size = id;
                let w = [(ID_S, "small"), (ID_M, "medium"), (ID_L, "large")];
                let n = w.iter().find(|p| p.0 == id).map_or("", |p| p.1);
                self.said(&format!("Size: {n}."));
            }
            ID_WIFI | ID_SOUND => {
                let on = value != 0;
                if id == ID_WIFI {
                    self.wifi = on;
                } else {
                    self.sound = on;
                }
                let what = if id == ID_WIFI { "Wi-Fi" } else { "Sound" };
                self.said(&format!("{what} {}.", if on { "on" } else { "off" }));
            }
            ID_SHOP => {
                let mut got = Vec::new();
                for (i, item) in SHOPPING.iter().enumerate() {
                    self.got[i] = ctl::checked(ID_SHOP, i as u32).unwrap_or(false);
                    if self.got[i] {
                        got.push(*item);
                    }
                }
                if got.is_empty() {
                    self.said("Nothing yet.");
                } else {
                    self.said(&format!("Got: {}", got.join(", ")));
                }
            }
            ID_WEEKS => self.said(&format!("Day {}.", value + 1)),
            ID_VOL | ID_TICKS | ID_VALUE => self.set_level(value),
            ID_PROMPT => match dialog::prompt("Rename", "Name:", &self.name, Input::Text, 100) {
                Some(s) => {
                    self.said(&format!("Name: {s}"));
                    self.name = s;
                }
                None => self.said("Cancelled."),
            },
            ID_SECRET => match dialog::prompt("Password", "Password:", "", Input::Password, 63) {
                Some(s) => self.said(&format!("A password of {} letters.", s.len())),
                None => self.said("Cancelled."),
            },
            ID_NUMBER => match dialog::prompt("Age", "Years:", &self.age, Input::Number, 4) {
                Some(s) => {
                    self.said(&format!("Age: {s}"));
                    self.age = s;
                }
                None => self.said("Cancelled."),
            },
            ID_CHOOSE => match dialog::choose("Fruit", &FRUIT, Some(2)) {
                Some(i) => self.said(&format!("Chose {}.", FRUIT[i])),
                None => self.said("Cancelled."),
            },
            ID_WORK => {
                // A job done a step at a time from the timer.
                dialog::progress_open("Counting", "Step 0 of 10");
                self.work = Some(0);
                pda::set_timer(Some(100));
            }
            ID_STATUS => dialog::status(Some("A status line: gone in 3 seconds."), 3000),
            _ => {}
        }
    }

    fn timer(&mut self) {
        let Some(w) = self.work else { return };
        let w = w + 1;
        self.work = Some(w);
        if !dialog::progress_set(w * 10, Some(&format!("Step {w} of 10"))) {
            dialog::progress_close();
            self.said(&format!("Cancelled at step {w}."));
            self.work = None;
            return;
        }
        if w >= 10 {
            dialog::progress_close();
            self.work = None;
            self.said("Done: 10 steps.");
            return;
        }
        pda::set_timer(Some(100));
    }
}

impl App for Styles {
    fn start() -> Self {
        pda::title("Styles");
        let _ = ctl::add(ID_TABS, Kind::Tabs, Rect::new(4, 18, 232, 18), "", 0);
        let _ = ctl::set_items(ID_TABS, &["Buttons", "Text", "Bars", "Dialogs"]);
        let _ = ctl::add(
            ID_SAID,
            Kind::Label,
            Rect::new(4, 218, 232, 18),
            "Tap a control.",
            0,
        );
        styled(ID_SAID, style::LABEL_REVERSED);
        let mut s = Styles {
            view: ID_DAY,
            size: ID_M,
            wifi: true,
            sound: false,
            x: 0,
            y: 0,
            name: String::from("Ada"),
            pass: String::from("secret"),
            age: String::from("36"),
            got: [false, true, false, false, false],
            level: 40,
            shown: Vec::new(),
            work: None,
        };
        s.buttons();
        s
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Control { id, value, .. } => self.control(id, value),
            Event::Timer => self.timer(),
            _ => {}
        }
    }
}

pda::app!(Styles);
