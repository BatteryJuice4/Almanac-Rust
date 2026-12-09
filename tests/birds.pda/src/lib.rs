//! Birds: a test app for revision 27 (two sides, a list and its details). The same
//! screens as the OS repo's Lua example `sdk/examples/birds.pda`; tests/birds.txt and
//! tests/birdswide.txt check them against the OS's pictures.
#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use pda::ctl::{self, Kind, Rect};
use pda::{App, Event, Font};

const ID_SPLIT: u16 = 1;
const ID_LIST: u16 = 2;
const ID_NAME: u16 = 3;
const ID_LATIN: u16 = 4;
const ID_TEXT: u16 = 5;
const ID_SEEN: u16 = 6;

const BIRDS: [(&str, &str, &str); 10] = [
    ("Robin", "Erithacus rubecula",
     "A small, round bird with an **orange-red breast**. Sings through the winter, often \
      at dusk, and follows gardeners for worms."),
    ("Wren", "Troglodytes troglodytes",
     "Tiny and brown, with a **cocked tail**. Its song is astonishingly loud for its size."),
    ("Blackbird", "Turdus merula",
     "The male is all black with a **yellow bill**; the female is brown. Turns over leaves \
      on lawns."),
    ("Song thrush", "Turdus philomelos",
     "Brown above, **spotted below**. Repeats each phrase two or three times, and breaks \
      snail shells on a favourite stone."),
    ("Blue tit", "Cyanistes caeruleus",
     "Blue cap, yellow breast. Hangs **upside down** from feeders and twigs."),
    ("Great tit", "Parus major",
     "Larger than the blue tit, with a **black stripe** down its yellow breast. Calls \
      \"teacher, teacher\"."),
    ("Chaffinch", "Fringilla coelebs",
     "Pink-breasted male with **white wing bars**; feeds on the ground under tables."),
    ("Goldfinch", "Carduelis carduelis",
     "A **red face** and gold wing bars. Comes for thistle and teasel seed."),
    ("Starling", "Sturnus vulgaris",
     "Glossy, speckled, a **fine mimic**. Flocks wheel together over reed beds at dusk."),
    ("Magpie", "Pica pica",
     "Black and white with a **long tail**; bold, noisy, and curious about shiny things."),
];

/// A control on a side (0 the list, 1 the details), at x, y from its corner.
fn on_side(id: u16, kind: Kind, side: u32, x: i32, y: i32, w: i32, h: i32, text: &str) {
    let _ = ctl::add(id, kind, Rect::new(x, y, w, h), text, 0);
    let _ = ctl::set_side(id, ID_SPLIT, Some(side), x, y);
}

struct Birds {
    seen: [bool; 10],
    shown: usize,
}

impl Birds {
    fn show(&mut self, i: usize) {
        self.shown = i;
        let b = BIRDS[i];
        let _ = ctl::set_text(ID_NAME, b.0);
        let _ = ctl::set_text(ID_LATIN, b.1);
        let _ = ctl::set_long_text(ID_TEXT, b.2);
        let _ = ctl::set_value(ID_SEEN, self.seen[i] as i32);
    }
}

impl App for Birds {
    fn start() -> Self {
        pda::title("Birds");
        let sc = pda::screen();
        let _ = ctl::add(ID_SPLIT, Kind::Split, Rect::new(0, 18, sc.width, sc.height - 18), "", 0);
        let (w1, h1) = ctl::side_size(ID_SPLIT, 0).unwrap_or((240, 222));
        let (w2, h2) = ctl::side_size(ID_SPLIT, 1).unwrap_or((240, 204));
        let names: Vec<&str> = BIRDS.iter().map(|b| b.0).collect();
        on_side(ID_LIST, Kind::List, 0, 2, 2, w1 - 4, h1 - 4, "");
        let _ = ctl::set_items(ID_LIST, &names);
        on_side(ID_NAME, Kind::Label, 1, 4, 2, w2 - 8, Font::Large.height(), "");
        let _ = ctl::set_font(ID_NAME, Font::Large);
        on_side(ID_LATIN, Kind::Label, 1, 4, 26, w2 - 8, Font::Small.height(), "");
        let _ = ctl::set_font(ID_LATIN, Font::Small);
        on_side(ID_TEXT, Kind::TextView, 1, 4, 40, w2 - 8, h2 - 64, "");
        let text = "Seen this year";
        let w = pda::text_width(Font::Std, text) + 20;
        on_side(ID_SEEN, Kind::Check, 1, 4, h2 - 20, w, Font::Std.height() + 4, text);
        let mut b = Birds {
            seen: [false; 10],
            shown: 0,
        };
        b.show(0);
        if ctl::value(ID_SPLIT) == Ok(2) {
            // side by side: the first bird is chosen
            let _ = ctl::set_value(ID_LIST, 0);
        }
        pda::form_draw();
        b
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Control {
                id: ID_LIST, value, ..
            } => {
                self.show((value.max(0) as usize).min(BIRDS.len() - 1));
                if ctl::value(ID_SPLIT) != Ok(2) {
                    // one side at a time: go to the details
                    let _ = ctl::set_value(ID_SPLIT, 1);
                }
                pda::form_draw();
            }
            Event::Control {
                id: ID_SEEN, value, ..
            } => self.seen[self.shown] = value != 0,
            Event::Control { id: ID_SPLIT, .. } => {
                // Back: the list again (already drawn)
                let _ = ctl::set_value(ID_LIST, self.shown as i32);
                pda::form_draw();
            }
            _ => {}
        }
    }
}

pda::app!(Birds);
