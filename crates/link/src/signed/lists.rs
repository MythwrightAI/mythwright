//! Detached signatures cover the bytes as received, including the last newline.
use aws_lc_rs::signature::{ML_DSA_65, UnparsedPublicKey};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

const LIMIT: usize = 65536;
const FIRST: &str = "# a signed list of files, format ";

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Missing,
    Signature,
    Wrong,
    Newer(String),
}

pub struct Signed {
    pub bytes: Vec<u8>,
    pub ed: Vec<u8>,
    pub ml: Vec<u8>,
}

impl Signed {
    pub fn read(path: &Path) -> Result<Self, Refusal> {
        fn bounded(path: &Path, max: usize) -> Result<Vec<u8>, Refusal> {
            if !path.is_file() {
                return Err(Refusal::Missing);
            }
            let file = std::fs::File::open(path).map_err(|_| Refusal::Missing)?;
            let meta = file.metadata().map_err(|_| Refusal::Missing)?;
            if !meta.is_file() || meta.len() > max as u64 {
                return Err(Refusal::Signature);
            }
            let mut bytes = Vec::new();
            file.take(max as u64).read_to_end(&mut bytes).map_err(|_| Refusal::Missing)?;
            if bytes.len() as u64 != meta.len() {
                return Err(Refusal::Signature);
            }
            Ok(bytes)
        }
        Ok(Self {
            bytes: bounded(path, LIMIT)?,
            ed: bounded(&path.with_extension("list.ed25519"), 64)?,
            ml: bounded(&path.with_extension("list.ml-dsa-65"), 3309)?,
        })
    }
}

pub struct Pair {
    ed: Vec<u8>,
    ml: Vec<u8>,
}

impl Pair {
    pub fn new(ed: &[u8], ml: &[u8]) -> Option<Self> {
        (super::is_key(ed) && ml.len() == 1952).then(|| Self { ed: ed.to_vec(), ml: ml.to_vec() })
    }
    fn read(line: &str) -> Option<Self> {
        let (ed, ml) = line.split_once(' ')?;
        Self::new(&decode(ed, 32)?, &decode(ml, 1952)?)
    }
    pub fn name(&self) -> String {
        let hash = Sha256::new().chain_update(&self.ed).chain_update(&self.ml).finalize();
        hash[..10]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[a, b]| format!("{a:02x}{b:02x}"))
            .collect::<Vec<_>>()
            .join("-")
    }
    pub fn verify(&self, s: &Signed) -> Result<(), Refusal> {
        if s.ed.is_empty() || s.ml.is_empty() {
            return Err(Refusal::Missing);
        }
        if s.bytes.len() > LIMIT
            || s.ml.len() != 3309
            || !super::checks(&self.ed, &s.bytes, &s.ed)
            || UnparsedPublicKey::new(&ML_DSA_65, &self.ml).verify(&s.bytes, &s.ml).is_err()
        {
            return Err(Refusal::Signature);
        }
        Ok(())
    }
    pub fn release(&self, s: &Signed, product: &str) -> Result<Release, Refusal> {
        self.verify(s)?;
        let first = s.bytes.split(|&b| b == b'\n').next().unwrap_or_default();
        if let Some((form, since)) = std::str::from_utf8(first)
            .ok()
            .and_then(|l| l.strip_prefix(FIRST))
            .and_then(|l| l.split_once(", read since "))
            && number(form).is_some_and(|n| n > 1)
            && version(since).is_some()
        {
            return Err(Refusal::Newer(since.into()));
        }
        parse(&s.bytes, product).ok_or(Refusal::Wrong)
    }
}

pub struct Keys {
    pub number: u32,
    pub release: Pair,
    change: Pair,
}
impl Keys {
    /// Only for the built-in trust anchor and the authenticated successor below.
    pub fn read(bytes: &[u8], product: &str) -> Option<Self> {
        let mut lines = lines(bytes)?;
        let n = lines.next()?.strip_prefix(&format!("# keys {product} "))?;
        let number = u32::try_from(number(n)?).ok()?;
        let release = Pair::read(lines.next()?.strip_prefix("# release ")?)?;
        let change = Pair::read(lines.next()?.strip_prefix("# change ")?)?;
        if number == 0 || release.ed == change.ed || release.ml == change.ml || lines.next().is_some() {
            return None;
        }
        Some(Self { number, release, change })
    }
    pub fn follow(mut self, product: &str, mut get: impl FnMut(u32) -> Option<Signed>) -> Self {
        while let Some(n) = self.number.checked_add(1) {
            let Some(s) = get(n) else { break };
            if self.change.verify(&s).is_err() {
                break;
            }
            let Some(next) = Self::read(&s.bytes, product).filter(|k| k.number == n) else { break };
            self = next;
        }
        self
    }
}

fn lines(bytes: &[u8]) -> Option<impl Iterator<Item = &str>> {
    let mut lines = std::str::from_utf8(bytes).ok()?.strip_suffix('\n')?.split('\n');
    (lines.next()?.strip_prefix(FIRST)? == "1").then_some(lines)
}

fn number(s: &str) -> Option<u64> {
    let n = s.parse::<u64>().ok()?;
    (n.to_string() == s).then_some(n)
}
pub fn version(s: &str) -> Option<[u64; 3]> {
    let mut parts = s.split('.');
    let v = [number(parts.next()?)?, number(parts.next()?)?, number(parts.next()?)?];
    parts.next().is_none().then_some(v)
}
fn decode(s: &str, len: usize) -> Option<Vec<u8>> {
    if s.len() != len * 2 || !s.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}
fn fingerprint(s: &str) -> bool {
    s.len() == 24 && s.split('-').count() == 5 && s.split('-').all(|p| decode(p, 2).is_some())
}
fn timestamp(s: &str) -> bool {
    if s.len() != 20 || !s.is_ascii() {
        return false;
    }
    let digits =
        |part: &str| part.bytes().all(|b| b.is_ascii_digit()).then(|| part.parse::<u16>().ok()).flatten();
    let Some(year) = digits(&s[..4]) else { return false };
    let days = match &s[5..7] {
        "04" | "06" | "09" | "11" => 30,
        "02" if year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100)) => 29,
        "02" => 28,
        "01" | "03" | "05" | "07" | "08" | "10" | "12" => 31,
        _ => return false,
    };
    &s[4..5] == "-"
        && &s[7..8] == "-"
        && digits(&s[8..10]).is_some_and(|d| (1..=days).contains(&d))
        && &s[10..11] == "T"
        && digits(&s[11..13]).is_some_and(|h| h < 24)
        && &s[13..14] == ":"
        && digits(&s[14..16]).is_some_and(|m| m < 60)
        && &s[16..17] == ":"
        && digits(&s[17..19]).is_some_and(|v| v < 60)
        && s.ends_with('Z')
}

#[derive(Debug)]
pub struct Release {
    pub version: [u64; 3],
    pub files: Vec<(u64, String)>,
}

fn parse(bytes: &[u8], product: &str) -> Option<Release> {
    let mut lines = lines(bytes)?;
    let version = version(lines.next()?.strip_prefix(&format!("# release {product} "))?)?;
    decode(lines.next()?.strip_prefix("# commit ")?, 20)?;
    if !timestamp(lines.next()?.strip_prefix("# made ")?) {
        return None;
    }
    let (r, c) = lines.next()?.strip_prefix("# believes release ")?.split_once(" change ")?;
    if !fingerprint(r) || !fingerprint(c) {
        return None;
    }
    let mut sizes = BTreeMap::new();
    let mut files = Vec::new();
    for line in lines {
        let (value, name) = line.split_once("  ")?;
        if name.is_empty()
            || matches!(name, "." | "..")
            || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return None;
        }
        if let Some(size) = value.strip_prefix("# size ") {
            let size = number(size)?;
            if size == 0 || sizes.insert(name, Some(size)).is_some() {
                return None;
            }
        } else {
            decode(value, 32)?;
            files.push((sizes.get_mut(name)?.take()?, value.to_owned()));
        }
    }
    (!files.is_empty() && files.len() == sizes.len()).then_some(Release { version, files })
}
