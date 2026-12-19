//! Crypt Test: a test app for the cryptography (revision 21, `pda::crypto`). Opens a box
//! sealed on a PC with Python's cryptography package (the same one the OS's Lua test
//! opens), seals and opens its own, and checks that changes and wrong keys are refused;
//! writes one fact a line into `result.txt` for tests/cryptest.txt's `filehas`.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use pda::crypto;
use pda::{App, Error, Event};

const PC_KEY: &str = "a3578d7c341bee3e32a0aca10aa8b842dea32df30882820c782655cae8617735";
const PC_BOX: &str =
    "000102030405060708090a0b47c50103e262e15bfae69253d5b071e1796159fa829415e4008be905a5b8";

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(h: &str) -> Vec<u8> {
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
        .collect()
}

fn key_from(pw: &str) -> [u8; 32] {
    let mut k = [0u8; 32];
    crypto::pbkdf2(pw.as_bytes(), b"almanac-salt-16b", 1000, &mut k).unwrap();
    k
}

struct CryptTest;

impl App for CryptTest {
    fn start() -> Self {
        let mut out = String::new();
        out += &format!("sha256 {}\n", &hex(&crypto::sha256(b"abc").unwrap())[..16]);
        let mac =
            crypto::hmac_sha256(b"key", b"The quick brown fox jumps over the lazy dog").unwrap();
        out += &format!("hmac {}\n", &hex(&mac)[..16]);
        let key = key_from("hunter2");
        out += &format!("pbkdf2 matches PC: {}\n", hex(&key) == PC_KEY);
        match crypto::decrypt(&key, &unhex(PC_BOX), b"v1") {
            Ok(t) => out += &format!("PC box: {}\n", String::from_utf8_lossy(&t)),
            Err(e) => out += &format!("PC box: {e:?}\n"),
        }
        let mine = crypto::encrypt(&key, b"Sealed in Rust", b"v1").unwrap();
        out += &format!("sealed {} bytes\n", mine.len());
        let back = crypto::decrypt(&key, &mine, b"v1").unwrap();
        out += &format!("opened: {}\n", String::from_utf8_lossy(&back));
        let again = crypto::encrypt(&key, b"Sealed in Rust", b"v1").unwrap();
        out += &format!("new IV each time: {}\n", again[..12] != mine[..12]);
        let mut bad = mine.clone();
        bad[15] ^= 1;
        out += &format!(
            "changed byte: {:?}\n",
            crypto::decrypt(&key, &bad, b"v1").err()
        );
        out += &format!(
            "wrong key: {:?}\n",
            crypto::decrypt(&key_from("hunter3"), &mine, b"v1").err()
        );
        out += &format!(
            "other aad: {:?}\n",
            crypto::decrypt(&key, &mine, b"v2").err()
        );
        out += &format!("short: {:?}\n", crypto::decrypt(&key, b"abc", b"").err());
        let mut big = alloc::vec![0u8; 5000]; // more than one call's 4096
        crypto::random_bytes(&mut big).unwrap();
        out += &format!("random tail set: {}\n", big[4096..].iter().any(|&b| b != 0));
        let mut zero = [0u8; 0];
        out += &format!(
            "bad pbkdf2: {:?}\n",
            crypto::pbkdf2(b"x", b"y", 0, &mut zero).err()
        );
        let mut k = key;
        crypto::wipe(&mut k);
        out += &format!("wiped: {}\n", k.iter().all(|&b| b == 0));
        out += &format!(
            "app key: {}\n",
            match crypto::app_key() {
                Ok(k) => k.iter().map(|b| format!("{:02x}", b)).collect::<String>(),
                Err(e) => format!("{:?}", e),
            }
        );
        let _ = Error::Auth;
        let _ = pda::fs::write("result.txt", out.as_bytes());
        CryptTest
    }

    fn event(&mut self, _e: &Event) {}
}

pda::app!(CryptTest);
