//! When in Rust: the same screens as the OS repo's Lua example `sdk/examples/when.pda`
//! (revision 40): one moment in every form, and a week from the user's first day.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use pda::time::{self, Form, Order};
use pda::{App, Color, Event, Font};

const FORMS: [(&str, Form); 7] = [
    ("time", Form::Time),
    ("tight", Form::Tight),
    ("hour", Form::Hour),
    ("date", Form::Date),
    ("weekday", Form::Weekday),
    ("long", Form::Long),
    ("day", Form::MonthDay),
];
const DAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];

struct When;

/// Text of the app's own: the order says which comes first.
fn month_day(t: i64) -> String {
    let d = time::datetime(t);
    let month = MONTHS[d.month as usize - 1];
    match time::style().order {
        Order::MonthFirst => format!("{month} {}", d.day),
        _ => format!("{} {month}", d.day),
    }
}

fn draw() {
    let now = time::now();
    pda::fill_rect(0, 20, 240, 220, Color::BG);
    for (i, (name, form)) in FORMS.iter().enumerate() {
        let y = 28 + i as i32 * 18;
        pda::text(Font::Std, 8, y, name, Color::TEXT);
        pda::text(Font::Bold, 80, y, &time::format(*form, now), Color::TEXT);
    }
    pda::text(Font::Std, 8, 166, "in full", Color::TEXT);
    pda::text(Font::Bold, 80, 166, &month_day(now), Color::TEXT);
    let (today, first) = (time::datetime(now).weekday, time::style().week_start);
    for i in 0..7 {
        let day = (first + i) % 7;
        let (x, s) = (18 + i as i32 * 30, DAYS[day as usize]);
        if day == today {
            pda::round_rect(x - 4, 202, pda::text_width(Font::Bold, s) + 8, 18, 4, Color::ACCENT);
        }
        pda::text(Font::Bold, x, 204, s, Color::TEXT);
    }
}

impl App for When {
    fn start() -> Self {
        pda::title("When");
        draw();
        pda::set_timer(Some(60_000));
        When
    }

    fn event(&mut self, e: &Event) {
        match e {
            Event::Redraw => draw(),
            Event::Timer => {
                draw();
                pda::set_timer(Some(60_000));
            }
            _ => {}
        }
    }
}

pda::app!(When);
