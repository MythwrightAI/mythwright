//! The two formats produced by xtask. Never restore ownership, links,
//! device nodes or special permissions. All output is in a fresh tree.
use flate2::read::GzDecoder;
use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

fn invalid() -> io::Error {
    io::Error::other("Invalid release archive.")
}
fn require(ok: bool) -> io::Result<()> {
    if ok { Ok(()) } else { Err(invalid()) }
}

struct Tree<'a> {
    dir: &'a Path,
    root: Option<String>,
    left: u64,
    entries: usize,
}

impl Tree<'_> {
    fn put(
        &mut self,
        input: &mut impl Read,
        name: &str,
        size: u64,
        folder: bool,
        runs: bool,
    ) -> io::Result<()> {
        self.entries = self.entries.checked_sub(1).ok_or_else(invalid)?;
        self.left = self.left.checked_sub(size).ok_or_else(invalid)?;
        let name = if folder { name.strip_suffix('/').unwrap_or(name) } else { name };
        let mut path = self.dir.to_owned();
        for (i, part) in name.split('/').enumerate() {
            require(
                i < 64
                    && !part.is_empty()
                    && !part.ends_with(['.', ' '])
                    && !part.contains(['\\', ':'])
                    && !part.chars().any(char::is_control),
            )?;
            let stem = part.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
            require(
                !matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
                    && !["COM", "LPT"].iter().any(|prefix| {
                        stem.strip_prefix(prefix).is_some_and(|s| {
                            matches!(
                                s,
                                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                            )
                        })
                    }),
            )?;
            if i == 0 {
                require(self.root.get_or_insert_with(|| part.to_owned()) == part)?
            }
            path.push(part);
        }
        if folder {
            require(size == 0)?;
            return fs::create_dir_all(path);
        }
        require(name.contains('/'))?;
        fs::create_dir_all(path.parent().ok_or_else(invalid)?)?;
        let mut out = File::create_new(path)?;
        require(io::copy(&mut input.take(size), &mut out)? == size)?;
        #[cfg(unix)]
        if runs {
            use std::os::unix::fs::PermissionsExt;
            out.set_permissions(fs::Permissions::from_mode(0o755))?;
        }
        #[cfg(not(unix))]
        let _ = runs;
        Ok(())
    }
}

fn text(b: &[u8]) -> io::Result<&str> {
    std::str::from_utf8(b).map_err(|_| invalid())
}
fn field(b: &[u8]) -> io::Result<&str> {
    text(b.split(|&n| n == 0).next().unwrap_or_default())
}
fn octal(b: &[u8]) -> io::Result<u64> {
    u64::from_str_radix(field(b)?.trim(), 8).map_err(|_| invalid())
}

// GNU tar writes a long name in its own record. BSD tar uses PAX
// records. Never give a metadata record its own entry on disk.
fn extended(kind: u8, mut bytes: &[u8]) -> io::Result<Option<String>> {
    if kind == b'L' {
        return Ok(Some(text(bytes.strip_suffix(&[0]).ok_or_else(invalid)?)?.into()));
    }
    let mut path = None;
    while !bytes.is_empty() {
        let space = bytes.iter().position(|&b| b == b' ').ok_or_else(invalid)?;
        let n = text(&bytes[..space])?.parse::<usize>().map_err(|_| invalid())?;
        let record = bytes.get(space + 1..n).and_then(|r| r.strip_suffix(b"\n")).ok_or_else(invalid)?;
        let (key, value) = text(record)?.split_once('=').ok_or_else(invalid)?;
        match key {
            "path" if path.is_none() => path = Some(value.to_owned()),
            "mtime" | "atime" | "ctime" => {}
            _ => return Err(invalid()),
        }
        bytes = &bytes[n..];
    }
    Ok(path)
}

fn tar(input: impl Read, tree: &mut Tree) -> io::Result<()> {
    let mut input = GzDecoder::new(input);
    let mut h = [0; 512];
    let mut pending = None;
    loop {
        input.read_exact(&mut h)?;
        if h == [0; 512] {
            input.read_exact(&mut h)?;
            require(h == [0; 512] && pending.is_none())?;
            let mut end = Vec::new();
            input.take(65537).read_to_end(&mut end)?;
            return require(end.len() <= 65536 && end.iter().all(|&v| v == 0));
        }
        let sum = octal(&h[148..156])?;
        h[148..156].fill(b' ');
        require(sum == h.iter().map(|&b| u64::from(b)).sum::<u64>())?;
        let size = octal(&h[124..136])?;
        let padding = (512 - size % 512) % 512;
        if matches!(h[156], b'L' | b'x') {
            require(pending.is_none() && size <= 8192)?;
            let mut bytes = vec![0; size as usize];
            input.read_exact(&mut bytes)?;
            pending = Some(extended(h[156], &bytes)?);
            input.read_exact(&mut h[..padding as usize])?;
            continue;
        }
        let name = if let Some(path) = pending.take().flatten() {
            path
        } else {
            let mut name = field(&h[..100])?.to_owned();
            if &h[257..263] == b"ustar\0" {
                let prefix = field(&h[345..500])?;
                if !prefix.is_empty() {
                    name = format!("{prefix}/{name}")
                }
            }
            name
        };
        require(matches!(h[156], 0 | b'0' | b'5'))?;
        tree.put(&mut input, &name, size, h[156] == b'5', octal(&h[100..108])? & 0o111 != 0)?;
        input.read_exact(&mut h[..padding as usize])?;
    }
}

fn short(b: &[u8]) -> usize {
    u16::from_le_bytes([b[0], b[1]]) as usize
}
fn long(b: &[u8]) -> u64 {
    u64::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
fn name(input: &mut impl Read, n: usize) -> io::Result<String> {
    require(n <= 4096)?;
    let mut bytes = vec![0; n];
    input.read_exact(&mut bytes)?;
    Ok(text(&bytes)?.into())
}

// Only the stored ZIP written by xtask/src/zip.rs. Check both directories
// before returning the program, including Unix file types in the trailer.
fn zip(mut input: impl Read, tree: &mut Tree) -> io::Result<()> {
    let mut entries = Vec::new();
    let mut offset = 0;
    let mut tag = [0; 4];
    loop {
        input.read_exact(&mut tag)?;
        if &tag == b"PK\x01\x02" {
            break;
        }
        require(&tag == b"PK\x03\x04")?;
        let mut h = [0; 26];
        input.read_exact(&mut h)?;
        let size = long(&h[14..]);
        require(
            short(&h[2..]) == 2048 && short(&h[4..]) == 0 && size == long(&h[18..]) && short(&h[24..]) == 0,
        )?;
        let file = name(&mut input, short(&h[22..]))?;
        tree.put(&mut input, &file, size, false, false)?;
        let start = offset;
        offset += 30 + file.len() as u64 + size;
        entries.push((file, h, start));
    }
    let mut length = 0;
    for (file, h, start) in &entries {
        require(&tag == b"PK\x01\x02")?;
        let mut c = [0; 42];
        input.read_exact(&mut c)?;
        require(
            c[2..26] == h[..24]
                && c[26..34] == [0; 8]
                && short(&c[36..]) & 0o170000 == 0o100000
                && long(&c[38..]) == *start,
        )?;
        require(name(&mut input, short(&c[24..]))? == *file)?;
        length += 46 + file.len() as u64;
        input.read_exact(&mut tag)?;
    }
    require(&tag == b"PK\x05\x06")?;
    let mut end = [0; 18];
    input.read_exact(&mut end)?;
    require(
        end[..4] == [0; 4]
            && short(&end[4..]) == entries.len()
            && short(&end[6..]) == entries.len()
            && long(&end[8..]) == length
            && long(&end[12..]) == offset
            && short(&end[16..]) == 0
            && input.read(&mut tag)? == 0,
    )
}

pub fn program(copy: File, dir: &Path, windows: bool) -> io::Result<PathBuf> {
    let mut tree = Tree { dir, root: None, left: 2_000_000_000, entries: 20000 };
    let reader = BufReader::new(copy);
    if windows {
        zip(reader, &mut tree)?
    } else {
        tar(reader, &mut tree)?
    }
    let program = dir.join(tree.root.ok_or_else(invalid)?).join(format!(
        "{}{}",
        brand::CLI,
        if windows { ".exe" } else { "" }
    ));
    require(program.is_file())?;
    Ok(program)
}
