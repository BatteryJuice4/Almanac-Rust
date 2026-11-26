//! ELF -> app.bin, as the OS's tools/mkpdabin.py does (format: the OS's
//! sdk/include/pda_native.h). Keep the two in step: tests/run.sh checks they give the same
//! bytes.
use std::collections::BTreeSet;

const HEADER: usize = 40;
const RELOC_MOVT: u32 = 0x8000_0000;
const F_ALIGN_64K: u32 = 1;
const SHT_PROGBITS: u32 = 1;
const SHT_RELA: u32 = 4;
const SHT_NOBITS: u32 = 8;
const SHT_REL: u32 = 9;
const SHF_ALLOC: u32 = 2;
const SHN_UNDEF: u16 = 0;
const SHN_ABS: u16 = 0xFFF1;
const R_ABS32: u32 = 2;
const R_TARGET1: u32 = 38;
const R_MOVW_ABS_NC: u32 = 47;
const R_MOVT_ABS: u32 = 48;
/// PC-relative (or no-op) relocations: right wherever the image lands.
const PC_RELATIVE: &[u32] = &[
    0, 3, 10, 11, 28, 29, 30, 40, 42, 49, 50, 51, 52, 53, 54, 102, 103,
];

pub struct Summary {
    pub image: usize,
    pub bss: u32,
    pub words: usize,
    pub movt: usize,
}

fn u16_at(b: &[u8], o: usize) -> Result<u16, String> {
    b.get(o..o + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .ok_or_else(|| "truncated ELF file".into())
}

fn u32_at(b: &[u8], o: usize) -> Result<u32, String> {
    b.get(o..o + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or_else(|| "truncated ELF file".into())
}

struct Sec {
    name: u32,
    typ: u32,
    flags: u32,
    addr: u32,
    off: u32,
    size: u32,
    link: u32,
    info: u32,
}

fn crc32(mut crc: u32, data: &[u8]) -> u32 {
    crc = !crc;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

pub fn convert(
    elf: &[u8],
    api_version: u16,
    api_revision: u16,
) -> Result<(Vec<u8>, Summary), String> {
    if elf.len() < 52 || &elf[..4] != b"\x7fELF" || elf[4] != 1 || elf[5] != 1 {
        return Err("not a 32-bit little-endian ELF file".into());
    }
    let e_type = u16_at(elf, 16)?;
    let e_machine = u16_at(elf, 18)?;
    let e_entry = u32_at(elf, 24)?;
    let e_shoff = u32_at(elf, 32)? as usize;
    let e_shentsize = u16_at(elf, 46)? as usize;
    let e_shnum = u16_at(elf, 48)? as usize;
    let e_shstrndx = u16_at(elf, 50)? as usize;
    if e_machine != 40 {
        return Err("not an Arm file".into());
    }
    if e_type != 2 {
        return Err("not a linked executable".into());
    }
    let mut secs = Vec::with_capacity(e_shnum);
    for i in 0..e_shnum {
        let o = e_shoff + i * e_shentsize;
        secs.push(Sec {
            name: u32_at(elf, o)?,
            typ: u32_at(elf, o + 4)?,
            flags: u32_at(elf, o + 8)?,
            addr: u32_at(elf, o + 12)?,
            off: u32_at(elf, o + 16)?,
            size: u32_at(elf, o + 20)?,
            link: u32_at(elf, o + 24)?,
            info: u32_at(elf, o + 28)?,
        });
    }
    let cstr = |sec: usize, off: u32| -> String {
        let Some(s) = secs.get(sec) else {
            return String::new();
        };
        let start = (s.off + off) as usize;
        let end = elf[start.min(elf.len())..]
            .iter()
            .position(|&c| c == 0)
            .map_or(elf.len(), |n| start + n);
        String::from_utf8_lossy(&elf[start.min(end)..end]).into_owned()
    };
    let name = |s: &Sec| cstr(e_shstrndx, s.name);

    let mut parts: Vec<(usize, &[u8])> = Vec::new();
    let (mut image_end, mut bss_lo, mut bss_hi) = (0usize, None::<usize>, 0usize);
    for s in &secs {
        if s.flags & SHF_ALLOC == 0 || s.size == 0 {
            continue;
        }
        let n = name(s);
        if n.starts_with(".init_array")
            || n.starts_with(".preinit_array")
            || n.starts_with(".ctors")
        {
            return Err("the app has constructors: not supported".into());
        }
        let (addr, size) = (s.addr as usize, s.size as usize);
        if s.typ == SHT_NOBITS {
            bss_lo = Some(bss_lo.map_or(addr, |b| b.min(addr)));
            bss_hi = bss_hi.max(addr + size);
        } else if matches!(s.typ, SHT_PROGBITS | 14 | 15 | 16) {
            let data = elf
                .get(s.off as usize..s.off as usize + size)
                .ok_or("truncated ELF file")?;
            parts.push((addr, data));
            image_end = image_end.max(addr + size);
        }
    }
    image_end = (image_end + 3) & !3;
    let mut blob = vec![0u8; image_end];
    for (addr, data) in parts {
        blob[addr..addr + data.len()].copy_from_slice(data);
    }
    if bss_lo.is_some_and(|b| b < image_end) {
        return Err("zero-fill sections overlap the image: link with pda_app.ld".into());
    }
    let bss = if bss_lo.is_some() {
        (bss_hi - image_end) as u32
    } else {
        0
    };

    let (mut fixups, mut flags, mut found) = (BTreeSet::<(u32, u32)>::new(), 0u32, false);
    for s in &secs {
        let Some(target) = secs.get(s.info as usize) else {
            continue;
        };
        if s.typ == SHT_RELA && target.flags & SHF_ALLOC != 0 {
            return Err(format!("{}: RELA relocations not supported", name(s)));
        }
        if s.typ != SHT_REL || target.flags & SHF_ALLOC == 0 || target.size == 0 {
            continue;
        }
        found = true;
        let symtab = secs.get(s.link as usize).ok_or("bad symbol table")?;
        for k in 0..(s.size / 8) as usize {
            let r_off = u32_at(elf, s.off as usize + k * 8)?;
            let r_info = u32_at(elf, s.off as usize + k * 8 + 4)?;
            let (typ, sym) = (r_info & 0xFF, (r_info >> 8) as usize);
            if PC_RELATIVE.contains(&typ) {
                continue;
            }
            let so = symtab.off as usize + sym * 16;
            let st_name = u32_at(elf, so)?;
            let st_shndx = u16_at(elf, so + 14)?;
            if st_shndx == SHN_UNDEF || st_shndx == SHN_ABS {
                continue; // an absent weak symbol (0) or a constant: not an address in the image
            }
            let off = r_off as usize;
            match typ {
                R_ABS32 | R_TARGET1 => {
                    if off + 4 > image_end {
                        return Err(format!("address word at 0x{off:x} is outside the image"));
                    }
                    fixups.insert((r_off, r_off));
                }
                R_MOVT_ABS => {
                    if off & 1 != 0 || off + 4 > image_end {
                        return Err(format!("MOVT at 0x{off:x} is misplaced"));
                    }
                    fixups.insert((r_off, r_off | RELOC_MOVT));
                    flags |= F_ALIGN_64K;
                }
                R_MOVW_ABS_NC => flags |= F_ALIGN_64K,
                _ => {
                    return Err(format!(
                        "relocation type {typ} against '{}' at 0x{off:x} is not supported",
                        cstr(symtab.link as usize, st_name)
                    ))
                }
            }
        }
    }
    if !found {
        return Err("no relocations kept: link with --emit-relocs".into());
    }
    if e_entry & 1 == 0 || (e_entry & !1) as usize >= image_end {
        return Err("entry is not Thumb code inside the image (pda__entry missing?)".into());
    }
    let mut rel = Vec::with_capacity(fixups.len() * 4);
    for &(_, r) in &fixups {
        rel.extend_from_slice(&r.to_le_bytes());
    }
    let crc = crc32(crc32(0, &blob), &rel);
    let mut out = Vec::with_capacity(HEADER + blob.len() + rel.len());
    out.extend_from_slice(&pda_sys::PDA_BIN_MAGIC.to_le_bytes());
    out.extend_from_slice(&(pda_sys::PDA_BIN_FORMAT as u16).to_le_bytes());
    out.extend_from_slice(&(HEADER as u16).to_le_bytes());
    out.extend_from_slice(&api_version.to_le_bytes());
    out.extend_from_slice(&api_revision.to_le_bytes());
    for v in [
        image_end as u32,
        bss,
        e_entry,
        fixups.len() as u32,
        crc,
        flags,
        0,
    ] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    debug_assert_eq!(out.len(), HEADER);
    out.extend_from_slice(&blob);
    out.extend_from_slice(&rel);
    let movt = fixups.iter().filter(|f| f.1 & RELOC_MOVT != 0).count();
    Ok((
        out,
        Summary {
            image: image_end,
            bss,
            words: fixups.len() - movt,
            movt,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_zlib() {
        assert_eq!(crc32(0, b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(crc32(0, b"1234"), b"56789"), 0xCBF4_3926);
    }

    #[test]
    fn refuses_other_files() {
        assert!(convert(
            b"not an elf file at all, but long enough to parse.....",
            1,
            4
        )
        .is_err());
    }
}
