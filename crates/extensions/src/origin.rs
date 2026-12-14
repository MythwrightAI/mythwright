//! Where an installed package came from, kept beside its copy as it is
//! installed: whether it came with the program, or from a folder, a file
//! or an archive (and where that was), its version, its SHA-256, the
//! program's version that installed it, and its manifest as it came.
//!
//! The manifest as it came is what tells a copy somebody changed since
//! (it differs from the copy) from one an earlier program installed (it
//! is the copy, and came with a program of another version). The hash is
//! what a package handed over is checked by: an archive's is the
//! archive's own, as `sha256sum` says it; a folder's is [`files`]. No
//! signature is checked, and nothing is fetched from anywhere.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::extension::MANIFEST;

/// The file beside an installed package's manifest that says where it came from.
pub const ORIGIN: &str = "origin.json";

/// Where an installed package came from, as it was installed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origin {
    /// `program` (it came with the program), `folder`, `file` (a manifest alone), `archive`, or `text` (its
    /// manifest's text, sent with no place, as the client's From a file sends it).
    pub from: String,
    /// Where the folder, file or archive was, as the one who installed it named it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Its version, as its manifest said it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Its SHA-256 in hex: the archive's, or its files' ([`files`]).
    pub sha256: String,
    /// What was hashed: `archive` or `files`.
    pub hashed: String,
    /// The program's version that installed it.
    pub program: String,
    /// Its manifest as it came.
    pub manifest: String,
}

impl Origin {
    /// What was kept of where the package in `folder` came from; none for one installed before this was kept.
    pub fn read(folder: &Path) -> Option<Origin> {
        serde_json::from_str(&std::fs::read_to_string(folder.join(ORIGIN)).ok()?).ok()
    }

    pub fn write(&self, folder: &Path) -> std::io::Result<()> {
        std::fs::write(folder.join(ORIGIN), serde_json::to_string_pretty(self).unwrap_or_default())
    }

    /// As it is listed, beside whether the copy installed (`now`) was changed since it came: all but the
    /// manifest's text.
    pub fn listed(&self, now: &str) -> Value {
        json!({
            "from": self.from, "path": self.path, "version": self.version, "sha256": self.sha256,
            "hashed": self.hashed, "program": self.program, "changed": self.manifest != now,
        })
    }
}

/// Where a package being installed comes from, as its door knows it: what [`Origin`] keeps of it but what the
/// package itself says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Given {
    /// As [`Origin::from`].
    pub from: String,
    pub path: Option<String>,
    /// The archive's SHA-256, where it came as one; its files are hashed where it did not.
    pub archive: Option<String>,
}

impl Given {
    /// One of the packages that came with the program.
    pub fn program() -> Given {
        Given { from: "program".into(), path: None, archive: None }
    }

    /// A manifest's text sent with no place.
    pub fn text() -> Given {
        Given { from: "text".into(), path: None, archive: None }
    }

    /// What is kept of a package of `manifest` and the files `beside`, coming from here, as the program at
    /// `program` installs it.
    pub fn origin(
        &self,
        manifest: &str,
        beside: &BTreeMap<String, String>,
        version: Option<&str>,
        program: &str,
    ) -> Origin {
        let (sha256, hashed) = match &self.archive {
            Some(sha) => (sha.clone(), "archive"),
            None => (files(manifest, beside), "files"),
        };
        Origin {
            from: self.from.clone(),
            path: self.path.clone(),
            version: version.map(str::to_string),
            sha256,
            hashed: hashed.into(),
            program: program.into(),
            manifest: manifest.into(),
        }
    }
}

/// The SHA-256 of some bytes, in hex.
pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A package's files hashed as one: the SHA-256 of the lines `<the file's SHA-256>  <its place>`, one for each
/// file (its manifest, `extension.yaml`, among them), in order of place, each ended by a new line. Those lines are
/// what `sha256sum` prints of the files, run in the package's folder and sorted by place.
pub fn files(manifest: &str, beside: &BTreeMap<String, String>) -> String {
    let mut all: BTreeMap<&str, &str> =
        beside.iter().map(|(at, text)| (at.as_str(), text.as_str())).collect();
    all.insert(MANIFEST, manifest);
    let lines: String = all.iter().map(|(at, text)| format!("{}  {at}\n", sha256(text.as_bytes()))).collect();
    sha256(lines.as_bytes())
}

/// Refuses a package whose SHA-256 is not the one it was given with, in a sentence; a hash given in capitals or
/// with spaces about it is the same hash.
pub fn matches(what: &str, given: Option<&str>, actual: &str) -> Result<(), String> {
    let Some(given) = given.map(|given| given.trim().to_ascii_lowercase()) else { return Ok(()) };
    if given.len() != 64 || !given.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!(
            "`{given}` is not a SHA-256: one is 64 letters and digits, 0 to 9 and a to f, as `sha256sum` prints it"
        ));
    }
    if given != actual {
        return Err(format!(
            "the {what}'s SHA-256 is {actual}, not the {given} it was given with: it is not the {what} that was \
             published, or the hash was copied wrong. Nothing was installed."
        ));
    }
    Ok(())
}
