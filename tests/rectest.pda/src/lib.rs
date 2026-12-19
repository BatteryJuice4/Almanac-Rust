//! Rec Test: a test app for the built-in apps' records (revision 31, `pda::records`), on
//! the OS's test data (tests/ui/records/data): lists, reads, replaces, adds and deletes
//! events, contacts and to-dos; once the script has hidden private records, the second run
//! finds the private event locked. Writes one fact a line into `result.txt` (then
//! `locked.txt`) for tests/rectest.txt's `filehas`; Expenses' rows (revision 63) into
//! `expense.txt`.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use pda::records::{self, Info, Kind};
use pda::{App, Event};

fn ids(list: &[Info]) -> String {
    let words: Vec<String> = list
        .iter()
        .map(|r| {
            let id = if r.id.len() == 36 { "new" } else { r.id.as_str() };
            let flags = format!("{}{}", if r.private { "p" } else { "" }, if r.locked { "L" } else { "" });
            if flags.is_empty() {
                String::from(id)
            } else {
                format!("{}({})", id, flags)
            }
        })
        .collect();
    words.join(" ")
}

fn first_run() -> String {
    let mut out: Vec<String> = Vec::new();
    let ev = records::list(Kind::Event).unwrap_or_default();
    out.push(format!("events: {}", ids(&ev)));
    out.push(format!("summed: {}", ev.iter().all(|r| r.locked || r.sum != 0)));
    let a1 = records::get(Kind::Event, "a1").unwrap_or_default();
    out.push(format!("a1 keeps ATTENDEE: {}", a1.contains("ATTENDEE")));
    out.push(format!("put a1: {:?}", records::put(Kind::Event, &a1.replace("SUMMARY:Dentist", "SUMMARY:Dentist moved"))));
    let again = records::get(Kind::Event, "a1").unwrap_or_default();
    out.push(format!("a1 now: {}, ATTENDEE {}", again.contains("Dentist moved"), again.contains("ATTENDEE")));
    let ev2 = records::list(Kind::Event).unwrap_or_default();
    let sum = |l: &[Info]| l.iter().find(|r| r.id == "a1").map(|r| r.sum);
    out.push(format!("a1's sum changed: {}", sum(&ev) != sum(&ev2)));
    let new = records::put(
        Kind::Event,
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nDTSTART:20261210T150000\r\n\
         DTEND:20261210T160000\r\nSUMMARY:Tea with Ana\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
    );
    out.push(format!("new event id: {:?}", new.map(|i| i.len())));
    out.push(format!("delete b2: {:?}", records::delete(Kind::Event, "b2")));
    out.push(format!("b2 again: {:?}", records::get(Kind::Event, "b2").err()));
    out.push(format!("not an event: {:?}", records::put(Kind::Event, "hello").err()));
    let c = records::list(Kind::Contact).unwrap_or_default();
    out.push(format!("contacts: {}", ids(&c)));
    out.push(format!("ann keeps X-PET: {}", records::get(Kind::Contact, "u-ann").unwrap_or_default().contains("X-PET")));
    out.push(format!("delete bob: {:?}", records::delete(Kind::Contact, "u-bob")));
    let t = records::list(Kind::Todo).unwrap_or_default();
    out.push(format!("todos: {}", ids(&t)));
    let t1 = records::get(Kind::Todo, "t1").unwrap_or_default();
    out.push(format!("put t1: {:?}", records::put(Kind::Todo, &t1.replace("Buy stamps", "Buy stamps and envelopes"))));
    out.push(format!("delete t2: {:?}", records::delete(Kind::Todo, "t2")));
    out.push(format!("todos: {}", records::list(Kind::Todo).map(|l| l.len()).unwrap_or(0)));
    out.join("\n")
}

fn expenses() -> String {
    let mut out: Vec<String> = Vec::new();
    let e = records::list(Kind::Expense).unwrap_or_default();
    out.push(format!("expenses: {}", ids(&e)));
    let a1 = records::get(Kind::Expense, "00000000000000a1").unwrap_or_default();
    out.push(format!("a1: {}", a1));
    out.push(format!("put a1: {:?}", records::put(Kind::Expense, &a1.replace("42.10", "44.60"))));
    let new = records::put(Kind::Expense, ",2026-12-09,Meals,4.50,Cash,Corner Cafe,Tea");
    out.push(format!("new expense id: {:?}", new.as_ref().map(|i| i.len())));
    out.push(format!("delete a2: {:?}", records::delete(Kind::Expense, "00000000000000a2")));
    out.push(format!("not an expense: {:?}", records::put(Kind::Expense, "hello").err()));
    out.push(format!("expenses: {}", records::list(Kind::Expense).map(|l| l.len()).unwrap_or(0)));
    let all = records::read_all(Kind::Expense).unwrap_or_default();
    out.push(format!("read all: {}, first {}", all.len(), all.first().map_or("", |s| s.as_str())));
    out.push(format!("from 1: {:?}", records::read_from(Kind::Expense, 1).map(|l| l.len())));
    out.join("\n")
}

fn second_run() -> String {
    let ev = records::list(Kind::Event).unwrap_or_default();
    [
        format!("events: {}", ids(&ev)),
        format!("get c3: {:?}", records::get(Kind::Event, "c3").err()),
        format!("delete c3: {:?}", records::delete(Kind::Event, "c3").err()),
    ]
    .join("\n")
}

struct RecTest;

impl App for RecTest {
    fn start() -> Self {
        pda::title("Rec Test");
        let second = pda::fs::read("result.txt").is_ok();
        let text = if second { second_run() } else { first_run() };
        let _ = pda::fs::write(if second { "locked.txt" } else { "result.txt" }, format!("{}\n", text));
        if !second {
            let _ = pda::fs::write("expense.txt", format!("{}\n", expenses()));
        }
        RecTest
    }

    fn event(&mut self, _e: &Event) {}
}

pda::app!(RecTest);
