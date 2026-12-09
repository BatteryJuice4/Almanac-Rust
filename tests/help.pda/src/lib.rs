//! Help Pages: a test app for revision 22 (styled text views, links, the find bar). The
//! same screens as the OS repo's Lua example `sdk/examples/help.pda`; tests/help.txt
//! checks them against the OS's pictures.
#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use pda::ctl::{self, Kind, Rect};
use pda::{App, Event, Font};

const VIEW: u16 = 1;
const BACK: u16 = 2;
const HOME: u16 = 3;
const M_FIND: u16 = 1;
const M_ABOUT: u16 = 2;

const PAGES: [(&str, &str); 4] = [
    (
        "home",
        "# Help Pages
This is a **styled text view**. Tap a link to follow it, drag the text to scroll, and use
Options > Find to look for a word.
## Topics
- [Writing text](writing)
- [The silkscreen buttons](buttons)
- [Keeping the battery going](battery)
---
> Links can go anywhere the app likes: here they name other pages.",
    ),
    (
        "writing",
        "# Writing text
Write letters in the box under the screen, one stroke each.
1. Letters go on the left half of the box.
2. Numbers go on the right half.
3. A dot before a stroke makes a capital.

Tap **Keyboard** in the Edit menu for keys instead. Back to [the start](home).",
    ),
    (
        "buttons",
        "# The silkscreen buttons
- **Home** shows the apps.
- **Menu** opens the menus of the app you are in.
- **Calc** opens the calculator; **Find** looks through your notes and contacts.
Holding a button does nothing more; a tap is enough. See also [Writing text](writing).",
    ),
    (
        "battery",
        "# Keeping the battery going
The screen keeps its picture without power, so the device sleeps between taps. A charge
lasts **weeks**, not hours.
## Saving more
- Turn Wi-Fi and Bluetooth off when you are not using them.
- Keep the front light low.
- Set Auto-off to one minute.
## When it runs low
A battery warning shows at 10%. Your notes are safe: they are on the card, not in memory.
Back to [the start](home).",
    ),
];

fn page(name: &str) -> Option<(&'static str, &'static str)> {
    PAGES.iter().copied().find(|(n, _)| *n == name)
}

struct Help {
    history: Vec<&'static str>,
    page: &'static str,
}

impl Help {
    fn show(&mut self, name: &'static str) {
        self.page = name;
        let _ = ctl::set_long_text(VIEW, page(name).map(|p| p.1).unwrap_or(""));
        let _ = ctl::show(BACK, !self.history.is_empty());
        pda::form_draw();
    }
}

fn button(id: u16, x: i32, y: i32, text: &str) {
    let w = pda::text_width(Font::Std, text) + 16;
    let _ = ctl::add(
        id,
        Kind::Button,
        Rect::new(x, y, w, Font::Std.height() + 4),
        text,
        0,
    );
}

impl App for Help {
    fn start() -> Self {
        pda::title("Help Pages");
        let s = pda::screen();
        let _ = pda::menu::add("Options", M_FIND, "Find...", Some('F'));
        let _ = pda::menu::add("Options", M_ABOUT, "About Help Pages", None);
        let r = Rect::new(0, 18, s.width, s.height - 40);
        let _ = ctl::add(VIEW, Kind::TextView, r, "", 0);
        let _ = ctl::set_long_text(VIEW, PAGES[0].1);
        button(BACK, 4, s.height - 18, "Back");
        button(HOME, 50, s.height - 18, "Start");
        let _ = ctl::show(BACK, false);
        Help {
            history: Vec::new(),
            page: "home",
        }
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Control {
                id: VIEW, value, ..
            } => {
                // a link: its number; ctl::link gives the target
                if let Some(p) = ctl::link(VIEW, value).and_then(|t| page(&t)) {
                    self.history.push(self.page);
                    self.show(p.0);
                }
            }
            Event::Control { id: BACK, .. } => {
                if let Some(p) = self.history.pop() {
                    self.show(p);
                }
            }
            Event::Control { id: HOME, .. } => {
                self.history.clear();
                self.show("home");
            }
            Event::Menu(M_FIND) => {
                let _ = ctl::find_bar(VIEW);
            }
            Event::Menu(M_ABOUT) => {
                pda::alert(
                    pda::AlertKind::Info,
                    "About Help Pages",
                    "An example of styled text views, links and the find bar.",
                    "OK",
                );
            }
            _ => {}
        }
    }
}

pda::app!(Help);
