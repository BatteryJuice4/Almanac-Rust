//! Mod Test: a test app for the module API (revision 7, `pda::module`) against the
//! simulator's Maker module (the OS's `sim/maker_fake.c`, `docs/maker.md`). It writes what
//! it found to `result.txt` and the module's news to `events.txt`; tests/modtest.txt
//! checks both with the simulator's `filehas`.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use pda::{module, App, Error, Event, ModuleEvent};

struct ModTest {
    events: String,
}

const ADS1115: u8 = 0x49;

/// A0 against ground on the 4.096 V range, single shot (as the OS's Lua maker.lua does),
/// in millivolts.
fn read_a0() -> Result<i32, Error> {
    let cfg: u16 = 0x8000 | 4 << 12 | 1 << 9 | 0x0100 | 7 << 5 | 3;
    module::i2c(ADS1115, &[1, (cfg >> 8) as u8, cfg as u8], &mut [])?;
    let mut c = [0u8; 2];
    module::i2c(ADS1115, &[0], &mut c)?;
    let code = i16::from_be_bytes(c) as i32;
    Ok(code * 4096 / 32768)
}

impl App for ModTest {
    fn start() -> Self {
        let mut out = String::new();
        match module::info() {
            Some(m) => out += &format!("name={} product={} baud={} ", m.name, m.product, m.baud),
            None => out += "none ",
        }
        if let Ok(d) = module::data() {
            out += &format!("ads=0x{:02x} ", d.get(1).copied().unwrap_or(0));
        }
        out += &format!("own={:?} ", module::i2c(0x50, &[0], &mut [0u8; 1]));
        out += &format!("absent={:?} ", module::i2c(0x22, &[0], &mut []));
        match read_a0() {
            Ok(mv) => out += &format!("a0={mv}mV "),
            Err(e) => out += &format!("a0={e:?} "),
        }
        out += &format!("uart={:?} ", module::uart_open(9600));
        out += &format!("sent={:?}", module::uart_write(b"hi"));
        let _ = pda::fs::write("result.txt", out.as_bytes());
        ModTest {
            events: String::new(),
        }
    }

    fn event(&mut self, e: &Event) {
        if let Event::Module(m) = e {
            self.events += match m {
                ModuleEvent::Ready => "ready ",
                ModuleEvent::Removed => "removed ",
                ModuleEvent::Int => "int ",
                ModuleEvent::Data => "data ",
                ModuleEvent::Other(_) => "other ",
            };
            let _ = pda::fs::write("events.txt", self.events.as_bytes());
        }
    }
}

pda::app!(ModTest);
