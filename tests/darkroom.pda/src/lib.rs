//! Darkroom in Rust: the same screens as the OS repo's Lua example `sdk/examples/darkroom.pda`
//! (revision 47): a picture decoded to shades of grey, changed by the app and drawn by it.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::vec::Vec;
use pda::ctl::{self, style, Kind, Rect};
use pda::{App, Event, Font, GrayPicture};

const NORMAL: u16 = 1;
const NEGATIVE: u16 = 2;
const POSTER: u16 = 3;
const INFO: u16 = 4;
const PICTURE: &str = "pkg:images/hills.png";

struct Darkroom {
    original: Option<GrayPicture>,
    shown: Vec<u8>,
}

impl Darkroom {
    fn draw(&self) {
        if let Some(p) = &self.original {
            pda::gray(8, 28, p.w, p.h, &self.shown);
        }
    }
}

fn push(id: u16, x: i32, text: &str, on: bool) {
    let _ = ctl::add(id, Kind::Push, Rect::new(x, 186, 70, Font::Std.height() + 4), text, 0);
    let _ = ctl::set_group(id, 1);
    let _ = ctl::set_style(id, style::PUSH_SEGMENT);
    let _ = ctl::set_value(id, on as i32);
}

impl App for Darkroom {
    fn start() -> Self {
        pda::title("Darkroom");
        push(NORMAL, 8, "Print", true);
        push(NEGATIVE, 77, "Negative", false);
        push(POSTER, 146, "Poster", false);
        let _ = ctl::add(INFO, Kind::Label, Rect::new(8, 210, 224, Font::Std.height()), "", 0);
        let original = match pda::decode_picture(PICTURE, 224, 150) {
            Ok(p) => {
                let (iw, ih) = ctl::picture_size(PICTURE).unwrap_or((0, 0));
                let _ = ctl::set_text(INFO, &format!("{} x {}, shown at {} x {}", iw, ih, p.w, p.h));
                Some(p)
            }
            Err(why) => {
                let _ = ctl::set_text(INFO, &format!("Can't read the picture: {:?}.", why));
                None
            }
        };
        let shown = original.as_ref().map(|p| p.pixels.clone()).unwrap_or_default();
        Darkroom { original, shown }
    }

    fn event(&mut self, e: &Event) {
        let f: fn(u8) -> u8 = match *e {
            Event::Redraw => return self.draw(),
            Event::Control { id: NORMAL, .. } => |v| v,
            Event::Control { id: NEGATIVE, .. } => |v| 255 - v,
            Event::Control { id: POSTER, .. } => |v| (v / 64) * 85,
            _ => return,
        };
        if let Some(p) = &self.original {
            self.shown = p.pixels.iter().map(|&v| f(v)).collect();
            self.draw();
        }
    }
}

pda::app!(Darkroom);
