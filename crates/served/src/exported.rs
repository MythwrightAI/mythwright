//! A page run in a frame, written out with its site (card 910, C9): its
//! whole folder beside it, subfolders included, since a scene names its
//! models and modules in its script and not only in its HTML; each HTML
//! file of it given the import map that names three by a path from where
//! it is; and three itself, once, at the site's top, where a frame's files
//! import it, with three's licence and the notices of what it carries.
//!
//! The folder is read as each file of the site is (card 911: as whoever
//! will read it, and as its publisher), and never the project's top, the
//! design's, or where the site is published (`kernel::importmap::
//! folder_refused`): there only what the page names in its HTML is
//! written, as before, and the notes say so. A folder is written to
//! `MOST_FILES` files and `MOST_BYTES` bytes, and the notes say where it
//! stopped.

use std::path::Path;

use kernel::Principal;
use kernel::importmap::{THREE, exported_base, three_named};
use studio::Studio;

use crate::sitetopics;

/// The most files of a frame's folder written beside a site.
pub const MOST_FILES: usize = 400;
/// The most bytes of a frame's folder written beside a site.
pub const MOST_BYTES: usize = 64 * 1024 * 1024;

/// The files of the folder `page` is in, each its path from the top of `project` and its bytes, as `who` may read
/// it: subfolders included, nothing of `_frames/`, the design or a folder nothing lists; and whether it stopped at
/// the most.
pub async fn folder_of(
    studio: &Studio,
    project: &str,
    page: &str,
    who: &Principal,
) -> (Vec<(String, Vec<u8>)>, bool) {
    let folder = page.rsplit_once('/').map_or("", |(folder, _)| folder);
    let within = format!("{folder}/");
    let mut found = Vec::new();
    let (mut bytes, mut stopped) = (0, false);
    let mut entries: Vec<String> = studio
        .projects
        .tree(project)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|entry| !entry.dir && entry.path.starts_with(&within) && entry.path != page)
        .map(|entry| entry.path)
        .filter(|path| !path.split('/').any(|part| part == "_frames"))
        .collect();
    entries.sort();
    for path in entries {
        let Some(read) = sitetopics::framed(studio, project, &path, who).await else { continue };
        if found.len() >= MOST_FILES || bytes + read.len() > MOST_BYTES {
            stopped = true;
            break;
        }
        bytes += read.len();
        found.push((path, read));
    }
    (found, stopped)
}

/// What a file of a frame written at `at` of the site holds: an HTML file given the import map, by a path from there.
pub fn mapped(at: &str, bytes: Vec<u8>) -> Vec<u8> {
    crate::ways::mapped(at, bytes, &exported_base(at).replace(THREE, ""))
}

/// The files of three a site whose frames say `said` (each a frame's file) is given at its top, each its path there
/// and its bytes, read from three as the client's build put it (`root`, the client's folder): nothing where no frame
/// imports three; else three, its core, each addon named and what each imports in turn, three's licence and the
/// notices of what it carries.
pub fn three_for(root: &Path, said: &[Vec<u8>]) -> Vec<(String, Vec<u8>)> {
    // What each says of itself, and not the map it was given, which names three in every page.
    let named: Vec<String> = said
        .iter()
        .flat_map(|bytes| three_named(&kernel::importmap::unmapped(&String::from_utf8_lossy(bytes))))
        .collect();
    if named.is_empty() {
        return Vec::new();
    }
    let top = root.join(THREE);
    let mut wanted: Vec<String> =
        ["three.module.js", "three.core.js", "LICENSE", "NOTICES.txt"].map(str::to_string).to_vec();
    let mut left: Vec<String> = named
        .iter()
        .filter_map(|one| one.strip_prefix("three/addons/"))
        .map(|rest| format!("addons/{rest}"))
        .collect();
    while let Some(next) = left.pop() {
        if wanted.contains(&next) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(top.join(&next)) else { continue };
        wanted.push(next.clone());
        let folder = next.rsplit_once('/').map_or("", |(folder, _)| folder);
        for one in three_named(&text) {
            if let Some(rest) = one.strip_prefix("three/addons/") {
                left.push(format!("addons/{rest}"));
            }
        }
        for relative in relatives(&text) {
            if let Some(path) = joined(folder, &relative) {
                left.push(path);
            }
        }
    }
    wanted
        .into_iter()
        .filter_map(|path| Some((format!("{THREE}{path}"), std::fs::read(top.join(&path)).ok()?)))
        .collect()
}

/// Each relative module a script names (`'./x.js'`, `"../y.js"`).
fn relatives(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for quote in ['\'', '"'] {
        for mark in [format!("{quote}./"), format!("{quote}../")] {
            for (at, _) in text.match_indices(&mark) {
                let rest = &text[at + 1..];
                if let Some(end) = rest.find(quote) {
                    found.push(rest[..end].to_string());
                }
            }
        }
    }
    found
}

/// `relative` from the folder `folder`, kept inside it and what is above it up to `addons/`'s top.
fn joined(folder: &str, relative: &str) -> Option<String> {
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    for part in relative.split('/') {
        match part {
            "." | "" => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    let path = parts.join("/");
    path.starts_with("addons/").then_some(path)
}

/// What the notes say of a site with frames that are modules: how it is to be served.
pub const SERVED: &str = "A page run in a frame here loads its modules (three among them) as a stranger: serve the site \
                          over http from a host that answers `Access-Control-Allow-Origin: *` for `_frames/` and \
                          `_app/`. Opened from the disk, or from a host that does not, its modules do not run.";
