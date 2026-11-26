//! The app's menu bar (pda.h "Menus"): up to 4 menus of 10 commands. The Menu button
//! opens it; a choice sends [`Event::Menu`](crate::Event::Menu) with the command's id.
use crate::sys::pda_call;
use crate::{check, cstr, Result};

/// Adds a command to menu `menu` (made on first use, in order). `shortcut` is the letter
/// for the command stroke.
pub fn add(menu: &str, id: u16, label: &str, shortcut: Option<char>) -> Result<()> {
    let sc = shortcut.filter(char::is_ascii).map_or(0, |c| c as u8) as core::ffi::c_char;
    check(cstr::with(menu, |m| {
        cstr::with(label, |l| pda_call!(menu_add(m, id, l, sc)))
    }))
    .map(drop)
}

/// Removes every menu.
pub fn clear() {
    pda_call!(menu_clear())
}
