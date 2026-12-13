//! `cargo pda pack`: a one-file package (`<id>.<version>.pda`, the OS's docs/store.md and
//! os/pkgzip.h): the device build, then the files the device needs in a ZIP, deflated.
//! Left out, as Almanac Studio's Install to Card does: dot files, `src/`, `target/`,
//! `build/`, Cargo.toml, Cargo.lock, CMakeLists.txt and the simulator's `.so`.

use std::fs;
use std::path::{Path, PathBuf};

pub const MAX_BYTES: u64 = 4 * 1024 * 1024;
pub const MAX_FILES: usize = 256;
pub const MAX_DEPTH: usize = 4;

/// The package-relative files the device needs, sorted.
/// `old`: native code that this build did not make.
pub fn device_files(pkg: &Path, native: &str, old: &[String], with_so: bool) -> Result<Vec<String>, String> {
    let so = native.replace(".bin", ".so");
    let mut out = Vec::new();
    walk(pkg, pkg, &mut out)?;
    out.retain(|rel| {
        let top = rel.split('/').next().unwrap_or("");
        let skip_dir = rel.contains('/') && matches!(top, "src" | "target" | "build");
        let skip_file = matches!(rel.as_str(), "Cargo.toml" | "Cargo.lock" | "CMakeLists.txt") || (*rel == so && !with_so) || old.contains(rel);
        !skip_dir && !skip_file
    });
    out.sort();
    Ok(out)
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
    for e in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let e = e.map_err(|e| e.to_string())?;
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let p = e.path();
        if p.is_dir() {
            if dir == root && matches!(name.as_str(), "target" | "build" | "src") {
                continue;
            }
            walk(root, &p, out)?;
        } else {
            let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            out.push(rel);
        }
    }
    Ok(())
}

/// The rules the device checks (os/pkgzip.c), so a package it would refuse is never made.
pub fn check(files: &[(String, Vec<u8>)]) -> Result<u64, String> {
    if !files.iter().any(|(n, _)| n == "manifest.json") {
        return Err("no manifest.json".into());
    }
    if files.len() > MAX_FILES {
        return Err(format!("{} files: at most {MAX_FILES}", files.len()));
    }
    let mut total = 0u64;
    for (n, d) in files {
        let depth = n.matches('/').count();
        if depth > MAX_DEPTH
            || n.split('/').any(|p| p.is_empty() || p.starts_with('.'))
            || n.chars().any(|c| (c as u32) < 32 || c == '\u{7f}' || c == '\\' || c == ':')
        {
            return Err(format!("{n}: a name the device refuses"));
        }
        total += d.len() as u64;
    }
    if total > MAX_BYTES {
        return Err(format!("{total} bytes unpacked: at most {MAX_BYTES}"));
    }
    Ok(total)
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

/// A ZIP of `files` (name, data), each deflated unless that makes it bigger.
pub fn zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in files {
        let crc = crc32(data);
        let packed = miniz_oxide::deflate::compress_to_vec(data, 9);
        let (method, body): (u16, &[u8]) = if packed.len() < data.len() { (8, &packed) } else { (0, data) };
        let offset = out.len() as u32;
        let head = |v: &mut Vec<u8>, sig: u32, central: bool| {
            v.extend_from_slice(&sig.to_le_bytes());
            if central {
                v.extend_from_slice(&20u16.to_le_bytes()); // made by
            }
            v.extend_from_slice(&20u16.to_le_bytes()); // needed
            v.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 names
            v.extend_from_slice(&method.to_le_bytes());
            v.extend_from_slice(&0u32.to_le_bytes()); // time and date
            v.extend_from_slice(&crc.to_le_bytes());
            v.extend_from_slice(&(body.len() as u32).to_le_bytes());
            v.extend_from_slice(&(data.len() as u32).to_le_bytes());
            v.extend_from_slice(&(name.len() as u16).to_le_bytes());
            v.extend_from_slice(&0u16.to_le_bytes()); // extra
        };
        head(&mut out, 0x0403_4b50, false);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(body);
        head(&mut central, 0x0201_4b50, true);
        central.extend_from_slice(&[0; 6]); // comment length, disk, internal attributes
        central.extend_from_slice(&0u32.to_le_bytes()); // external attributes
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let dir_at = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&dir_at.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

/// The manifest's "version" ("0" without one).
pub fn version(manifest: &str) -> String {
    let Some(at) = manifest.find("\"version\"") else { return "0".into() };
    let rest = &manifest[at + 9..];
    let Some(q) = rest.find('"') else { return "0".into() };
    let rest = &rest[q + 1..];
    rest.split('"').next().unwrap_or("0").to_string()
}

/// Writes the package for folder `pkg` (named `<id>.pda`, or `id` given) to `out` or
/// `<pkg's parent>/<id>.<version>.pda`. Returns the file written.
pub fn pack(pkg: &Path, native: &str, old: &[String], with_so: bool, out: Option<PathBuf>) -> Result<PathBuf, String> {
    let names = device_files(pkg, native, old, with_so)?;
    let mut files = Vec::new();
    for n in names {
        let d = fs::read(pkg.join(&n)).map_err(|e| format!("{n}: {e}"))?;
        files.push((n, d));
    }
    // the simulator's .so (--sim) is for tests on a PC: not counted against the limits
    let so = native.replace(".bin", ".so");
    let device: Vec<(String, Vec<u8>)> = files.iter().filter(|(n, _)| *n != so).cloned().collect();
    let total = check(&device)?;
    let base = pkg.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let id = base.strip_suffix(".pda").unwrap_or(&base).to_string();
    let manifest = String::from_utf8_lossy(&files.iter().find(|(n, _)| n == "manifest.json").unwrap().1).into_owned();
    let out = out.unwrap_or_else(|| pkg.parent().unwrap_or(Path::new(".")).join(format!("{id}.{}.pda", version(&manifest))));
    let z = zip(&files);
    fs::write(&out, &z).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("cargo-pda: {} ({} files, {total} bytes unpacked, {} packed)", out.display(), files.len(), z.len());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        let ok = vec![("manifest.json".to_string(), b"{}".to_vec()), ("a/b.txt".to_string(), vec![1; 10])];
        assert_eq!(check(&ok), Ok(12));
        let dot = vec![("manifest.json".to_string(), vec![]), ("a/.x".to_string(), vec![])];
        assert!(check(&dot).is_err());
        let up = vec![("manifest.json".to_string(), vec![]), ("../x".to_string(), vec![])];
        assert!(check(&up).is_err());
        assert!(check(&[("main.lua".to_string(), vec![])]).is_err());
        assert_eq!(version(r#"{"name": "T", "version": "1.2", "api": 1}"#), "1.2");
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn zip_is_readable() {
        // the same shape os/zip.c reads: deflated text, a stored binary, a folder
        let files = vec![
            ("manifest.json".to_string(), b"{\"name\": \"T\"} ".repeat(20)),
            ("app.bin".to_string(), (0..=255u8).collect()),
        ];
        let z = zip(&files);
        assert_eq!(&z[..4], &[0x50, 0x4b, 3, 4]);
        assert_eq!(u16::from_le_bytes([z[8], z[9]]), 8); // deflated
        let end = z.len() - 22;
        assert_eq!(&z[end..end + 4], &[0x50, 0x4b, 5, 6]);
        assert_eq!(u16::from_le_bytes([z[end + 10], z[end + 11]]), 2);
        // the central directory: each entry 46 bytes plus its name, one after the other
        let mut at = u32::from_le_bytes([z[end + 16], z[end + 17], z[end + 18], z[end + 19]]) as usize;
        for (name, _) in &files {
            assert_eq!(&z[at..at + 4], &[0x50, 0x4b, 1, 2]);
            let n = u16::from_le_bytes([z[at + 28], z[at + 29]]) as usize;
            assert_eq!(&z[at + 46..at + 46 + n], name.as_bytes());
            at += 46 + n;
        }
        assert_eq!(at, end);
    }
}
