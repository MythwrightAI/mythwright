//! A project's archive of runs: where an ended run's steps and its event's
//! data go once the run is older than its project keeps runs whole, and
//! where they are read from again.
//!
//! The runner and the pipelines decide from a run's row (its status, when
//! it ended and what it gave), and read its steps only while it is under
//! way and for a page; the steps are what weighs. So packing takes the
//! steps of an ended run and its event's data, nothing else: the row
//! stays, and says where they went (`runs.archived`), and which numbers
//! they named and who said them (`run_named`), which is what a removal of
//! a comment's words finds a packed run by.
//!
//! Each project's archive is a folder of the data folder, by the project's
//! id (`archive/runs/<project>/`, and `@` for runs of no project), of
//! parts, `<day>.<part>.<n>.gz`: a series of gzip members of about a
//! mebibyte of lines each, a line a run, so that `zcat` reads a part whole
//! and one run is read by inflating one member. A part is never changed
//! once a row names it: what changes one (a removal's clearing) writes it
//! again under the next `n`, names that in one write that waits for the
//! disk and checks that every row still names what was read, and removes
//! the old file after. A file no row names is a part whose write never
//! came, and the next pass sweeps it ([`pack`]).
//!
//! Everything that writes a part, or clears a run that packing could
//! take, holds the project's archive lock ([`Archive::lock`]), and every
//! naming write checks what it read all the same, so that a missed lock
//! is a retry and never a loss.

pub mod deleted;
mod member;
pub mod named;
mod pack;
mod read;
mod rewrite;

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use journal::Journal;
use kernel::Cancel;
use serde::Serialize;

pub use behaviour::at::Days;
pub use pack::Packed;
pub use read::read_member;
pub use rewrite::{Line, Rewritten};

/// The folder of a data folder the archives are kept in, and of it, the runs'.
pub const FOLDER: &str = "archive";
pub const RUNS: &str = "runs";
/// The folder of the runs of no project.
pub const NOBODYS: &str = kernel::place::FACTORY;
/// How many bytes of gzip a part comes to at most, and how many runs it
/// holds at most: what the one write that names a part costs the journal's
/// thread goes by its runs, each read again and checked. Measured on the
/// gate's machine with the built program (`docs/design/runs-kept.md`, §2):
/// insights' trains, about 1,800 runs to a part of 4 MiB, 0.9 s at most (8 MiB
/// was 3.5 s); a telemetry round's runs, 9,000 in one write, 0.8 s.
pub const PART_BYTES: usize = 4 << 20;
pub const PART_RUNS: usize = 8_000;
/// How many bytes of lines a member holds, about: what one run's reading inflates.
pub const MEMBER_BYTES: usize = 1 << 20;
/// How many times a naming write that found the rows changed is done
/// again, and a reader that found its file gone reads the row again,
/// before either stops and says so.
pub const TRIES: usize = 8;
/// What a packed run's event keeps of its data.
pub const PACKED_DATA: &str = r#"{"archived":true}"#;
/// Said in the write that names a part packed.
pub const PACKED: &str = "runs.packed";
/// Said where a part that a row names cannot be read, once a day at most.
pub const UNREAD: &str = "runs.unread";

/// Where a packed run's steps are: the member of a part that holds them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The part, as its file is named without `.gz`: `<day>.<part>.<n>`.
    pub stem: String,
    pub offset: u64,
    pub length: u64,
}

impl Place {
    /// The place as `runs.archived` writes it.
    pub fn read(text: &str) -> Option<Place> {
        let (stem, member) = text.split_once('@')?;
        let (offset, length) = member.split_once('+')?;
        let place =
            Place { stem: stem.to_string(), offset: offset.parse().ok()?, length: length.parse().ok()? };
        (place.stem.split('.').count() == 3).then_some(place)
    }

    pub fn said(&self) -> String {
        format!("{}@{}+{}", self.stem, self.offset, self.length)
    }

    /// The part's file, in its project's folder.
    pub fn file(&self) -> String {
        format!("{}.gz", self.stem)
    }

    /// The day its runs ended, as the part is named by it.
    pub fn day(&self) -> &str {
        self.stem.split('.').next().unwrap_or_default()
    }

    /// The part a stem is of, whichever `n` it is written as: `<day>.<part>`.
    pub fn part_of(stem: &str) -> &str {
        stem.rsplit_once('.').map_or(stem, |(part, _)| part)
    }

    /// The stem of the part written again: the same day and part, the next `n`.
    pub fn next(stem: &str) -> String {
        let mut parts: Vec<&str> = stem.split('.').collect();
        let n = parts.pop().and_then(|n| n.parse::<u64>().ok()).unwrap_or(0) + 1;
        format!("{}.{n}", parts.join("."))
    }
}

/// What a run's row says of where its steps and its event's data went, as
/// it is handed out (`RunInfo::archived`): none while they are in the journal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Archived {
    /// The day it ended, which its part is named by.
    pub day: String,
    #[serde(skip)]
    pub place: String,
    /// Why its steps could not be read back, where they could not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
}

impl Archived {
    /// As a row's `archived` says it: nothing for a place that is not one.
    pub fn at(text: &str) -> Option<Archived> {
        let place = Place::read(text)?;
        Some(Archived { day: place.day().to_string(), place: text.to_string(), unread: None })
    }
}

/// Where a test has a pass stop, as a daemon stopped there would.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Halt {
    /// After the part is on the disk, before the write that names it.
    BeforeNaming,
    /// In the write that names it, which is then not kept: as a write lost
    /// with the power before it was on the disk.
    InNaming,
    /// After the write that names it, before the old files are removed and
    /// what goes after it is done: a night's deleting stopped there.
    AfterNaming,
}

/// What every handle on one data folder's archive shares: one lock for
/// each project's archive, and what a test has it do.
#[derive(Default)]
struct Shared {
    locks: Mutex<BTreeMap<String, Arc<tokio::sync::Mutex<()>>>>,
    holds: Mutex<Vec<(String, Cancel, Cancel)>>,
    skips_lock: AtomicBool,
    halts: Mutex<Option<Halt>>,
    /// The parts said unreadable, each with the day it was said.
    unread: Mutex<HashMap<String, String>>,
}

/// The one shared state of each data folder's archive in this process:
/// several factories may be open in one (a test's), each its own.
fn kept() -> &'static Mutex<HashMap<PathBuf, Weak<Shared>>> {
    static KEPT: OnceLock<Mutex<HashMap<PathBuf, Weak<Shared>>>> = OnceLock::new();
    KEPT.get_or_init(Mutex::default)
}

/// A factory's archive of runs.
#[derive(Clone)]
pub struct Archive {
    /// `archive/runs` of its data folder; none for a factory in memory.
    root: Option<PathBuf>,
    shared: Arc<Shared>,
}

/// A project's archive lock, held: none where a test has it skipped.
pub struct Held {
    _guard: Option<tokio::sync::OwnedMutexGuard<()>>,
}

impl Archive {
    /// The archive of the factory `journal` is a journal of.
    pub fn of(journal: &Journal) -> Archive {
        let root = journal.data_folder().map(|data| data.join(FOLDER).join(RUNS));
        let Some(at) = &root else { return Archive { root, shared: Arc::default() } };
        let mut kept = kept().lock().expect("archive lock");
        kept.retain(|_, shared| shared.strong_count() > 0);
        let shared = match kept.get(at).and_then(Weak::upgrade) {
            Some(shared) => shared,
            None => {
                let shared = Arc::<Shared>::default();
                kept.insert(at.clone(), Arc::downgrade(&shared));
                shared
            }
        };
        Archive { root, shared }
    }

    /// The folder of a project's archive: of `@` for runs of no project.
    pub fn folder(&self, project: &str) -> Option<PathBuf> {
        Some(self.root.as_ref()?.join(folder_of(project)))
    }

    /// The folder every project's archive is in.
    pub fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    fn mutex(&self, project: &str) -> Arc<tokio::sync::Mutex<()>> {
        let mut locks = self.shared.locks.lock().expect("archive lock");
        locks.entry(folder_of(project).to_string()).or_default().clone()
    }

    /// Holds a project's archive lock, waiting for whoever holds it:
    /// whatever writes a part of it, or clears a run packing could take,
    /// holds it from what it reads to its last write.
    pub async fn lock(&self, project: &str) -> Held {
        if self.shared.skips_lock.load(Ordering::SeqCst) {
            return Held { _guard: None };
        }
        Held { _guard: Some(self.mutex(project).lock_owned().await) }
    }

    /// Holds every project's archive lock, in the order of the projects'
    /// ids, for whatever reads the archive whole as of one moment (a copy
    /// of the factory): each that is there now and each known. Off the
    /// threads tasks run on.
    pub fn lock_every(&self) -> Vec<Held> {
        let mut projects: Vec<String> =
            self.shared.locks.lock().expect("archive lock").keys().cloned().collect();
        let there = self.root.iter().flat_map(|root| std::fs::read_dir(root).into_iter().flatten().flatten());
        projects.extend(there.map(|entry| entry.file_name().to_string_lossy().into_owned()));
        projects.sort();
        projects.dedup();
        if self.shared.skips_lock.load(Ordering::SeqCst) {
            return Vec::new();
        }
        projects
            .iter()
            .map(|project| Held { _guard: Some(self.mutex(project).blocking_lock_owned()) })
            .collect()
    }

    /// Removes a project's archive, as the project is deleted for good.
    pub async fn forget(&self, project: &str) -> std::io::Result<()> {
        let _held = self.lock(project).await;
        match self.folder(project) {
            Some(folder) if folder.is_dir() => std::fs::remove_dir_all(folder),
            _ => Ok(()),
        }
    }

    /// Has the next to reach `point` stop there: `reached` is cancelled,
    /// and it goes on once `go` is. For a test that plays two things at once.
    pub fn holds_once(&self, point: &str, reached: Cancel, go: Cancel) {
        self.shared.holds.lock().expect("archive lock").push((point.to_string(), reached, go));
    }

    /// Stops here where a test asked it to ([`Archive::holds_once`]).
    pub async fn held_at(&self, point: &str) {
        let held = {
            let mut holds = self.shared.holds.lock().expect("archive lock");
            holds.iter().position(|(at, ..)| at == point).map(|at| holds.remove(at))
        };
        if let Some((_, reached, go)) = held {
            reached.cancel();
            go.cancelled().await;
        }
    }

    /// Has every lock skipped, for a test that shows what the checks
    /// catch without it.
    pub fn skips_lock(&self, skips: bool) {
        self.shared.skips_lock.store(skips, Ordering::SeqCst);
    }

    /// Has the next naming write stop where a test says.
    pub fn halts_once(&self, halt: Halt) {
        *self.shared.halts.lock().expect("archive lock") = Some(halt);
    }

    fn halt(&self) -> Option<Halt> {
        self.shared.halts.lock().expect("archive lock").take()
    }

    /// Whether a part that cannot be read is to be said today: once a day at most.
    fn says_unread(&self, part: &str, today: &str) -> bool {
        let mut unread = self.shared.unread.lock().expect("archive lock");
        match unread.get(part) {
            Some(said) if said == today => false,
            _ => {
                unread.insert(part.to_string(), today.to_string());
                true
            }
        }
    }
}

/// A project's folder by its id: `@` for none.
pub fn folder_of(project: &str) -> &str {
    if project.is_empty() { NOBODYS } else { project }
}

/// The project of a run called `kept`, as the database is asked it: the
/// empty text where it is nobody's, a run a program from before wrote
/// reached through its instance (`crate::apart`).
pub fn project_of_run() -> String {
    format!("coalesce({}, '')", crate::apart::Told::SaysOrProcess("instance").reads())
}

/// The project a folder of the archive is of, as a run says it: the
/// empty text for `@`.
pub(crate) fn as_said(project: &str) -> &str {
    if project == NOBODYS { "" } else { project }
}

/// Writes `bytes` to `file` and has them on the disk before it is answered:
/// what a row is to name is never named before it is there.
pub(crate) fn durable(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut written = std::fs::File::create(file)?;
    written.write_all(bytes)?;
    written.sync_all()?;
    // And its name in the folder, where the system lets a folder be held so.
    if let Some(folder) = file.parent()
        && let Ok(opened) = std::fs::File::open(folder)
    {
        let _ = opened.sync_all();
    }
    Ok(())
}

/// Writes `bytes` to `file` where no file of that name is there, as
/// [`durable`] does: false, and nothing written, where one is.
pub(crate) fn durable_new(file: &Path, bytes: &[u8]) -> std::io::Result<bool> {
    use std::io::Write;
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut written = match std::fs::OpenOptions::new().write(true).create_new(true).open(file) {
        Ok(written) => written,
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => return Ok(false),
        Err(err) => return Err(err),
    };
    written.write_all(bytes)?;
    written.sync_all()?;
    if let Some(folder) = file.parent()
        && let Ok(opened) = std::fs::File::open(folder)
    {
        let _ = opened.sync_all();
    }
    Ok(true)
}

/// The parts the rows of a journal's database name, and the deletions
/// files its batches of runs deleted name (`deleted/<stem>.gz`), each with
/// the folder of its project's archive: for a copy of the factory, which
/// takes those and no other file of the archive. Nothing of a database from before
/// there was one.
pub fn named_in(connection: &rusqlite::Connection) -> rusqlite::Result<Vec<(String, String)>> {
    let columns: Vec<String> = connection
        .prepare("SELECT name FROM pragma_table_info('runs')")?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    if !columns.iter().any(|column| column == "archived") {
        return Ok(Vec::new());
    }
    let named: Vec<(String, String)> = connection
        .prepare(&format!(
            "SELECT DISTINCT {}, substr(archived, 1, instr(archived, '@') - 1) FROM runs kept WHERE archived IS NOT NULL",
            project_of_run()
        ))?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut named: Vec<(String, String)> = named
        .into_iter()
        .map(|(project, stem)| (folder_of(&project).to_string(), format!("{stem}.gz")))
        .collect();
    // And the deletions files of the runs deleted, which the Trash gives back (`deleted`).
    if connection.table_exists(None, "runs_deleted")? {
        let files: Vec<(String, String)> = connection
            .prepare("SELECT project, file FROM runs_deleted")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        named.extend(files.into_iter().map(|(project, stem)| {
            (folder_of(&project).to_string(), format!("{}/{stem}.gz", deleted::DELETIONS))
        }));
    }
    Ok(named)
}
