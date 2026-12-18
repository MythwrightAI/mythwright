//! One whole count: every project's folder, the factory's place for each and its data folder, each walked once, each
//! file counted once (a file linked twice is one file) and in one line, by where it is (`kernel::storage::sorted`).
//! Links are counted as links and never followed, and a folder on another disk than the one walked is left alone.
//! What the disk holds is counted where the system says it (`st_blocks`), elsewhere a file's length.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use kernel::storage::{Count, Line, sorted};

/// A project as a count walks it.
pub(crate) struct Root {
    pub id: String,
    /// Its folder.
    pub dir: PathBuf,
    /// What the factory keeps for it in its data folder.
    pub place: PathBuf,
}

/// Whose a thing of the data folder is, and whether it is kept from some readers: what rows say of it, read before
/// the walk.
#[derive(Default)]
pub(crate) struct Known {
    /// A project's journal's file, by its name, and the project.
    pub journals: HashMap<String, String>,
    /// What is attached, by its id: whose (none for the factory's), whether kept, and in which line.
    pub attached: HashMap<String, (Option<String>, bool, Line)>,
    /// What is in the Trash, by its entry's id: whose, and whether kept.
    pub trashed: HashMap<String, (Option<String>, bool)>,
}

/// What a walk is held to.
pub(crate) struct Asked<'a> {
    pub data: &'a Path,
    pub roots: &'a [Root],
    pub known: &'a Known,
    pub built: &'a [String],
    /// Whether a file of a project, by its path there, is in a folder a table keeps private.
    pub private: &'a (dyn Fn(&str, &str) -> bool + Sync),
    /// The disk each folder walked is on, by where it is mounted.
    pub disks: &'a HashMap<PathBuf, String>,
    pub cut: &'a Arc<AtomicBool>,
}

struct Walk<'a> {
    asked: &'a Asked<'a>,
    count: Count,
    /// Files linked more than once, by device and number, each counted at the first.
    seen: HashSet<(u64, u64)>,
    /// The folders walked as roots of their own, which the data folder's walk passes by.
    apart: HashSet<PathBuf>,
}

/// Each file found under a folder: its path from the folder, `/` between parts, and what it holds on the disk.
type Found<'f> = dyn FnMut(&str, u64) + 'f;

/// The whole count, or none where it was cut before its end: then nothing of it is kept.
pub(crate) fn count(asked: &Asked<'_>, began: i64) -> Option<Count> {
    let apart = asked
        .roots
        .iter()
        .flat_map(|root| [root.dir.clone(), root.place.clone()])
        .flat_map(|path| [kernel::whole::whole(&path).unwrap_or_else(|_| path.clone()), path])
        .collect();
    let mut walk = Walk { asked, count: Count { began, ..Count::default() }, seen: HashSet::new(), apart };
    for root in asked.roots {
        walk.project(root);
    }
    walk.data();
    (!asked.cut.load(Ordering::SeqCst)).then_some(walk.count)
}

impl Walk<'_> {
    fn project(&mut self, root: &Root) {
        let mut weighed = self.count.projects.remove(&root.id).unwrap_or_default();
        let (built, private) = (self.asked.built, self.asked.private);
        let id = root.id.as_str();
        let walked = self.walk(&root.dir, &mut |path, bytes| {
            let line = sorted(path, built);
            // A card's copy of a private folder is kept as the folder is.
            let in_its_lane =
                path.strip_prefix(".lanes/").and_then(|rest| rest.split_once('/')).map(|(_, rest)| rest);
            let kept = private(id, path) || in_its_lane.is_some_and(|rest| private(id, rest));
            weighed.add(line, bytes, kept);
        });
        self.on_disk(&root.dir, walked);
        let walked = self.walk(&root.place, &mut |_, bytes| weighed.add(Line::Kept, bytes, false));
        self.on_disk(&root.place, walked);
        self.count.projects.insert(root.id.clone(), weighed);
    }

    /// The data folder, but for the folders of projects and the places walked with their projects.
    fn data(&mut self) {
        let data = self.asked.data.to_path_buf();
        let known = self.asked.known;
        let mut found: Vec<(Option<String>, Line, bool, u64)> = Vec::new();
        let walked = self.walk(&data, &mut |path, bytes| {
            let (whose, line, kept) = of_data(path, known);
            found.push((whose, line, kept, bytes));
        });
        self.on_disk(&data, walked);
        for (whose, line, kept, bytes) in found {
            match whose.and_then(|whose| self.count.projects.get_mut(&whose)) {
                Some(weighed) => weighed.add(line, bytes, kept),
                None => self.count.factory.add(line, bytes, kept),
            }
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
        let Ok(top) = std::fs::symlink_metadata(root) else { return 0 };
        let device = device_of(&top);
        let mut total = 0;
        let mut pending: Vec<(PathBuf, String)> = vec![(root.to_path_buf(), String::new())];
        while let Some((dir, under)) = pending.pop() {
            if self.asked.cut.load(Ordering::SeqCst) {
                return total;
            }
            let Ok(listing) = std::fs::read_dir(&dir) else {
                self.count.unread.push(dir.display().to_string());
                continue;
            };
            for item in listing.flatten() {
                let Ok(meta) = item.metadata() else { continue };
                let name = item.file_name().to_string_lossy().into_owned();
                let path = if under.is_empty() { name } else { format!("{under}/{name}") };
                if meta.is_dir() {
                    let at = item.path();
                    // Another disk is left alone, and a folder walked as a root of its own (a project's under the
                    // data folder, or one inside another's) is left to its own walk.
                    if device_of(&meta) != device || self.apart.contains(&at) {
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

    #[cfg(unix)]
    fn first_time(&mut self, meta: &std::fs::Metadata) -> bool {
        use std::os::unix::fs::MetadataExt;
        meta.nlink() < 2 || self.seen.insert((meta.dev(), meta.ino()))
    }

    #[cfg(not(unix))]
    fn first_time(&mut self, _: &std::fs::Metadata) -> bool {
        true
    }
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
            Some((whose, kept, line)) => (whose.clone(), *line, *kept),
            None => factory(Line::Attached),
        },
        "trash" => match known.trashed.get(next) {
            Some((whose, kept)) => (whose.clone(), Line::Trashed, *kept),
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
