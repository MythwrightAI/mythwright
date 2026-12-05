//! What the repository keeps whole as it came from elsewhere, unchanged:
//! a folder of another project's files, its licence beside them and a
//! note of the release it is (`PINNED.txt`), brought in on the owner's
//! word because the code is written against it. None of it is built into
//! a program, and none of it is the application speaking: the `providers`
//! gate does not read it (it may name the hosting service its project
//! lives on), and its notice is the third part of the notices file
//! (`notices.rs`), made from the files themselves.

use std::path::Path;

use crate::notices::{Group, Library, Of, half, kept};
use crate::sha256;

/// A folder brought in whole.
pub struct Brought {
    /// Where it is, from the top of the repository, with the `/` after it.
    pub folder: &'static str,
    /// What its project calls it, and the release, as its `PINNED.txt` says them.
    pub name: &'static str,
    pub version: &'static str,
    /// Its licence, as a manifest would write it, and as people call it.
    pub licence: &'static str,
    pub called: &'static str,
}

/// Each folder brought in.
pub const BROUGHT: &[Brought] = &[Brought {
    // The OpenTelemetry protocol's `.proto` files and its specification, which `received` decodes by (card 951).
    folder: "crates/received/proto/",
    name: "opentelemetry-proto",
    version: "1.12.0",
    licence: "Apache-2.0",
    called: "Apache License 2.0",
}];

/// What the notices file's third part is headed by.
pub const HEADING: &str = "## Kept in the repository: files brought in whole";

/// Whether `file`, from the top of the repository, is in a folder brought in whole.
pub fn is_brought(file: &str) -> bool {
    BROUGHT.iter().any(|one| file.starts_with(one.folder))
}

/// What the third part is made from, for the notices file's head: each folder's licence and note as they are.
pub fn mark(top: &Path) -> String {
    let mut all = String::new();
    for one in BROUGHT {
        for file in ["LICENSE", "PINNED.txt"] {
            all.push_str(one.folder);
            all.push_str(file);
            all.push('\n');
            all.push_str(&std::fs::read_to_string(top.join(one.folder).join(file)).unwrap_or_default());
        }
    }
    sha256::hex(all.as_bytes())
}

/// The third part of the notices file: each folder there is, under its licence with the licence's text as it carries
/// it. A folder whose note does not name the release said here is refused: the two are to be changed together.
pub fn part(top: &Path) -> Result<String, String> {
    let mut groups = Vec::new();
    for one in BROUGHT {
        let folder = top.join(one.folder);
        if !folder.is_dir() {
            continue;
        }
        let read = |file: &str| {
            std::fs::read_to_string(folder.join(file)).map_err(|err| {
                format!("{}{file} could not be read ({err}): it is brought in with the folder", one.folder)
            })
        };
        let (licence, pinned) = (read("LICENSE")?, read("PINNED.txt")?);
        if !pinned.contains(&format!("{} v{}", one.name, one.version)) {
            return Err(format!(
                "{}PINNED.txt does not say `{} v{}`: change the release in `xtask/src/brought.rs` with the files",
                one.folder, one.name, one.version
            ));
        }
        groups.push(Group {
            licence: one.licence.into(),
            called: one.called.into(),
            standard: false,
            file: String::new(),
            libraries: vec![Library {
                name: one.name.into(),
                version: one.version.into(),
                place: one.folder.trim_end_matches('/').into(),
                by: Vec::new(),
                manifest: String::new(),
            }],
            text: kept(&licence),
        });
    }
    if groups.is_empty() {
        return Ok(String::new());
    }
    Ok(format!(
        "\nFiles kept whole in the repository as they came from elsewhere, which the code\nis written against and \
         no program is built from.\n\n{}",
        half(&groups, Of::Crates)
    ))
}
