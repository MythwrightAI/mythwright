//! A package handed over as one file: a `.tar`, a gzipped one (`.tar.gz`,
//! `.tgz`) or a `.zip` (stored or deflated), read here into its manifest
//! and the files beside it, as a folder of it would be read.
//!
//! Each is read by hand, with the standard library and the gzip and
//! deflate the workspace already has, so that a package needs nothing new
//! built. What it is is said by its first bytes, not by its name. Only what
//! a package can hold is taken (its manifest, its blueprints and the words
//! they read: [`crate::brought::beside`]); anything else in it is passed
//! over. A place that would climb out of the package, an entry that is
//! not a plain file or folder, more than [`MOST_BYTES`] in all, and an
//! archive whose own checks do not hold are each refused in a sentence.

use std::collections::BTreeMap;
use std::io::Read;

use crate::brought::{BEHAVIOURS, BLUEPRINTS, WORDS, is_script};
use crate::extension::MANIFEST;

/// The most an archive may come to, unpacked: far beyond any package's
/// text, and short of what would fill a disk.
pub const MOST_BYTES: usize = 16 * 1024 * 1024;

/// The most an archive itself may be, as it is sent.
pub const MOST_SENT: usize = 4 * 1024 * 1024;

/// A package read out of an archive: its manifest, and what is beside it by where each is in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unpacked {
    pub manifest: String,
    pub beside: BTreeMap<String, String>,
}

/// Reads a package out of an archive's bytes, or says why it cannot.
pub fn unpack(bytes: &[u8]) -> Result<Unpacked, String> {
    if bytes.len() > MOST_SENT {
        return Err(format!(
            "the archive is {} bytes, more than the {MOST_SENT} a package's archive may be",
            bytes.len()
        ));
    }
    let entries = if bytes.starts_with(&[0x1f, 0x8b]) {
        let mut inflated = Vec::new();
        flate2::read::GzDecoder::new(bytes)
            .take(MOST_BYTES as u64 + 1)
            .read_to_end(&mut inflated)
            .map_err(|err| format!("the archive is gzipped and does not inflate: {err}"))?;
        if inflated.len() > MOST_BYTES {
            return Err(too_much());
        }
        tar(&inflated)?
    } else if bytes.starts_with(b"PK") {
        zip(bytes)?
    } else if bytes.len() >= 512 && checksum_holds(&bytes[..512]) {
        tar(bytes)?
    } else {
        return Err(
            "the file is not an archive this reads: a package's archive is a .tar, a .tar.gz (.tgz) or a .zip"
                .into(),
        );
    };
    package(entries)
}

fn too_much() -> String {
    format!("the archive unpacks to more than the {MOST_BYTES} bytes a package may be")
}

/// Its place made plain: `./` and a leading `/` taken off, and `..` refused.
fn place(name: &str) -> Result<String, String> {
    let name = name.replace('\\', "/");
    let parts: Vec<&str> = name.split('/').filter(|part| !part.is_empty() && *part != ".").collect();
    if parts.contains(&"..") || name.starts_with('/') || name.contains(':') {
        return Err(format!("the archive holds `{name}`, which would be put outside the package"));
    }
    Ok(parts.join("/"))
}

/// The package among an archive's files: at its top, or in its one folder there.
fn package(entries: Vec<(String, Vec<u8>)>) -> Result<Unpacked, String> {
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (name, bytes) in entries {
        files.insert(place(&name)?, bytes);
    }
    let under = if files.contains_key(MANIFEST) {
        String::new()
    } else {
        let tops: std::collections::BTreeSet<&str> =
            files.keys().filter_map(|name| name.split_once('/').map(|(top, _)| top)).collect();
        match tops.into_iter().collect::<Vec<_>>()[..] {
            [top] if files.contains_key(&format!("{top}/{MANIFEST}")) => format!("{top}/"),
            _ => {
                return Err(format!(
                    "the archive holds no `{MANIFEST}`, at its top or in its one folder: a package's archive is \
                     its folder, packed"
                ));
            }
        }
    };
    let text = |name: &str, bytes: Vec<u8>| {
        String::from_utf8(bytes).map_err(|_| format!("`{name}` in the archive is not text"))
    };
    let mut manifest = None;
    let mut beside = BTreeMap::new();
    for (name, bytes) in files {
        let Some(within) = name.strip_prefix(&under) else { continue };
        let (folder, file) = within.rsplit_once('/').unwrap_or(("", within));
        if within == MANIFEST {
            manifest = Some(text(within, bytes)?);
        } else if [BLUEPRINTS, BEHAVIOURS].contains(&folder) && is_script(file)
            || WORDS.contains(&folder) && file.ends_with(".md") && !file.starts_with('.')
        {
            beside.insert(within.to_string(), text(within, bytes)?);
        }
    }
    Ok(Unpacked { manifest: manifest.unwrap_or_default(), beside })
}

/// Whether a block is a tar header whose own sum holds.
fn checksum_holds(header: &[u8]) -> bool {
    let Some(said) = octal(&header[148..156]) else { return false };
    let sum: u64 = header
        .iter()
        .enumerate()
        .map(|(at, byte)| if (148..156).contains(&at) { 32 } else { u64::from(*byte) })
        .sum();
    sum == said
}

fn octal(field: &[u8]) -> Option<u64> {
    let text: String = field.iter().take_while(|byte| **byte != 0).map(|byte| *byte as char).collect();
    let text = text.trim();
    if text.is_empty() {
        return Some(0);
    }
    u64::from_str_radix(text, 8).ok()
}

fn named(field: &[u8]) -> String {
    String::from_utf8_lossy(&field[..field.iter().position(|byte| *byte == 0).unwrap_or(field.len())])
        .into_owned()
}

/// A tar's plain files, with the long names GNU and POSIX write for them.
fn tar(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let broken = || "the archive is not a whole tar: it ends inside an entry".to_string();
    let mut found = Vec::new();
    let mut total = 0usize;
    let mut long: Option<String> = None;
    let mut at = 0;
    while at + 512 <= bytes.len() {
        let header = &bytes[at..at + 512];
        if header.iter().all(|byte| *byte == 0) {
            break;
        }
        if !checksum_holds(header) {
            return Err(format!("the archive's entry at byte {at} does not check: it is not a whole tar"));
        }
        let size = usize::try_from(octal(&header[124..136]).ok_or_else(broken)?).map_err(|_| broken())?;
        let start = at + 512;
        let end = start.checked_add(size).filter(|end| *end <= bytes.len()).ok_or_else(broken)?;
        let data = &bytes[start..end];
        let mut name = named(&header[0..100]);
        let prefix = named(&header[345..500]);
        if &header[257..262] == b"ustar" && !prefix.is_empty() {
            name = format!("{prefix}/{name}");
        }
        match header[156] {
            b'L' => long = Some(named(data)),
            b'x' => {
                // POSIX records, `<length> path=<name>\n`: only the name is read.
                let records = String::from_utf8_lossy(data);
                long = records
                    .lines()
                    .find_map(|line| line.split_once(" path=").map(|(_, name)| name.to_string()));
            }
            b'g' => {}
            b'0' | 0 | b'7' => {
                total += size;
                if total > MOST_BYTES {
                    return Err(too_much());
                }
                found.push((long.take().unwrap_or(name), data.to_vec()));
            }
            b'5' => long = None,
            other => {
                return Err(format!(
                    "the archive holds `{}`, which is not a plain file or folder (a link or a device, of kind `{}`): \
                     a package's archive holds only files",
                    long.take().unwrap_or(name),
                    other as char
                ));
            }
        }
        at = start + size.div_ceil(512) * 512;
    }
    // One cut short ends neither with its blocks of nothing nor where its last entry does.
    if at > bytes.len() || at < bytes.len() && bytes[at..].len() < 512 {
        return Err(broken());
    }
    Ok(found)
}

fn u16_at(bytes: &[u8], at: usize) -> Option<usize> {
    bytes.get(at..at + 2).map(|b| usize::from(u16::from_le_bytes([b[0], b[1]])))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    bytes.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// A zip's files, from its central directory, each checked against its CRC.
fn zip(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let broken = || "the archive is not a whole zip: its directory does not read".to_string();
    let lowest = bytes.len().saturating_sub(22 + 65_535);
    let end = (lowest..=bytes.len().saturating_sub(22))
        .rev()
        .find(|at| u32_at(bytes, *at) == Some(0x0605_4b50))
        .ok_or_else(broken)?;
    let count = u16_at(bytes, end + 10).ok_or_else(broken)?;
    let mut at = u32_at(bytes, end + 16).ok_or_else(broken)? as usize;
    let mut found = Vec::new();
    let mut total = 0usize;
    for _ in 0..count {
        if u32_at(bytes, at) != Some(0x0201_4b50) {
            return Err(broken());
        }
        let flags = u16_at(bytes, at + 8).ok_or_else(broken)?;
        let method = u16_at(bytes, at + 10).ok_or_else(broken)?;
        let crc = u32_at(bytes, at + 16).ok_or_else(broken)?;
        let packed = u32_at(bytes, at + 20).ok_or_else(broken)?;
        let size = u32_at(bytes, at + 24).ok_or_else(broken)?;
        let (name_len, extra, comment) = (
            u16_at(bytes, at + 28).ok_or_else(broken)?,
            u16_at(bytes, at + 30).ok_or_else(broken)?,
            u16_at(bytes, at + 32).ok_or_else(broken)?,
        );
        let local = u32_at(bytes, at + 42).ok_or_else(broken)? as usize;
        let name =
            String::from_utf8_lossy(bytes.get(at + 46..at + 46 + name_len).ok_or_else(broken)?).into_owned();
        at += 46 + name_len + extra + comment;
        if name.ends_with('/') {
            continue;
        }
        if flags & 1 == 1 {
            return Err(format!(
                "`{name}` in the archive is locked with a password, which this does not open"
            ));
        }
        if packed == u32::MAX || size == u32::MAX {
            return Err(
                "the archive is a zip64, which a package's archive need not be: pack it as a plain zip"
                    .into(),
            );
        }
        total += size as usize;
        if total > MOST_BYTES {
            return Err(too_much());
        }
        if u32_at(bytes, local) != Some(0x0403_4b50) {
            return Err(broken());
        }
        let start = local
            + 30
            + u16_at(bytes, local + 26).ok_or_else(broken)?
            + u16_at(bytes, local + 28).ok_or_else(broken)?;
        let data = bytes.get(start..start + packed as usize).ok_or_else(broken)?;
        let unpacked = match method {
            0 => data.to_vec(),
            8 => {
                let mut out = Vec::with_capacity(size as usize);
                flate2::read::DeflateDecoder::new(data)
                    .take(u64::from(size) + 1)
                    .read_to_end(&mut out)
                    .map_err(|err| format!("`{name}` in the archive does not inflate: {err}"))?;
                out
            }
            other => {
                return Err(format!(
                    "`{name}` in the archive is packed in a way this does not read (method {other}): pack it \
                     stored or deflated, as every zip program does by default"
                ));
            }
        };
        let mut sum = flate2::Crc::new();
        sum.update(&unpacked);
        if unpacked.len() != size as usize || sum.sum() != crc {
            return Err(format!(
                "`{name}` in the archive is not what the archive says it is: it was damaged"
            ));
        }
        found.push((name, unpacked));
    }
    Ok(found)
}
