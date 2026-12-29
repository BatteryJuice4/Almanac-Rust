//! Borrowed buttons (pda.h revision 73): while it is open, an app can take buttons the system
//! keeps, as Palm games took the quick buttons: a PDA's four front buttons, a phone's three
//! shortcut keys, its soft keys and its number keys. A borrowed button arrives as
//! [`crate::Event::KeyDown`] / [`crate::Event::KeyUp`] with [`Key::App`], [`Key::Soft`],
//! [`Key::Number`], [`Key::Star`] or [`Key::Hash`] and does nothing else. They are given back
//! when the app closes; a dialog it opens has the keys as usual. Power, Home, the volume keys
//! and a phone's OK, Back, Call and End are never lent.
//!
//! ```ignore
//! use pda::keys::{self, Keys};
//! let lent = keys::borrow(Keys::APP | Keys::SOFT);
//! if lent.has(pda::Key::App(1)) { /* fire with the first button */ }
//! ```

use crate::sys::{self, pda_call};
use crate::{api_version, Key};

/// A set of buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys(pub u32);

impl Keys {
    pub const NONE: Keys = Keys(0);
    /// The front buttons (a phone's shortcut keys).
    pub const APP: Keys = Keys(0xF << sys::PDA_KEY_APP1);
    /// A phone's two soft keys.
    pub const SOFT: Keys = Keys(0x3 << sys::PDA_KEY_SOFT1);
    /// A phone's number keys, * and #.
    pub const NUMBERS: Keys =
        Keys((0x3FF << sys::PDA_KEY_0) | (1 << sys::PDA_KEY_STAR) | (1 << sys::PDA_KEY_HASH));

    /// One key.
    pub fn of(key: Key) -> Keys {
        let k = key.raw();
        Keys(if k < 32 { 1 << k } else { 0 })
    }

    pub fn has(self, key: Key) -> bool {
        Keys::of(key).0 & self.0 != 0 && Keys::of(key).0 != 0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl core::ops::BitOr for Keys {
    type Output = Keys;
    fn bitor(self, o: Keys) -> Keys {
        Keys(self.0 | o.0)
    }
}

impl From<Key> for Keys {
    fn from(k: Key) -> Keys {
        Keys::of(k)
    }
}

fn new_enough() -> bool {
    api_version().1 >= 73
}

/// Borrows `keys`, replacing what was borrowed ([`Keys::NONE`] gives them back). Returns the
/// keys lent: those this device has (none on a system older than revision 73).
pub fn borrow(keys: Keys) -> Keys {
    if !new_enough() {
        return Keys::NONE;
    }
    Keys(pda_call!(keys_borrow(keys.0)))
}

/// The keys held now: the arrows and the borrowed keys.
pub fn held() -> Keys {
    if !new_enough() {
        return Keys::NONE;
    }
    Keys(pda_call!(keys_held()))
}
