//! What has an id or a folder already, asked before a project is made with it and once more in the write that makes
//! its row (card 1875).
//!
//! A project in the Trash keeps its folder, its tables, its runs, its environments and their secrets under its id, to
//! be given back whole. So its id, and the folder its entry says, are given to no new project, whoever asks. Whoever
//! opens everything is told that it is in the Trash and what to do; anybody else is told only that the name is taken
//! ([`crate::created::only_taken`]). It is never decided by whether they open the id: in a factory where a second
//! project of the id was made before this, that says who opens the second.
//!
//! A folder that holds something is somebody's too, where the factory makes projects as anywhere: it is taken up by
//! whoever holds `admin` ([`crate::created`]). What the factory itself was writing there as it was stopped is told
//! from that by a note ([`MAKING`]), kept from before the folder is made until the write that makes the row, and
//! goes on for whoever it was being made for, and for nobody else.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use super::*;

/// Who is making which project, by its id, in the factory's journal, from before its folder is made until the write
/// that makes its row: `by`, `path`, `at`. No copy of the factory takes it.
pub const MAKING: &str = "project.making";

/// The ids and folders projects are being made or given back with in this daemon, each until that is over: two never
/// go on at once with one.
pub(crate) type UnderWay = Arc<Mutex<HashSet<String>>>;

/// An id or a folder held while a project is made or given back with it, or deleted for good, let go of as this goes.
pub struct Held {
    under_way: UnderWay,
    what: String,
}

impl Drop for Held {
    fn drop(&mut self) {
        self.under_way.lock().expect("projects lock").remove(&self.what);
    }
}

/// A project's entry in the Trash, by what it keeps from any other: its id, and its folder.
#[derive(Clone, Debug)]
pub(crate) struct Kept {
    pub entry: String,
    /// Its id, and the id it is given back under, which are one but where the id was changed since.
    pub ids: [String; 2],
    pub called: String,
    pub path: String,
    pub at: i64,
}

/// What has an id, a name or a folder already.
#[derive(Clone, Debug)]
pub(crate) enum Claim {
    /// A project there is, by its id or what it is called.
    Named(Project),
    /// A project there is, by its folder.
    Folder(Project),
    /// One in the Trash, by its id or its folder.
    Trashed(Kept),
}

/// How a folder a project is to be made in stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Folder {
    /// It is not there, or has nothing in it.
    Empty,
    /// It has something in it, which is somebody's.
    Holds,
    /// It has what the factory was writing for whoever asks now as it was stopped.
    Begun,
}

/// Every project's entry in the Trash, the latest first: none where the Trash has no table yet, which the studio
/// makes (`crate::trashed`).
pub(crate) fn kept(connection: &Connection) -> rusqlite::Result<Vec<Kept>> {
    let made: bool = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'trash')",
        [],
        |row| row.get(0),
    )?;
    if !made {
        return Ok(Vec::new());
    }
    let mut statement = connection.prepare(
        "SELECT id, thing, coalesce(json_extract(kept, '$.project.id'), thing), called,
                coalesce(json_extract(kept, '$.project.path'), ''), at
         FROM trash WHERE kind = 'project' ORDER BY at DESC, id DESC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(Kept {
            entry: row.get(0)?,
            ids: [row.get(1)?, row.get(2)?],
            called: row.get(3)?,
            path: row.get(4)?,
            at: row.get(5)?,
        })
    })?;
    rows.collect()
}

/// Whether there is a project of the id `project`.
pub(crate) fn has_project(connection: &Connection, project: &str) -> rusqlite::Result<bool> {
    connection.query_row("SELECT EXISTS (SELECT 1 FROM projects WHERE id = ?1)", [project], |row| row.get(0))
}

/// Whether what is kept under `project` is still an entry's of the Trash, which it is given back with.
pub(crate) fn kept_under(connection: &Connection, project: &str) -> rusqlite::Result<bool> {
    Ok(kept(connection)?.iter().any(|kept| kept.ids.iter().any(|id| id == project)))
}

/// The project there is whose id is `id`, or that is called `name` whatever its capitals.
fn named(connection: &Connection, id: &str, name: &str) -> rusqlite::Result<Option<Project>> {
    optional(connection.query_row(
        &format!(
            "SELECT {PROJECT} FROM projects WHERE id = ?1 OR lower(trim(name)) = lower(?2) \
             ORDER BY id = ?1 DESC LIMIT 1"
        ),
        [id, name],
        read_project,
    ))
}

/// The project there is whose folder is `path`, as it is written.
pub(crate) fn placed_at(connection: &Connection, path: &str) -> rusqlite::Result<Option<Project>> {
    optional(connection.query_row(
        &format!("SELECT {PROJECT} FROM projects WHERE path = ?1"),
        [path],
        read_project,
    ))
}

/// What has `id`, `name` or `path` already, asked in the write that is to make a project with them.
pub(crate) fn claimed(
    connection: &Connection,
    id: &str,
    name: &str,
    path: &str,
) -> rusqlite::Result<Option<Claim>> {
    if let Some(other) = named(connection, id, name)? {
        return Ok(Some(Claim::Named(other)));
    }
    let trashed = kept(connection)?.into_iter().find(|kept| kept.path == path || kept.has(id));
    if let Some(kept) = trashed {
        return Ok(Some(Claim::Trashed(kept)));
    }
    Ok(placed_at(connection, path)?.map(Claim::Folder))
}

/// Takes away, in the write that has a project in `path` under `id`, whatever says one was being made there: from
/// then on what the folder holds is that project's.
pub(crate) fn made(connection: &Connection, id: &str, path: &str) -> rusqlite::Result<()> {
    connection
        .execute(
            "DELETE FROM kv WHERE namespace = ?1 AND (key = ?2 OR json_extract(value, '$.path') = ?3)",
            [MAKING, id, path],
        )
        .map(|_| ())
}

impl Kept {
    fn has(&self, id: &str) -> bool {
        self.ids.iter().any(|one| one == id)
    }

    /// What is said of it to whoever opens everything, who asked for `name`.
    fn said(&self, name: &str) -> String {
        let (id, entry, cli) = (&self.ids[0], &self.entry, brand::CLI);
        format!(
            "`{name}` is taken: the project {} (`{id}`) is in the Trash, and its folder and everything kept of it \
             stay its own. Give it back (`{cli} trash restore {entry}`), or delete it for good first (`{cli} trash \
             forget {entry}`), or call this one something else",
            self.called
        )
    }
}

impl Claim {
    /// Whether the folder `path` is its own.
    pub(crate) fn has_folder(&self, path: &str) -> bool {
        match self {
            Claim::Named(other) | Claim::Folder(other) => other.path == path,
            Claim::Trashed(kept) => kept.path == path,
        }
    }

    /// Why `by` makes no project called `name` in `dir`, for this: which it is to whoever opens that one, and that
    /// the name is taken, and nothing more, to anybody else.
    pub(crate) fn refuses(&self, name: &str, dir: &Path, by: &Principal) -> Error {
        Error::conflict(match self {
            Claim::Named(other) if by.opens(&other.id) => created::taken_by(name, other),
            Claim::Folder(other) if by.opens(&other.id) => format!("{} is already a project", dir.display()),
            Claim::Trashed(kept) if by.opens.every() => kept.said(name),
            _ => created::only_taken(name),
        })
    }
}

impl Projects {
    /// Holds `what` (an id, or a folder as it is written) while a project is made or given back with it, or what was
    /// kept under it is taken away for good (`trash`): nothing where something else holds it. No id has a separator in
    /// it, and every folder has.
    pub fn hold(&self, what: &str) -> Option<Held> {
        let anew = self.under_way.lock().expect("projects lock").insert(what.to_string());
        anew.then(|| Held { under_way: self.under_way.clone(), what: what.to_string() })
    }

    /// Why a project may not be called `name` (its id `id`): another is called it already, by its id or by its name
    /// whatever its capitals; it was another's id; or it is the id of one in the Trash. The sentence says which to
    /// `by` who opens that one, or everything for one in the Trash, and to anybody else only that the name is taken.
    pub(crate) async fn taken(&self, id: &str, name: &str, by: &Principal) -> Result<Option<Error>> {
        if let Some(other) = self.former(id) {
            return Ok(Some(Error::conflict(match by.opens(&other) {
                true => newid::taken_before(id, &other),
                false => created::only_taken(name),
            })));
        }
        let (key, called) = (id.to_string(), name.to_string());
        let (found, trashed) = self
            .journal
            .db()
            .call(move |connection| {
                let trashed = kept(connection)?.into_iter().find(|kept| kept.has(&key));
                Ok((named(connection, &key, &called)?, trashed))
            })
            .await?;
        let claim = match (found, trashed) {
            (Some(other), _) => Claim::Named(other),
            (None, _) if self.dir_of(id).is_some() => {
                return Ok(Some(Error::conflict(match by.opens(id) {
                    true => format!("there is already a project `{id}`: call this one something else"),
                    false => created::only_taken(name),
                })));
            }
            (None, Some(kept)) => Claim::Trashed(kept),
            (None, None) => return Ok(None),
        };
        Ok(Some(claim.refuses(name, &self.root.join(id), by)))
    }

    /// How the folder `dir` stands for a project `id` called `name` that `by` makes there, or why it is not made
    /// there: it is a project's, or one's in the Trash; the factory was stopped as it wrote it for somebody else; or
    /// it holds something, and `by` does not hold `admin`, which taking up a folder with files in it takes wherever
    /// it is, since it puts every one of them within reach.
    pub(crate) async fn folder_for(
        &self,
        id: &str,
        name: &str,
        dir: &Path,
        by: &Principal,
    ) -> Result<std::result::Result<Folder, Error>> {
        let path = dir.to_string_lossy().into_owned();
        let (placed, trashed) = self
            .journal
            .db()
            .call(move |connection| Ok((placed_at(connection, &path)?, kept(connection)?)))
            .await?;
        if let Some(other) = placed {
            return Ok(Err(Claim::Folder(other).refuses(name, dir, by)));
        }
        let notes = self.journal.kv_list(MAKING).await?;
        let at = dir.to_path_buf();
        // Two ways of writing one folder are one folder, which only the disk can say.
        let (trashed, notes, holds) = blocking(move || {
            let whole = real(&at);
            let same = |path: &str| !path.is_empty() && kernel::whole::same(&real(Path::new(path)), &whole);
            let trashed = trashed.into_iter().find(|kept| same(&kept.path));
            let notes: Vec<_> = notes
                .into_iter()
                .filter(|(_, note)| same(note["path"].as_str().unwrap_or_default()))
                .collect();
            Ok((trashed, notes, holds_something(&at)))
        })
        .await?;
        if let Some(kept) = trashed {
            return Ok(Err(Claim::Trashed(kept).refuses(name, dir, by)));
        }
        if !holds {
            return Ok(Ok(Folder::Empty));
        }
        let whose = |note: &serde_json::Value| note["by"].as_str().unwrap_or_default().to_string();
        if let Some((_, note)) = notes.iter().find(|(of, note)| of != id || whose(note) != made_by(by)) {
            return Ok(Err(Error::conflict(match by.opens.every() {
                true => format!(
                    "`{name}` is taken: {} was being made into a project by {} as it was cut off, and only they go \
                     on with it, by making it again. Move that folder away for the name to be anybody's, or call \
                     this one something else",
                    dir.display(),
                    whose(note)
                ),
                false => created::only_taken(name),
            })));
        }
        Ok(match (notes.is_empty(), by.can("admin")) {
            (false, _) => Ok(Folder::Begun),
            (true, true) => Ok(Folder::Holds),
            (true, false) => Err(Error::conflict(created::only_taken(name))),
        })
    }

    /// Whether `by` could make a project called `name` where the factory makes them: what whoever chooses a name of
    /// its own asks (`shaped::given`), in the very words making one is refused by.
    pub async fn is_free(&self, name: &str, by: &Principal) -> Result<bool> {
        let id = kernel::text::slug(name);
        if self.taken(&id, name, by).await?.is_some() {
            return Ok(false);
        }
        Ok(self.folder_for(&id, name, &self.root.join(&id), by).await?.is_ok())
    }

    /// Writes down that `by` is making the project `id` in `dir`, before anything is there.
    pub(crate) async fn note_making(&self, id: &str, dir: &Path, by: &Principal) -> Result<()> {
        let note = json!({ "by": made_by(by), "path": dir.to_string_lossy(), "at": self.journal.now_ms() });
        self.journal.kv_set(MAKING, id, &note).await
    }

    /// Takes that away again: nothing was written there.
    pub(crate) async fn not_making(&self, id: &str) -> Result<()> {
        self.journal.kv_set(MAKING, id, &serde_json::Value::Null).await
    }

    /// Tells whoever keeps which directories are whose that `dir` is not this factory's after all, unless a project
    /// of it is there.
    pub(crate) async fn give_back(&self, dir: &Path) {
        let taken = self.dirs.lock().expect("projects lock").values().any(|held| held == dir);
        let Some(holdings) = self.holdings().filter(|_| !taken) else { return };
        let dir = dir.to_path_buf();
        let _ = blocking(move || {
            holdings.give_back(&dir);
            Ok(())
        })
        .await;
    }
}

/// Whether anything is at `path` but an empty folder. What cannot be looked into is somebody's too.
fn holds_something(path: &Path) -> bool {
    match std::fs::read_dir(path) {
        Ok(mut entries) => entries.next().is_some(),
        Err(_) => std::fs::symlink_metadata(path).is_ok(),
    }
}
