//! cargo-pda: builds Almanac apps written in Rust.
//!
//!   cargo pda build [--sim] [--device] [--for arm,riscv32|all] [--release] [--manifest-path Cargo.toml] [--out DIR]
//!   cargo pda new NAME [--sdk DIR]
//!   cargo pda bin APP.ELF APP.BIN
//!   cargo pda pack [--sim] [--for arm,riscv32|all] [--manifest-path Cargo.toml] [--out FILE.pda]
//!
//! `pack` builds for the device, then writes a one-file package (`<id>.<version>.pda`
//! beside the package folder: the files the device needs, zipped; pack.rs). `--sim` also
//! puts in the simulator's `.so`, for testing store installs in the simulator.
//!
//! `build --sim` makes the simulator's `app.so` (a host cdylib), `--device` the device's
//! `app.bin` (a thumbv8m staticlib, linked at address 0 with rust-lld and the SDK's
//! pda_app.ld, then converted); with neither, both. Results go in the package folder
//! (the one with manifest.json), or `--out`. The app's file name comes from the
//! manifest's "native" (app.bin; the simulator's is the same with .so). `--for` names other
//! processors than Arm to build for: riscv32 makes `app.riscv32.bin` (riscv32imac).
mod pack;
mod pdabin;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};


/// A kind of processor devices have: the name for `--for`, what its file's name has before the
/// `.bin`, the Rust target, and what the linker must be told (the OS's sdk/include/pda_native.h).
struct Machine {
    name: &'static str,
    part: &'static str,
    target: &'static str,
    link: &'static [&'static str],
}

const MACHINES: &[Machine] = &[
    Machine {
        name: "arm",
        part: "",
        target: "thumbv8m.main-none-eabihf",
        link: &[],
    },
    Machine {
        name: "riscv32",
        part: ".riscv32",
        target: "riscv32imac-unknown-none-elf",
        link: &["--no-relax"], // relaxing assumes the app stays at address 0
    },
];

/// `--for arm,riscv32` or `--for all`.
fn machines(list: &str) -> Result<Vec<&'static Machine>, String> {
    if list == "all" {
        return Ok(MACHINES.iter().collect());
    }
    list.split(',')
        .map(|n| {
            MACHINES
                .iter()
                .find(|m| m.name == n)
                .ok_or_else(|| format!("--for: unknown processor {n} (arm, riscv32 or all)"))
        })
        .collect()
}
const LINKER_SCRIPT: &str = include_str!("../../os/sdk/native/pda_app.ld");
const SDK_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("pda") {
        args.remove(0); // run as `cargo pda ...`
    }
    let r = match args.first().map(String::as_str) {
        Some("build") => build(&args[1..]),
        Some("new") => new(&args[1..]),
        Some("pack") => pack_cmd(&args[1..]),
        Some("bin") if args.len() == 3 => bin(Path::new(&args[1]), Path::new(&args[2])),
        // The SDK's folder (its pda crate, examples and tests), for tools such as Almanac
        // Studio that copy its examples.
        Some("sdk") if args.len() == 1 => fs::canonicalize(SDK_DIR)
            .map(|p| println!("{}", p.display()))
            .map_err(|e| format!("{SDK_DIR}: {e}")),
        _ => Err(USAGE.into()),
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("cargo-pda: {e}");
            ExitCode::FAILURE
        }
    }
}

const USAGE: &str = "usage:
  cargo pda build [--sim] [--device] [--for arm,riscv32|all] [--release] [--manifest-path Cargo.toml] [--out DIR]
  cargo pda new NAME [--sdk DIR]
  cargo pda bin APP.ELF APP.BIN
  cargo pda pack [--sim] [--for arm,riscv32|all] [--manifest-path Cargo.toml] [--out FILE.pda]
  cargo pda sdk                (prints the SDK's folder)";

struct Opts {
    sim: bool,
    device: bool,
    machines: Vec<&'static Machine>,
    release: bool,
    manifest: PathBuf,
    out: Option<PathBuf>,
}

fn build(args: &[String]) -> Result<(), String> {
    let mut o = Opts {
        sim: false,
        device: false,
        machines: vec![&MACHINES[0]],
        release: false,
        manifest: "Cargo.toml".into(),
        out: None,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--sim" => o.sim = true,
            "--device" => o.device = true,
            "--for" => {
                o.device = true;
                o.machines = machines(it.next().ok_or("--for needs a processor")?)?;
            }
            "--release" => o.release = true,
            "--manifest-path" => {
                o.manifest = it.next().ok_or("--manifest-path needs a file")?.into()
            }
            "--out" => o.out = Some(it.next().ok_or("--out needs a folder")?.into()),
            _ => return Err(format!("unknown option {a}\n{USAGE}")),
        }
    }
    if !o.sim && !o.device {
        o.sim = true;
        o.device = true;
    }
    let manifest =
        fs::canonicalize(&o.manifest).map_err(|e| format!("{}: {e}", o.manifest.display()))?;
    let pkg = manifest.parent().unwrap().to_path_buf();
    let out = match &o.out {
        Some(d) => {
            fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
            fs::canonicalize(d).map_err(|e| e.to_string())?
        }
        None => pkg.clone(),
    };
    let native = native_name(&pkg)?;
    if o.sim {
        let lib = cargo_lib(&manifest, "cdylib", None, o.release, &[])?;
        let so = out.join(native.replace(".bin", ".so"));
        fs::copy(&lib, &so).map_err(|e| format!("{}: {e}", so.display()))?;
        println!("cargo-pda: {} (simulator)", so.display());
    }
    if o.device {
        // Device builds are always optimized, without unwinding.
        let cfg = [
            "profile.release.panic=\"abort\"",
            "profile.release.opt-level=\"s\"",
            "profile.release.lto=true",
            "profile.release.codegen-units=1",
            "profile.release.debug=false",
        ];
        for m in &o.machines {
            check_target(m.target)?;
            let lib = cargo_lib(&manifest, "staticlib", Some(m.target), true, &cfg)?;
            let dir = lib.parent().unwrap();
            let ld = dir.join("pda_app.ld");
            fs::write(&ld, LINKER_SCRIPT).map_err(|e| e.to_string())?;
            let elf = dir.join(native.replace(".bin", ".elf"));
            let lld = rust_lld()?;
            let st = Command::new(&lld)
                .args(["-flavor", "gnu", "--emit-relocs", "--gc-sections"])
                .args(m.link)
                .arg("-T")
                .arg(&ld)
                .arg(&lib)
                .arg("-o")
                .arg(&elf)
                .status()
                .map_err(|e| format!("{}: {e}", lld.display()))?;
            if !st.success() {
                return Err("linking failed".into());
            }
            bin(&elf, &out.join(native.replace(".bin", &format!("{}.bin", m.part))))?;
        }
    }
    Ok(())
}

fn pack_cmd(args: &[String]) -> Result<(), String> {
    let mut manifest = PathBuf::from("Cargo.toml");
    let mut out = None;
    let mut sim = false;
    let mut list = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--sim" => sim = true,
            "--for" => list = Some(it.next().ok_or("--for needs a processor")?.clone()),
            "--manifest-path" => manifest = it.next().ok_or("--manifest-path needs a file")?.into(),
            "--out" => out = Some(PathBuf::from(it.next().ok_or("--out needs a file")?)),
            _ => return Err(format!("unknown option {a}\n{USAGE}")),
        }
    }
    let m = manifest.to_string_lossy().into_owned();
    let mut b = vec!["--manifest-path".to_string(), m];
    if !sim {
        b.push("--device".into());
        if let Some(l) = &list {
            b.extend(["--for".into(), l.clone()]);
        }
    } else {
        b.push("--release".into()); // --sim: both, the .so optimized, for the simulator's tests
    }
    build(&b)?;
    let full = fs::canonicalize(&manifest).map_err(|e| e.to_string())?;
    let pkg = full.parent().unwrap();
    let native = native_name(pkg)?;
    // Only what was just built: another processor's file may be left from an older build.
    let built = match (&list, sim) {
        (Some(l), false) => machines(l)?,
        _ => vec![&MACHINES[0]],
    };
    let old: Vec<String> = MACHINES
        .iter()
        .filter(|m| !built.iter().any(|b| b.name == m.name))
        .map(|m| native.replace(".bin", &format!("{}.bin", m.part)))
        .collect();
    pack::pack(pkg, &native, &old, sim, out).map(|_| ())
}

/// The manifest's "native" file name (app.bin when the manifest has none).
fn native_name(pkg: &Path) -> Result<String, String> {
    let path = pkg.join("manifest.json");
    let m = fs::read_to_string(&path).map_err(|e| {
        format!(
            "{}: {e} (an app package needs a manifest.json)",
            path.display()
        )
    })?;
    let Some(at) = m.find("\"native\"") else {
        return Err(format!(
            "{}: no \"native\": \"app.bin\" (a native app needs one)",
            path.display()
        ));
    };
    let rest = m[at + 8..]
        .trim_start()
        .strip_prefix(':')
        .map(str::trim_start)
        .unwrap_or("");
    let name = rest
        .strip_prefix('"')
        .and_then(|r| r.split('"').next())
        .unwrap_or("");
    if !(5..=15).contains(&name.len()) || !name.ends_with(".bin") || name.contains('/') {
        return Err(format!(
            "{}: \"native\" must be a file name ending in .bin, up to 15 characters",
            path.display()
        ));
    }
    Ok(name.to_string())
}

/// `cargo rustc --lib --crate-type KIND`; the file it made.
fn cargo_lib(
    manifest: &Path,
    kind: &str,
    target: Option<&str>,
    release: bool,
    cfg: &[&str],
) -> Result<PathBuf, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut c = Command::new(cargo);
    c.args([
        "rustc",
        "--lib",
        "--crate-type",
        kind,
        "--message-format=json-render-diagnostics",
    ]);
    c.arg("--manifest-path").arg(manifest);
    if let Some(t) = target {
        c.args(["--target", t]);
    }
    if release {
        c.arg("--release");
    }
    for k in cfg {
        c.args(["--config", k]);
    }
    let out = c
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("cargo: {e}"))?;
    if !out.status.success() {
        if target.is_some()
            && String::from_utf8_lossy(&out.stdout).contains("can't find crate for `core`")
        {
            return Err(format!(
                "the device target is missing: rustup target add {}",
                target.unwrap_or("")
            ));
        }
        return Err("the build failed".into());
    }
    let ext: &[&str] = if kind == "staticlib" {
        &[".a"]
    } else {
        &[".so", ".dylib", ".dll"]
    };
    let want = format!("\"manifest_path\":\"{}\"", manifest.display());
    let mut found = None;
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        if !line.contains("\"reason\":\"compiler-artifact\"") || !line.contains(&want) {
            continue;
        }
        if let Some(f) = line.find("\"filenames\":[").map(|i| &line[i + 13..]) {
            for name in f.split(']').next().unwrap_or("").split(',') {
                let name = name.trim_matches('"');
                if ext.iter().any(|e| name.ends_with(e)) {
                    found = Some(PathBuf::from(name));
                }
            }
        }
    }
    found.ok_or_else(|| format!("cargo made no {kind} for {}", manifest.display()))
}

/// The device target's libraries are installed in the toolchain that builds the app.
fn check_target(target: &str) -> Result<(), String> {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let o = Command::new(&rustc)
        .args(["--print", "sysroot"])
        .output()
        .map_err(|e| format!("rustc: {e}"))?;
    let sysroot = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if Path::new(&sysroot)
        .join("lib/rustlib")
        .join(target)
        .exists()
    {
        return Ok(());
    }
    Err(format!(
        "the device target is not installed in {sysroot}: rustup target add {target} \
         (a distribution's Rust has no device target: use rustup's, ~/.cargo/bin first on PATH)"
    ))
}

/// rust-lld from the toolchain that builds the app.
fn rust_lld() -> Result<PathBuf, String> {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let q = |args: &[&str]| -> Result<String, String> {
        let o = Command::new(&rustc)
            .args(args)
            .output()
            .map_err(|e| format!("rustc: {e}"))?;
        Ok(String::from_utf8_lossy(&o.stdout).into_owned())
    };
    let sysroot = q(&["--print", "sysroot"])?.trim().to_string();
    let vv = q(&["-vV"])?;
    let host = vv
        .lines()
        .find_map(|l| l.strip_prefix("host: "))
        .ok_or("rustc -vV: no host")?;
    let exe = if cfg!(windows) {
        "rust-lld.exe"
    } else {
        "rust-lld"
    };
    let p = Path::new(&sysroot)
        .join("lib/rustlib")
        .join(host)
        .join("bin")
        .join(exe);
    if p.exists() {
        Ok(p)
    } else {
        Err(format!(
            "{} not found (it comes with rustup's toolchains)",
            p.display()
        ))
    }
}

fn bin(elf: &Path, out: &Path) -> Result<(), String> {
    let data = fs::read(elf).map_err(|e| format!("{}: {e}", elf.display()))?;
    let (bytes, s) = pdabin::convert(
        &data,
        pda_sys::PDA_API_VERSION as u16,
        pda_sys::PDA_API_REVISION as u16,
    )?;
    fs::write(out, bytes).map_err(|e| format!("{}: {e}", out.display()))?;
    println!(
        "cargo-pda: {}: {} bytes of code and data, {} zero-filled, {} address words, {} {}",
        out.display(),
        s.image,
        s.bss,
        s.words,
        s.upper,
        if s.riscv { "LUI" } else { "MOVT" }
    );
    Ok(())
}

// ---- cargo pda new ----------------------------------------------------------------------

fn new(args: &[String]) -> Result<(), String> {
    let mut name = None;
    let mut sdk = PathBuf::from(SDK_DIR);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--sdk" => sdk = it.next().ok_or("--sdk needs a folder")?.into(),
            _ if name.is_none() && !a.starts_with('-') => name = Some(a.clone()),
            _ => return Err(format!("unknown option {a}\n{USAGE}")),
        }
    }
    let name = name.ok_or(USAGE)?;
    let base = name.trim_end_matches(".pda");
    let crate_name: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    if crate_name.is_empty() || !crate_name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return Err("the name must start with a letter".into());
    }
    let dir = PathBuf::from(format!("{base}.pda"));
    if dir.exists() {
        return Err(format!("{} already exists", dir.display()));
    }
    let sdk = fs::canonicalize(&sdk).map_err(|e| format!("{}: {e}", sdk.display()))?;
    let title: String = base.chars().take(20).collect();
    let files = template(&crate_name, &title, &sdk.join("pda"));
    fs::create_dir_all(dir.join("src")).map_err(|e| e.to_string())?;
    for (path, text) in files {
        fs::write(dir.join(path), text).map_err(|e| e.to_string())?;
    }
    println!(
        "cargo-pda: made {} (build it with: cargo pda build --manifest-path {}/Cargo.toml)",
        dir.display(),
        dir.display()
    );
    Ok(())
}

/// A new app's files. Almanac Studio's Rust template is the same app.
fn template(crate_name: &str, title: &str, pda: &Path) -> Vec<(&'static str, String)> {
    let pda = pda.display().to_string().replace('\\', "/");
    vec![
        (
            "Cargo.toml",
            format!(
                "[package]\nname = \"{crate_name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n\
                 [lib]\npath = \"src/lib.rs\"\n\n[dependencies]\npda = {{ path = \"{pda}\" }}\n\n\
                 # Its own workspace, wherever the folder is.\n[workspace]\n"
            ),
        ),
        (
            "manifest.json",
            format!(
                "{{\n  \"name\": \"{title}\",\n  \"version\": \"0.1\",\n  \"api\": 1,\n  \"native\": \"app.bin\"\n}}\n"
            ),
        ),
        ("src/lib.rs", APP_TEMPLATE.replace("{TITLE}", title)),
        ("icon.pbm", ICON_TEMPLATE.into()),
        (".gitignore", "/target\n/app.so\n/app.bin\n/app.*.bin\n".into()),
    ]
}

const APP_TEMPLATE: &str = r#"//! {TITLE}: an Almanac app in Rust.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::ctl::{self, Kind, Rect};
use pda::{App, Color, Event, Font};

const ID_TAP: u16 = 1;

struct MyApp {
    taps: u32,
}

impl MyApp {
    fn draw(&self) {
        let w = pda::screen().width;
        pda::fill_rect(0, 60, w, 60, Color::BG);
        let s = format!("Tapped {} times", self.taps);
        pda::text(Font::Bold, (w - pda::text_width(Font::Bold, &s)) / 2, 80, &s, Color::TEXT);
    }
}

impl App for MyApp {
    fn start() -> Self {
        pda::title("{TITLE}");
        let _ = ctl::add(ID_TAP, Kind::Button, Rect::new(70, 170, 100, 30), "Tap me", 0);
        MyApp { taps: 0 }
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Redraw => self.draw(),
            Event::Control { id: ID_TAP, .. } => {
                self.taps += 1;
                self.draw();
            }
            _ => {}
        }
    }
}

pda::app!(MyApp);
"#;

const ICON_TEMPLATE: &str = "P1\n# app icon\n24 24\n\
000000000000000000000000\n011111111111111111111110\n010000000000000000000010\n\
010000000000000000000010\n010011111111111111110010\n010010000000000000010010\n\
010010000000000000010010\n010010000000000000010010\n010010000000000000010010\n\
010010000000000000010010\n010010000000000000010010\n010011111111111111110010\n\
010000000000000000000010\n010000000000000000000010\n010001111000000111100010\n\
010001111000000111100010\n010000000000000000000010\n010000000000000000000010\n\
010000000000000000000010\n011111111111111111111110\n000000000000000000000000\n\
000000000000000000000000\n000000000000000000000000\n000000000000000000000000\n";
