//! A project made: added under the projects directory with its first files, or a folder that is already somewhere
//! taken up as one, its row and that it was made one write. What made it, who and through which door, is kept with
//! its row and said as it is made (card 1462).
//!
//! A name that is a project's already is refused. Whoever opens that project is told which it is and who made it.
//! Anybody else is told that the name is taken and nothing more, in the one sentence ([`only_taken`]) and with the
//! one kind of error, whatever of the project the name is: its name, its id, an id it had, or a folder held for it.
//! It is asked here, of whoever makes the project, so that every door has it.
//!
//! What a name or a folder is taken by, a project in the Trash among it, and whose a folder with something in it is,
//! is [`crate::claimed`].

use super::*;
use crate::claimed::Folder;

impl Projects {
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
        let Given { files: given, owed, through } = given;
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
        // Two who make one at the same moment: one of them has it, and the other is told as of any taken name.
        let taken = || Error::conflict(only_taken(&name));
        let _making = self.hold(&id).ok_or_else(taken)?;
        // A name that is taken is refused, saying whose it is to whoever opens that one: never made into another with
        // a number after it.
        if let Some(why) = self.taken(&id, &name, by).await? {
            return Err(why);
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
        // Nor in a folder that is another project's, there or in the Trash, nor in one that holds something, but for
        // whoever may take that up (`claimed`).
        let _there = self.hold(&dir.to_string_lossy()).ok_or_else(taken)?;
        let stands = self.folder_for(&id, &name, &dir, by).await??;
        // Before anything is written: a directory that is refused is left as it was.
        if let Some(holdings) = self.holdings() {
            let dir = dir.clone();
            blocking(move || holdings.take(&dir)).await?;
        }
        // And who it is made for, so that one stopped before its row is there is theirs to go on with.
        if stands == Folder::Empty {
            self.note_making(&id, &dir, by).await?;
        }
        let (scaffold_dir, scaffold_name) = (dir.clone(), name.clone());
        let (commits, may_take_up) = (self.commits_first(), by.can("admin"));
        let made = blocking(move || {
            std::fs::create_dir_all(&scaffold_dir)?;
            let has_files = std::fs::read_dir(&scaffold_dir)?.next().is_some();
            // A folder that has anything in it is somebody's: nothing is
            // written there, and nothing of theirs is committed for them.
            if has_files && stands != Folder::Begun {
                // Filled since it was looked at, it is theirs who may take one up, as any other is.
                return Ok(may_take_up.then_some((true, None)));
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
                // One written before a stop is left as it is; one that was cut off as it was written has nothing in it.
                if !std::fs::metadata(&target).is_ok_and(|there| there.len() > 0) {
                    std::fs::write(target, content)?;
                }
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
            // One stopped after its first commit has it.
            let begun = stands == Folder::Begun && first::has_one(&scaffold_dir);
            if !commits || begun || !made.is_ok_and(|made| made.success()) {
                return Ok(Some((false, None)));
            }
            Ok(Some((false, Some(first::commit(&scaffold_dir, &scaffold_name, written)))))
        });
        let (brownfield, first_commit) = match made.await {
            Ok(Some(made)) => made,
            // Nothing was written there.
            Ok(None) => {
                self.not_making(&id).await?;
                self.give_back(&dir).await;
                return Err(taken());
            }
            Err(err) => {
                self.give_back(&dir).await;
                return Err(err);
            }
        };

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
            repository: kernel::git::is_repository(&dir),
            made_by: made_by(by),
            made_through: through.unwrap_or_default(),
            under: String::new(),
            group: String::new(),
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
            self.give_back(&dir).await;
            return Err(err);
        }
        let mut data = json!({
            "project": id, "name": project.name, "path": project.path, "brownfield": brownfield,
            "by": project.made_by, "through": project.made_through,
        });
        if let Some(first) = first_commit.as_ref().filter(|first| !first.commit.is_empty()) {
            data["committed"] = json!(first.commit);
        }
        let (row, placing, asked) = (project.clone(), self.placed.anew(), workspace.map(str::to_string));
        let placer = Source::actor(by.actor());
        // Its row and that it was made are one write: a daemon stopped anywhere leaves both or neither, and
        // whatever hears projects made (a project's conductor, its repository followed, the search of its
        // files) is never left with one nobody said.
        let written = self.journal.write(move |writing| {
            // Asked once more where nothing can come between: a project renamed, moved or put in the Trash since.
            if let Some(claim) = claimed::claimed(writing.transaction(), &row.id, &row.name, &row.path)? {
                if claim.has_folder(&row.path) {
                    claimed::made(writing.transaction(), &row.id, &row.path)?;
                }
                return Ok(Some(claim));
            }
            claimed::made(writing.transaction(), &row.id, &row.path)?;
            writing.transaction().execute(
                &format!("INSERT INTO projects ({PROJECT}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)"),
                params![
                    row.id,
                    row.name,
                    row.path,
                    row.brownfield,
                    row.created,
                    row.trusted,
                    row.made_by,
                    row.made_through
                ],
            )?;
            // And its place, with what is said of that: all of it or none (`placed`).
            placing(writing, &row.id, asked.as_deref(), &placer)?;
            // And what it is to be given, so that a stop before it is begun leaves it owed (`SETUP_OWED`).
            if let Some(owed) = &owed {
                writing.keep(SETUP_OWED, &row.id, owed)?;
            }
            writing.say_here("project.created", placer, data)?;
            Ok(None)
        });
        let refused = match written.await {
            Ok((None, _)) => return Ok((project, first_commit)),
            Ok((Some(claim), _)) => claim.refuses(&project.name, &dir, by),
            Err(err) if err.kind == kernel::ErrorKind::Conflict => Error::conflict(only_taken(&project.name)),
            Err(err) => err,
        };
        self.unmade(&id).await;
        self.give_back(&dir).await;
        Err(refused)
    }
}

/// Who made a project, as its row keeps it: the key it was made with, by its id, where it was one somebody made,
/// and otherwise whoever it was (a person, an agent, a conductor).
pub fn made_by(by: &Principal) -> String {
    by.key.as_ref().map(|key| format!("key:{key}")).unwrap_or_else(|| by.actor())
}

/// All that is said of a name refused to somebody who does not open the project that has it: `name` as they said it,
/// and nothing of that project, nor how the name is its. Names are the whole factory's, so that it is taken is said.
pub(crate) fn only_taken(name: &str) -> String {
    format!("`{name}` is taken: call this one something else")
}

/// What is said where `name` is refused for `other` having it, to whoever opens `other`.
pub(crate) fn taken_by(name: &str, other: &Project) -> String {
    let who = match other.made_by.as_str() {
        "" => String::new(),
        by => format!(", made by {by}"),
    };
    format!(
        "`{name}` is taken: there is already a project {} (`{}`{who}). Call this one something else, or open that one",
        other.name, other.id
    )
}
