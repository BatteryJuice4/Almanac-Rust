//! Browse: a test app for revision 25 (sortable table columns, several list rows chosen,
//! tree views, path bars, field hints). The same screens as the OS repo's Lua example
//! `sdk/examples/browse.pda`; tests/browse.txt checks them against the OS's pictures.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use pda::ctl::{self, flags, style, Kind, Rect};
use pda::{App, Color, Event, Font};

const ID_TABS: u16 = 1;
const ID_SAID: u16 = 2;
const ID_TABLE: u16 = 10;
const ID_PATH: u16 = 20;
const ID_TREE: u16 = 21;
const ID_FILTER: u16 = 30;
const ID_PICK: u16 = 31;
const ID_ALL: u16 = 32;
const ID_NONE: u16 = 33;
const ID_DELETE: u16 = 34;
const ID_COUNT: u16 = 35;

/// Name, size in KB, date.
type File = (&'static str, i32, &'static str);
const FILES: [File; 8] = [
    ("budget.csv", 12, "2026-11-30"),
    ("hedgerow.md", 4, "2026-12-02"),
    ("lane.png", 182, "2026-10-14"),
    ("letters.txt", 38, "2026-12-08"),
    ("moths.csv", 9, "2026-09-21"),
    ("orchard.jpg", 640, "2026-08-05"),
    ("recipes.md", 21, "2026-12-01"),
    ("walks.gpx", 77, "2026-11-11"),
];

/// Two spaces a level; "icon\tName".
const TREE: [&str; 12] = [
    "folder\tPDA",
    "  folder\tbooks",
    "    note\tmoths.md",
    "    note\tlanes.md",
    "  folder\tphotos",
    "    folder\tDecember 2026",
    "      folder\tWinter walk",
    "        star\tlane.jpg",
    "  folder\tsketches",
    "    note\tbarn.png",
    "folder\tMusic",
    "  heart\tbirdsong.wav",
];
const TREE_LEN: usize = TREE.len();

const NAMES: [&str; 12] = [
    "Alder",
    "Ash",
    "Beech",
    "Birch",
    "Blackthorn",
    "Elder",
    "Hawthorn",
    "Hazel",
    "Holly",
    "Oak",
    "Rowan",
    "Willow",
];

// The files in their order now; the table's cells read them.
static mut ORDER: [File; 8] = FILES;

fn files() -> &'static mut [File; 8] {
    // SAFETY: an app runs on one thread (the system's UI task).
    unsafe { &mut *core::ptr::addr_of_mut!(ORDER) }
}

struct Browse {
    path: Vec<String>,
    names: Vec<&'static str>,
    shown: Vec<&'static str>,
}

fn said(s: &str) {
    let _ = ctl::set_text(ID_SAID, s);
    ctl::draw(ID_SAID);
}

/// A control on tab `tab` (from 1, as in the Lua example).
fn on(id: u16, tab: u32) {
    let _ = ctl::set_tab(id, ID_TABS, Some(tab - 1));
}

fn depth(s: &str) -> usize {
    s.bytes().take_while(|&b| b == b' ').count() / 2
}

fn name(s: &str) -> &str {
    s.split('\t').nth(1).unwrap_or("")
}

/// The path to tree row i: "Card", its parents' names, then its own.
fn path_to(i: usize) -> Vec<String> {
    let mut p: Vec<String> = Vec::new();
    let mut want = depth(TREE[i]) as i32;
    for j in (0..=i).rev() {
        if depth(TREE[j]) as i32 == want {
            p.insert(0, name(TREE[j]).to_string());
            want -= 1;
        }
        if want < 0 {
            break;
        }
    }
    p.insert(0, "Card".to_string());
    p
}

fn cell(c: ctl::Cell) {
    let f = files()[c.row as usize];
    let fg = if c.selected {
        Color::SELECT_TEXT
    } else {
        Color::TEXT
    };
    let r = c.rect;
    if c.col == 1 {
        let s = format!("{} KB", f.1);
        pda::text(
            Font::Std,
            r.x + r.w - pda::text_width(Font::Std, &s) - 4,
            r.y + 1,
            &s,
            fg,
        );
    } else {
        let s = if c.col == 0 { f.0 } else { f.2 };
        pda::text(Font::Std, r.x + 2, r.y + 1, s, fg);
    }
}

fn button(id: u16, x: i32, text: &str) {
    let w = pda::text_width(Font::Std, text) + 16;
    let _ = ctl::add(
        id,
        Kind::Button,
        Rect::new(x, 192, w, Font::Std.height() + 4),
        text,
        0,
    );
    on(id, 3);
}

impl Browse {
    fn count(&self) {
        let n = ctl::chosen(ID_PICK).map(|v| v.len()).unwrap_or(0);
        let t = if n == 0 {
            "None chosen".to_string()
        } else {
            format!("{n} chosen")
        };
        let _ = ctl::set_text(ID_COUNT, &t);
        ctl::draw(ID_COUNT);
    }

    fn filter(&mut self) {
        let want = ctl::field_text(ID_FILTER).to_lowercase();
        self.shown = self
            .names
            .iter()
            .copied()
            .filter(|n| want.is_empty() || n.to_lowercase().contains(&want))
            .collect();
        let _ = ctl::set_items(ID_PICK, &self.shown);
    }

    fn sort(&self, col: i32, desc: bool) {
        files().sort_by(|a, b| {
            let o = match col {
                1 => a.1.cmp(&b.1),
                2 => a.2.cmp(b.2),
                _ => a.0.cmp(b.0),
            };
            let o = if desc { o.reverse() } else { o };
            o.then(a.0.cmp(b.0))
        });
        pda::form_draw();
        let by = ["name", "size", "date"][col.clamp(0, 2) as usize];
        said(&format!(
            "By {by}{}",
            if desc { ", from the end." } else { "." }
        ));
    }
}

impl App for Browse {
    fn start() -> Self {
        pda::title("Browse");
        let _ = ctl::add(ID_TABS, Kind::Tabs, Rect::new(4, 19, 232, 17), "", 0);
        let _ = ctl::set_style(ID_TABS, style::TABS_SEGMENT);
        let _ = ctl::set_items(ID_TABS, &["Table", "Tree", "Pick"]);

        let rh = Font::Std.height() + 2;
        let _ = ctl::table(
            ID_TABLE,
            Rect::new(4, 42, 232, 170),
            8,
            &[0, 56, 76],
            rh,
            cell,
        );
        on(ID_TABLE, 1);
        let _ = ctl::set_heads(ID_TABLE, &["Name", "Size", "Date"]);
        let _ = ctl::set_sort(ID_TABLE, Some(0), false);

        let path: Vec<String> = ["Card", "PDA", "photos"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let _ = ctl::add(ID_PATH, Kind::Tabs, Rect::new(4, 40, 232, 16), "", 0);
        let _ = ctl::set_style(ID_PATH, style::TABS_PATH);
        let _ = ctl::set_items(ID_PATH, &path);
        on(ID_PATH, 2);
        let _ = ctl::add(ID_TREE, Kind::List, Rect::new(4, 60, 232, 152), "", 0);
        let _ = ctl::set_style(ID_TREE, style::LIST_TREE);
        let _ = ctl::set_items(ID_TREE, &TREE[..TREE_LEN]);
        on(ID_TREE, 2);

        let _ = ctl::field(ID_FILTER, Rect::new(4, 40, 232, 16), 21, "", 0);
        let _ = ctl::set_style(ID_FILTER, style::FIELD_SEARCH);
        let _ = ctl::set_hint(ID_FILTER, "Filter trees");
        on(ID_FILTER, 3);
        let _ = ctl::add(ID_PICK, Kind::List, Rect::new(4, 60, 232, 124), "", 0);
        let _ = ctl::set_style(ID_PICK, style::LIST_MULTI);
        let _ = ctl::set_items(ID_PICK, &NAMES);
        on(ID_PICK, 3);
        button(ID_ALL, 4, "All");
        button(ID_NONE, 38, "None");
        button(ID_DELETE, 82, "Delete");
        let r = Rect::new(136, 194, 100, Font::Std.height());
        let _ = ctl::add(ID_COUNT, Kind::Label, r, "None chosen", flags::RIGHT);
        on(ID_COUNT, 3);

        let r = Rect::new(4, 222, 232, Font::Small.height());
        let _ = ctl::add(ID_SAID, Kind::Label, r, "", 0);
        let _ = ctl::set_font(ID_SAID, Font::Small);
        Browse {
            path,
            names: NAMES.to_vec(),
            shown: NAMES.to_vec(),
        }
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Sort { col, desc, .. } => self.sort(col, desc),
            Event::Control {
                id: ID_TABLE,
                value,
                ..
            } => said(&format!("Open {}.", files()[value.clamp(0, 7) as usize].0)),
            Event::Control {
                id: ID_PATH, value, ..
            } => {
                // a part of the path: go back up to it
                self.path.truncate(value as usize + 1);
                let _ = ctl::set_items(ID_PATH, &self.path);
                pda::form_draw();
                said(&format!("Up to {}.", self.path[value as usize]));
            }
            Event::Control {
                id: ID_TREE, value, ..
            } => {
                let i = (value as usize).min(TREE_LEN - 1);
                self.path = path_to(i);
                let _ = ctl::set_items(ID_PATH, &self.path);
                pda::form_draw();
                said(name(TREE[i]));
            }
            Event::Control { id: ID_FILTER, .. } => {
                self.filter();
                pda::form_draw();
                self.count();
            }
            Event::Control { id: ID_PICK, .. } => self.count(),
            Event::Control { id, .. } if id == ID_ALL || id == ID_NONE => {
                let _ = ctl::set_all_checked(ID_PICK, id == ID_ALL);
                ctl::draw(ID_PICK);
                self.count();
            }
            Event::Control { id: ID_DELETE, .. } => {
                let gone = ctl::chosen(ID_PICK).unwrap_or_default();
                for &k in gone.iter().rev() {
                    let n = self.shown.remove(k as usize);
                    self.names.retain(|&m| m != n);
                }
                let _ = ctl::set_items(ID_PICK, &self.shown);
                pda::form_draw();
                self.count();
                said(&format!("Deleted {}.", gone.len()));
            }
            _ => {}
        }
    }
}

pda::app!(Browse);
