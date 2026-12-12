//! A version as a package's manifest says it (`version: 1.2.0`), and what
//! it may say it needs of another's (`requires`): read, compared, and
//! whether one meets what is wanted, each refused in a sentence.
//!
//! A version is three numbers with dots between (`1.2.0`), and may have a
//! word after a dash (`1.2.0-rc1`), which comes before the same numbers
//! with none. What is wanted is one or more comparisons with commas
//! between (`>= 1.2, < 2`), each a version of one to three numbers, those
//! left out being nought; `*` is any version.

use std::cmp::Ordering;
use std::fmt;

/// A version, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub numbers: [u64; 3],
    /// What follows a dash, which is before the same numbers without one.
    pub pre: Option<String>,
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.numbers.cmp(&other.numbers).then_with(|| match (&self.pre, &other.pre) {
            (None, None) => Ordering::Equal,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (Some(mine), Some(theirs)) => mine.cmp(theirs),
        })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [major, minor, patch] = self.numbers;
        write!(f, "{major}.{minor}.{patch}")?;
        match &self.pre {
            Some(pre) => write!(f, "-{pre}"),
            None => Ok(()),
        }
    }
}

/// Reads up to three numbers with dots between, and what follows a dash.
fn numbers(text: &str, whole: bool) -> Result<Version, String> {
    let (numbers, pre) = match text.split_once('-') {
        Some((numbers, pre)) => (numbers, Some(pre)),
        None => (text, None),
    };
    let parts: Vec<&str> = numbers.split('.').collect();
    let read: Option<Vec<u64>> = parts
        .iter()
        .map(|part| {
            (!part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
                .then(|| part.parse().ok())
                .flatten()
        })
        .collect();
    let fits =
        |pre: &str| !pre.is_empty() && pre.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'.');
    match read {
        Some(read)
            if (whole && read.len() == 3 || !whole && (1..=3).contains(&read.len()))
                && pre.is_none_or(fits) =>
        {
            let mut all = [0; 3];
            all[..read.len()].copy_from_slice(&read);
            Ok(Version { numbers: all, pre: pre.map(str::to_string) })
        }
        _ if whole => Err(format!(
            "`{text}` is not a version: a version is three numbers with dots between, such as 1.2.0, with a \
             word after a dash if it is not yet released (1.2.0-rc1)"
        )),
        _ => Err(format!(
            "`{text}` is not a version: write one to three numbers with dots between, such as 1.2"
        )),
    }
}

/// Reads a version of three numbers, or says why it is not one.
pub fn version(text: &str) -> Result<Version, String> {
    numbers(text.trim(), true)
}

/// How a version is compared with what is wanted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    AtLeast,
    Above,
    AtMost,
    Below,
    Exactly,
}

/// What is wanted of a version: each comparison must hold. None is any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    pub all: Vec<(Op, Version)>,
}

/// Reads what is wanted (`>= 1.2, < 2`, or `*`), or says why it cannot.
pub fn wanted(text: &str) -> Result<Wanted, String> {
    let text = text.trim();
    if text == "*" {
        return Ok(Wanted { all: Vec::new() });
    }
    let mut all = Vec::new();
    for clause in text.split(',').map(str::trim) {
        let (op, rest) = [
            (">=", Op::AtLeast),
            ("<=", Op::AtMost),
            (">", Op::Above),
            ("<", Op::Below),
            ("=", Op::Exactly),
        ]
        .into_iter()
        .find_map(|(written, op)| clause.strip_prefix(written).map(|rest| (op, rest)))
        .ok_or_else(|| {
            format!(
                "`{clause}` says no comparison: write each as one of >=, >, <=, < or = and a version, such \
                     as `>= 1.2`, with commas between (`>= 1.2, < 2`), or `*` for any version"
            )
        })?;
        all.push((op, numbers(rest.trim(), false)?));
    }
    Ok(Wanted { all })
}

impl Wanted {
    /// Whether `version` is what is wanted.
    pub fn meets(&self, version: &Version) -> bool {
        self.all.iter().all(|(op, wanted)| match op {
            Op::AtLeast => version >= wanted,
            Op::Above => version > wanted,
            Op::AtMost => version <= wanted,
            Op::Below => version < wanted,
            Op::Exactly => version == wanted,
        })
    }
}
