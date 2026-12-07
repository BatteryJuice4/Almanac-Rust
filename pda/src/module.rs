//! The expansion module (pda.h revision 7, the OS's `docs/maker.md`): what is plugged in,
//! its serial port, and the chips on its I2C.
//!
//! Any module can be plugged in: check [`Info::vendor`] and [`Info::product`] before
//! talking to it. News from it arrives as [`crate::Event::Module`]. On a system older than
//! revision 7, [`info`] is `None` and the rest give [`Error::NotFound`].
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_int, c_void};

use crate::sys::{self, pda_call};
use crate::{api_version, check, Error, Result};

/// What the module's ID says about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    /// 0x0001: Almanac's own modules; 0xFFFF: experiments.
    pub vendor: u16,
    /// Per vendor (the OS's `docs/expansion.md` lists the known ones).
    pub product: u16,
    /// Its hardware revision.
    pub revision: u8,
    /// What its ID asks for: the `FLAG_*` bits.
    pub flags: u8,
    /// The most current it draws from the switched 3.3 V, mA.
    pub max_ma: u16,
    /// Its UART's speed (0: no UART).
    pub baud: u32,
    /// The app it opens: a built-in app's name or an installed app's id.
    pub app: String,
    /// Its name, as shown to the user.
    pub name: String,
    /// It is powered now.
    pub powered: bool,
}

pub const FLAG_UART: u8 = sys::PDA_MODULE_F_UART as u8;
pub const FLAG_SPI: u8 = sys::PDA_MODULE_F_SPI as u8;
pub const FLAG_INT: u8 = sys::PDA_MODULE_F_INT as u8;
/// Its app opens when it is plugged in.
pub const FLAG_OPEN: u8 = sys::PDA_MODULE_F_OPEN as u8;
/// It is powered only while its app runs (or an app talks to it).
pub const FLAG_APP_POWER: u8 = sys::PDA_MODULE_F_APP_POWER as u8;
/// The module-specific bytes of its ID, at most.
pub const DATA_SIZE: usize = sys::PDA_MODULE_DATA_SIZE as usize;

fn new_enough() -> bool {
    api_version().1 >= 7
}

fn text(field: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = field
        .iter()
        .map(|&c| c as u8)
        .take_while(|&b| b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The module plugged in, or `None`.
pub fn info() -> Option<Info> {
    if !new_enough() {
        return None;
    }
    // SAFETY: an all-zero pda_module_t is valid (integers and character arrays).
    let mut m: sys::pda_module_t = unsafe { core::mem::zeroed() };
    if pda_call!(module_info(&mut m)) != 1 {
        return None;
    }
    Some(Info {
        vendor: m.vendor,
        product: m.product,
        revision: m.revision,
        flags: m.flags,
        max_ma: m.max_ma,
        baud: m.baud,
        app: text(&m.app),
        name: text(&m.name),
        powered: m.powered != 0,
    })
}

/// The module-specific bytes of its ID ([`DATA_SIZE`]; laid out by its maker).
pub fn data() -> Result<Vec<u8>> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    let mut buf = alloc::vec![0u8; DATA_SIZE];
    let n = check(pda_call!(module_data(
        buf.as_mut_ptr() as *mut c_void,
        DATA_SIZE as c_int
    )))?;
    buf.truncate(n as usize);
    Ok(buf)
}

/// Sets its UART's speed (`0`: the module's own). It goes back to the module's own when
/// the app stops. [`Error::Busy`] for modules the system drives itself.
pub fn uart_open(baud: u32) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    check(pda_call!(module_uart_open(baud))).map(|_| ())
}

/// Queues bytes on its UART; returns how many were taken (fewer when the queue is full).
pub fn uart_write(data: &[u8]) -> Result<usize> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    let n = data.len().min(i32::MAX as usize) as c_int;
    check(pda_call!(module_uart_write(
        data.as_ptr() as *const c_void,
        n
    )))
    .map(|n| n as usize)
}

/// The bytes that arrived (0: none). [`crate::ModuleEvent::Data`] says some are waiting;
/// it comes again only after a read has taken them all.
pub fn uart_read(buf: &mut [u8]) -> Result<usize> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    let cap = buf.len().min(i32::MAX as usize) as c_int;
    check(pda_call!(module_uart_read(
        buf.as_mut_ptr() as *mut c_void,
        cap
    )))
    .map(|n| n as usize)
}

/// One I2C transaction with a chip on the module: writes `tx` (if not empty), then fills
/// `rx` (if not empty). [`Error::Io`] when the chip does not answer, [`Error::Invalid`]
/// for the device's own addresses (0x34, 0x48, 0x50, 0x51) or above 0x7F.
pub fn i2c(addr: u8, tx: &[u8], rx: &mut [u8]) -> Result<()> {
    if !new_enough() {
        return Err(Error::NotFound);
    }
    if tx.len() > i32::MAX as usize || rx.len() > i32::MAX as usize {
        return Err(Error::Invalid);
    }
    let txp = if tx.is_empty() {
        core::ptr::null()
    } else {
        tx.as_ptr() as *const c_void
    };
    let rxp = if rx.is_empty() {
        core::ptr::null_mut()
    } else {
        rx.as_mut_ptr() as *mut c_void
    };
    check(pda_call!(module_i2c(
        addr,
        txp,
        tx.len() as c_int,
        rxp,
        rx.len() as c_int
    )))
    .map(|_| ())
}
