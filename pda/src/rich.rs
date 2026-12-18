//! Rich-text fields (pda.h revision 61). A field made with [`crate::ctl::flags::RICH`] keeps its
//! text as Markdown, exactly as typed, and draws it as it reads while it is edited (**bold**,
//! *italic*, ~~struck~~, `code`, "# " headings, "- " items, "> " quotes; the marks greyed).
//! While it has the cursor the OS adds a Format menu after Edit; [`format`] does the same for the
//! app's own buttons.
use crate::sys::{self, pda_call};
use crate::{api_version, check, Error, Result};

/// `**bold**`
pub const BOLD: u32 = sys::PDA_FMT_BOLD;
/// `*italic*`
pub const ITALIC: u32 = sys::PDA_FMT_ITALIC;
/// `~~struck~~`
pub const STRIKE: u32 = sys::PDA_FMT_STRIKE;
/// `` `code` ``
pub const CODE: u32 = sys::PDA_FMT_CODE;
/// A "# " line.
pub const HEADING: u32 = sys::PDA_FMT_HEADING;
/// A "- " item.
pub const LIST: u32 = sys::PDA_FMT_LIST;
/// A "> " line.
pub const QUOTE: u32 = sys::PDA_FMT_QUOTE;

/// Applies one format to field `id`'s selection (or the cursor's line for [`HEADING`], [`LIST`],
/// [`QUOTE`]): marks put around it, or taken away when they are there; an empty pair at the
/// cursor to type into. `Err(NoMemory)`: no room in the field.
pub fn format(id: u16, fmt: u32) -> Result<()> {
    if api_version().1 < 61 {
        return Err(Error::Invalid);
    }
    check(pda_call!(field_format(id, fmt))).map(drop)
}

/// The formats at field `id`'s cursor (to show a toolbar's state).
pub fn formats(id: u16) -> Result<u32> {
    check(pda_call!(field_formats(id))).map(|v| v as u32)
}
