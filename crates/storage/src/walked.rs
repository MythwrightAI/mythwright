//! One whole count: every project's folder, the factory's place for each and its data folder, each walked once, each
//! file counted once (a file linked twice is one file) and in one line, by where it is (`kernel::storage::sorted`).
//!
//! Each root is walked as the folder it is, whatever path reached it: a project's folder given by a link, or by two
//! spellings, is one folder, and a folder that is another root (a project's under the data folder, or one inside
//! another's, or the data folder inside a project's) is left to its own walk, known by the folder it is and not by
//! how it is written. A link inside a root is counted as a link and never followed, and a folder on another disk than
//! its root is left alone. What the disk holds is counted where the system says it (`st_blocks`), elsewhere a file's
//! length.
//!
//! A walk that could not read everything is no count: a root that is not there, or a folder that could not be read,
//! makes it incomplete, and nothing of it is kept. A folder that went while it was walked (a build cleaning its
//! output) is no longer there to be counted, and is not missed.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use kernel::storage::{Count, Line, Weighed, Whose, sorted};

/// A project as a count walks it.
pub(crate) struct Root {
    pub id: String,
    /// When it was made, and its folder as the factory has it: which project the figures are of.
    pub made: i64,
    pub dir: PathBuf,
    /// What the factory keeps for it in its data folder; not there until something is kept.
    pub place: PathBuf,
    /// The folders a table keeps private, from the top of the project (`""` for all of it).
    pub private: Vec<String>,
}

/// Whose a thing of the data folder is, said in bulk by the crate that keeps each kind, before the walk.
#[derive(Default)]
pub(crate) struct Known {
    /// A project's journal's file, by its name, and the project.
    pub journals: HashMap<String, String>,
    /// What is attached to a record, and what is kept for a message, by its id: whose, kept, and its line.
    pub attached: HashMap<String, (Whose, Line)>,
    /// What is in the Trash, by its entry's id.
    pub trashed: HashMap<String, Whose>,
}

/// What a walk is held to.
pub(crate) struct Asked<'a> {
    pub data: &'a Path,
    pub roots: &'a [Root],
    pub known: &'a Known,
    pub built: &'a [String],
    /// The disk each folder walked is on, by where it is mounted.
    pub disks: &'a HashMap<PathBuf, String>,
    pub cut: &'a Arc<AtomicBool>,
}

/// Why a walk is no count.
pub(crate) enum Missed {
    /// The daemon is stopping.
    Cut,
    /// What could not be read, a folder a line.
    Unread(Vec<String>),
}

/// What a root is as a count comes to it.
enum Reached {
    Walk(PathBuf),
    /// Walked already, reached by another path.
    Walked,
    Absent,
    Unreadable,
}

/// A folder as the system knows it, whatever path reaches it.
type Same = (u64, u64);

struct Walk<'a> {
    asked: &'a Asked<'a>,
    count: Count,
    /// Files linked more than once, each counted at the first.
    seen: HashSet<Same>,
    /// Every root's folder, which no other walk goes into.
    roots: HashSet<Same>,
    /// The same by whole path, where the system has no number for a folder.
    whole: HashSet<PathBuf>,
    /// Roots already walked, so that one reached twice is walked once; by whole path where the system has no number.
    walked: HashSet<Same>,
    walked_whole: HashSet<PathBuf>,
    unread: Vec<String>,
}

/// Each file found under a folder: its path from the folder, `/` between parts, and what it holds on the disk.
type Found<'f> = dyn FnMut(&str, u64) + 'f;

/// The whole count, or why there is none: then nothing of it is kept.
pub(crate) fn count(asked: &Asked<'_>, progress: impl Fn(&str)) -> Result<Count, Missed> {
    let mut walk = Walk {
        asked,
        count: Count { built: asked.built.to_vec(), ..Count::default() },
        seen: HashSet::new(),
        roots: HashSet::new(),
        whole: HashSet::new(),
        walked: HashSet::new(),
        walked_whole: HashSet::new(),
        unread: Vec::new(),
    };
    let data = asked.data.to_path_buf();
    let folders = asked.roots.iter().flat_map(|root| [&root.dir, &root.place]).chain([&data]);
    for folder in folders {
        if let Ok(whole) = kernel::whole::whole(folder) {
            if let Some(same) = same_of(&whole) {
                walk.roots.insert(same);
            }
            walk.whole.insert(whole);
        }
    }
    for root in asked.roots {
        progress(&root.id);
        walk.project(root);
    }
    // Close the project updates before the separate walk of the data folder.
    drop(progress);
    walk.data();
    if asked.cut.load(Ordering::SeqCst) {
        return Err(Missed::Cut);
    }
    match walk.unread.is_empty() {
        true => Ok(walk.count),
        false => Err(Missed::Unread(walk.unread)),
    }
}

impl Walk<'_> {
    fn project(&mut self, root: &Root) {
        // A project with no journal of its own has its records in the factory's, counted as the factory's.
        let records_with_the_factory = !self.asked.known.journals.values().any(|project| *project == root.id);
        let mut weighed = Weighed {
            made: root.made,
            folder: root.dir.display().to_string(),
            records_with_the_factory,
            ..Weighed::default()
        };
        let built = self.asked.built;
        let private = |path: &str| {
            root.private
                .iter()
                .any(|folder| folder.is_empty() || path == folder || path.starts_with(&format!("{folder}/")))
        };
        match self.root(&root.dir) {
            Reached::Walk(dir) => {
                let walked = self.walk(&dir, &mut |path, bytes| {
                    let line = sorted(path, built);
                    // A card's copy of a private folder is kept as the folder is.
                    let in_its_lane = path
                        .strip_prefix(".lanes/")
                        .and_then(|rest| rest.split_once('/'))
                        .map(|(_, rest)| rest);
                    let kept = private(path) || in_its_lane.is_some_and(private);
                    weighed.add(line, bytes, kept);
                });
                self.on_disk(&root.dir, walked);
            }
            Reached::Walked => {}
            Reached::Absent | Reached::Unreadable => {
                self.unread.push(format!("{} (the folder of `{}`)", root.dir.display(), root.id))
            }
        }
        // Not there until the factory keeps something for the project.
        match self.root(&root.place) {
            Reached::Walk(place) => {
                let walked = self.walk(&place, &mut |_, bytes| weighed.add(Line::Kept, bytes, false));
                self.on_disk(&root.place, walked);
            }
            Reached::Unreadable => self.unread.push(root.place.display().to_string()),
            Reached::Walked | Reached::Absent => {}
        }
        self.count.projects.insert(root.id.clone(), weighed);
    }

    /// The data folder, but for the folders of projects and the places walked with their projects.
    fn data(&mut self) {
        let known = self.asked.known;
        let Reached::Walk(data) = self.root(self.asked.data) else {
            self.unread.push(format!("{} (the data folder)", self.asked.data.display()));
            return;
        };
        let mut found: Vec<(Option<String>, Line, bool, u64)> = Vec::new();
        let walked = self.walk(&data, &mut |path, bytes| {
            let (whose, line, kept) = of_data(path, known);
            found.push((whose, line, kept, bytes));
        });
        self.on_disk(self.asked.data, walked);
        for (whose, line, kept, bytes) in found {
            match whose.and_then(|whose| self.count.projects.get_mut(&whose)) {
                Some(weighed) => weighed.add(line, bytes, kept),
                None => self.count.factory.add(line, bytes, kept),
            }
        }
    }

    /// A root as the folder it is: to be walked the first time it is reached, and not again under another path.
    fn root(&mut self, path: &Path) -> Reached {
        match kernel::whole::whole(path) {
            Ok(whole) if whole.is_dir() => {
                let first = match same_of(&whole) {
                    Some(same) => self.walked.insert(same),
                    None => self.walked_whole.insert(whole.clone()),
                };
                if first { Reached::Walk(whole) } else { Reached::Walked }
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Reached::Absent,
            _ => Reached::Unreadable,
        }
    }

    fn on_disk(&mut self, root: &Path, bytes: u64) {
        let mount = self.asked.disks.get(root).cloned().unwrap_or_default();
        if bytes > 0 || self.count.disks.contains_key(&mount) {
            *self.count.disks.entry(mount).or_default() += bytes;
        }
    }

    /// Walks `root`, telling `found` of each file once, and says how many bytes were found.
    fn walk(&mut self, root: &Path, found: &mut Found<'_>) -> u64 {
        let Ok(top) = std::fs::metadata(root) else {
            self.unread.push(root.display().to_string());
            return 0;
        };
        let device = device_of(&top);
        let mut total = 0;
        let mut pending: Vec<(PathBuf, String)> = vec![(root.to_path_buf(), String::new())];
        while let Some((dir, under)) = pending.pop() {
            if self.asked.cut.load(Ordering::SeqCst) {
                return total;
            }
            let listing = match std::fs::read_dir(&dir) {
                Ok(listing) => listing,
                // Gone while it was walked: nothing of it is there to count.
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => {
                    self.unread.push(dir.display().to_string());
                    continue;
                }
            };
            // Every look that fails is kept with where it was: nothing unread is counted as nothing.
            for item in listing {
                let Ok(item) = item else {
                    self.missed(&dir);
                    continue;
                };
                let meta = match item.metadata() {
                    Ok(meta) => meta,
                    // Gone since it was listed: nothing of it is there to count.
                    Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(_) => {
                        self.missed(&dir);
                        continue;
                    }
                };
                let name = item.file_name().to_string_lossy().into_owned();
                let path = if under.is_empty() { name } else { format!("{under}/{name}") };
                if meta.is_dir() {
                    let at = item.path();
                    // Another disk is left alone, and another root is left to its own walk.
                    let another = match same_from(&meta) {
                        Some(same) => self.roots.contains(&same),
                        None => self.whole.contains(&at),
                    };
                    if device_of(&meta) != device || another {
                        continue;
                    }
                    pending.push((at, path));
                    continue;
                }
                if !self.first_time(&meta) {
                    continue;
                }
                let bytes = held(&meta);
                total += bytes;
                found(&path, bytes);
            }
        }
        total
    }

    /// A folder something in which could not be looked at, said once however much in it could not.
    fn missed(&mut self, dir: &Path) {
        let said = dir.display().to_string();
        if self.unread.last() != Some(&said) {
            self.unread.push(said);
        }
    }

    fn first_time(&mut self, meta: &std::fs::Metadata) -> bool {
        match same_from(meta) {
            Some(same) if links_of(meta) > 1 => self.seen.insert(same),
            _ => true,
        }
    }
}

fn same_of(path: &Path) -> Option<Same> {
    same_from(&std::fs::metadata(path).ok()?)
}

#[cfg(unix)]
fn same_from(meta: &std::fs::Metadata) -> Option<Same> {
    use std::os::unix::fs::MetadataExt;
    Some((meta.dev(), meta.ino()))
}

#[cfg(not(unix))]
fn same_from(_: &std::fs::Metadata) -> Option<Same> {
    None
}

#[cfg(unix)]
fn links_of(meta: &std::fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.nlink()
}

#[cfg(not(unix))]
fn links_of(_: &std::fs::Metadata) -> u64 {
    1
}

#[cfg(unix)]
fn device_of(meta: &std::fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.dev()
}

#[cfg(not(unix))]
fn device_of(_: &std::fs::Metadata) -> u64 {
    0
}

/// What a file holds on the disk: whole blocks where the system says so, else its length.
#[cfg(unix)]
fn held(meta: &std::fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.blocks() * 512
}

#[cfg(not(unix))]
fn held(meta: &std::fs::Metadata) -> u64 {
    meta.len()
}

/// Whose a file of the data folder is, in which line, and whether it is kept from some readers, by its path there.
fn of_data(path: &str, known: &Known) -> (Option<String>, Line, bool) {
    let mut parts = path.split('/');
    let top = parts.next().unwrap_or_default();
    let next = parts.next().unwrap_or_default();
    let factory = |line| (None, line, false);
    match top {
        "journal.db" | "journal.db-wal" | "journal.db-shm" => factory(Line::Journal),
        _ if top.starts_with("search.db") => factory(Line::Search),
        "journals" => {
            let file = next.trim_end_matches("-wal").trim_end_matches("-shm");
            match known.journals.get(file) {
                Some(project) => (Some(project.clone()), Line::Records, false),
                None => factory(Line::Journal),
            }
        }
        "attachments" => match known.attached.get(next) {
            Some((whose, line)) => (whose.project.clone(), *line, whose.kept),
            None => factory(Line::Attached),
        },
        "trash" => match known.trashed.get(next) {
            Some(whose) => (whose.project.clone(), Line::Trashed, whose.kept),
            None => factory(Line::Trashed),
        },
        runs::archive::FOLDER => {
            let project = parts.next().unwrap_or_default();
            match next == runs::archive::RUNS && !project.is_empty() && project != runs::archive::NOBODYS {
                true => (Some(project.to_string()), Line::Records, false),
                false => factory(Line::Logs),
            }
        }
        "logs" | "run" => factory(Line::Logs),
        "slots" | "signins" => factory(Line::Agents),
        "extensions" | "bin" | "client" | "ui" => factory(Line::Program),
        _ => factory(Line::Other),
    }
}
