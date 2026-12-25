//! What the device can do, and where each thing comes from (revision 37, the OS's
//! `docs/porting.md`). One device has a GPS receiver built in, another gets it from an
//! expansion module, a third has none: ask for the feature, never for a module. Changes
//! arrive as [`crate::Event::Feature`]. An app says what it needs in its manifest:
//! `"uses": {"location": "needed", "camera": "optional"}`.

use crate::api_version;
use crate::sys::{self, pda_call};

/// Something a device can have. The comment's first word is its name in manifests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Feature {
    /// `wifi`: Wi-Fi.
    Wifi,
    /// `bluetooth`: Bluetooth.
    Bluetooth,
    /// `nfc`: NFC.
    Nfc,
    /// `remote`: Infrared remote control, learning and sending.
    Remote,
    /// `irbeam`: Beaming over infrared.
    IrBeam,
    /// `location`: GPS ([`crate::location`]).
    Location,
    /// `camera`: A camera.
    Camera,
    /// `microphone`: A microphone.
    Microphone,
    /// `speaker`: Plays recordings (not the beeper).
    Speaker,
    /// `mesh`: A Meshtastic radio.
    Mesh,
    /// `cellular`: Text messages.
    Cellular,
    /// `climate`: Temperature, humidity...
    Climate,
    /// `thermal`: A thermal camera.
    Thermal,
    /// `fingerprint`: A fingerprint reader.
    Fingerprint,
    /// `keyboard`: Keys to type on (not a Bluetooth keyboard).
    Keyboard,
    /// `serial`: A serial port for the user's own things.
    Serial,
    /// `color`: A screen that can show colors.
    Color,
    /// `touch`: A touchscreen.
    Touch,
    /// `light`: A screen light.
    Light,
    /// `sound`: A buzzer (revision 38, [`crate::sound`], [`crate::beep`]).
    Sound,
    /// `vibrate`: A vibration motor (revision 38).
    Vibrate,
    /// `card`: A memory card slot (a card may be out).
    Card,
    /// `modules`: The expansion connector.
    Modules,
    /// `radio`: An FM / AM radio (revision 69, [`crate::radio`]).
    Radio,
    /// One this version of the crate does not know.
    Other(u16),
}

/// Where a feature comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// It is part of the device.
    BuiltIn,
    /// The expansion module that is in brings it.
    Module,
}

impl Feature {
    pub(crate) fn from_raw(f: u16) -> Feature {
        match f as u32 {
            sys::PDA_FEAT_WIFI => Feature::Wifi,
            sys::PDA_FEAT_BLUETOOTH => Feature::Bluetooth,
            sys::PDA_FEAT_NFC => Feature::Nfc,
            sys::PDA_FEAT_REMOTE => Feature::Remote,
            sys::PDA_FEAT_IRBEAM => Feature::IrBeam,
            sys::PDA_FEAT_LOCATION => Feature::Location,
            sys::PDA_FEAT_CAMERA => Feature::Camera,
            sys::PDA_FEAT_MICROPHONE => Feature::Microphone,
            sys::PDA_FEAT_SPEAKER => Feature::Speaker,
            sys::PDA_FEAT_MESH => Feature::Mesh,
            sys::PDA_FEAT_CELLULAR => Feature::Cellular,
            sys::PDA_FEAT_CLIMATE => Feature::Climate,
            sys::PDA_FEAT_THERMAL => Feature::Thermal,
            sys::PDA_FEAT_FINGERPRINT => Feature::Fingerprint,
            sys::PDA_FEAT_KEYBOARD => Feature::Keyboard,
            sys::PDA_FEAT_SERIAL => Feature::Serial,
            sys::PDA_FEAT_COLOR => Feature::Color,
            sys::PDA_FEAT_TOUCH => Feature::Touch,
            sys::PDA_FEAT_LIGHT => Feature::Light,
            sys::PDA_FEAT_SOUND => Feature::Sound,
            sys::PDA_FEAT_VIBRATE => Feature::Vibrate,
            sys::PDA_FEAT_CARD => Feature::Card,
            sys::PDA_FEAT_MODULES => Feature::Modules,
            sys::PDA_FEAT_RADIO => Feature::Radio,
            _ => Feature::Other(f),
        }
    }

    fn raw(self) -> u32 {
        match self {
            Feature::Wifi => sys::PDA_FEAT_WIFI,
            Feature::Bluetooth => sys::PDA_FEAT_BLUETOOTH,
            Feature::Nfc => sys::PDA_FEAT_NFC,
            Feature::Remote => sys::PDA_FEAT_REMOTE,
            Feature::IrBeam => sys::PDA_FEAT_IRBEAM,
            Feature::Location => sys::PDA_FEAT_LOCATION,
            Feature::Camera => sys::PDA_FEAT_CAMERA,
            Feature::Microphone => sys::PDA_FEAT_MICROPHONE,
            Feature::Speaker => sys::PDA_FEAT_SPEAKER,
            Feature::Mesh => sys::PDA_FEAT_MESH,
            Feature::Cellular => sys::PDA_FEAT_CELLULAR,
            Feature::Climate => sys::PDA_FEAT_CLIMATE,
            Feature::Thermal => sys::PDA_FEAT_THERMAL,
            Feature::Fingerprint => sys::PDA_FEAT_FINGERPRINT,
            Feature::Keyboard => sys::PDA_FEAT_KEYBOARD,
            Feature::Serial => sys::PDA_FEAT_SERIAL,
            Feature::Color => sys::PDA_FEAT_COLOR,
            Feature::Touch => sys::PDA_FEAT_TOUCH,
            Feature::Light => sys::PDA_FEAT_LIGHT,
            Feature::Sound => sys::PDA_FEAT_SOUND,
            Feature::Vibrate => sys::PDA_FEAT_VIBRATE,
            Feature::Card => sys::PDA_FEAT_CARD,
            Feature::Modules => sys::PDA_FEAT_MODULES,
            Feature::Radio => sys::PDA_FEAT_RADIO,
            Feature::Other(f) => f as u32,
        }
    }
}

impl Source {
    pub(crate) fn from_raw(here: i32) -> Option<Source> {
        match here as u32 {
            sys::PDA_HERE_BUILTIN => Some(Source::BuiltIn),
            sys::PDA_HERE_MODULE => Some(Source::Module),
            _ => None,
        }
    }
}

/// Where the device has a feature now, or `None` when it has not (or the system is older
/// than revision 37). One that is here may still be switched off, as Wi-Fi.
pub fn feature(f: Feature) -> Option<Source> {
    if api_version().1 < 37 {
        return None;
    }
    Source::from_raw(pda_call!(feature(f.raw() as core::ffi::c_int)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_round_trip() {
        for n in 1..sys::PDA_FEAT_COUNT as u16 {
            let f = Feature::from_raw(n);
            assert!(!matches!(f, Feature::Other(_)), "no name for feature {n}");
            assert_eq!(f.raw(), n as u32);
        }
        assert_eq!(Feature::from_raw(999), Feature::Other(999));
        assert_eq!(Source::from_raw(0), None);
        assert_eq!(Source::from_raw(2), Some(Source::Module));
    }
}
