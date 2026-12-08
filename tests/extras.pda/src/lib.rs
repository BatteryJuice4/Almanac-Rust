//! Extras: a test app for revision 13 (list icons, a button popup, a suggesting field,
//! segmented and bottom tabs, inline / page / wheel steppers, a meter, a busy bar, heart
//! and dot ratings, labels cut short, a text view, an arrow scroll bar and
//! `pda::dialog::prompt_number`). The same screens as the OS repo's Lua example
//! `sdk/examples/extras.pda`; tests/extras.txt checks them against the OS's pictures.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, style, Kind, Rect};
use pda::{App, Event, Font};

const ID_TABS: u16 = 1;
const ID_SAID: u16 = 2;
const ID_INBOX: u16 = 10;
const ID_SORT_L: u16 = 11;
const ID_SORT: u16 = 12;
const ID_TOWN_L: u16 = 13;
const ID_TOWN: u16 = 14;
const ID_VIEW: u16 = 15;
const ID_COPIES_L: u16 = 20;
const ID_COPIES: u16 = 21;
const ID_PAGE_L: u16 = 22;
const ID_PAGE: u16 = 23;
const ID_MINUTE: u16 = 24;
const ID_METER: u16 = 25;
const ID_LEVEL: u16 = 26;
const ID_BUSY: u16 = 27;
const ID_STEP: u16 = 28;
const ID_LOVE: u16 = 29;
const ID_DOTS: u16 = 30;
const ID_PATH: u16 = 40;
const ID_WRAP: u16 = 41;
const ID_READ: u16 = 42;
const ID_ITEM: u16 = 43;
const ID_ARROWS: u16 = 44;
const ID_NUMBER: u16 = 45;

const INBOX: [&str; 5] = [
    "mail\tInbox\t12",
    "flag\tFlagged\t3",
    "note\tDrafts\t1",
    "folder\tArchive\t240",
    "trash\tBin\t0",
];
const SORT: [&str; 3] = ["By name", "By date", "By size"];
const TOWNS: [&str; 10] = [
    "Aberdeen",
    "Abingdon",
    "Bath",
    "Bristol",
    "Cambridge",
    "Canterbury",
    "Durham",
    "Exeter",
    "Oxford",
    "York",
];
const VIEWS: [&str; 3] = ["Day", "Week", "Month"];
const STORY: &str = "The hedgerow runs the length of the lane, hawthorn and hazel woven \
together over many years. In spring it fills with blossom; by autumn there are sloes, hips \
and haws, and the birds come for them all winter.\n\nA hedge like this is laid every few \
years: the stems are cut almost through, bent over and woven between stakes, so that it \
grows thick from the bottom again. Tap the arrows or drag the bar to read on.";

struct Extras {
    busy: i32,
    copies: i32,
}

/// A control on tab `tab` (from 1, as in the Lua example) of the tab row.
fn on(id: u16, tab: u32) {
    let _ = ctl::set_tab(id, ID_TABS, Some(tab - 1));
}

/// A label; `w` < 0: as wide as its text, `h` < 0: one line.
fn label(id: u16, tab: u32, x: i32, y: i32, w: i32, h: i32, text: &str, s: u32) {
    let w = if w < 0 {
        pda::text_width(Font::Std, text) + 1
    } else {
        w
    };
    let h = if h < 0 { Font::Std.height() } else { h };
    let _ = ctl::add(id, Kind::Label, Rect::new(x, y, w, h), text, 0);
    if s != 0 {
        let _ = ctl::set_style(id, s);
    }
    on(id, tab);
}

/// A control with a range, as Lua's `min`, `max`, `step` and `value`.
fn ranged(id: u16, tab: u32, kind: Kind, r: Rect, rng: (i32, i32, i32), v: i32, s: u32) {
    let _ = ctl::add(id, kind, r, "", 0);
    if s != 0 {
        let _ = ctl::set_style(id, s);
    }
    let _ = ctl::set_range(id, rng.0, rng.1, rng.2);
    let _ = ctl::set_value(id, v);
    on(id, tab);
}

fn button(id: u16, tab: u32, r: Rect, text: &str) {
    let _ = ctl::add(id, Kind::Button, r, text, 0);
    on(id, tab);
}

impl Extras {
    fn said(&self, s: &str) {
        let _ = ctl::set_text(ID_SAID, s);
        ctl::draw(ID_SAID);
    }

    fn choose_tab(&self) {
        let _ = ctl::add(ID_INBOX, Kind::List, Rect::new(4, 40, 232, 92), "", 0);
        let _ = ctl::set_style(ID_INBOX, style::LIST_ICONS | style::LIST_COLUMNS);
        let _ = ctl::set_items(ID_INBOX, &INBOX);
        on(ID_INBOX, 1);
        label(ID_SORT_L, 1, 8, 141, -1, -1, "Sort:", 0);
        let _ = ctl::add(ID_SORT, Kind::Popup, Rect::new(60, 138, 110, 18), "", 0);
        let _ = ctl::set_style(ID_SORT, style::POPUP_BUTTON);
        let _ = ctl::set_items(ID_SORT, &SORT);
        let _ = ctl::set_value(ID_SORT, 1);
        on(ID_SORT, 1);
        label(ID_TOWN_L, 1, 8, 165, -1, -1, "Town:", 0);
        let _ = ctl::field(ID_TOWN, Rect::new(60, 162, 172, 18), 31, "", 0);
        let _ = ctl::set_style(ID_TOWN, style::FIELD_SUGGEST);
        let _ = ctl::set_items(ID_TOWN, &TOWNS);
        on(ID_TOWN, 1);
        let _ = ctl::add(ID_VIEW, Kind::Tabs, Rect::new(4, 192, 232, 18), "", 0);
        let _ = ctl::set_style(ID_VIEW, style::TABS_BOTTOM);
        let _ = ctl::set_items(ID_VIEW, &VIEWS);
        on(ID_VIEW, 1);
    }

    fn numbers_tab(&self) {
        label(ID_COPIES_L, 2, 8, 45, -1, -1, "Copies:", 0);
        let r = Rect::new(64, 42, 90, 20);
        let s = style::STEPPER_INLINE;
        ranged(ID_COPIES, 2, Kind::Stepper, r, (1, 9, 1), self.copies, s);
        label(ID_PAGE_L, 2, 8, 71, -1, -1, "Page:", 0);
        let r = Rect::new(64, 68, 110, 20);
        ranged(
            ID_PAGE,
            2,
            Kind::Stepper,
            r,
            (1, 5, 1),
            2,
            style::STEPPER_PAGES,
        );
        let r = Rect::new(186, 40, 46, 54);
        ranged(
            ID_MINUTE,
            2,
            Kind::Stepper,
            r,
            (0, 59, 5),
            30,
            style::STEPPER_WHEEL,
        );
        let r = Rect::new(8, 98, 22, 90);
        ranged(
            ID_METER,
            2,
            Kind::Progress,
            r,
            (0, 100, 1),
            70,
            style::PROGRESS_METER,
        );
        let r = Rect::new(40, 104, 120, 15);
        ranged(ID_LEVEL, 2, Kind::Slider, r, (0, 100, 5), 70, 0);
        let r = Rect::new(40, 130, 120, 12);
        ranged(
            ID_BUSY,
            2,
            Kind::Progress,
            r,
            (0, 100, 1),
            0,
            style::PROGRESS_BUSY,
        );
        button(ID_STEP, 2, Rect::new(168, 126, 64, 20), "Work");
        let r = Rect::new(40, 152, 120, 18);
        ranged(
            ID_LOVE,
            2,
            Kind::Slider,
            r,
            (0, 5, 1),
            3,
            style::SLIDER_HEARTS,
        );
        let r = Rect::new(40, 176, 120, 14);
        ranged(
            ID_DOTS,
            2,
            Kind::Slider,
            r,
            (0, 5, 1),
            2,
            style::SLIDER_ROUND,
        );
    }

    fn text_tab(&self) {
        let path = "/sd/PDA/books/A Long Book About Laying Hedges.txt";
        label(ID_PATH, 3, 8, 38, 224, -1, path, style::LABEL_MIDDLE);
        let wrap = "A wrapped label with more to say than fits ends in three dots.";
        label(ID_WRAP, 3, 8, 55, 150, 32, wrap, style::LABEL_WRAP);
        let _ = ctl::field(ID_READ, Rect::new(8, 88, 224, 82), 601, STORY, 0);
        let _ = ctl::set_style(ID_READ, style::FIELD_VIEW);
        on(ID_READ, 3);
        label(ID_ITEM, 3, 8, 182, -1, -1, "Item 3 of 10", 0);
        let r = Rect::new(96, 176, 12, 26);
        ranged(
            ID_ARROWS,
            3,
            Kind::Scroll,
            r,
            (1, 10, 1),
            3,
            style::SCROLL_ARROWS,
        );
        button(ID_NUMBER, 3, Rect::new(132, 180, 100, 20), "Copies...");
    }

    fn copies_said(&self, n: i32) {
        self.said(&format!("{n} {}", if n == 1 { "copy." } else { "copies." }));
    }

    fn control(&mut self, id: u16, value: i32) {
        let item = |a: &[&'static str], v: i32| a.get(v as usize).copied().unwrap_or("?");
        match id {
            ID_INBOX => {
                let name = item(&INBOX, value).split('\t').nth(1).unwrap_or("?");
                self.said(&format!("Open {name}."));
            }
            ID_SORT => {
                let s = item(&SORT, value).to_lowercase();
                self.said(&format!("Sorted {s}."));
            }
            ID_TOWN => self.said(&format!("Town: {}", ctl::field_text(ID_TOWN))),
            ID_VIEW => self.said(&format!("{} view.", item(&VIEWS, value))),
            ID_COPIES => {
                self.copies = value;
                self.copies_said(value);
            }
            ID_PAGE => self.said(&format!("Page {value} of 5.")),
            ID_MINUTE => self.said(&format!("At :{value:02}.")),
            ID_LEVEL => {
                let _ = ctl::set_value(ID_METER, value);
                ctl::draw(ID_METER);
            }
            ID_STEP => {
                self.busy += 1;
                let _ = ctl::set_value(ID_BUSY, self.busy); // each new value: a step on
                ctl::draw(ID_BUSY);
                let s = if self.busy == 1 { "step." } else { "steps." };
                self.said(&format!("Worked {} {s}", self.busy));
            }
            ID_LOVE => self.said(&format!("Loved {value} of 5.")),
            ID_DOTS => self.said(&format!("Dots: {value} of 5.")),
            ID_ARROWS => {
                let _ = ctl::set_text(ID_ITEM, &format!("Item {value} of 10"));
                ctl::draw(ID_ITEM);
            }
            ID_NUMBER => {
                match pda::dialog::prompt_number("Copies", "How many:", self.copies, 1, 99) {
                    Some(n) => {
                        self.copies = n.min(9);
                        let _ = ctl::set_value(ID_COPIES, self.copies);
                        ctl::draw(ID_COPIES);
                        self.copies_said(n);
                    }
                    None => self.said("Cancelled."),
                }
            }
            _ => {}
        }
    }
}

impl App for Extras {
    fn start() -> Self {
        pda::title("Extras");
        let _ = ctl::add(ID_TABS, Kind::Tabs, Rect::new(4, 19, 232, 17), "", 0);
        let _ = ctl::set_style(ID_TABS, style::TABS_SEGMENT);
        let _ = ctl::set_items(ID_TABS, &["Choose", "Numbers", "Text"]);
        let e = Extras { busy: 0, copies: 2 };
        e.choose_tab();
        e.numbers_tab();
        e.text_tab();
        let r = Rect::new(4, 218, 232, 18);
        let _ = ctl::add(ID_SAID, Kind::Label, r, "Tap a control.", 0);
        let _ = ctl::set_style(ID_SAID, style::LABEL_REVERSED);
        e
    }

    fn event(&mut self, e: &Event) {
        if let Event::Control { id, value, .. } = *e {
            self.control(id, value);
        }
    }
}

pda::app!(Extras);
