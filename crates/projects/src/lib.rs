//! Projects and their files.
//!
//! This came out of `studio` whole, when that crate was at its ceiling:
//! it asked nothing of the rest but what it can be handed as plain values
//! (what a table keeps private, the record a file is), and `studio` offers
//! it under the names it always had (`studio::projects`, `studio::Projects`,
//! and the Trash's rows and files as `studio::trash`). The records' tables,
//! the Trash's among them, are the studio's: a row of the Trash is written
//! here into a table this crate does not make, as `workspaces` writes a
//! column of `talk`'s.
//!
//! A project is a directory. Its files are the project's resources: docs,
//! behaviours, code. Nothing about a project lives only in the database, so
//! an existing repository can be added as it stands and a project can be
//! opened in any other tool.
//!
//! Changes made through here are announced as they happen. Changes made
//! behind our back (an agent editing files, a build writing output) are found
//! by [`Projects::scan`], which is called at the moments something is likely
//! to have changed (an agent's turn ending, a run finishing) rather than by
//! watching or by a timer: nothing here costs anything while the project is
//! quiet.

pub use named::{folders, kind};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use journal::{Journal, optional};
use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde::Serialize;
use serde_json::json;

use crate::own::PLACE;
pub use kernel::given::{put_in_place, real, resolve};
pub use kernel::walked::{Entry, MAX_ENTRIES};
pub use kernel::walked::{IGNORED_DIRS, entry, stamp_now, walk};
pub mod aliases;
mod closed;
pub mod copied;
pub mod events;
mod first;
mod listed;
mod made;
pub mod moving;
pub mod named;
pub mod newid;
pub mod own;
mod placed;
mod renamed;
mod roots;
pub mod shifted;
pub mod templates;
pub mod trashed;

/// What a project added owes of its setting up, by its id, in the factory's small durable state: written with its
/// row, and cleared once what sets it up is begun (`setup::owed`, card 1416).
pub const SETUP_OWED: &str = "project.setup.owed";

/// What a project is made with beside its name: files of the factory's own, and what it owes of its setting up.
#[derive(Default)]
pub struct Given {
    pub files: Vec<(String, String)>,
    pub owed: Option<serde_json::Value>,
}
mod using;
mod writable;
mod writing;
pub use aliases::Alias;
pub use closed::holds;
pub use first::FirstCommit;
pub use moving::{Moved, Stop};
pub use newid::{Changed, Noted};
pub use placed::{Forgetting, Placed, Placing};
pub use renamed::{LONGEST_NAME, named};
pub use roots::Roots;
pub use using::Use;

pub const SCHEMA: &[&str] = &[
    "
    CREATE TABLE projects (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        path TEXT NOT NULL UNIQUE,
        brownfield INTEGER NOT NULL,
        created INTEGER NOT NULL
    );

    CREATE TABLE project_files (
        project TEXT NOT NULL,
        path TEXT NOT NULL,
        mtime INTEGER NOT NULL,
        size INTEGER NOT NULL,
        PRIMARY KEY (project, path)
    ) WITHOUT ROWID;
",
    "
    -- Whether a project's own files may stand in for the blueprints that
    -- ship. One the factory made is; one made of a folder that was already
    -- there is not, until the factory's owner says so.
    ALTER TABLE projects ADD COLUMN trusted INTEGER NOT NULL DEFAULT 0;
    UPDATE projects SET trusted = 1 WHERE brownfield = 0;
",
    aliases::STEP,
];

/// The files a project's fleet behaviour may be, at its top and in the
/// factory's place for its own.
fn fleet_files() -> Vec<String> {
    let files = brand::text_files("fleet");
    files.iter().cloned().chain(files.iter().map(|file| format!("{PLACE}/{file}"))).collect()
}

/// Above this many changes a scan reports one summary event instead of one
/// event per file.
const MAX_CHANGE_EVENTS: usize = 200;
/// The largest file that can be read as text through here.
pub const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
/// The largest file handed over, or written, as it is: a picture, say.
pub const MAX_RAW_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Project {
    /// A slug of the name, used everywhere a project is referred to.
    pub id: String,
    pub name: String,
    pub path: String,
    /// The directory already had files when it was added; adding it wrote nothing to it.
    pub brownfield: bool,
    /// Its own files may stand in for the behaviours that ship. A project
    /// made of a folder that was already there starts without this: what
    /// is in it was written by whoever wrote the folder.
    pub trusted: bool,
    pub created: i64,
    /// Whose its folder is: [`GIVEN`], one whoever added it said, or
    /// [`OWN`], one the factory made for it where it keeps the projects
    /// it makes. Worked out from where the folder is each time a project
    /// is handed out, and kept nowhere.
    pub folder: &'static str,
    /// Whether its folder is a git repository of its own, which a page of
    /// its repository is offered for. Looked at each time it is handed out,
    /// as `folder` is, and kept nowhere.
    pub repository: bool,
}

/// A project's folder is one whoever added it said: a repository, or
/// files that were already somewhere.
pub const GIVEN: &str = "given";
/// A project's folder is one the factory made for it, since nobody said
/// one: where its documents and behaviours are kept, and nothing anybody
/// asked to have.
pub const OWN: &str = "own";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Change {
    pub path: String,
    /// `added`, `modified` or `removed`.
    pub change: &'static str,
}

/// Whoever knows which directories on this device are already somebody's.
///
/// A project is a directory, and nothing here can see who else on the
/// device works in one: another installation with its own database could
/// adopt the same directory, and the two would then share its files. So
/// before a directory becomes a project's, whoever does know is asked, and
/// may refuse; and is told when a project is forgotten.
pub trait Holdings: Send + Sync {
    /// Asked before `dir` becomes a project's. An error refuses it, and is
    /// what the person adding the project reads.
    fn take(&self, dir: &Path) -> Result<()>;
    /// `dir` is no longer a project's here.
    fn give_back(&self, dir: &Path);
}

#[derive(Clone)]
pub struct Projects {
    pub(crate) journal: Journal,
    /// Where new projects are created unless a path is given.
    pub(crate) root: PathBuf,
    /// Project directories, for the lookups that cannot wait on the database.
    pub(crate) dirs: Arc<Mutex<HashMap<String, PathBuf>>>,
    /// Who is asked before a directory is taken, when anyone is.
    pub(crate) holdings: Arc<Mutex<Option<Arc<dyn Holdings>>>>,
    /// The projects whose own files may stand in for what ships, for the
    /// lookups that cannot wait on the database.
    pub(crate) trusted: Arc<Mutex<std::collections::HashSet<String>>>,
    /// The factory's own data folder, which no project may be made over or
    /// inside: every credential it has is a file there.
    pub(crate) data: Arc<Mutex<Option<PathBuf>>>,
    /// The folders of each project that a table keeps private, for the
    /// lookups that cannot wait on the database (`closed`).
    pub(crate) kept: Arc<Mutex<HashMap<String, Vec<closed::Kept>>>>,
    /// What is written with a project's row as it is made and as it is
    /// forgotten, by what keeps where things belong.
    pub(crate) placed: placed::Placed,
    /// Whether a new project's starting files are its first commit (`first`).
    pub(crate) commits_first: Arc<std::sync::atomic::AtomicBool>,
    /// The files being written through here, which a look leaves alone (`writing`).
    pub(crate) writing: writing::Writing,
    /// What works in each project's folder, and which are being moved (`using`).
    pub(crate) uses: Arc<using::Uses>,
    /// Whether a folder moved is copied wherever it goes (`moving`): a test's.
    pub(crate) copies_moves: Arc<std::sync::atomic::AtomicBool>,
    /// The ids projects had, which answer for them for a while (`aliases`).
    pub(crate) aliases: Arc<Mutex<aliases::Held>>,
    /// The application project, whose files are the factory's own parts, which `files:write` alone never writes
    /// (`writable`).
    pub(crate) parts: Arc<Mutex<Option<String>>>,
}

pub const PROJECT: &str = "id, name, path, brownfield, created, trusted";

pub fn read_project(row: &rusqlite::Row<'_>) -> rusqlite::Result<Project> {
    Ok(Project {
        id: row.get(0)?,
        name: row.get(1)?,
        path: row.get(2)?,
        brownfield: row.get::<_, i64>(3)? != 0,
        created: row.get(4)?,
        trusted: row.get::<_, i64>(5)? != 0,
        // Said by whoever hands the project out, who knows where the factory keeps its own (`Projects::whose`).
        folder: GIVEN,
        repository: false,
    })
}

pub async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|err| Error::internal(format!("a file operation crashed: {err}")))?
}

impl Projects {
    pub async fn open(journal: Journal, root: impl Into<PathBuf>) -> Result<Projects> {
        journal.db().migrate("projects", SCHEMA).await?;
        // A project's tables, and what a scan last saw of its files, are
        // kept in its own journal where that keeps them, and such a
        // journal is made with the tables for them: whoever opens this
        // says so to the journal next (`studio::apart::makes`), before any
        // project can be added.
        let projects = Projects {
            journal,
            root: root.into(),
            dirs: Arc::default(),
            holdings: Arc::default(),
            trusted: Arc::default(),
            data: Arc::default(),
            kept: Arc::default(),
            placed: placed::Placed::default(),
            commits_first: Arc::default(),
            writing: writing::Writing::default(),
            uses: Arc::default(),
            copies_moves: Arc::default(),
            aliases: Arc::default(),
            parts: Arc::default(),
        };
        projects.load_aliases().await?;
        for project in projects.list().await? {
            if project.trusted {
                projects.trusted.lock().expect("projects lock").insert(project.id.clone());
            }
            projects.dirs.lock().expect("projects lock").insert(project.id, PathBuf::from(project.path));
        }
        Ok(projects)
    }

    /// Says where the factory keeps what is its own, so that no project is
    /// made over that folder or inside it.
    pub fn keeps_out_of(&self, data: &Path) {
        *self.data.lock().expect("projects lock") = Some(data.to_path_buf());
    }

    /// Whether a project's own files may stand in for the behaviours that
    /// ship, without touching the database.
    /// The folder the factory makes projects in, as its own projects' paths
    /// begin: a client lists the projects whose folders were put together in
    /// a folder of it under that folder (`GET /api/projects`).
    pub fn made_in(&self) -> &Path {
        &self.root
    }

    /// The factory's journal, for what is kept of a project's files beside them (a design's history).
    pub fn journal(&self) -> &Journal {
        &self.journal
    }

    pub fn is_trusted(&self, id: &str) -> bool {
        self.trusted.lock().expect("projects lock").contains(id)
    }

    /// Says whether a project's own files may stand in for the behaviours
    /// that ship. The owner's to say, and nobody else's: from then on a
    /// file in that project called `std/board` is what `std/board` means
    /// there, with the authority of whoever applies it.
    pub async fn trust(&self, id: &str, trusted: bool, by: &Principal) -> Result<Project> {
        by.require("admin")?;
        // What the files of a repository agents write in then do runs as
        // whoever applies it: handing power on, done elevated. Taking the
        // trust back hands nothing on.
        if trusted {
            by.require("elevated:grant")?;
        }
        self.dir(id)?;
        let lookup = id.to_string();
        self.journal
            .db()
            .call(move |connection| {
                connection.execute("UPDATE projects SET trusted = ?2 WHERE id = ?1", params![lookup, trusted])
            })
            .await?;
        {
            let mut held = self.trusted.lock().expect("projects lock");
            if trusted {
                held.insert(id.to_string());
            } else {
                held.remove(id);
            }
        }
        let (said, of) = (Source::actor(by.actor()), json!({ "project": id }));
        let _ = if trusted {
            self.journal.emit("project.trusted", said, of).await
        } else {
            self.journal.emit("project.untrusted", said, of).await
        };
        self.get(id).await
    }

    /// Has `holdings` asked before any directory becomes a project's from
    /// here on, and told when one stops being.
    pub fn held_through(&self, holdings: Arc<dyn Holdings>) {
        *self.holdings.lock().expect("projects lock") = Some(holdings);
    }

    pub(crate) fn holdings(&self) -> Option<Arc<dyn Holdings>> {
        self.holdings.lock().expect("projects lock").clone()
    }

    /// Where a project's files are, without touching the database.
    pub fn dir_of(&self, id: &str) -> Option<PathBuf> {
        self.dirs.lock().expect("projects lock").get(id).cloned()
    }

    pub(crate) fn dir(&self, id: &str) -> Result<PathBuf> {
        self.dir_of(id).ok_or_else(|| self.missing(id))
    }

    /// Adds a project. With no `path` it is created under the projects
    /// directory and given a starting set of files. With a `path` that
    /// already has files in it, the directory is adopted exactly as it is.
    pub async fn create(&self, name: &str, path: Option<PathBuf>, by: &Principal) -> Result<Project> {
        self.create_with(name, path, by, true).await
    }

    /// The same, saying whether a project that is made here is given its
    /// first documents (`docs/overview.md`, `docs/architecture.md`): a
    /// project whoever adds it wants no library for begins without them.
    pub async fn create_with(
        &self,
        name: &str,
        path: Option<PathBuf>,
        by: &Principal,
        documents: bool,
    ) -> Result<Project> {
        self.create_in(name, path, by, documents, None).await
    }

    /// The same, saying which workspace it is to be in, by its id. With
    /// none said, or one that is not there, it is in the usual one
    /// (`workspaces`): its place is written with its row.
    pub async fn create_in(
        &self,
        name: &str,
        path: Option<PathBuf>,
        by: &Principal,
        documents: bool,
        workspace: Option<&str>,
    ) -> Result<Project> {
        Ok(self.create_begun(name, path, by, documents, workspace, None).await?.0)
    }

    /// The same, with what came of committing the files it was started
    /// with, where the factory made its folder a repository (`first`):
    /// said to whoever added it, as it is made, and kept nowhere.
    pub async fn create_begun(
        &self,
        name: &str,
        path: Option<PathBuf>,
        by: &Principal,
        documents: bool,
        workspace: Option<&str>,
        owed: Option<serde_json::Value>,
    ) -> Result<(Project, Option<FirstCommit>)> {
        self.create_given(name, path, by, documents, workspace, Given { owed, ..Given::default() }).await
    }

    /// The same, with files of the factory's own written beside what a new
    /// project starts with, where its folder is made (each `(path, text)`,
    /// in place of a starting file of the same path): in its first commit
    /// with them.
    pub async fn create_given(
        &self,
        name: &str,
        path: Option<PathBuf>,
        by: &Principal,
        documents: bool,
        workspace: Option<&str>,
        given: Given,
    ) -> Result<(Project, Option<FirstCommit>)> {
        let Given { files: given, owed } = given;
        by.require("projects:write")?;
        if let Some((wrong, _)) = given.iter().find(|(path, _)| !own::is_safe_name(path)) {
            return Err(Error::invalid(format!("`{wrong}` is not a path within a project's folder")));
        }
        let name = name.trim().to_string();
        let id = kernel::text::slug(&name);
        if id.is_empty() {
            return Err(Error::invalid("a project needs a name with at least one letter or digit"));
        }
        // Its address is `/<id>`, which is never one of the factory's own (`kernel::paths`).
        if let Some(why) = kernel::paths::refused(&id) {
            return Err(Error::invalid(why));
        }
        if self.dir_of(&id).is_some() {
            return Err(Error::conflict(format!("there is already a project called `{id}`")));
        }
        if let Some(other) = self.former(&id) {
            return Err(Error::conflict(newid::taken_before(&id, &other)));
        }
        let dir = match path {
            Some(path) if path.is_absolute() => {
                // A folder that is already somewhere is whoever's it is:
                // taking one up puts every file in it within reach of
                // anyone who may read a project.
                by.require("admin")?;
                self.outside_the_factory(&path)?;
                // Said here, in words: making the folder would only say that something is there.
                if path.is_file() {
                    return Err(Error::invalid(format!(
                        "{} is a file, and a project is a folder. Say the folder it is in, or leave the path \
                         out and the project is made where the factory keeps projects",
                        path.display()
                    )));
                }
                path
            }
            Some(_) => return Err(Error::invalid("a project's path must be absolute")),
            None => self.root.join(&id),
        };
        let (scaffold_dir, scaffold_name) = (dir.clone(), name.clone());
        let (holdings, commits) = (self.holdings(), self.commits_first());
        let (brownfield, first_commit) = blocking(move || {
            // Before anything is written: a directory that is refused is left as it was.
            if let Some(holdings) = holdings {
                holdings.take(&scaffold_dir)?;
            }
            std::fs::create_dir_all(&scaffold_dir)?;
            let has_files = std::fs::read_dir(&scaffold_dir)?.next().is_some();
            // A folder that has anything in it is somebody's: nothing is
            // written there, and nothing of theirs is committed for them.
            if has_files {
                return Ok((true, None));
            }
            let mut written = Vec::new();
            let mut files = templates::project(&scaffold_name, documents);
            files.retain(|(path, _)| !given.iter().any(|(own, _)| own == path));
            files.extend(given);
            for (path, content) in files {
                let target = scaffold_dir.join(&path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(target, content)?;
                written.push(path);
            }
            // A new project is a repository from the start, with what it
            // was started with as its first commit, so that lanes can
            // branch it and merge into it (`first`). Not having git is not
            // an error.
            let made = kernel::git::git(&scaffold_dir)
                .args(["init", "--quiet", "--initial-branch=main"])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
            if !commits || !made.is_ok_and(|made| made.success()) {
                return Ok((false, None));
            }
            Ok((false, Some(first::commit(&scaffold_dir, &scaffold_name, written))))
        })
        .await?;

        let project = Project {
            id: id.clone(),
            name,
            path: dir.to_string_lossy().into_owned(),
            brownfield,
            // What the factory wrote itself it can stand behind; a folder
            // that was already there was written by somebody else.
            trusted: !brownfield,
            created: self.journal.now_ms(),
            folder: Self::folder_of(&real(&self.root), &dir),
            repository: dir.join(".git").exists(),
        };
        // A project has a journal of its own from before anything is
        // said or kept of it, where the factory keeps its projects'
        // journals apart (`journal::Journal::own`). One whose tables
        // the factory's own journal holds (a project of a factory from
        // before, taken away and added again) is given one that keeps
        // what is run for it and no more: its rows stay where they
        // are, whole, until its owner has the project moved apart
        // (`studio::apart::makes`).
        self.journal.own(&id).await?;
        // Where it is, and what is there now, are known before it is said to be: whatever hears it finds its
        // folder, and the first scan reports only what changes after.
        self.hold_dir(&id, &dir, project.trusted);
        if let Err(err) = self.snapshot(&id, false).await {
            self.unmade(&id).await;
            return Err(err);
        }
        let mut data =
            json!({ "project": id, "name": project.name, "path": project.path, "brownfield": brownfield });
        if let Some(first) = first_commit.as_ref().filter(|first| !first.commit.is_empty()) {
            data["committed"] = json!(first.commit);
        }
        let (row, placing, asked) = (project.clone(), self.placed.anew(), workspace.map(str::to_string));
        let placer = Source::actor(by.actor());
        // Its row and that it was made are one write: a daemon stopped anywhere leaves both or neither, and
        // whatever hears projects made (a project's conductor, its repository followed, the search of its
        // files) is never left with one nobody said.
        let written = self.journal.write(move |writing| {
            writing.transaction().execute(
                "INSERT INTO projects (id, name, path, brownfield, created, trusted) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![row.id, row.name, row.path, row.brownfield, row.created, row.trusted],
            )?;
            // And its place, with what is said of that: all of it or none (`placed`).
            placing(writing, &row.id, asked.as_deref(), &placer)?;
            // And what it is to be given, so that a stop before it is begun leaves it owed (`SETUP_OWED`).
            if let Some(owed) = &owed {
                writing.keep(SETUP_OWED, &row.id, owed)?;
            }
            writing.say_here("project.created", placer, data)?;
            Ok(())
        });
        if let Err(err) = written.await {
            self.unmade(&id).await;
            return Err(match err.kind {
                kernel::ErrorKind::Conflict => {
                    Error::conflict(format!("{} is already a project", dir.display()))
                }
                _ => err,
            });
        }
        Ok((project, first_commit))
    }

    /// Refuses a folder to be taken up as a project when it holds the
    /// factory's own data or is inside it. The one place inside that a
    /// project may be is where the factory makes them itself.
    fn outside_the_factory(&self, path: &Path) -> Result<()> {
        let Some(data) = self.data.lock().expect("projects lock").clone() else { return Ok(()) };
        let (path, data, made) = (real(path), real(&data), real(&self.root));
        if kernel::whole::within(&path, &made) && path != made {
            return Ok(());
        }
        if kernel::whole::within(&data, &path) {
            return Err(Error::invalid(format!(
                "{} holds this factory's own data ({}), and a project there would put every credential \
                 the factory has among its files. Choose a folder that is the project's alone",
                path.display(),
                data.display()
            )));
        }
        if kernel::whole::within(&path, &data) {
            return Err(Error::invalid(format!(
                "{} is inside this factory's own data ({}), where its credentials are kept. Choose a \
                 folder outside it, or leave the path out and the project is made where the factory \
                 keeps projects",
                path.display(),
                data.display()
            )));
        }
        // Nor where the command line keeps its sessions: a project's files
        // are shown to its agents, and a session kept there would be too.
        let settings = real(&brand::config_dir());
        if kernel::whole::within(&settings, &path) || kernel::whole::within(&path, &settings) {
            return Err(Error::invalid(format!(
                "{} holds, or is inside, where the command line keeps its sessions ({}), and a project there \
                 would show them to its agents. Choose a folder that is the project's alone",
                path.display(),
                settings.display()
            )));
        }
        Ok(())
    }

    /// The journal whose database keeps what a scan last saw of
    /// `project`'s files: the one that keeps the project's tables
    /// ([`Journal::records_of`]).
    fn files(&self, project: &str) -> Journal {
        self.journal.records_of(Some(project))
    }

    /// Whose a folder is: the factory's own where it is inside the folder
    /// the factory makes projects in (`made`), and otherwise one somebody
    /// gave. It goes by where the folder is and by nothing kept, so a
    /// project of a factory from before is answered for as one made now
    /// is; and a folder somebody named that is in there reads as the
    /// factory's own, which is where the factory would have made it.
    fn folder_of(made: &Path, dir: &Path) -> &'static str {
        let dir = real(dir);
        if kernel::whole::within(&dir, made) && !kernel::whole::same(&dir, made) { OWN } else { GIVEN }
    }

    /// Forgets a project. Its files are left exactly where they are. It
    /// is kept in the Trash, where the factory keeps what is deleted, to
    /// be given back: what it is there is given back.
    pub async fn forget(&self, id: &str, by: &Principal) -> Result<Option<String>> {
        by.require("projects:write")?;
        let _use = self.briefly(id, "its being forgotten").await;
        self.dir(id)?;
        // The project first, and then what a scan last saw of its files,
        // which may be another file's: stopped between the two, the
        // project is gone, and what is left is written over by the look
        // at its files if it is ever added again.
        // With what was placed by it, in the one write: its channels are
        // somewhere from the moment it is gone.
        // Into the Trash, where the factory keeps what is deleted: with its
        // row and its workspace, read in the write before either goes.
        let trashed = match crate::trashed::keeping(&self.journal).await.at_once() {
            true => None,
            false => Some((self.journal.new_id("trash"), self.journal.now_ms(), by.actor())),
        };
        let trash = trashed.as_ref().map(|(trash, ..)| trash.clone());
        let (lookup, forgetting, forgetter) =
            (id.to_string(), self.placed.forgotten(), Source::actor(by.actor()));
        // Gone from what is held before it is said to be gone, and back where it was if the write is refused.
        let dir = self.dirs.lock().expect("projects lock").remove(id);
        let trusted = self.trusted.lock().expect("projects lock").remove(id);
        // Its row going and that it went are one write, as its making is.
        let written = self.journal.write(move |writing| {
            // Read before its place goes; kept with the channels its going made the workspace's own (card 1483).
            let entry = trashed.as_ref().map(|kept| crate::trashed::project_entry(writing, &lookup, kept));
            let entry = entry.transpose()?.flatten();
            let moved = forgetting(writing, &lookup, &forgetter, trashed.is_none())?;
            entry.map(|entry| crate::trashed::put_project(writing, entry, moved)).transpose()?;
            writing.transaction().execute("DELETE FROM projects WHERE id = ?1", [&lookup])?;
            writing.say_here("project.removed", forgetter, json!({ "project": lookup }))?;
            Ok(())
        });
        if let Err(err) = written.await {
            if let Some(dir) = &dir {
                self.hold_dir(id, dir, trusted);
            }
            return Err(err);
        }
        // Its own files go with it, to be given back with it.
        if let Some(trash) = &trash {
            self.carry_place(id, trash, true)?;
        }
        let lookup = id.to_string();
        self.files(id)
            .db()
            .call(move |connection| {
                connection.execute("DELETE FROM project_files WHERE project = ?1", [&lookup])
            })
            .await?;
        if let (Some(holdings), Some(dir)) = (self.holdings(), dir) {
            let _ = blocking(move || {
                holdings.give_back(&dir);
                Ok(())
            })
            .await;
        }
        Ok(trash)
    }

    /// Holds a project's folder, and whether it is trusted, as what is made or given back is about to be said.
    pub(crate) fn hold_dir(&self, id: &str, dir: &Path, trusted: bool) {
        self.dirs.lock().expect("projects lock").insert(id.to_string(), dir.to_path_buf());
        if trusted {
            self.trusted.lock().expect("projects lock").insert(id.to_string());
        }
    }

    /// Lets go of what was held of a project whose row was then not written: its folder, and what the look at
    /// its files wrote down.
    pub(crate) async fn unmade(&self, id: &str) {
        self.dirs.lock().expect("projects lock").remove(id);
        self.trusted.lock().expect("projects lock").remove(id);
        let lookup = id.to_string();
        let _ = self
            .files(id)
            .db()
            .call(move |connection| {
                connection.execute("DELETE FROM project_files WHERE project = ?1", [&lookup])
            })
            .await;
    }

    /// Every file and directory of a project.
    pub async fn tree(&self, id: &str) -> Result<Vec<Entry>> {
        let dir = self.dir(id)?;
        blocking(move || Ok(walk(&dir))).await
    }

    /// One file's entry: its size and when it last changed.
    pub async fn stat(&self, id: &str, path: &str) -> Result<Entry> {
        let (dir, path) = (self.roots(id)?, path.to_string());
        blocking(move || {
            let target = dir.resolve(&path)?;
            let meta =
                std::fs::metadata(&target).map_err(|_| Error::not_found(format!("there is no `{path}`")))?;
            Ok(dir.entry(&target, &meta))
        })
        .await
    }

    pub async fn read(&self, id: &str, path: &str) -> Result<String> {
        let (dir, path) = (self.roots(id)?, path.to_string());
        blocking(move || {
            let target = dir.resolve(&path)?;
            let meta = std::fs::metadata(&target)
                .map_err(|_| Error::not_found(format!("there is no file `{path}`")))?;
            if meta.is_dir() {
                return Err(Error::invalid(format!("`{path}` is a directory")));
            }
            if meta.len() > MAX_FILE_BYTES {
                return Err(Error::invalid(format!(
                    "`{path}` is too large to open here ({} bytes)",
                    meta.len()
                )));
            }
            let bytes = std::fs::read(&target)?;
            String::from_utf8(bytes).map_err(|_| Error::invalid(format!("`{path}` is not text")))
        })
        .await
    }

    /// A file as it is on disk, whatever is in it: for showing a picture,
    /// or handing over something that is not text.
    pub async fn read_bytes(&self, id: &str, path: &str) -> Result<Vec<u8>> {
        let (dir, path) = (self.roots(id)?, path.to_string());
        blocking(move || {
            let target = dir.resolve(&path)?;
            let meta = std::fs::metadata(&target)
                .map_err(|_| Error::not_found(format!("there is no file `{path}`")))?;
            if meta.is_dir() {
                return Err(Error::invalid(format!("`{path}` is a directory")));
            }
            if meta.len() > MAX_RAW_BYTES {
                return Err(Error::invalid(format!(
                    "`{path}` is too large to hand over here ({} bytes)",
                    meta.len()
                )));
            }
            Ok(std::fs::read(&target)?)
        })
        .await
    }

    /// Writes a file, text or not, byte for byte, creating its directories, and announces the change.
    pub async fn write(&self, id: &str, path: &str, body: impl AsRef<[u8]>, by: &Principal) -> Result<Entry> {
        self.may_write_file(id, path, by)?;
        let _use = self.briefly(id, format!("a file of it written through the factory ({path})")).await;
        // What a table keeps private is not written over by whoever may not read it.
        self.may_read_path(id, path, by).await?;
        if body.as_ref().len() as u64 > MAX_RAW_BYTES {
            return Err(Error::invalid("that is too much to write to one file here"));
        }
        let (dir, relative, content) = (self.roots(id)?, path.to_string(), body.as_ref().to_vec());
        let (writing, project) = (self.writing.clone(), id.to_string());
        let (written, existed, held) = blocking(move || {
            let target = dir.resolve(&relative)?;
            let existed = target.exists();
            if target.is_dir() {
                return Err(Error::invalid(format!("`{relative}` is a directory")));
            }
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            // Held from before it is on the disk until it is written down (`writing`).
            let held = dir.called(&target).map(|called| writing.hold(&project, &called));
            put_in_place(&target, &content)?;
            Ok((dir.entry(&target, &std::fs::metadata(&target)?), existed, held))
        })
        .await?;
        // A file somewhere that is never listed (a lane's place, a build's
        // output) is written and nothing more: remembered, it would be
        // found missing by the next scan and said to have been removed.
        if written.path.split('/').any(|part| IGNORED_DIRS.contains(&part)) {
            return Ok(written);
        }
        self.remember(id, &written).await?;
        drop(held);
        let change = if existed { "modified" } else { "added" };
        self.announce(id, &written.path, change, by).await;
        Ok(written)
    }

    pub async fn remove(&self, id: &str, path: &str, by: &Principal) -> Result<()> {
        self.may_write_file(id, path, by)?;
        let _use = self.briefly(id, format!("a file of it taken away through the factory ({path})")).await;
        self.may_read_path(id, path, by).await?;
        // Nor is a folder that holds such a one taken away whole.
        if let Some(inside) = self.kept_from(id, by).iter().find(|kept| closed::holds(path, kept)) {
            return Err(Error::denied(format!(
                "`{path}` holds `{inside}`, which is kept private in `{id}` and is not {}'s to take away",
                by.name
            )));
        }
        let (dir, relative) = (self.roots(id)?, path.to_string());
        blocking(move || {
            let target = dir.resolve(&relative)?;
            if dir.is_top(&target) {
                return Err(Error::invalid("that is the project itself"));
            }
            match std::fs::metadata(&target) {
                Ok(meta) if meta.is_dir() => Ok(std::fs::remove_dir_all(&target)?),
                Ok(_) => Ok(std::fs::remove_file(&target)?),
                Err(_) => Err(Error::not_found(format!("there is no `{relative}`"))),
            }
        })
        .await?;
        // Whatever was under it is found, and announced, by a scan.
        self.scan(id).await?;
        Ok(())
    }

    /// Moves a file or a folder of a project to `to`, which must not be there yet, making the folders it goes into:
    /// renamed on the disk, so that its bytes are as they were and git sees a move. What moved is found, and
    /// announced, by a scan.
    pub async fn move_file(&self, id: &str, from: &str, to: &str, by: &Principal) -> Result<()> {
        self.may_write_file(id, from, by)?;
        self.may_write_file(id, to, by)?;
        let _use = self.briefly(id, format!("a file of it moved through the factory ({from} to {to})")).await;
        self.may_read_path(id, from, by).await?;
        self.may_read_path(id, to, by).await?;
        let (dir, from, to) = (self.roots(id)?, from.to_string(), to.to_string());
        blocking(move || {
            let (source, target) = (dir.resolve(&from)?, dir.resolve(&to)?);
            if dir.is_top(&source) || dir.is_top(&target) {
                return Err(Error::invalid("that is the project itself"));
            }
            if !source.exists() {
                return Err(Error::not_found(format!("there is no `{from}`")));
            }
            if target.exists() {
                return Err(Error::conflict(format!("there is a `{to}` already")));
            }
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            Ok(std::fs::rename(&source, &target)?)
        })
        .await?;
        self.scan(id).await?;
        Ok(())
    }

    /// Whether a project's fleet behaviour is there and is word for word
    /// what this factory writes for it: one a factory made, in a folder
    /// that was let go of and is taken up again, and nobody else's text.
    pub async fn fleet_as_written(&self, id: &str) -> Result<bool> {
        let project = self.get(id).await?;
        let ours = templates::fleet(&project.name, &project.id);
        let files: Vec<PathBuf> = fleet_files().iter().filter_map(|file| self.file_of(id, file)).collect();
        // Whatever it is called there, and only if it is the one file for the name.
        blocking(move || {
            let there: Vec<String> =
                files.iter().filter_map(|file| std::fs::read_to_string(file).ok()).collect();
            Ok(there.len() == 1 && there[0] == ours)
        })
        .await
    }

    async fn announce(&self, project: &str, path: &str, change: &str, by: &Principal) {
        let stamp = self.roots(project).ok().and_then(|dir| dir.stamp(path));
        let data = file_said(project, path, change, stamp);
        let source = Source::actor(by.actor()).taking(self.takes_to_read(project, path).as_deref());
        let _ = self.journal.emit("project.file.changed", source, data).await;
    }

    async fn remember(&self, id: &str, entry: &Entry) -> Result<()> {
        let row = (id.to_string(), entry.path.clone(), entry.modified, entry.size);
        self.files(id)
            .db()
            .call(move |connection| {
                connection.execute(
                    "INSERT OR REPLACE INTO project_files (project, path, mtime, size) VALUES (?1, ?2, ?3, ?4)",
                    params![row.0, row.1, row.2, row.3 as i64],
                )
            })
            .await
            .map(|_| ())
    }

    /// Finds what changed in a project's files since the last look, and
    /// announces it. Cheap when nothing changed: one walk of the directory
    /// and no writes.
    pub async fn scan(&self, id: &str) -> Result<Vec<Change>> {
        self.snapshot(id, true).await
    }

    pub(crate) async fn snapshot(&self, id: &str, announce: bool) -> Result<Vec<Change>> {
        // Walked where it is: never half way through being moved, when a walk finds nothing.
        let _use = self.briefly(id, "a look over its files").await;
        let dir = self.roots(id)?;
        let now: BTreeMap<String, (i64, u64)> = blocking(move || Ok(dir.stamps())).await?;
        let project = id.to_string();
        let (seen, dir, writing) = (now.clone(), self.roots(id)?, self.writing.clone());
        let changes: Vec<(Change, Option<(i64, u64)>)> = self
            .files(id)
            .db()
            .call(move |connection| {
                let transaction = journal::whole(connection)?;
                let mut before: BTreeMap<String, (i64, u64)> = BTreeMap::new();
                {
                    let mut statement = transaction.prepare("SELECT path, mtime, size FROM project_files WHERE project = ?1")?;
                    let mut rows = statement.query([&project])?;
                    while let Some(row) = rows.next()? {
                        before.insert(row.get(0)?, (row.get(1)?, row.get::<_, i64>(2)? as u64));
                    }
                }
                // The walk was a while ago by now, and what is written down
                // may be newer than it: a file written through the daemon
                // since, or found by another look that walked later. So a
                // file the walk and the table disagree about is looked at
                // again, as it is now, and that is what is said of it. Going
                // by the walk, a file written in between was said to have
                // been removed, and was gone from what is searched until
                // something looked again.
                let differ = seen.iter().filter(|(path, stamp)| before.get(*path) != Some(*stamp)).map(|(path, _)| path);
                let gone = before.keys().filter(|path| !seen.contains_key(*path));
                let mut changes = Vec::new();
                for path in differ.chain(gone) {
                    let now = dir.stamp(path);
                    // One being written through the factory is its writer's
                    // to write down and say, as who they are (`writing`):
                    // asked after it is looked at, as it is now.
                    if writing.holds(&project, path) {
                        continue;
                    }
                    let change = match (before.get(path), now) {
                        (None, None) => continue,
                        (Some(old), Some(stamp)) if *old == stamp => continue,
                        (Some(_), None) => {
                            transaction.execute("DELETE FROM project_files WHERE project = ?1 AND path = ?2", params![project, path])?;
                            "removed"
                        }
                        (old, Some(stamp)) => {
                            transaction.execute(
                                "INSERT OR REPLACE INTO project_files (project, path, mtime, size) VALUES (?1, ?2, ?3, ?4)",
                                params![project, path, stamp.0, stamp.1 as i64],
                            )?;
                            if old.is_some() { "modified" } else { "added" }
                        }
                    };
                    changes.push((Change { path: path.clone(), change }, now));
                }
                transaction.commit()?;
                Ok(changes)
            })
            .await?;
        if announce && !changes.is_empty() {
            let source = Source::actor("system");
            if changes.len() > MAX_CHANGE_EVENTS {
                let data = json!({ "project": id, "changed": changes.len() });
                let _ = self.journal.emit("project.rescanned", source, data).await;
            } else {
                for (change, stamp) in &changes {
                    let data = file_said(id, &change.path, change.change, *stamp);
                    let source = source.clone().taking(self.takes_to_read(id, &change.path).as_deref());
                    let _ = self.journal.emit("project.file.changed", source, data).await;
                }
            }
        }
        Ok(changes.into_iter().map(|(change, _)| change).collect())
    }
}

/// What `project.file.changed` says of a file: where it is, and, where it
/// is there, how large it is and when it was written, as the system says,
/// so that a page showing it can tell whether what it read was the whole of
/// what was said (a program writing a large file is heard of as it writes).
fn file_said(project: &str, path: &str, change: &str, stamp: Option<(i64, u64)>) -> serde_json::Value {
    let mut data = json!({
        "project": project,
        "path": path,
        "folders": folders(path),
        "kind": kind(path),
        "change": change,
    });
    if let Some((modified, size)) = stamp.filter(|_| change != "removed") {
        data["size"] = json!(size);
        data["modified"] = json!(modified);
    }
    data
}
