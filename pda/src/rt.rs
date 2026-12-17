//! The runtime behind [`app!`](crate::app): the entry the system calls, the app's state
//! between events, panics, and the memory allocator (pda_malloc on the device, the PC's counted in
//! the simulator).
use alloc::boxed::Box;
use core::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

use crate::sys;
use crate::{App, Event};

static STATE: AtomicPtr<()> = AtomicPtr::new(core::ptr::null_mut());
/// A panic happened: the app's state may be broken, so it gets no more calls.
static POISONED: AtomicBool = AtomicBool::new(false);

/// `pda__entry`: keeps the table, returns the app.
///
/// # Safety
/// Called by the system, once, with its table.
pub unsafe fn entry(
    api: *const sys::pda_api_table_t,
    app: &'static sys::pda_app_t,
) -> *const sys::pda_app_t {
    if api.is_null() || unsafe { (*api).version } != sys::PDA_API_VERSION {
        return core::ptr::null();
    }
    unsafe { sys::set_api(api) };
    POISONED.store(false, Ordering::Relaxed);
    #[cfg(not(target_os = "none"))]
    std::panic::set_hook(Box::new(|info| {
        let msg = alloc::format!("panic: {info}");
        crate::log(&msg);
        crate::crash_report(&msg); /* revision 48: PDA/logs/<id>.crash.txt */
    }));
    app
}

pub unsafe extern "C" fn start<T: App>() {
    guard(|| {
        let app = Box::new(T::start());
        STATE.store(Box::into_raw(app) as *mut (), Ordering::Release);
    });
}

pub unsafe extern "C" fn event<T: App>(e: *const sys::pda_event_t) {
    let p = STATE.load(Ordering::Acquire) as *mut T;
    if p.is_null() || e.is_null() || POISONED.load(Ordering::Relaxed) {
        return;
    }
    // SAFETY: the system passes a valid event; p is the app made by start().
    let ev = Event::from_raw(unsafe { &*e });
    guard(|| unsafe { (*p).event(&ev) });
}

pub unsafe extern "C" fn stop<T: App>() {
    let p = STATE.swap(core::ptr::null_mut(), Ordering::AcqRel) as *mut T;
    if !p.is_null() {
        // SAFETY: made by Box::into_raw in start().
        let mut app = unsafe { Box::from_raw(p) };
        if !POISONED.load(Ordering::Relaxed) {
            guard(|| app.stop());
        }
        if !POISONED.load(Ordering::Relaxed) {
            drop(app);
        } else {
            core::mem::forget(app); // its memory goes with the app's anyway
        }
    }
    crate::ctl::forget_all();
}

/// Runs app code. In the simulator a panic is caught: the app shows an alert and ends,
/// the simulator goes on. On the device, see the panic handler below.
pub(crate) fn guard(f: impl FnOnce()) {
    #[cfg(not(target_os = "none"))]
    {
        if POISONED.load(Ordering::Relaxed) {
            return;
        }
        if std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).is_err() {
            POISONED.store(true, Ordering::Relaxed);
            crate::alert(
                crate::AlertKind::Error,
                "App Error",
                "The app stopped (a panic; see the log).",
                "OK",
            );
            crate::exit();
        }
    }
    #[cfg(target_os = "none")]
    f()
}

// ---- The device -----------------------------------------------------------------------

/// A panic on the device cannot unwind back into the system, and the app cannot simply
/// return: it logs the message, shows it, and restarts the device (the user's data is on
/// the card and in flash; only this app's unsaved state is lost). Untested on hardware.
#[cfg(target_os = "none")]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    use core::fmt::Write;
    struct Buf([u8; 160], usize);
    impl Write for Buf {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            for &b in s.as_bytes() {
                if self.1 < self.0.len() - 1 {
                    self.0[self.1] = b;
                    self.1 += 1;
                }
            }
            Ok(())
        }
    }
    let mut b = Buf([0; 160], 0);
    let _ = write!(b, "panic: {}", info);
    let msg = core::str::from_utf8(&b.0[..b.1]).unwrap_or("panic");
    if !POISONED.swap(true, Ordering::Relaxed) {
        crate::log(msg);
        crate::crash_report(msg); // revision 48: on the card before the restart
        crate::alert(crate::AlertKind::Error, "App Error", msg, "Restart");
    }
    // SCB->AIRCR: VECTKEY | SYSRESETREQ (Armv8-M Architecture Reference Manual, B3.2).
    unsafe { core::ptr::write_volatile(0xE000_ED0C as *mut u32, 0x05FA_0004) };
    loop {
        core::hint::spin_loop();
    }
}

#[cfg(target_os = "none")]
mod heap {
    use crate::sys::pda_call;
    use core::alloc::{GlobalAlloc, Layout};
    use core::ffi::c_void;

    /// Memory from pda_malloc: zeroed, 8-byte aligned, all released when the app stops.
    /// Bigger alignments over-allocate and keep the real block's address just before.
    struct PdaAlloc;

    const WORD: usize = core::mem::size_of::<usize>();

    unsafe impl GlobalAlloc for PdaAlloc {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            if l.align() <= 8 {
                return pda_call!(malloc(l.size())) as *mut u8;
            }
            let Some(n) = l.size().checked_add(l.align()) else {
                return core::ptr::null_mut();
            };
            let p = pda_call!(malloc(n)) as usize;
            if p == 0 {
                return core::ptr::null_mut();
            }
            let a = (p + l.align()) & !(l.align() - 1); // at least 8 bytes after p
            unsafe { *((a - WORD) as *mut usize) = p };
            a as *mut u8
        }

        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
            unsafe { self.alloc(l) } // pda_malloc's blocks are zeroed
        }

        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            let real = if l.align() <= 8 {
                p as usize
            } else {
                unsafe { *((p as usize - WORD) as *const usize) }
            };
            pda_call!(free(real as *mut c_void))
        }

        unsafe fn realloc(&self, p: *mut u8, l: Layout, new_size: usize) -> *mut u8 {
            if l.align() <= 8 {
                return pda_call!(realloc(p as *mut c_void, new_size)) as *mut u8;
            }
            let Ok(nl) = Layout::from_size_align(new_size, l.align()) else {
                return core::ptr::null_mut();
            };
            let q = unsafe { self.alloc(nl) };
            if !q.is_null() {
                unsafe {
                    core::ptr::copy_nonoverlapping(p, q, l.size().min(new_size));
                    self.dealloc(p, l);
                }
            }
            q
        }
    }

    #[global_allocator]
    static HEAP: PdaAlloc = PdaAlloc;
}

/// In the simulator: the PC's allocator, counted, so the simulator's `memory` script
/// command and Almanac Studio can tell how much the app's own code uses (on the device it
/// is part of pda_malloc's figures).
#[cfg(not(target_os = "none"))]
pub(crate) mod heap {
    use core::alloc::{GlobalAlloc, Layout};
    use core::sync::atomic::{AtomicUsize, Ordering};
    use std::alloc::System;

    static IN_USE: AtomicUsize = AtomicUsize::new(0);
    static PEAK: AtomicUsize = AtomicUsize::new(0);

    struct Counted;

    fn more(n: usize) {
        let now = IN_USE.fetch_add(n, Ordering::Relaxed) + n;
        PEAK.fetch_max(now, Ordering::Relaxed);
    }

    unsafe impl GlobalAlloc for Counted {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            let p = unsafe { System.alloc(l) };
            if !p.is_null() {
                more(l.size());
            }
            p
        }

        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
            let p = unsafe { System.alloc_zeroed(l) };
            if !p.is_null() {
                more(l.size());
            }
            p
        }

        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            unsafe { System.dealloc(p, l) };
            IN_USE.fetch_sub(l.size(), Ordering::Relaxed);
        }

        unsafe fn realloc(&self, p: *mut u8, l: Layout, new_size: usize) -> *mut u8 {
            let q = unsafe { System.realloc(p, l, new_size) };
            if !q.is_null() {
                IN_USE.fetch_sub(l.size(), Ordering::Relaxed);
                more(new_size);
            }
            q
        }
    }

    #[global_allocator]
    static HEAP: Counted = Counted;

    /// Bytes the app's Rust code has now and has had at most ([`crate::memory`]).
    pub(crate) fn counts() -> (usize, usize) {
        (IN_USE.load(Ordering::Relaxed), PEAK.load(Ordering::Relaxed))
    }

    /// `pda__heap`: bytes the app's Rust code has now and has had at most (the simulator
    /// looks it up; not part of pda.h).
    ///
    /// # Safety
    /// Both pointers are valid or null.
    #[no_mangle]
    pub unsafe extern "C" fn pda__heap(in_use: *mut usize, peak: *mut usize) {
        if !in_use.is_null() {
            unsafe { *in_use = IN_USE.load(Ordering::Relaxed) };
        }
        if !peak.is_null() {
            unsafe { *peak = PEAK.load(Ordering::Relaxed) };
        }
    }
}
