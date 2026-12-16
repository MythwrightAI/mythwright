//! Being told when a file changes, instead of looking.
//!
//! The daemon follows files that other programs write: the output of
//! everything it runs (which goes to files so that those programs outlive
//! it), and the client's folder. Looking at each of them on a timer costs
//! nothing for one and is a steady load for a hundred, whether or not any of
//! them is doing anything. So the operating system is asked to say when one
//! changes (inotify on Linux, FSEvents on macOS, ReadDirectoryChangesW on
//! Windows), and what is quiet costs nothing at all.
//!
//! Where the system cannot do that (its limit on watches is used up, or the
//! folder is on a filesystem that reports nothing), whoever cannot do
//! without the file's contents may ask to fall back to looking, slowly; see
//! [`Changes::or_looking`]. [`Watch::problem`] says when that is happening.
//! Whoever follows files a person or another program saves, and acts on
//! each save (a branch moved, a part of the factory or a project's settings
//! edited), asks to look still more slowly, and is woken only where what it
//! follows looks other than it did ([`Changes::or_looking_slowly`]): the
//! limit is the user's, shared by everything they run, and a busy machine
//! used it up while a test waited on a save it was never told of.
//!
//! On Windows there is one more thing the system does not say in time:
//! that a file was written to by a program that keeps it open, which is
//! what the output of everything the daemon runs is. Whoever asked to
//! fall back to looking looks there always.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use notify::event::{AccessKind, AccessMode, EventKind};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use tokio::sync::Notify;
use tokio::time::Instant;

/// The least time between two wake-ups for the same files. A program that
/// writes without pause is read twenty times a second, not once a line.
const SETTLE: Duration = Duration::from_millis(50);
/// How often files are looked at when the system will not say that they
/// changed and whoever follows them asked for that.
const LOOK_EVERY: Duration = Duration::from_millis(250);
/// How often files are looked at, where the system will not say that they
/// changed, by whoever asked to look slowly: a stat of each, and of each
/// file in each folder, compared with what it was.
pub const LOOK_SLOWLY: Duration = Duration::from_secs(1);

/// Whether the system says that a file was written to while whoever
/// writes it keeps it open. Windows says so of the first writing, and
/// then when the file is let go of or the system has put what it kept
/// on the disk: a program that goes on printing into the file it was
/// started with was heard of when it ended, and a step's second line
/// was not read for as long as its program went on (seen there, on
/// 2026-11-19). So there, whoever cannot do without what is in the
/// files looks as well as being told ([`Changes::or_looking`]).
const TOLD_OF_A_FILE_KEPT_OPEN: bool = !cfg!(windows);

/// Who is waiting on which file.
type Waiting = Mutex<HashMap<PathBuf, Vec<Weak<Notify>>>>;

/// The system's file notifications, for any number of folders.
#[derive(Clone)]
pub struct Watch {
    inner: Arc<Inner>,
}

struct Inner {
    waiting: Arc<Waiting>,
    /// Who is waiting on anything at all in which folder.
    within: Arc<Waiting>,
    /// `None` when the system would not give one.
    watcher: Mutex<Option<RecommendedWatcher>>,
    /// The folders asked about, by the name they were given under: the name
    /// each is watched under, or `None` for one that could not be watched.
    folders: Mutex<HashMap<PathBuf, Option<PathBuf>>>,
    problem: Mutex<Option<String>>,
    /// How many [`Changes`] look on a timer now ([`Watch::looking`]).
    looking: Arc<AtomicUsize>,
}

/// Passes what the system reports on to whoever waits for those files, or
/// for anything in the folders they are in.
fn tell(waiting: &Waiting, within: &Waiting, event: notify::Result<notify::Event>) {
    let (Ok(waiting), Ok(within)) = (waiting.lock(), within.lock()) else { return };
    let wake = |waiters: &Vec<Weak<Notify>>| {
        waiters.iter().filter_map(Weak::upgrade).for_each(|signal| signal.notify_one());
    };
    match event {
        Ok(event) if !event.need_rescan() => {
            // Opening or reading a file does not change it, and reports of
            // the daemon's own reads would wake it to read again, for ever.
            // The last writer letting go is different: it is how a process
            // that died without a word is noticed.
            let only_looked = matches!(event.kind, EventKind::Access(_))
                && !matches!(event.kind, EventKind::Access(AccessKind::Close(AccessMode::Write)));
            if !only_looked {
                event.paths.iter().filter_map(|path| waiting.get(path)).for_each(wake);
                // Something in a folder, or the folder itself going.
                let folders = event.paths.iter().flat_map(|path| [path.parent(), Some(path.as_path())]);
                folders.flatten().filter_map(|folder| within.get(folder)).for_each(wake);
            }
        }
        // Reports were lost, or the watch itself failed: everyone looks once.
        _ => waiting.values().chain(within.values()).for_each(wake),
    }
}

impl Default for Watch {
    fn default() -> Self {
        Self::new()
    }
}

impl Watch {
    pub fn new() -> Watch {
        let (waiting, within): (Arc<Waiting>, Arc<Waiting>) = Default::default();
        let (told, told_within) = (waiting.clone(), within.clone());
        let heard = move |event| tell(&told, &told_within, event);
        let (watcher, problem) = match notify::recommended_watcher(heard) {
            Ok(watcher) => (Some(watcher), None),
            Err(err) => (None, Some(format!("the system gave no way to watch files: {err}"))),
        };
        Watch {
            inner: Arc::new(Inner {
                waiting,
                within,
                watcher: Mutex::new(watcher),
                folders: Mutex::default(),
                problem: Mutex::new(problem),
                looking: Arc::default(),
            }),
        }
    }

    /// Gives the system's notifications back, for good. A daemon that has
    /// stopped follows nothing; kept, each one that ever ran in a process
    /// would go on holding what the system gives a user only so many of,
    /// and the next to ask would be told there were none left.
    pub fn close(&self) {
        *self.inner.watcher.lock().expect("watch lock") = None;
        self.inner.folders.lock().expect("watch lock").clear();
        *self.inner.problem.lock().expect("watch lock") =
            Some("nothing is watched any more: what this watch was for has stopped".to_string());
    }

    /// Why some files are not being watched, if any are not.
    pub fn problem(&self) -> Option<String> {
        self.inner.problem.lock().expect("watch lock").clone()
    }

    /// Starts watching a folder (not the folders inside it) and answers the
    /// name the system knows it by, or `None` if it cannot be watched.
    pub fn folder(&self, folder: &Path) -> Option<PathBuf> {
        let mut folders = self.inner.folders.lock().expect("watch lock");
        if let Some(known) = folders.get(folder) {
            return known.clone();
        }
        // The system reports files by their real path, which is not always
        // the one given (a symbolic link on the way, a `..`). The folder is
        // watched under its real name so that the two can be matched.
        let real = kernel::whole::whole(folder).unwrap_or_else(|_| folder.to_path_buf());
        let watched = match self.inner.watcher.lock().expect("watch lock").as_mut() {
            Some(watcher) => match watcher.watch(&real, RecursiveMode::NonRecursive) {
                Ok(()) => Some(real),
                Err(err) => {
                    let problem = format!("{} cannot be watched: {err}", folder.display());
                    *self.inner.problem.lock().expect("watch lock") = Some(problem);
                    None
                }
            },
            None => None,
        };
        folders.insert(folder.to_path_buf(), watched.clone());
        watched
    }

    /// Watches a folder afresh. For one that may have been removed and made
    /// again: the system goes on watching the one that is gone.
    pub fn refresh(&self, folder: &Path) {
        let known = self.inner.folders.lock().expect("watch lock").remove(folder);
        if let Some(Some(real)) = known
            && let Some(watcher) = self.inner.watcher.lock().expect("watch lock").as_mut()
        {
            let _ = watcher.unwatch(&real);
        }
        self.folder(folder);
    }

    /// Follows a folder no more: one that is gone, whose name is not used again.
    pub fn leave(&self, folder: &Path) {
        let known = self.inner.folders.lock().expect("watch lock").remove(folder);
        if let Some(Some(real)) = known
            && let Some(watcher) = self.inner.watcher.lock().expect("watch lock").as_mut()
        {
            let _ = watcher.unwatch(&real);
        }
    }

    /// How many of what this watch handed out look at files on a timer now, because the system will not say when they
    /// change ([`Changes::or_looking`], [`Changes::or_looking_slowly`]). Nothing does in a daemon at rest where the
    /// system notifies: a look nobody needs is a wake of the daemon a second for as long as it runs (card 956).
    pub fn looking(&self) -> usize {
        self.inner.looking.load(Ordering::SeqCst)
    }

    /// How many are told of what changes in `folder` ([`Watch::within`]),
    /// by the name it was asked under: for a test that holds a folder to
    /// be followed once, whatever it is followed for.
    pub fn followers(&self, folder: &Path) -> usize {
        let Some(Some(real)) = self.inner.folders.lock().expect("watch lock").get(folder).cloned() else {
            return 0;
        };
        let within = self.inner.within.lock().expect("watch lock");
        within.get(&real).map_or(0, |waiting| waiting.iter().filter(|one| one.strong_count() > 0).count())
    }

    /// Asks to be told when any of these files changes: is made, written to,
    /// let go of by whoever was writing it, moved into place, or removed. A
    /// file need not exist yet; its folder must. Asked of no files at all,
    /// it is told: there is nothing to look at.
    pub fn files(&self, paths: &[&Path]) -> Changes {
        let signal = Arc::new(Notify::new());
        let mut keys = Vec::new();
        let mut told = true;
        for path in paths {
            match (path.parent().and_then(|folder| self.folder(folder)), path.file_name()) {
                (Some(folder), Some(name)) => keys.push(folder.join(name)),
                _ => told = false,
            }
        }
        let mut waiting = self.inner.waiting.lock().expect("watch lock");
        for key in &keys {
            waiting.entry(key.clone()).or_default().push(Arc::downgrade(&signal));
        }
        Changes {
            signal,
            told,
            look: Look::Never,
            asked: paths.iter().map(|path| path.to_path_buf()).collect(),
            not_before: Instant::now(),
            keys,
            waiting: self.inner.waiting.clone(),
            looking: self.inner.looking.clone(),
            counted: false,
        }
    }

    /// Asks to be told when anything in any of these folders changes: a
    /// file made there, written, moved in or out, or removed, or the
    /// folder itself going. Not what is in the folders inside them: each
    /// of those that matters is named too. A folder that is not there is
    /// not followed. Asked of no folders at all, it is told: there is
    /// nothing to look at, and looking at nothing once a second woke an
    /// idle daemon for each that followed folders it had none of yet.
    pub fn within(&self, folders: &[&Path]) -> Changes {
        let signal = Arc::new(Notify::new());
        let mut keys = Vec::new();
        let mut told = true;
        for folder in folders {
            match self.folder(folder) {
                Some(real) => keys.push(real),
                None => told = false,
            }
        }
        let mut waiting = self.inner.within.lock().expect("watch lock");
        for key in &keys {
            waiting.entry(key.clone()).or_default().push(Arc::downgrade(&signal));
        }
        Changes {
            signal,
            told,
            look: Look::Never,
            asked: folders.iter().map(|folder| folder.to_path_buf()).collect(),
            not_before: Instant::now(),
            keys,
            waiting: self.inner.within.clone(),
            looking: self.inner.looking.clone(),
            counted: false,
        }
    }

    /// Has `changes`, asked for with [`Watch::within`], follow these
    /// folders from now instead of those it followed, as the same changes.
    /// What it was told of and has not returned for yet is kept, and a
    /// folder it followed and still follows is never untold for a moment:
    /// asking [`Watch::within`] again would drop what the old changes held
    /// and leave a gap before the new ones are heard.
    ///
    /// Answers the folders it did not follow before. Of those, nothing
    /// that happened before this is told: read them once after it.
    pub fn within_now<'a>(&self, changes: &mut Changes, folders: &[&'a Path]) -> Vec<&'a Path> {
        assert!(
            Arc::ptr_eq(&changes.waiting, &self.inner.within),
            "only changes asked for with `within` of this watch follow other folders"
        );
        let mut keys: Vec<PathBuf> = Vec::new();
        let mut new = Vec::new();
        let mut told = true;
        for folder in folders {
            match self.folder(folder) {
                Some(real) => {
                    if !changes.keys.contains(&real) {
                        new.push(*folder);
                    }
                    if !keys.contains(&real) {
                        keys.push(real);
                    }
                }
                None => {
                    told = false;
                    new.push(*folder);
                }
            }
        }
        let mut waiting = self.inner.within.lock().expect("watch lock");
        for key in keys.iter().filter(|key| !changes.keys.contains(key)) {
            waiting.entry(key.clone()).or_default().push(Arc::downgrade(&changes.signal));
        }
        for key in changes.keys.iter().filter(|key| !keys.contains(key)) {
            no_longer(&mut waiting, key, &changes.signal);
        }
        changes.keys = keys;
        changes.told = told;
        // What is looked at, where it is looked at, is what it looked like
        // when it was last seen; a folder followed anew from now. Where the
        // system says, nothing is looked at.
        if let Look::Slowly(seen) = &mut changes.look {
            let mut now: HashMap<PathBuf, u64> = HashMap::new();
            for folder in folders.iter().filter(|_| !told) {
                let had = seen.get(*folder).copied();
                now.insert(folder.to_path_buf(), had.unwrap_or_else(|| stamp(folder)));
            }
            *seen = now;
        }
        changes.asked = folders.iter().map(|folder| folder.to_path_buf()).collect();
        changes.recount();
        new
    }
}

/// Whether, and how, [`Changes`] looks where it is not told.
enum Look {
    Never,
    /// A few times a second, and on Windows always ([`Changes::or_looking`]).
    Often,
    /// Once in a while, where what was asked about looks other than it did
    /// ([`Changes::or_looking_slowly`]): each by how it looked last.
    Slowly(HashMap<PathBuf, u64>),
}

/// Changes to a set of files, as they happen.
pub struct Changes {
    signal: Arc<Notify>,
    told: bool,
    look: Look,
    /// The files or folders asked about, as they were named.
    asked: Vec<PathBuf>,
    not_before: Instant,
    keys: Vec<PathBuf>,
    waiting: Arc<Waiting>,
    /// The count of those that look on a timer ([`Watch::looking`]), and whether this is among them.
    looking: Arc<AtomicUsize>,
    counted: bool,
}

impl Changes {
    /// Whether the system is saying when these files change.
    pub fn told(&self) -> bool {
        self.told
    }

    /// For whoever cannot do without what is in the files: if the system
    /// will not say when they change, [`Changes::next`] also returns a few
    /// times a second, so that they are looked at instead. On Windows it
    /// always does: what the system says there of a file that is kept
    /// open comes when the file is let go of.
    pub fn or_looking(mut self) -> Self {
        self.look = Look::Often;
        self.recount();
        self
    }

    /// Whether [`Changes::next`] looks on a timer as it is now, counted where it does.
    fn recount(&mut self) {
        let looks = match self.look {
            Look::Never => false,
            Look::Often => !self.told || !TOLD_OF_A_FILE_KEPT_OPEN,
            Look::Slowly(_) => !self.told,
        };
        match (looks, self.counted) {
            (true, false) => self.looking.fetch_add(1, Ordering::SeqCst),
            (false, true) => self.looking.fetch_sub(1, Ordering::SeqCst),
            _ => 0,
        };
        self.counted = looks;
    }

    /// For whoever acts on each change and follows what people save: if
    /// the system will not say when these files change, [`Changes::next`]
    /// also returns where one of them, or anything in one of the folders,
    /// looks other than it did ([`LOOK_SLOWLY`], by its size and when it
    /// was written). Where the system does say, it never looks.
    pub fn or_looking_slowly(mut self) -> Self {
        let told = self.told;
        self.look = Look::Slowly(
            self.asked.iter().filter(|_| !told).map(|path| (path.clone(), stamp(path))).collect(),
        );
        self.recount();
        self
    }

    /// Waits until one of the files has changed since this last returned.
    ///
    /// A change made while nobody was waiting is not lost, and neither is
    /// one made while a call to this was abandoned half-way. Anything that
    /// happened before the files were asked about is: read once after
    /// asking, then wait.
    ///
    /// This is a reason to look, not a promise that there is something to
    /// see. A file is reported as let go of when the *last* holder of it
    /// closes it, and a process being started holds, for a moment, a copy of
    /// everything its parent had open; so that report can arrive late and
    /// about nothing.
    pub async fn next(&mut self) {
        tokio::time::sleep_until(self.not_before).await;
        match &self.look {
            Look::Often if !self.told || !TOLD_OF_A_FILE_KEPT_OPEN => {
                tokio::select! {
                    () = self.signal.notified() => {}
                    () = tokio::time::sleep(LOOK_EVERY) => {}
                }
            }
            Look::Slowly(_) if !self.told => loop {
                tokio::select! {
                    () = self.signal.notified() => break,
                    () = tokio::time::sleep(LOOK_SLOWLY) => {
                        if self.looked_other().await {
                            break;
                        }
                    }
                }
            },
            _ => self.signal.notified().await,
        }
        self.not_before = Instant::now() + SETTLE;
    }

    /// Whether anything asked about looks other than it did when last
    /// seen, keeping how it looks now. Abandoned half-way, nothing is kept,
    /// and what changed is found the next time.
    async fn looked_other(&mut self) -> bool {
        let asked = self.asked.clone();
        let now = tokio::task::spawn_blocking(move || {
            asked
                .into_iter()
                .map(|path| {
                    let at = stamp(&path);
                    (path, at)
                })
                .collect::<HashMap<_, _>>()
        })
        .await;
        let (Ok(now), Look::Slowly(seen)) = (now, &mut self.look) else { return false };
        let other = now != *seen;
        *seen = now;
        other
    }
}

impl Drop for Changes {
    fn drop(&mut self) {
        if self.counted {
            self.looking.fetch_sub(1, Ordering::SeqCst);
        }
        let Ok(mut waiting) = self.waiting.lock() else { return };
        for key in &self.keys {
            no_longer(&mut waiting, key, &self.signal);
        }
    }
}

/// How a file or a folder looks, in short: whether it is there, its size
/// and when it was written, and, of a folder, the same of each thing in it
/// by its name. Two that differ are two that changed; read again and again
/// for as long as the system says nothing, so nothing is read of a file.
fn stamp(path: &Path) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let of = |meta: &std::fs::Metadata, hasher: &mut std::collections::hash_map::DefaultHasher| {
        (meta.is_dir(), meta.len(), meta.modified().ok()).hash(hasher);
    };
    match std::fs::metadata(path) {
        Err(_) => 0u8.hash(&mut hasher),
        Ok(meta) => {
            of(&meta, &mut hasher);
            if meta.is_dir() {
                let mut entries: Vec<_> = std::fs::read_dir(path)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|entry| (entry.file_name(), entry.metadata().ok()))
                    .collect();
                entries.sort_by(|one, other| one.0.cmp(&other.0));
                for (name, meta) in entries {
                    name.hash(&mut hasher);
                    if let Some(meta) = meta {
                        of(&meta, &mut hasher);
                    }
                }
            }
        }
    }
    hasher.finish()
}

/// Takes `signal` from those waiting on `key`, and the key with the last.
fn no_longer(waiting: &mut HashMap<PathBuf, Vec<Weak<Notify>>>, key: &Path, signal: &Arc<Notify>) {
    if let Some(waiters) = waiting.get_mut(key) {
        waiters.retain(|other| other.upgrade().is_some_and(|other| !Arc::ptr_eq(&other, signal)));
        if waiters.is_empty() {
            waiting.remove(key);
        }
    }
}
