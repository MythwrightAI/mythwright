//! Authenticate the list before opening the archive. Hold the same private
//! file open from the hash through extraction.
use link::signed::{Keys, Refusal, Signed, version};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub enum Expected {
    Signed { key: String, files: Vec<(u64, String)> },
    Typed(String),
}

pub fn refusal(why: Refusal, file: &str, next: u32) -> String {
    match why {
        Refusal::Missing => format!("`{file}` needs its release's `.list` and both signatures beside it."),
        Refusal::Signature => format!(
            "The list was changed, or signed by a key this program does not know. If the release has a `{}-keys-{next}.list`, put it here too, with its signatures.",
            brand::ID
        ),
        Refusal::Wrong => format!(
            "`{file}` is not a file this list names. Download it again, and tell us if it happens twice."
        ),
        Refusal::Newer(v) => format!(
            "This list is of a newer form than this program reads, and is not a false one. Install {v} first, or check by hand."
        ),
    }
}

pub fn age(v: [u64; 3], installed: &str, older: bool) -> Result<(), String> {
    let [a, b, c] = v;
    if !older && v < version(installed).ok_or("Cannot read the installed version.")? {
        return Err(format!(
            "This is {a}.{b}.{c}, and {installed} is installed, whose data it does not open. `--older` installs it all the same."
        ));
    }
    Ok(())
}

fn list(dir: &Path, file: &str) -> Option<PathBuf> {
    let id = brand::ID;
    let mut found = None;
    let mut ambiguous = false;
    for entry in fs::read_dir(dir).ok()? {
        let path = entry.ok()?.path();
        let Some(stem) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".list"))
        else {
            continue;
        };
        if stem.starts_with(&format!("{id}-keys-")) {
            continue;
        }
        if file.strip_prefix(stem).is_some_and(|rest| rest.starts_with('-')) {
            return Some(path);
        }
        ambiguous |= found.is_some();
        found = Some(path);
    }
    found.filter(|_| !ambiguous)
}

pub fn expected(path: &Path, anchor: &[u8], typed: Option<&str>, older: bool) -> Result<Expected, String> {
    if let Some(hash) = typed {
        eprintln!("Nothing signed says this is a release of ours.");
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("A SHA-256 takes 64 hexadecimal digits.".into());
        }
        return Ok(Expected::Typed(hash.to_ascii_lowercase()));
    }
    let id = brand::ID;
    let keys = Keys::read(anchor, id).ok_or("This build knows no release key.")?;
    let file = path.file_name().unwrap_or_default().to_string_lossy();
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let keys = keys.follow(id, |n| Signed::read(&dir.join(format!("{id}-keys-{n}.list"))).ok());
    let release = list(dir, &file)
        .ok_or(Refusal::Missing)
        .and_then(|p| Signed::read(&p))
        .and_then(|s| keys.release.release(&s, id))
        .map_err(|why| refusal(why, &file, keys.number.saturating_add(1)))?;
    age(release.version, env!("CARGO_PKG_VERSION"), older)?;
    Ok(Expected::Signed { key: keys.release.name(), files: release.files })
}

pub fn limited(input: impl Read, mut output: impl Write, max: u64) -> io::Result<u64> {
    let count = io::copy(&mut input.take(max.saturating_add(1)), &mut output)?;
    if count > max {
        return Err(io::Error::other("File exceeds the size limit."));
    }
    Ok(count)
}

impl Expected {
    pub fn copy(self, path: &Path, dir: &Path) -> Result<(File, String), String> {
        let mismatch = || refusal(Refusal::Wrong, &path.display().to_string(), 0);
        let input = File::open(path).map_err(|e| format!("Cannot open {} ({e}).", path.display()))?;
        let meta = input.metadata().map_err(|e| e.to_string())?;
        if !meta.is_file() {
            return Err("The archive must be a plain file.".into());
        }
        let size = meta.len();
        let max = match &self {
            Self::Signed { files, .. } if files.iter().any(|(n, _)| *n == size) => size,
            Self::Signed { .. } => return Err(mismatch()),
            Self::Typed(_) => 1_000_000_000,
        };
        let mut copy = File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(dir.join("checked"))
            .map_err(|e| e.to_string())?;
        let count = limited(input, &mut copy, max).map_err(|e| e.to_string())?;
        copy.rewind().map_err(|e| e.to_string())?;
        let mut hash = Sha256::new();
        let mut buf = [0; 65536];
        loop {
            let n = copy.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
        }
        let hash = hex(&hash.finalize());
        let said = match self {
            Self::Signed { key, files } if count == size && files.contains(&(count, hash.clone())) => {
                format!(
                    "Signed by the release key {key}, which this program knows. The file is the one its list names."
                )
            }
            Self::Signed { .. } => return Err(mismatch()),
            Self::Typed(wanted) if wanted == hash => "The file has the SHA-256 you gave.".into(),
            Self::Typed(_) => return Err("The file does not have the SHA-256 you gave.".into()),
        };
        copy.rewind().map_err(|e| e.to_string())?;
        Ok((copy, said))
    }
}
