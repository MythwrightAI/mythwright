//! A database a test's factory makes anew, as a copy of one made by the
//! same steps.
//!
//! A factory's database is made by running every step of every list of
//! its tables, one after another ([`crate::steps`]), and so is each
//! project's journal as it is made: some 150 steps, 20 to 25 ms of the
//! processor's each time. A factory that is run does that once in its
//! life. The API suite starts some 2,500 factories, and a test's factory
//! is made the same way as every other: a minute and more of every run
//! of the suite was the same tables made again (card 1148,
//! `docs/build-times.md`).
//!
//! So a factory made for a test ([`Made::Copied`]) has each database it
//! makes anew made as a copy of one of its kind that this program made
//! already. Its kind is what it is to a factory: its own database, its
//! search index, a project's journal (and how much of the project it
//! keeps). The first of a kind is made by its steps as any other is, and
//! what it was asked to run is kept, list by list, in the order each was
//! first asked for. Once it is said to be made whole ([`Db::made`]) one
//! of its kind is made from that, by the same steps run by the same code
//! ([`crate::steps::run`]) in a database in memory, and kept for as long
//! as the program runs, as the image of its file (`sqlite3_serialize`).
//! Each made after it is a copy of that one: the image written whole
//! into its file before the file is first opened, so that nothing else
//! has it open and nothing of a log is left behind. Making them through
//! the database's backup, under the one lock of every kind, held each
//! node's start behind every other's (card 1468). Such a database then
//! finds every list it is asked to run run already, and is not asked to
//! run any of them again ([`Making::ran`]).
//!
//! **A copy is held to what it would have been.** What each database of
//! the kind was asked to run is kept as it goes, a copy's too, and when
//! it is said to be made whole it is held to what the kind's was made
//! by: one asked for other lists, or the same in another order, or the
//! same list with other steps, is refused with a sentence, and the test
//! that started it fails. So a copy is a database made by the same steps
//! as it would have made itself, for every factory a test starts. What
//! is not the same is that its steps were run before anything was
//! written in it, where a database made by its steps has some rows
//! written between one list and the next; no step reads what another
//! list's tables hold, and the API suite's `templated` compares a copy's
//! tables, row by row, with those of a database its steps made.
//!
//! **Only a test's factory is made so.** [`Made::Migrated`] is what every
//! factory is made with unless told otherwise, and what a daemon is: the
//! command line never says anything else, nothing in a program's
//! environment does, and a test that is to make a copy says so of its
//! node. Every list's steps are tested from nothing by the journal's
//! suite and the API suite's `steps`, whose databases are made by them.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use kernel::{Error, Result};
use rusqlite::Connection;

use crate::db::{PAGE, db_error};
use crate::disk::Disk;

/// How a database that is new is made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Made {
    /// By its steps, every one run in it: as every factory that is run
    /// is made.
    #[default]
    Migrated,
    /// As a copy of one of its kind made by the same steps, where this
    /// program has made one; by its steps where it has not, and that one
    /// is then what the next is a copy of. For a factory made for a test.
    Copied,
}

/// The lists a database was asked to run, each by the name its tables
/// are made under, in the order each was first asked for.
type Asked = Vec<(&'static str, &'static [&'static str])>;

/// How many rows each list's steps wrote, by the list's name.
type Changed = BTreeMap<&'static str, u64>;

/// A database of one kind as its steps make it, as the image of its
/// file, and what they were.
struct Template {
    image: Arc<[u8]>,
    asked: Asked,
    changed: Changed,
}

/// The kind of a project's journal made to keep `level` of its project
/// (`crate::keeps`): one made to keep less is made with fewer lists.
pub fn of_project(level: i64) -> String {
    format!("a project's journal keeping {level}")
}

/// The lists the first database of `kind` this program made was made
/// by, in their order, where it made one: for a test that makes another
/// by them, as a factory that is run is made.
pub fn lists(kind: &str) -> Option<Vec<(&'static str, &'static [&'static str])>> {
    templates().lock().expect("template lock").get(kind).map(|template| template.asked.clone())
}

/// Every kind this program has made one of, by its kind.
fn templates() -> &'static Mutex<BTreeMap<String, Template>> {
    static TEMPLATES: OnceLock<Mutex<BTreeMap<String, Template>>> = OnceLock::new();
    TEMPLATES.get_or_init(Mutex::default)
}

/// A database made anew for a test: of which kind, whether it is a copy,
/// and what it has been asked to run.
pub(crate) struct Making {
    kind: String,
    copied: bool,
    /// What the database it is a copy of was made by: nothing for one made by its steps.
    ran: Asked,
    asked: Mutex<Asked>,
    /// How many rows each list's steps wrote as they were run in it.
    changed: Mutex<Changed>,
    made: AtomicBool,
}

impl Making {
    /// It was asked to run `steps` under `namespace`: kept the first time.
    pub(crate) fn asked(&self, namespace: &'static str, steps: &'static [&'static str]) {
        let mut asked = self.asked.lock().expect("template lock");
        if !asked.iter().any(|(was, _)| *was == namespace) {
            asked.push((namespace, steps));
        }
    }

    /// Running the steps of `namespace` in it wrote `rows`: kept the
    /// first time, when every one of them is run.
    pub(crate) fn changed(&self, namespace: &'static str, rows: u64) {
        self.changed.lock().expect("template lock").entry(namespace).or_insert(rows);
    }

    pub(crate) fn copied(&self) -> bool {
        self.copied
    }

    /// Whether it is a copy of a database made by `steps` under `namespace`, which it then has run already: asked
    /// to run them, it asks nothing of its database. What it was asked for is still held to what that one was made
    /// by, as it is made whole ([`made`]).
    pub(crate) fn ran(&self, namespace: &'static str, steps: &'static [&'static str]) -> bool {
        self.copied && self.ran.iter().any(|(was, made)| *was == namespace && *made == steps)
    }
}

/// Before the file at `path` is opened: where it is not there and is to
/// be made a copy, and a database of its `kind` was made already, it is
/// made a copy of that one. What is then made of it is followed, for
/// whatever is opened as a copy is to be: nothing for any other.
pub(crate) fn begin(path: &Path, made: Made, kind: &str, disk: Disk) -> Result<Option<Arc<Making>>> {
    if made != Made::Copied || path.exists() {
        return Ok(None);
    }
    // Only the image is taken under the lock, and the file is written outside it.
    let image = templates()
        .lock()
        .expect("template lock")
        .get(kind)
        .map(|template| (template.image.clone(), template.asked.clone()));
    let ran = match image {
        Some((image, asked)) => {
            copy(&image, path, disk)?;
            Some(asked)
        }
        None => None,
    };
    Ok(Some(Arc::new(Making {
        kind: kind.to_string(),
        copied: ran.is_some(),
        ran: ran.unwrap_or_default(),
        asked: Mutex::default(),
        changed: Mutex::default(),
        made: AtomicBool::new(false),
    })))
}

/// Writes the image of a template into a new file at `path` that nothing has open, kept on the disk before it is
/// opened where the disk is waited for.
fn copy(image: &[u8], path: &Path, disk: Disk) -> Result<()> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let within = |err: std::io::Error| {
        Error::internal(format!("a template could not be copied to {}: {err}", path.display()))
    };
    let mut file = std::fs::File::create_new(path).map_err(within)?;
    file.write_all(image).map_err(within)?;
    if disk == Disk::Waited {
        file.sync_all().map_err(within)?;
    }
    Ok(())
}

/// Says that the database `making` follows is made whole: every list it
/// is made with was asked for. The first of its kind is what the rest
/// are made a copy of from here; each other is held to what that one
/// was made by. And one made by its steps, the first or one made before
/// the first was made whole, is held to each list's steps having
/// written as many rows in it, where a program wrote rows of its own
/// between one list and the next, as they write in a database that
/// holds nothing else: a step that read what was written before it is
/// a step a copy would not make the same.
pub(crate) fn made(making: &Making) -> Result<()> {
    if making.made.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let asked = making.asked.lock().expect("template lock").clone();
    let mut templates = templates().lock().expect("template lock");
    let Some(template) = templates.get(&making.kind) else {
        // The first of its kind made whole, which no copy is.
        let (image, changed) = build(&asked)?;
        alike(making, &changed)?;
        templates.insert(making.kind.clone(), Template { image, asked, changed });
        return Ok(());
    };
    if template.asked != asked {
        return Err(Error::internal(format!(
            "a test's database, {} ({}), was made by other lists of steps than the first of its kind \
             was, and a copy of that one is not what its steps make: it asked for {}, and that one for {}. \
             Its kind is to say what tells the two apart (`journal::template`)",
            making.kind,
            if making.copied { "a copy" } else { "made by its steps" },
            said(&asked),
            said(&template.asked),
        )));
    }
    match making.copied {
        true => Ok(()),
        false => alike(making, &template.changed),
    }
}

/// Whether each list's steps wrote as many rows in the database `making`
/// follows as they wrote where nothing else was written (`changed`).
fn alike(making: &Making, changed: &Changed) -> Result<()> {
    let wrote = making.changed.lock().expect("template lock").clone();
    match changed.iter().find(|(namespace, rows)| wrote.get(*namespace).is_some_and(|wrote| wrote != *rows)) {
        Some((namespace, rows)) => Err(Error::internal(format!(
            "the `{namespace}` steps wrote {} rows in a test's database, {}, where a program had written \
             rows of its own, and {rows} in one that held nothing else: a step reads what was written before \
             it, and a copy made by the steps alone is not what they make there (`journal::template`)",
            wrote[namespace], making.kind
        ))),
        None => Ok(()),
    }
}

/// The lists, by name and how many steps each has.
fn said(asked: &Asked) -> String {
    let lists: Vec<String> =
        asked.iter().map(|(namespace, steps)| format!("{namespace} ({})", steps.len())).collect();
    lists.join(", ")
}

/// A database in memory made by the steps `asked`, as a file is made:
/// its pages as big, and its rules as a database in a file is opened
/// with; as the image of its file, and how many rows each list's steps
/// wrote in it.
fn build(asked: &Asked) -> Result<(Arc<[u8]>, Changed)> {
    let mut db = Connection::open_in_memory().map_err(db_error)?;
    db.execute_batch(&format!(
        "PRAGMA page_size = {PAGE}; PRAGMA foreign_keys = ON; PRAGMA secure_delete = ON;"
    ))
    .map_err(db_error)?;
    crate::steps::kept_in(&db).map_err(db_error)?;
    let mut changed = Changed::new();
    for (namespace, steps) in asked {
        let before = db.total_changes();
        crate::steps::run(&mut db, namespace, steps, "a template made for a test")?;
        changed.insert(namespace, db.total_changes() - before);
    }
    let image: Arc<[u8]> = Arc::from(&*db.serialize(rusqlite::MAIN_DB).map_err(db_error)?);
    Ok((image, changed))
}
