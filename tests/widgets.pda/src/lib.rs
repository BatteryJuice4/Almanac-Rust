//! Widgets: a test app for the controls of revision 9 (charts, a month calendar, keypads,
//! system icons, and the badge, divider, group box, digits, search and details styles).
//! The same screens as the OS repo's Lua example `sdk/examples/widgets.pda`;
//! tests/widgets.txt checks them against the OS's pictures.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::vec::Vec;
use pda::ctl::{self, flags, icon, style, Kind, Rect};
use pda::{App, Event, Font};

const ID_TABS: u16 = 1;
const ID_SAID: u16 = 2;
const ID_LINE: u16 = 10;
const ID_BARS: u16 = 11;
const ID_DOTS: u16 = 12;
const ID_SPARK: u16 = 13;
const ID_SPARK_L: u16 = 14;
const ID_MORE: u16 = 15;
const ID_MONTH: u16 = 20;
const ID_DAY_L: u16 = 21;
const ID_ENTRY: u16 = 30;
const ID_PAD: u16 = 31;
const ID_DIGITS: u16 = 32;
const ID_PHONE: u16 = 33;
const ID_HEX: u16 = 34;
const ID_GROUP: u16 = 40;
const ID_MAIL: u16 = 41;
const ID_MAIL_N: u16 = 42;
const ID_ALARM: u16 = 43;
const ID_ALARM_N: u16 = 44;
const ID_WIFI: u16 = 45;
const ID_DOT: u16 = 46;
const ID_TIME: u16 = 47;
const ID_RULE: u16 = 48;
const ID_FIND: u16 = 49;
const ID_INFO: u16 = 50;
const ID_DOTTED: u16 = 51;

/// Days in December 2026 with something on.
const BUSY: [i32; 6] = [3, 8, 14, 24, 25, 31];
const INFO: [&str; 5] = [
    "Name\tAda Lovelace",
    "Phone\t555-0142",
    "Email\tada@example.org",
    "Born\t10 Dec 1815",
    "Notes\tFirst programmer",
];

struct Widgets {
    temps: Vec<i16>,
    rain: Vec<i16>,
    seed: i32,
    entry: alloc::string::String,
    pad: u16,
    year: i32,
    month: i32,
    day: i32,
    shown: Vec<u16>,
}

/// A control the Lua app makes with `pda.<kind>{...}`: label sizes worked out the same.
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

fn mark_busy() {
    for d in BUSY {
        let _ = ctl::set_checked(ID_MONTH, (d - 1) as u32, true);
    }
}

fn pad_style(id: u16) -> u32 {
    match id {
        ID_PHONE => style::KEYPAD_PHONE,
        ID_HEX => style::KEYPAD_HEX,
        _ => style::KEYPAD_DIGITS,
    }
}

impl Widgets {
    fn said(&self, s: &str) {
        let _ = ctl::set_text(ID_SAID, s);
        ctl::draw(ID_SAID);
    }

    fn charts(&mut self) {
        let sh = &mut self.shown;
        add(sh, ID_LINE, Kind::Chart, Rect::new(8, 42, 108, 70), "", 0);
        add(
            sh,
            ID_BARS,
            Kind::Chart,
            Rect::new(124, 42, 108, 70),
            "",
            style::CHART_BAR,
        );
        add(
            sh,
            ID_DOTS,
            Kind::Chart,
            Rect::new(8, 120, 108, 70),
            "",
            style::CHART_DOTS,
        );
        let _ = ctl::set_range(ID_DOTS, 0, 30, 1);
        add(
            sh,
            ID_SPARK,
            Kind::Chart,
            Rect::new(124, 124, 60, 16),
            "",
            style::CHART_SPARK,
        );
        for id in [ID_LINE, ID_DOTS, ID_SPARK] {
            let _ = ctl::set_data(id, &self.temps);
        }
        let _ = ctl::set_data(ID_BARS, &self.rain);
        let t = format!("{} C", self.temps[self.temps.len() - 1]);
        add(
            sh,
            ID_SPARK_L,
            Kind::Label,
            Rect::new(190, 125, -1, -1),
            &t,
            0,
        );
        let bh = Font::Std.height() + 4;
        add(
            sh,
            ID_MORE,
            Kind::Button,
            Rect::new(124, 170, 108, bh),
            "Next reading",
            0,
        );
    }

    fn month(&mut self) {
        add(
            &mut self.shown,
            ID_MONTH,
            Kind::Month,
            Rect::new(8, 40, 224, 150),
            "",
            0,
        );
        let _ = ctl::set_date(ID_MONTH, self.year, self.month, self.day);
        if self.year == 2026 && self.month == 12 {
            mark_busy();
        }
        let t = "Bold days have events.";
        add(
            &mut self.shown,
            ID_DAY_L,
            Kind::Label,
            Rect::new(8, 196, 224, Font::Std.height()),
            t,
            0,
        );
    }

    fn keypad(&mut self) {
        let _ = ctl::field(ID_ENTRY, Rect::new(8, 44, 224, 18), 21, &self.entry, 0);
        let _ = ctl::set_style(ID_ENTRY, style::FIELD_BOXED);
        self.shown.push(ID_ENTRY);
        let sh = &mut self.shown;
        add(
            sh,
            ID_PAD,
            Kind::Keypad,
            Rect::new(8, 70, 150, 140),
            "",
            pad_style(self.pad),
        );
        let bh = Font::Std.height() + 4;
        for (i, (id, t)) in [(ID_DIGITS, "Digits"), (ID_PHONE, "Phone"), (ID_HEX, "Hex")]
            .into_iter()
            .enumerate()
        {
            add(
                sh,
                id,
                Kind::Push,
                Rect::new(166, 70 + i as i32 * 24, 66, bh),
                t,
                0,
            );
            let _ = ctl::set_group(id, 1);
            let _ = ctl::set_value(id, (self.pad == id) as i32);
        }
        let _ = ctl::focus(ID_ENTRY);
    }

    fn more(&mut self) {
        let sh = &mut self.shown;
        add(
            sh,
            ID_GROUP,
            Kind::Label,
            Rect::new(8, 40, 130, 44),
            "Inbox",
            style::LABEL_GROUP,
        );
        for (id, x, i) in [
            (ID_MAIL, 16, icon::MAIL),
            (ID_ALARM, 62, icon::ALARM),
            (ID_WIFI, 106, icon::WIFI),
        ] {
            add(sh, id, Kind::Icon, Rect::new(x, 58, 16, 16), "", 0);
            let _ = ctl::set_value(id, i);
        }
        add(
            sh,
            ID_MAIL_N,
            Kind::Label,
            Rect::new(34, 56, 20, 12),
            "3",
            style::LABEL_BADGE,
        );
        add(
            sh,
            ID_ALARM_N,
            Kind::Label,
            Rect::new(80, 56, 20, 12),
            "12",
            style::LABEL_BADGE,
        );
        add(
            sh,
            ID_DOT,
            Kind::Label,
            Rect::new(124, 56, 8, 8),
            "",
            style::LABEL_BADGE,
        );
        let _ = ctl::add(
            ID_TIME,
            Kind::Label,
            Rect::new(146, 44, 86, 36),
            "12:45",
            flags::CENTER,
        );
        let _ = ctl::set_style(ID_TIME, style::LABEL_DIGITS);
        sh.push(ID_TIME);
        add(
            sh,
            ID_RULE,
            Kind::Label,
            Rect::new(8, 88, 224, 14),
            "Contact",
            style::LABEL_RULE,
        );
        let _ = ctl::field(ID_FIND, Rect::new(8, 104, 224, 18), 31, "", 0);
        let _ = ctl::set_style(ID_FIND, style::FIELD_SEARCH);
        sh.push(ID_FIND);
        add(
            sh,
            ID_INFO,
            Kind::List,
            Rect::new(8, 126, 224, 80),
            "",
            style::LIST_DETAILS,
        );
        let _ = ctl::set_items(ID_INFO, &INFO);
        add(
            sh,
            ID_DOTTED,
            Kind::Label,
            Rect::new(8, 206, 224, 10),
            "",
            style::LABEL_RULE_DOTTED,
        );
    }

    fn open_tab(&mut self, t: i32) {
        for id in core::mem::take(&mut self.shown) {
            if id == ID_ENTRY {
                self.entry = ctl::field_text(id);
            }
            let _ = ctl::remove(id);
        }
        pda::fill_rect(0, 37, 240, 180, pda::Color::BG);
        match t {
            0 => self.charts(),
            1 => self.month(),
            2 => self.keypad(),
            _ => self.more(),
        }
        pda::form_draw();
    }

    /// The next reading: a made-up number, the same every run (as the Lua app's).
    fn next_reading(&mut self) {
        self.seed = (self.seed * 37 + 11) % 101;
        let t = self.temps[self.temps.len() - 1] + (self.seed % 7 - 3) as i16;
        self.temps.remove(0);
        self.temps.push(t);
        self.rain.remove(0);
        self.rain.push((self.seed % 8) as i16);
        for id in [ID_LINE, ID_DOTS, ID_SPARK] {
            let _ = ctl::set_data(id, &self.temps);
            ctl::draw(id);
        }
        let _ = ctl::set_data(ID_BARS, &self.rain);
        ctl::draw(ID_BARS);
        let _ = ctl::set_text(ID_SPARK_L, &format!("{t} C"));
        ctl::draw(ID_SPARK_L);
        self.said(&format!(
            "Latest: {t} C, rain {} mm.",
            self.rain[self.rain.len() - 1]
        ));
    }

    fn control(&mut self, id: u16, value: i32) {
        match id {
            ID_TABS => self.open_tab(value),
            ID_MORE => self.next_reading(),
            ID_MONTH => {
                let (y, m, d) = ctl::date(ID_MONTH).unwrap_or((2026, 12, 8));
                (self.year, self.month, self.day) = (y, m, d);
                let dec = y == 2026 && m == 12;
                if value == 0 {
                    if dec {
                        mark_busy();
                        ctl::draw(ID_MONTH);
                    }
                    self.said(&format!("{y}-{m:02}"));
                } else {
                    let busy = if dec && BUSY.contains(&d) {
                        ": busy"
                    } else {
                        ""
                    };
                    self.said(&format!("{y}-{m:02}-{d:02}{busy}"));
                }
            }
            ID_DIGITS | ID_PHONE | ID_HEX => {
                self.pad = id;
                let _ = ctl::set_style(ID_PAD, pad_style(id));
                ctl::draw(ID_PAD);
                let _ = ctl::focus(ID_ENTRY);
            }
            ID_ENTRY => self.said(&format!("Typed: {}", ctl::field_text(ID_ENTRY))),
            ID_FIND => {
                let q = ctl::field_text(ID_FIND);
                if q.is_empty() {
                    self.said("Search cleared.");
                } else {
                    self.said(&format!("Search: {q}"));
                }
            }
            _ => {}
        }
    }
}

impl App for Widgets {
    fn start() -> Self {
        pda::title("Widgets");
        let _ = ctl::add(ID_TABS, Kind::Tabs, Rect::new(4, 18, 232, 18), "", 0);
        let _ = ctl::set_items(ID_TABS, &["Charts", "Month", "Keypad", "More"]);
        let _ = ctl::add(
            ID_SAID,
            Kind::Label,
            Rect::new(4, 218, 232, 18),
            "Tap a control.",
            0,
        );
        let _ = ctl::set_style(ID_SAID, style::LABEL_REVERSED);
        let mut w = Widgets {
            temps: Vec::from([12, 14, 13, 17, 19, 18, 21, 20, 16, 15, 18, 22]),
            rain: Vec::from([3, 0, 1, 6, 2, 0, 0, 4]),
            seed: 7,
            entry: alloc::string::String::new(),
            pad: ID_DIGITS,
            year: 2026,
            month: 12,
            day: 8,
            shown: Vec::new(),
        };
        w.charts();
        w
    }

    fn event(&mut self, e: &Event) {
        if let Event::Control { id, value, .. } = *e {
            self.control(id, value);
        }
    }
}

pda::app!(Widgets);
