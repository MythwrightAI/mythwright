//! Repositories inside an item's place: a folder of it that is a git
//! repository of its own, made or cloned there by whoever worked the item,
//! or a submodule of the project.
//!
//! **None is looked into.** Git asked about a worktree asks another git in
//! each repository the worktree records, and that one goes by the settings
//! there. Whoever made the repository wrote them, and they may name a
//! command. A question that can be told to leave them alone is
//! (`kernel::git::outside`). Putting forward what was changed (`git add`)
//! cannot be told, so here it is asked of everything but them, and each of
//! them is put forward by itself in a way that reads which commit it is at
//! and no more ([`Place::put_forward`]). A merge cannot be told either, and
//! is kept out another way ([`Place::kept_out`], [`Place::beside`]).
//!
//! **What is in one is not lost without a word.** Of a repository inside
//! another, git keeps which commit it is at and none of its files. So where
//! the project has none there, and nobody said in `.gitmodules` that it is
//! to have one, the work is not kept until that is decided
//! ([`Place::undecided`]), and a place that holds one is not taken away
//! ([`held`]).

use std::collections::BTreeSet;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use kernel::git;
use runner::ActionError;

use super::merged::Merged;
use super::{Place, styled};

/// How git writes, in its list of files, that an entry is a repository's commit.
const COMMIT: &str = "160000 ";

/// The repositories inside a worktree, each by its folder from the worktree's top.
pub(super) struct Inside {
    /// The worktree's top.
    top: PathBuf,
    /// Those its index records, whether or not they are there.
    recorded: BTreeSet<String>,
    /// Those it does not, but for what git is told to ignore.
    new: BTreeSet<String>,
}

impl Inside {
    fn there(&self, folder: &str) -> bool {
        std::fs::symlink_metadata(self.top.join(folder).join(".git")).is_ok()
    }
}

/// The entries in what git answered with `-z`.
fn entries(said: &str) -> impl Iterator<Item = &str> {
    said.split('\0').filter(|entry| !entry.is_empty())
}

impl Place {
    /// The repositories inside the worktree that has `at` in it, `prefix` under its top.
    pub(super) async fn inside(&self, at: &Path, prefix: &str) -> Result<Inside, ActionError> {
        let up = Path::new(prefix.trim()).components().count();
        let top = (0..up).fold(at.to_path_buf(), |at, _| at.join(".."));
        // Read whole: of what git says otherwise only the last lines are kept.
        let recorded = self.listing(&top, &["ls-files", "--stage", "-z"]).await?;
        let recorded = entries(&recorded)
            .filter(|entry| entry.starts_with(COMMIT))
            .filter_map(|entry| entry.split_once('\t'))
            .map(|(_, folder)| folder.to_string())
            .collect();
        // Every file is said by itself, and a repository by its folder alone, with a `/` after it.
        let new = self.listing(&top, &["ls-files", "--others", "--exclude-standard", "-z"]).await?;
        let new = entries(&new).filter_map(|entry| entry.strip_suffix('/')).map(str::to_string).collect();
        Ok(Inside { top, recorded, new })
    }

    /// Keeps `git`, which is to join two histories in the worktree at `at`, out of the repositories inside it. A merge
    /// does two things there of itself. It puts away what is changed before it begins (`git stash create`), and that
    /// looks at the files of each whose name in `.gitmodules` says so, whatever git is set to. And it looks in each
    /// for the commits it was moved to, and fetches those it lacks.
    ///
    /// `.gitmodules` is read here and again by that git. So where somebody may write it meanwhile, which is in the
    /// project's own folder, nothing is merged with one inside ([`Place::beside`]).
    pub(super) fn kept_out<'a>(
        &'a self,
        at: &'a Path,
        git: &'a mut std::process::Command,
    ) -> Pin<Box<dyn Future<Output = Result<(), ActionError>> + Send + 'a>> {
        Box::pin(async move {
            for name in self.told_to_look(at).await? {
                // Said by a variable, as a name may have an `=` in it.
                git.arg(format!("--config-env={name}={}", git::LEFT_ALONE.0));
                git.env(git::LEFT_ALONE.0, git::LEFT_ALONE.1);
            }
            if !self.may_fetch(at).await? {
                git.env(git::NO_FETCHING.0, git::NO_FETCHING.1);
            }
            Ok(())
        })
    }

    /// The settings by which `.gitmodules` of the worktree at `at` says how closely git looks at each it names:
    /// `submodule.<name>.ignore`. Read where git reads them: the file, or where there is none, what is put forward
    /// or committed of it.
    async fn told_to_look(&self, at: &Path) -> Result<Vec<String>, ActionError> {
        let up = self.ask(at, &["rev-parse", "--show-cdup"]).await?;
        let top = at.join(up.out.trim());
        let from = if std::fs::symlink_metadata(top.join(".gitmodules")).is_ok() {
            ["--file", ".gitmodules"]
        } else {
            let mut kept = None;
            for blob in [":.gitmodules", "HEAD:.gitmodules"] {
                if self.ask(&top, &["rev-parse", "--verify", "--quiet", blob]).await?.ok() {
                    kept = Some(blob);
                    break;
                }
            }
            let Some(blob) = kept else { return Ok(Vec::new()) };
            ["--blob", blob]
        };
        let which = ["-z", "--name-only", "--get-regexp", r"^submodule\..*\.ignore$"];
        let said = self.read(&top, &[&["config"][..], &from, &which].concat()).await?;
        // 1 is that it says none.
        match said.code {
            Some(0) => Ok(entries(&said.out).map(str::to_string).collect()),
            Some(1) => Ok(Vec::new()),
            // One written wrong is in nobody's way where there is none to look into.
            _ if !self.records_any(&top).await? => Ok(Vec::new()),
            _ => Err(ActionError::new(format!("`.gitmodules` cannot be read: {}", said.why()))),
        }
    }

    /// Whether what joins two histories in the worktree at `at` may fetch what it finds missing. Only a project
    /// that was itself cloned in part needs it to; and with a repository inside, that would be fetched for too, as
    /// its own settings say. What git ignores counts here: a merge finds it all the same.
    async fn may_fetch(&self, at: &Path) -> Result<bool, ActionError> {
        let asked = || async {
            let in_part = ["config", "--get-regexp", r"^(extensions\.partialclone|remote\..*\.promisor)$"];
            Ok::<_, ActionError>(self.read(&self.project, &in_part).await?.ok())
        };
        if !*self.in_part.get_or_try_init(asked).await? {
            return Ok(false);
        }
        let others = self.listing(at, &["ls-files", "--others", "-z"]).await?;
        Ok(!self.records_any(at).await? && !entries(&others).any(|entry| entry.ends_with('/')))
    }

    async fn records_any(&self, at: &Path) -> Result<bool, ActionError> {
        let recorded = self.listing(at, &["ls-files", "--stage", "-z"]).await?;
        Ok(entries(&recorded).any(|entry| entry.starts_with(COMMIT)))
    }

    /// Where a merge into the project's branch is made: in the project's own folder; or, where that records a
    /// repository inside, in a checkout beside the item's place, which has none of them in it and which nobody writes
    /// in. What came of it there is then brought into the folder by moving the branch on ([`Place::brought_in`]).
    pub(super) async fn beside(&self) -> Result<Option<PathBuf>, ActionError> {
        if !self.records_any(&self.project).await? {
            return Ok(None);
        }
        let head = self.does(&self.project, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
        self.aside(&head).await.map(Some)
    }

    /// What `merged` came to where it was made: brought into the project's folder, where that was beside it.
    pub(super) async fn brought_in(
        &self,
        beside: Option<PathBuf>,
        merged: Merged,
    ) -> Result<Merged, ActionError> {
        let Some(at) = beside else { return Ok(merged) };
        let brought = match merged {
            Merged::Made(said) => {
                let made = self.does(&at, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
                match styled::moved_on(self, &made).await? {
                    Merged::Made(_) => Merged::Made(said),
                    stuck => stuck,
                }
            }
            other => other,
        };
        self.no_aside().await?;
        Ok(brought)
    }

    async fn listing(&self, at: &Path, asked: &[&str]) -> Result<String, ActionError> {
        let said = self.read(at, asked).await?;
        if said.ok() { Ok(said.out) } else { Err(ActionError::new(said.why())) }
    }

    /// Puts forward everything that was changed in the worktree `inside` is of, a repository inside it by the
    /// commit it is at: what git said where it could not.
    pub(super) async fn put_forward(&self, inside: &Inside) -> Result<Result<(), String>, ActionError> {
        let declared = self.declared(inside).await?;
        let had = self.had(inside).await?;
        // One that was recorded by whoever worked the item, and is none any more, is files like any others now.
        let undone: Vec<&str> = inside
            .recorded
            .iter()
            .filter(|folder| !had.contains(*folder) && !declared.contains(*folder) && !inside.there(folder))
            .map(String::as_str)
            .collect();
        if !undone.is_empty() {
            let forget = [&["update-index", "--force-remove", "--"][..], &undone].concat();
            self.does(&inside.top, &forget).await?;
        }
        let apart: Vec<&str> = inside
            .recorded
            .iter()
            .filter(|folder| !undone.contains(&folder.as_str()))
            .chain(inside.new.iter().filter(|folder| declared.contains(*folder)))
            .map(String::as_str)
            .collect();
        let mut add = vec!["add".to_string(), "-A".to_string()];
        if !apart.is_empty() {
            add.extend(["--".to_string(), ".".to_string()]);
            add.extend(apart.iter().map(|folder| format!(":(top,exclude,literal){folder}")));
        }
        self.does(&inside.top, &add.iter().map(String::as_str).collect::<Vec<_>>()).await?;
        if apart.is_empty() {
            return Ok(Ok(()));
        }
        let moved = [&["update-index", "--add", "--remove", "--replace", "--"][..], &apart].concat();
        let moved = self.ask(&inside.top, &moved).await?;
        Ok(if moved.ok() { Ok(()) } else { Err(moved.words()) })
    }

    /// Those inside that nobody said are to be there: neither the project has one there, nor does
    /// `.gitmodules` name it.
    pub(super) async fn undecided(&self, inside: &Inside) -> Result<Vec<String>, ActionError> {
        let there = inside.recorded.iter().filter(|folder| inside.there(folder)).chain(&inside.new);
        let there: Vec<&String> = there.collect();
        if there.is_empty() {
            return Ok(Vec::new());
        }
        let (declared, had) = (self.declared(inside).await?, self.had(inside).await?);
        let decided = |folder: &String| declared.contains(folder) || had.contains(folder);
        Ok(there.into_iter().filter(|folder| !decided(folder)).cloned().collect())
    }

    /// Of those recorded, the ones the project records too: as its folder has them, or as the item's branch was cut.
    async fn had(&self, inside: &Inside) -> Result<BTreeSet<String>, ActionError> {
        let mut had = BTreeSet::new();
        if inside.recorded.is_empty() {
            return Ok(had);
        }
        let head = self.does(&self.project, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
        let cut = self.ask(&inside.top, &["merge-base", "HEAD", &head]).await?;
        let cut = cut.ok().then(|| cut.out.trim().to_string()).filter(|cut| !cut.is_empty() && *cut != head);
        for commit in std::iter::once(head).chain(cut) {
            let mut asked = vec!["ls-tree", "-z", "--full-tree", &commit, "--"];
            asked.extend(inside.recorded.iter().map(String::as_str));
            let listed = self.listing(&inside.top, &asked).await?;
            had.extend(
                entries(&listed)
                    .filter(|entry| entry.starts_with(COMMIT))
                    .filter_map(|entry| entry.split_once('\t'))
                    .map(|(_, folder)| folder.to_string()),
            );
        }
        Ok(had)
    }

    /// The folders `.gitmodules` of the worktree says are submodules.
    async fn declared(&self, inside: &Inside) -> Result<BTreeSet<String>, ActionError> {
        let file = inside.top.join(".gitmodules");
        // Git goes by no link of that name.
        if (inside.recorded.is_empty() && inside.new.is_empty())
            || !std::fs::symlink_metadata(&file).is_ok_and(|file| file.is_file())
        {
            return Ok(BTreeSet::new());
        }
        let asked = ["config", "--file", ".gitmodules", "-z", "--get-regexp", r"^submodule\..*\.path$"];
        let said = self.read(&inside.top, &asked).await?;
        // Each is its key, a line's end and its value; none, or a file that cannot be read, names nothing.
        let folders = entries(&said.out).filter_map(|entry| entry.split_once('\n'));
        Ok(folders.map(|(_, folder)| folder.trim_end_matches('/').to_string()).collect())
    }
}

fn named(folders: &[String]) -> String {
    let more = folders.len().saturating_sub(NAMED);
    let mut said =
        folders.iter().take(NAMED).map(|folder| format!("`{folder}`")).collect::<Vec<_>>().join(", ");
    if more > 0 {
        said.push_str(&format!(" and {more} more"));
    }
    said
}

/// How many folders are named in a sentence.
const NAMED: usize = 5;

/// Why work with `folders` undecided in it is not kept, in a line, and what whoever did it is told.
pub(super) fn refused(folders: &[String]) -> (String, String) {
    let (are, their) = match folders.len() {
        1 => ("is a git repository of its own", "its files"),
        _ => ("are git repositories of their own", "their files"),
    };
    let why = format!(
        "{} {are} inside this work, and git would keep which commit was there and none of {their}",
        named(folders)
    );
    let said = format!(
        "{why}. Decide what each is to be. Where its files are part of this work, take the `.git` in that folder \
         away, and they are kept like any others. Where it was only there to read, take the folder away, or \
         name it in `.gitignore`. Where it is to be a submodule of the project, name it in `.gitmodules`, with \
         its `path` and `url`"
    );
    (why, said)
}

/// Why a place with `inside` in it is not taken away, where it holds a repository; nothing where it holds none.
pub(super) fn held(inside: &Inside) -> Option<String> {
    let there = inside.recorded.iter().filter(|folder| inside.there(folder)).chain(&inside.new);
    let there: Vec<String> = there.cloned().collect();
    let (are, them) = match there.len() {
        0 => return None,
        1 => ("is a git repository of its own", "it"),
        _ => ("are git repositories of their own", "them"),
    };
    Some(format!(
        "{} {are}, and what was done in {them} may be nowhere else, so a person looks at {them} first",
        named(&there)
    ))
}
