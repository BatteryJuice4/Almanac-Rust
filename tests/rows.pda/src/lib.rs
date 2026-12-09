//! Rows in Rust: the OS's Lua Rows example (`sdk/examples/rows.pda`, pda.h revision 15),
//! drawing the same pictures. Holding the pen still on a list or table row opens its menu
//! ([`ctl::set_row_menu`], [`Event::RowMenu`]); a shopping row's grip drags it to a new
//! place (revision 16, [`ctl::style::LIST_REORDER`], [`Event::RowMoved`]).
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;
use pda::ctl::{self, Kind, Rect};
use pda::{App, Color, Event, Font};

const ID_LIST: u16 = 1;
const ID_TABLE: u16 = 2;
const ID_SAID: u16 = 3;

struct Chore {
    name: &'static str,
    day: &'static str,
    done: bool,
}

struct Rows {
    items: Vec<String>,
    chores: Rc<RefCell<Vec<Chore>>>,
}

fn said(text: &str) {
    let _ = ctl::set_text(ID_SAID, text);
    ctl::draw(ID_SAID);
}

fn heading(id: u16, y: i32, text: &str) {
    let w = pda::text_width(Font::Bold, text) + 1;
    let _ = ctl::add(
        id,
        Kind::Label,
        Rect::new(4, y, w, Font::Bold.height()),
        text,
        0,
    );
    let _ = ctl::set_font(id, Font::Bold);
}

impl App for Rows {
    fn start() -> Self {
        pda::title("Rows");
        let items: Vec<String> = ["Bread", "Milk", "Apples", "Cheese", "Tea", "Eggs", "Rice"]
            .iter()
            .map(|s| String::from(*s))
            .collect();
        let chores = Rc::new(RefCell::new(alloc::vec![
            Chore {
                name: "Bins",
                day: "Mon",
                done: false
            },
            Chore {
                name: "Hoover",
                day: "Wed",
                done: false
            },
            Chore {
                name: "Windows",
                day: "Sat",
                done: false
            },
        ]));
        heading(4, 20, "Shopping");
        let _ = ctl::add(ID_LIST, Kind::List, Rect::new(4, 36, 232, 82), "", 0);
        let _ = ctl::set_style(ID_LIST, ctl::style::LIST_REORDER);
        let _ = ctl::set_items(ID_LIST, &items);
        let _ = ctl::set_row_menu(ID_LIST, &["Move to Top", "Duplicate", "Delete"]);
        heading(5, 124, "Chores");
        let cells = chores.clone();
        let n = chores.borrow().len() as i32;
        let _ = ctl::table(
            ID_TABLE,
            Rect::new(4, 140, 232, 54),
            n,
            &[150, 0],
            Font::Std.height() + 2,
            move |c| {
                let list = cells.borrow();
                let Some(ch) = list.get(c.row as usize) else {
                    return;
                };
                let fg = if c.selected {
                    Color::SELECT_TEXT
                } else {
                    Color::TEXT
                };
                let s = if c.col == 0 {
                    if ch.done {
                        format!("{} (done)", ch.name)
                    } else {
                        String::from(ch.name)
                    }
                } else {
                    String::from(ch.day)
                };
                pda::text(Font::Std, c.rect.x + 2, c.rect.y + 1, &s, fg);
            },
        );
        let _ = ctl::set_row_menu(ID_TABLE, &["Done", "Delete"]);
        let _ = ctl::add(
            ID_SAID,
            Kind::Label,
            Rect::new(4, 200, 232, Font::Std.height()),
            "Hold a row for its menu.",
            0,
        );
        Rows { items, chores }
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::RowMenu {
                id: ID_LIST,
                row,
                item,
                ..
            } => {
                let row = row as usize;
                let name = self.items[row].clone();
                let chosen = match item {
                    0 => {
                        self.items.remove(row);
                        self.items.insert(0, name.clone());
                        0
                    }
                    1 => {
                        self.items.insert(row + 1, name.clone());
                        row + 1
                    }
                    _ => {
                        self.items.remove(row);
                        row.min(self.items.len().saturating_sub(1))
                    }
                };
                let _ = ctl::set_items(ID_LIST, &self.items);
                let _ = ctl::set_value(ID_LIST, chosen as i32);
                ctl::draw(ID_LIST);
                let verb = ["Moved ", "Copied ", "Deleted "][item.clamp(0, 2) as usize];
                said(&format!("{verb}{name}."));
            }
            Event::RowMenu {
                id: ID_TABLE,
                row,
                item,
                ..
            } => {
                let name;
                {
                    let mut chores = self.chores.borrow_mut();
                    let row = row as usize;
                    name = chores[row].name;
                    if item == 0 {
                        chores[row].done = true;
                    } else {
                        chores.remove(row);
                    }
                }
                let n = self.chores.borrow().len() as i32;
                let _ = ctl::set_rows(ID_TABLE, n);
                ctl::draw(ID_TABLE);
                said(&if item == 0 {
                    format!("Done: {name}.")
                } else {
                    format!("Deleted {name}.")
                });
            }
            Event::RowMoved {
                id: ID_LIST,
                from,
                to,
            } => {
                let name = self.items.remove(from as usize);
                self.items.insert(to as usize, name.clone());
                let _ = ctl::set_items(ID_LIST, &self.items);
                let _ = ctl::set_value(ID_LIST, to);
                ctl::draw(ID_LIST);
                said(&format!("Moved {name} to {}.", to + 1));
            }
            Event::Control {
                id: ID_LIST, value, ..
            } => {
                if let Some(s) = self.items.get(value as usize) {
                    said(&format!("Chose {s}."));
                }
            }
            _ => {}
        }
    }
}

pda::app!(Rows);
