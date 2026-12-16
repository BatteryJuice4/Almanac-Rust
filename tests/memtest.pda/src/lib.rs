//! Mem Test: pda::memory (revision 46) for a native app, checked through the file it writes:
//! the figures make sense, and taking 256 KB shows in `used` and `peak` and giving it back
//! lowers `used` but not `peak`.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::vec::Vec;
use pda::{App, Event};

struct MemTest;

fn sane(m: &pda::Memory) -> bool {
    m.used <= m.peak && m.used <= m.total && m.largest <= m.total && m.total > 0
}

impl App for MemTest {
    fn start() -> Self {
        let before = pda::memory().unwrap_or_default();
        let big: Vec<u8> = alloc::vec![7u8; 256 * 1024];
        let during = pda::memory().unwrap_or_default();
        let kept = big.iter().map(|&b| b as u32).sum::<u32>(); // keep `big` alive till here
        drop(big);
        let after = pda::memory().unwrap_or_default();
        let grew = during.used >= before.used + 256 * 1024;
        let fell = after.used + 256 * 1024 <= during.used && after.peak >= during.used;
        let text = format!(
            "sane={} grew={} fell={} kept={}",
            sane(&before) && sane(&during) && sane(&after),
            grew,
            fell,
            kept
        );
        let _ = pda::fs::write("result.txt", text);
        MemTest
    }

    fn event(&mut self, _e: &Event) {}
}

pda::app!(MemTest);
