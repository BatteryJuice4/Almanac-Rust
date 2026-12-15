//! Icons in the launcher's title row (revision 42).

use crate::sys::{self, pda_call};

/// One of the app's icons for the title row ([`set`]): a 16 x 16 picture, two bytes a row with
/// the top bit leftmost, the name the user sees in the folder and in Quick Buttons, and a short
/// text drawn beside it (a count). `on` draws it dark.
#[derive(Clone, Debug, Default)]
pub struct TitleIcon<'a> {
    pub bits: [u8; 32],
    pub label: &'a str,
    pub text: &'a str,
    pub on: bool,
}

/// The 32 bytes of a picture written as 64 hex digits, as in the Lua examples. `None` when
/// the text is not 64 hex digits.
pub fn bits_from_hex(hex: &str) -> Option<[u8; 32]> {
    let h = hex.as_bytes();
    if h.len() != 64 {
        return None;
    }
    let digit = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = digit(h[2 * i])? << 4 | digit(h[2 * i + 1])?;
    }
    Some(out)
}

fn copy(dst: &mut [core::ffi::c_char], s: &str) {
    let mut n = s.len().min(dst.len() - 1);
    while !s.is_char_boundary(n) {
        n -= 1;
    }
    for (d, &b) in dst.iter_mut().zip(&s.as_bytes()[..n]) {
        *d = b as core::ffi::c_char;
    }
    dst[n] = 0;
}

/// Offers icon `id` (0 to 3) for the launcher's title row, or changes it. The user is asked
/// once whether the app may show icons there; `false` when they said no, or the system is
/// older. Whether it shows, and on which side, is the user's choice (Quick Buttons); when the
/// row is full it is in a folder. A tap on it opens the app ([`tapped`]).
pub fn set(id: i32, icon: &TitleIcon) -> bool {
    if crate::api_version().1 < 42 {
        return false;
    }
    let mut t = sys::pda_title_icon_t { bits: icon.bits, label: [0; 24], text: [0; 8], on: icon.on as u8, pad: [0; 3] };
    copy(&mut t.label, icon.label);
    copy(&mut t.text, icon.text);
    pda_call!(title_icon_set(id, &t)) == 1
}

/// Takes icon `id` away.
pub fn clear(id: i32) {
    if crate::api_version().1 >= 42 {
        pda_call!(title_icon_clear(id));
    }
}

/// Which of the app's icons the user tapped to open it: ask in `start`. `None` when it was
/// opened any other way.
pub fn tapped() -> Option<i32> {
    if crate::api_version().1 < 42 {
        return None;
    }
    let id = pda_call!(title_icon_tapped());
    if id >= 0 { Some(id) } else { None }
}
