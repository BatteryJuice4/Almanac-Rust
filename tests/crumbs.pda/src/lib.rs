//! Crumbs in Rust: the OS's Lua Crumbs example (`sdk/examples/crumbs.pda`, pda.h revision 54),
//! drawing the same pictures. A row deleted at once, then a short message with Undo
//! ([`dialog::toast`], [`Event::Toast`]) that puts it back.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use pda::ctl::{self, Kind, Rect};
use pda::{dialog, App, Event, Font};

const ID_LIST: u16 = 1;
const ID_SAID: u16 = 2;

struct Undo {
    id: u16,
    name: String,
    row: usize,
}

struct Crumbs {
    items: Vec<String>,
    undo: Option<Undo>,
}

fn said(text: &str) {
    let _ = ctl::set_text(ID_SAID, text);
    ctl::draw(ID_SAID);
}

impl App for Crumbs {
    fn start() -> Self {
        pda::title("Crumbs");
        let items: Vec<String> = ["Bread", "Milk", "Apples", "Cheese", "Tea", "Eggs"]
            .iter()
            .map(|s| String::from(*s))
            .collect();
        let _ = ctl::add(ID_LIST, Kind::List, Rect::new(4, 20, 232, 120), "", 0);
        let _ = ctl::set_items(ID_LIST, &items);
        let _ = ctl::set_row_menu(ID_LIST, &["Delete"]);
        let _ = ctl::add(
            ID_SAID,
            Kind::Label,
            Rect::new(4, 148, 232, Font::Std.height()),
            "Hold a row to delete it.",
            0,
        );
        Crumbs { items, undo: None }
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::RowMenu { id: ID_LIST, row, .. } => {
                let row = row as usize;
                let name = self.items.remove(row); // deleted at once, no question asked
                let _ = ctl::set_items(ID_LIST, &self.items);
                ctl::draw(ID_LIST);
                self.undo = dialog::toast(&format!("{name} deleted"), Some("Undo"), 0)
                    .map(|id| Undo { id, name, row });
            }
            Event::Toast { id, used } => {
                let Some(u) = self.undo.take_if(|u| u.id == id) else {
                    return; // an older message
                };
                if used {
                    self.items.insert(u.row, u.name.clone());
                    let _ = ctl::set_items(ID_LIST, &self.items);
                    let _ = ctl::set_value(ID_LIST, u.row as i32);
                    ctl::draw(ID_LIST);
                    said(&format!("{} is back.", u.name));
                } else {
                    said(&format!("{} is gone for good.", u.name));
                }
            }
            _ => {}
        }
    }
}

pda::app!(Crumbs);
