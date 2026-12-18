//! Date ranges (pda.h revision 62). Dates are whole numbers `YYYYMMDD` (`20270612` for 12 June
//! 2027), 1970 to 2099. A [`crate::ctl::Kind::DateRange`] shows a first and last day; a tap opens
//! the range picker (a month, the First day and Last day buttons choosing which end the next tap
//! sets, the days between drawn as a band). [`prompt`] is the picker by itself; [`add`] and
//! [`between`] do day arithmetic.
use crate::sys::pda_call;
use crate::{api_version, check, cstr, Error, Result};

fn need() -> Result<()> {
    if api_version().1 < 62 {
        return Err(Error::Invalid);
    }
    Ok(())
}

/// Sets range control `id` to `first..=last`; `max_days` (0: any) limits ranges the user picks.
pub fn set(id: u16, first: i32, last: i32, max_days: i32) -> Result<()> {
    need()?;
    check(pda_call!(ctl_set_date_range(id, first, last, max_days))).map(|_| ())
}

/// The first and last day of range control `id`.
pub fn get(id: u16) -> Result<(i32, i32)> {
    need()?;
    let (mut a, mut b) = (0, 0);
    check(pda_call!(ctl_get_date_range(id, &mut a, &mut b)))?;
    Ok((a, b))
}

/// The range picker by itself: `Some((first, last))`, or `None` if cancelled. `""` as the title
/// gives "Dates".
pub fn prompt(title: &str, first: i32, last: i32, max_days: i32) -> Result<Option<(i32, i32)>> {
    need()?;
    let (mut a, mut b) = (first, last);
    let r = cstr::with(title, |t| pda_call!(prompt_date_range(t, &mut a, &mut b, max_days)));
    Ok(if check(r)? == 0 { None } else { Some((a, b)) })
}

/// The date `days` later (earlier if negative).
pub fn add(date: i32, days: i32) -> Result<i32> {
    need()?;
    check(pda_call!(date_add(date, days)))
}

/// How many days from `a` to `b` (`b - a`: 3 from the 12th to the 15th).
pub fn between(a: i32, b: i32) -> Result<i32> {
    need()?;
    if check(pda_call!(date_add(a, 0))).is_err() || check(pda_call!(date_add(b, 0))).is_err() {
        return Err(Error::Invalid);
    }
    Ok(pda_call!(days_between(a, b)))
}
