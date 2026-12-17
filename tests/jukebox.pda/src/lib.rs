//! Jukebox in Rust: the OS's Lua `sdk/examples/jukebox.pda` (pda.h revision 53), drawing the
//! same pictures: the card's music listed by its tags and played as a list, the player's news
//! said under it. The music goes on when the app closes.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use pda::ctl::{self, Kind, Rect};
use pda::fs::{self, DocKind};
use pda::media::{self, News, State};
use pda::{text_width, App, Event, Font};

const LIST: u16 = 1;
const PLAY: u16 = 2;
const NEXT: u16 = 3;
const STOP: u16 = 4;
const STATUS: u16 = 5;

struct Jukebox {
    names: Vec<String>,
}

fn say(text: &str) {
    let _ = ctl::set_text(STATUS, text);
    ctl::draw(STATUS);
}

fn button(id: u16, x: i32, y: i32, text: &str) {
    let r = Rect::new(x, y, text_width(Font::Std, text) + 16, Font::Std.height() + 4);
    let _ = ctl::add(id, Kind::Button, r, text, 0);
}

fn show_now() {
    let st = media::status();
    if st.state == State::Stopped {
        say("Tap a song, then Play.");
    } else {
        let title = if st.tags.title.is_empty() { st.name.as_str() } else { st.tags.title.as_str() };
        let what = if st.state == State::Playing { "Playing" } else { "Paused" };
        say(&format!("{}: {} ({} of {})", what, title, st.index + 1, st.count));
    }
}

impl App for Jukebox {
    fn start() -> Self {
        pda::title("Jukebox");
        let _ = ctl::add(LIST, Kind::List, Rect::new(4, 20, 232, 150), "", 0);
        button(PLAY, 4, 176, "Play");
        button(NEXT, 50, 176, "Next");
        button(STOP, 96, 176, "Stop");
        let _ = ctl::add(STATUS, Kind::Label, Rect::new(4, 200, 232, Font::Std.height()), "", 0);
        let names = fs::documents(DocKind::Music).unwrap_or_default();
        let rows: Vec<String> = names
            .iter()
            .map(|n| match media::tags(media::Kind::Music, n) {
                Ok(t) if !t.title.is_empty() => t.title,
                _ => n.clone(),
            })
            .collect();
        let rows: Vec<&str> = rows.iter().map(|s| s.as_str()).collect();
        let _ = ctl::set_items(LIST, &rows);
        if names.is_empty() {
            say("No music in PDA/music on the card.");
        }
        show_now();
        Jukebox { names }
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Control { id: PLAY, .. } => {
                let row = ctl::value(LIST).unwrap_or(-1);
                if row < 0 {
                    return say("Tap a song first.");
                }
                if let Err(e) = media::play(media::Kind::Music, &self.names, row as usize, 0) {
                    say(&format!("Can't play it: {:?}.", e));
                }
            }
            Event::Control { id: NEXT, .. } => {
                media::skip(1);
            }
            Event::Control { id: STOP, .. } => media::stop(),
            Event::Media(News::Ended) => say("The list played to the end."),
            Event::Media(News::Error(i)) => say(&format!("Song {} can't be played.", i + 1)),
            Event::Media(_) => show_now(),
            _ => {}
        }
    }
}

pda::app!(Jukebox);
