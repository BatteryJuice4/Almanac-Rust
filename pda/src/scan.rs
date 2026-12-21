//! Scanning a code with the camera (pda.h revision 68): a dialog with the viewfinder (the
//! built-in camera or the camera module) until a code is read or the user cancels. The camera
//! is on only while the dialog is open.
//!
//! ```ignore
//! match pda::scan::code("Scan Barcode", pda::scan::Want::Product) {
//!     Ok(Some(c)) => find_item(&c.text),       // c.kind: Kind::Ean13, Kind::Ean8 or Kind::Qr
//!     Ok(None) => {}                            // cancelled
//!     Err(pda::Error::NotFound) => no_camera(), // there is none
//!     Err(_) => {}
//! }
//! ```
use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Error, Result};
use alloc::string::String;
use core::ffi::{c_char, c_int};

/// What to look for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    /// Barcodes on goods: EAN-13, UPC-A, EAN-8.
    Product,
    /// QR codes.
    Qr,
    /// Either.
    Any,
}

/// The kind of code read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// 13 digits; a UPC-A is its 12 with a 0 in front, as shops' systems keep it.
    Ean13,
    /// 8 digits.
    Ean8,
    /// A QR code's bytes, as text (invalid UTF-8 replaced).
    Qr,
}

/// A code read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code {
    pub kind: Kind,
    pub text: String,
}

/// The longest text a code gives.
pub const TEXT_MAX: usize = 4096;

/// Shows the dialog; `Ok(None)` if the user cancelled. `Err(Error::NotFound)`: no camera
/// (`pda::feature` says so first), and on a system older than revision 68;
/// `Err(Error::NoMemory)`: no room for the viewfinder.
pub fn code(title: &str, want: Want) -> Result<Option<Code>> {
    if api_version().1 < 68 {
        return Err(Error::NotFound);
    }
    let kinds = match want {
        Want::Product => sys::PDA_SCAN_PRODUCT,
        Want::Qr => sys::PDA_SCAN_QR,
        Want::Any => 0,
    } as c_int;
    let mut buf = alloc::vec![0u8; TEXT_MAX + 1];
    let p = buf.as_mut_ptr() as *mut c_char;
    let r = cstr::with(title, |t| pda_call!(scan_code(t, kinds, p, buf.len() as c_int)));
    let r = check(r)?;
    let kind = match r as u32 {
        0 => return Ok(None),
        x if x == sys::PDA_CODE_EAN13 as u32 => Kind::Ean13,
        x if x == sys::PDA_CODE_EAN8 as u32 => Kind::Ean8,
        _ => Kind::Qr,
    };
    Ok(Some(Code { kind, text: cstr::from_buf(&buf) }))
}
