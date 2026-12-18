//! Day Plan in Rust: the OS's Lua Day Plan example (`sdk/examples/dayplan.pda`, pda.h revision
//! 56), drawing the same pictures. A day's timeline ([`timeline`], [`Event::Timeline`]): tap an
//! empty time to add an item, tap an item to choose it, drag it to another time or its bottom
//! edge to another end (Lunch is fixed); Delete takes out the chosen item.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, Kind, Rect};
use pda::time::{self, Form};
use pda::timeline::{self, What, FIXED, MARK, MOVE, NOW};
use pda::{text_width, App, Event, Font};

const DAY: u16 = 1;
const DELETE: u16 = 2;
const SAID: u16 = 3;
const LAST_HOUR: i32 = 21;

struct DayPlan;

fn said(text: &str) {
    let _ = ctl::set_text(SAID, text);
    ctl::draw(SAID);
}

/// "9:30 am" or "09:30", the user's way.
fn at(minutes: i32) -> alloc::string::String {
    time::format(Form::Time, minutes as i64 * 60)
}

impl App for DayPlan {
    fn start() -> Self {
        pda::title("Day Plan");
        let _ = timeline::add(DAY, Rect::new(0, 16, 240, 176), 7, LAST_HOUR, 15, NOW | MOVE);
        let _ = timeline::add_item(DAY, 9 * 60, 9 * 60 + 15, "Standup", 0);
        let _ = timeline::add_item(DAY, 9 * 60 + 30, 11 * 60, "Write report", MARK);
        let _ = timeline::add_item(DAY, 10 * 60, 10 * 60 + 30, "Call Sam", 0);
        let _ = timeline::add_item(DAY, 12 * 60, 13 * 60, "Lunch", FIXED);
        let _ = timeline::scroll(DAY, 8 * 60 + 30);
        let text = "Delete";
        let r = Rect::new(4, 198, text_width(Font::Std, text) + 16, Font::Std.height() + 4);
        let _ = ctl::add(DELETE, Kind::Button, r, text, 0);
        let r = Rect::new(4, 222, 232, Font::Std.height());
        let _ = ctl::add(SAID, Kind::Label, r, "Tap a time to add an item.", 0);
        DayPlan
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Timeline { id: DAY, item: None, minute, .. } => {
                let n = timeline::count(DAY).unwrap_or(0);
                if (n as usize) < timeline::MAX_ITEMS {
                    let to = (minute + 60).min(LAST_HOUR * 60);
                    let title = format!("New item {}", n + 1);
                    if let Ok(i) = timeline::add_item(DAY, minute, to, &title, 0) {
                        let _ = timeline::choose(DAY, Some(i));
                    }
                    said(&format!("Added at {}.", at(minute)));
                }
            }
            Event::Timeline { id: DAY, item: Some(i), what, .. } => {
                if let Ok(it) = timeline::item(DAY, i) {
                    match what {
                        What::Moved => said(&format!("{} moved to {}.", it.title, at(it.start))),
                        What::Resized => {
                            said(&format!("{} now ends at {}.", it.title, at(it.end)))
                        }
                        _ => said(&format!("{}, {} to {}", it.title, at(it.start), at(it.end))),
                    }
                }
            }
            Event::Control { id: DELETE, .. } => match timeline::chosen(DAY) {
                Ok(Some(i)) => {
                    let title = timeline::item(DAY, i).map(|it| it.title).unwrap_or_default();
                    let _ = timeline::remove(DAY, i);
                    said(&format!("{title} deleted."));
                }
                _ => said("Choose an item first."),
            },
            _ => {}
        }
    }
}

pda::app!(DayPlan);
