//! Doc Test: a test app for reading the card's documents and files in parts (revision 32,
//! `pda::fs`), on the OS's test data (tests/ui/docread/data): maps and books listed and
//! read in parts, its own file read in parts, names that leave the folder refused, the GPS
//! tracks after the user allows them. Writes one fact a line into `result.txt` for
//! tests/doctest.txt's `filehas`.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use pda::fs::{self, DocKind};
use pda::{App, Event};

fn names(kind: DocKind) -> String {
    match fs::documents(kind) {
        Ok(mut l) => {
            l.sort();
            l.join(" ")
        }
        Err(e) => format!("({:?})", e),
    }
}

fn part(kind: DocKind, name: &str, offset: u32, len: usize) -> String {
    let mut buf: Vec<u8> = alloc::vec![0; len];
    match fs::read_document(kind, name, offset, &mut buf) {
        Ok(n) => format!("\"{}\"", String::from_utf8_lossy(&buf[..n]).replace('\n', "|")),
        Err(e) => format!("{:?}", e),
    }
}

fn run() -> String {
    let mut own = [0u8; 4];
    let _ = fs::write("own.txt", "0123456789");
    let own_part = fs::read_at("own.txt", 3, &mut own).map(|n| String::from_utf8_lossy(&own[..n]).into_owned());
    let past = fs::read_at("own.txt", 50, &mut own);
    // revision 36: a file written in parts, then renamed into place
    let _ = fs::append("big.part", "abc");
    let _ = fs::append("big.part", "def");
    let at = fs::write_at("big.part", 1, "XY");
    let gap = fs::write_at("big.part", 9, "x");
    let moved = fs::rename("big.part", "big.txt");
    let big = fs::read_to_string("big.txt");
    [
        format!("maps: {}", names(DocKind::Map)),
        format!("city size: {:?}", fs::document_size(DocKind::Map, "city.map")),
        format!("city 11..20: {}", part(DocKind::Map, "city.map", 11, 10)),
        format!("city past end: {}", part(DocKind::Map, "city.map", 1000, 5)),
        format!("no such map: {}", part(DocKind::Map, "none.map", 0, 5)),
        format!("climbing out: {}", part(DocKind::Map, "../todo.json", 0, 5)),
        format!("books: {}", names(DocKind::Book)),
        format!("own 3..6: {:?}", own_part),
        format!("own past end: {:?}", past),
        format!("tracks: {}", names(DocKind::Track)),
        format!("track start: {}", part(DocKind::Track, "2026-12-08-walk.gpx", 0, 5)),
        format!("parts: {:?} {:?} {:?} {:?}", at, gap, moved, big),
    ]
    .join("\n")
}

struct DocTest;

impl App for DocTest {
    fn start() -> Self {
        pda::title("Doc Test");
        let _ = fs::write("result.txt", format!("{}\n", run()));
        DocTest
    }

    fn event(&mut self, _e: &Event) {}
}

pda::app!(DocTest);
