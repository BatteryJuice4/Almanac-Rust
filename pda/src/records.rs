//! The built-in apps' records (pda.h revision 31), for apps that sync Date Book, Address
//! and To Do with a server or another program, and (revision 63) budget apps that read
//! Expenses: list, read, replace or add, and delete whole records by their stable IDs (the
//! iCalendar or vCard UID, the to-do's `"id"`, the expense's 16 hex digits).
//!
//! Each record is text in its file's own format: an event is an iCalendar object
//! (`BEGIN:VCALENDAR`, the zone it uses, the VEVENT and its moved dates), a contact one
//! vCard, a to-do its JSON object as in `todo.json`, an expense one line of `expenses.csv`
//! (`id,date,category,amount,payment,vendor,note`, CSV quoting, no line end; leave the ID
//! out to add one). Lines the device doesn't use (attendees, photos, `X-` lines) are kept
//! when a record is replaced. Expenses have no change times and are never private.
//!
//! The manifest needs `"records": true`, and the user is asked once; without it every call
//! returns `Err(Error::Denied)`. A private record is [`Info::locked`] while private
//! records are hidden: it can't be read, changed or deleted then, so leave it alone (don't
//! take it as deleted). On a system older than revision 31 (63 for [`Kind::Expense`]) the
//! calls return `Err(Error::Invalid)`.
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::ffi::{c_char, c_int};

use crate::sys::{self, pda_call};
use crate::{check, cstr, Error, Result};

/// Which app's records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Date Book: iCalendar objects.
    Event,
    /// Address: vCards.
    Contact,
    /// To Do: JSON objects.
    Todo,
    /// Expenses (revision 63): lines of `expenses.csv`.
    Expense,
}

impl Kind {
    fn raw(self) -> c_int {
        (match self {
            Kind::Event => sys::PDA_REC_EVENT,
            Kind::Contact => sys::PDA_REC_CONTACT,
            Kind::Todo => sys::PDA_REC_TODO,
            Kind::Expense => sys::PDA_REC_EXPENSE,
        }) as c_int
    }
}

/// A record in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    pub id: String,
    /// When it was last changed (UTC seconds), if known: vCard REV, iCalendar
    /// LAST-MODIFIED, the to-do's "changed".
    pub changed: Option<i64>,
    /// A checksum of its text, as [`get`] gives it: it changes whenever the record changes,
    /// on the device or elsewhere. 0 for a locked record, or one over
    /// [`TEXT_MAX`] bytes.
    pub sum: u32,
    pub private: bool,
    /// Private while private records are hidden: no access.
    pub locked: bool,
}

/// Records longer than this have no [`Info::sum`].
pub const TEXT_MAX: usize = sys::PDA_REC_TEXT_MAX as usize;

fn new_enough(kind: Kind) -> Result<()> {
    if crate::api_version().1 < if kind == Kind::Expense { 63 } else { 31 } {
        Err(Error::Invalid)
    } else {
        Ok(())
    }
}

/// Every record of a kind, in the file's order. `Err(Error::NotFound)` when there is no
/// card, `Err(Error::Format)` when the file can't be read.
pub fn list(kind: Kind) -> Result<Vec<Info>> {
    new_enough(kind)?;
    let n = check(pda_call!(records(kind.raw(), core::ptr::null_mut(), 0)))? as usize;
    let mut raw: Vec<sys::pda_rec_info_t> = Vec::with_capacity(n);
    let got = check(pda_call!(records(kind.raw(), raw.as_mut_ptr(), n as c_int)))? as usize;
    // SAFETY: the system filled min(got, n) entries.
    unsafe { raw.set_len(got.min(n)) };
    Ok(raw
        .iter()
        .map(|r| {
            let id: Vec<u8> = r.id.iter().take_while(|c| **c != 0).map(|c| *c as u8).collect();
            Info {
                id: String::from_utf8_lossy(&id).into_owned(),
                changed: (r.changed != 0).then_some(r.changed),
                sum: r.sum,
                private: r.flags & sys::PDA_REC_F_PRIVATE != 0,
                locked: r.flags & sys::PDA_REC_F_LOCKED != 0,
            }
        })
        .collect())
}

/// The record with this ID, as text. `Err(Error::NotFound)` if there is none,
/// `Err(Error::Denied)` for a locked one.
pub fn get(kind: Kind, id: &str) -> Result<String> {
    new_enough(kind)?;
    let mut cap = 4096usize;
    loop {
        let mut buf = vec![0u8; cap];
        let r = cstr::with(id, |i| pda_call!(record_get(kind.raw(), i, buf.as_mut_ptr() as *mut c_char, cap as c_int)));
        match check(r) {
            Ok(n) => {
                buf.truncate(n as usize);
                return Ok(String::from_utf8_lossy(&buf).into_owned());
            }
            Err(Error::Limit) if cap < 1024 * 1024 => cap *= 4,
            Err(e) => return Err(e),
        }
    }
}

/// Every record's text in [`list`]'s order (an empty text for a locked one), read in a few
/// calls rather than a [`get`] for each (revision 63; `Err(Error::Invalid)` before).
pub fn read_all(kind: Kind) -> Result<Vec<String>> {
    read_from(kind, 0)
}

/// As [`read_all`], from the record numbered `first` (from 0) on.
pub fn read_from(kind: Kind, first: usize) -> Result<Vec<String>> {
    if crate::api_version().1 < 63 {
        return Err(Error::Invalid);
    }
    let mut out = Vec::new();
    let mut cap = 16 * 1024usize;
    loop {
        let mut buf = vec![0u8; cap];
        let at = (first + out.len()) as c_int;
        let r = pda_call!(records_read(kind.raw(), at, buf.as_mut_ptr() as *mut c_char, cap as c_int));
        match check(r) {
            Ok(0) => return Ok(out),
            Ok(n) => {
                let mut p = 0;
                for _ in 0..n {
                    let end = buf[p..].iter().position(|&b| b == 0).map_or(buf.len(), |e| p + e);
                    out.push(String::from_utf8_lossy(&buf[p..end]).into_owned());
                    p = (end + 1).min(buf.len());
                }
            }
            Err(Error::Limit) if cap < 1024 * 1024 => cap *= 4,
            Err(e) => return Err(e),
        }
    }
}

/// Adds a record, or replaces the one with the same ID (taken from the text; a record
/// without one gets a new ID). Returns the ID. `Err(Error::Invalid)` for text that is not
/// one record of that kind, `Err(Error::Limit)` when the list is full.
pub fn put(kind: Kind, text: &str) -> Result<String> {
    new_enough(kind)?;
    let mut id = [0u8; sys::PDA_REC_ID_MAX as usize];
    check(pda_call!(record_put(
        kind.raw(),
        text.as_ptr() as *const c_char,
        text.len().min(i32::MAX as usize) as c_int,
        id.as_mut_ptr() as *mut c_char,
        id.len() as c_int
    )))?;
    Ok(cstr::from_buf(&id))
}

/// Deletes the record with this ID (an event with its moved dates).
pub fn delete(kind: Kind, id: &str) -> Result<()> {
    new_enough(kind)?;
    check(cstr::with(id, |i| pda_call!(record_delete(kind.raw(), i))))?;
    Ok(())
}
