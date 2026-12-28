//! What an item's branch is called. As it always was, `lane/<item>`; or
//! the name whoever made its place said (`branch` of `place.make`, which a
//! stage fills from its row's template, card 721). A name of its own is
//! written down in the repository's own folder as the place is made, in a
//! file called after the item (`.git/lanes/<item>`), never committed, so
//! that everything asked of the item afterwards (keeping, sending, merging,
//! clearing) finds its branch whatever is said then: a template changed
//! while the item is worked names the branches of items begun after it.
//! What was always called so is written nowhere, and is found as it was.
//!
//! It was written in the repository's settings once (`lane.<item>.branch`),
//! and one that is there is read there still. Nothing is written there any
//! more, not even to take such a line away: git puts another file in the
//! place of its settings each time, and what a wall lays on that file is
//! gone with the one before (`hosting::repository`). So a name that is there
//! and is to be forgotten is said over, in the item's file.

use std::io::Write;
use std::path::{Path, PathBuf};

use hosting::repository::{NAMES, is_file, is_folder, names_of};
use kernel::Fields;
use runner::ActionError;

use super::{BRANCHES, Place, Said, is_a_name, text};

/// What a file is called here until it is whole: no item's.
const UNFINISHED: &str = ".unfinished-";

/// The branch an item's place has where nobody said otherwise.
pub(super) fn usual(item: &str) -> String {
    format!("{BRANCHES}/{item}")
}

/// Where the name of an item's own branch was kept in the settings.
pub(crate) fn key(item: &str) -> String {
    format!("{BRANCHES}.{item}.branch")
}

/// The name written down for `item`'s branch in the repository whose own
/// folder is `common`. Read from a file alone, as it was written here: where
/// a link leads is for whoever may write there to say, and the branch named
/// is merged, sent and deleted.
pub(crate) fn written(common: &Path, item: &str) -> Option<String> {
    let names = common.join(NAMES);
    let at = names.join(item);
    let there = is_a_name(item) && is_folder(&names) && is_file(&at);
    let said = there.then(|| std::fs::read_to_string(at).ok())??;
    Some(said.trim().to_string()).filter(|name| !name.is_empty())
}

/// Every item with a name written down there, and the name.
pub(crate) fn all_written(common: &Path) -> Vec<(String, String)> {
    let files = std::fs::read_dir(common.join(NAMES)).into_iter().flatten().flatten();
    let items = files.filter_map(|file| file.file_name().into_string().ok());
    items
        .filter(|item| !item.starts_with(UNFINISHED))
        .filter_map(|item| written(common, &item).map(|name| (item, name)))
        .collect()
}

/// Writes down that `item`'s branch is called `name`, whole or not at all.
fn write(common: &Path, item: &str, name: &str) -> std::io::Result<()> {
    let names = names_of(common)
        .ok_or_else(|| std::io::Error::other(format!("{} is not a folder", common.join(NAMES).display())))?;
    let unfinished = names.join(format!("{UNFINISHED}{}", kernel::id::secret()));
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&unfinished)?;
    let put = file.write_all(format!("{name}\n").as_bytes());
    drop(file);
    let put = put.and_then(|()| std::fs::rename(&unfinished, names.join(item)));
    if put.is_err() {
        let _ = std::fs::remove_file(&unfinished);
    }
    put
}

impl Place {
    /// The branch `item` has: the one written down for it, else as always.
    pub(super) async fn named_branch(&self, item: &str) -> Result<String, ActionError> {
        if let Some(name) = self.common().await?.and_then(|common| written(&common, item)) {
            return Ok(name);
        }
        Ok(self.in_settings(item).await?.unwrap_or_else(|| usual(item)))
    }

    /// The name of `item`'s branch in the repository's settings, where a
    /// program from before wrote it.
    async fn in_settings(&self, item: &str) -> Result<Option<String>, ActionError> {
        let kept = self.ask(&self.project, &["config", "--local", "--get", &key(item)]).await?;
        Ok(Some(kept.out.trim().to_string()).filter(|name| kept.ok() && !name.is_empty()))
    }

    /// The item's branch as it is to be asked of now: the one it has, and
    /// for an item with none yet, what `args` say it is to be called.
    pub(super) async fn branch_said(&self, args: &Fields) -> Result<String, ActionError> {
        let has = self.named_branch(&self.item).await?;
        let Some(said) = text(args, "branch").filter(|said| *said != has) else { return Ok(has) };
        // One begun as it always was goes on so.
        let head = format!("refs/heads/{has}");
        if self.ask(&self.project, &["rev-parse", "--verify", "--quiet", &head]).await?.ok() {
            return Ok(has);
        }
        let format = self.ask(&self.project, &["check-ref-format", "--branch", &said]).await?;
        if said.starts_with('-') || !format.ok() {
            return Err(ActionError::new(format!(
                "`{said}` cannot name a branch (git says so): the template its stage's row says for a card's \
                 branch (`branch`) is to come to a name such as `lane/{}` or `feature/{}`",
                self.item, self.item
            )));
        }
        Ok(said)
    }

    /// Writes down the item's branch where it is not called as always.
    pub(super) async fn keep_name(&self) -> Result<(), ActionError> {
        match self.branch() == usual(&self.item) {
            true => Ok(()),
            false => self.write_name(&self.item, &self.branch()).await,
        }
    }

    async fn write_name(&self, item: &str, name: &str) -> Result<(), ActionError> {
        let Some(common) = self.common().await? else { return Ok(()) };
        write(&common, item, name).map_err(|err| {
            ActionError::new(format!("what the branch of {item} is called could not be written down: {err}"))
        })
    }

    /// Forgets the name written down for `item`'s branch, once it is gone.
    pub(super) async fn forget_name(&self, item: &str) -> Result<(), ActionError> {
        // One in the settings stays there: it is said over, that the item's is called as always.
        if self.in_settings(item).await?.is_some() {
            return self.write_name(item, &usual(item)).await;
        }
        let Some(common) = self.common().await? else { return Ok(()) };
        match std::fs::remove_file(common.join(NAMES).join(item)) {
            Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(ActionError::new(format!(
                "what the branch of {item} was called is still written down: {err}"
            ))),
            _ => Ok(()),
        }
    }

    /// Deletes the branch `branch`, which was at `tip` as whoever asks looked
    /// at it, whatever is on it, as `git branch -D` does and with nothing
    /// written in the repository's settings: what that takes out of them
    /// (what the branch follows) is left where somebody else wrote it. One
    /// that a worktree has is refused as git refuses it, and one that was
    /// given a commit since is refused and keeps it: git compares `tip` as
    /// it deletes, and nothing is written before.
    pub(super) async fn drop_branch(&self, branch: &str, tip: &str) -> Result<Said, ActionError> {
        let head = format!("refs/heads/{branch}");
        let _list = self.list().await?;
        // `update-ref` does not ask whether a worktree has it.
        let on = self.ask(&self.project, &["for-each-ref", "--format=%(worktreepath)", &head]).await?;
        if !on.ok() {
            return Ok(on);
        }
        let on = Some(on.out.trim().to_string()).filter(|at| !at.is_empty());
        let has = match on {
            Some(at) => Some(at),
            None => self.common().await?.and_then(|common| under_way(&common, &self.project, branch)),
        };
        if let Some(at) = has {
            let err = format!("cannot delete branch '{branch}' used by worktree at '{at}'");
            self.note(&err);
            return Ok(Said { code: Some(1), out: String::new(), err });
        }
        self.ask(&self.project, &["update-ref", "-d", &head, tip]).await
    }

    /// Has the branch `from`, checked out at `at`, be called `to`, whatever
    /// branch was called so, as `git branch -M` does and with nothing
    /// written in the settings. Cut off anywhere, it is asked again. A row's
    /// template may give two pieces of work one name: there is then no other
    /// branch to delete, and it is done.
    pub(super) async fn rename_branch(&self, at: &Path, from: &str, to: &str) -> Result<Said, ActionError> {
        let head = format!("refs/heads/{from}");
        let was = self.ask(&self.project, &["rev-parse", "--verify", "--quiet", &head]).await?;
        if !was.ok() {
            return Ok(was);
        }
        let tip = was.out.trim();
        let on = self.ask(at, &["symbolic-ref", "--short", "--quiet", "HEAD"]).await?;
        if on.out.trim() != to {
            if from != to {
                let made = self.listed(&["branch", "--quiet", "--no-track", "-f", to, tip]).await?;
                if !made.ok() {
                    return Ok(made);
                }
            }
            let moved = self.ask(at, &["symbolic-ref", "HEAD", &format!("refs/heads/{to}")]).await?;
            if !moved.ok() {
                return Ok(moved);
            }
        }
        if from == to {
            self.note(&format!("its branch is called {to} already"));
            return Ok(was);
        }
        self.drop_branch(from, tip).await
    }
}

/// Where the branch `branch` is being rebased or bisected, in the
/// repository whose own folder is `common` and whose own files are in
/// `project`: git has that worktree on no branch meanwhile, says so to
/// whoever asks where the branch is checked out, and deletes it for nobody.
/// It is read where git keeps it, in the project's part and each worktree's,
/// a link among those being none.
fn under_way(common: &Path, project: &Path, branch: &str) -> Option<String> {
    let head = format!("refs/heads/{branch}");
    let says = |file: PathBuf| std::fs::read_to_string(file).unwrap_or_default();
    let has = |part: &Path| {
        ["rebase-merge/head-name", "rebase-apply/head-name"].iter().any(|of| says(part.join(of)).trim() == head)
            // The branches moved along with it (`--update-refs`), each a line of three.
            || says(part.join("rebase-merge/update-refs")).lines().step_by(3).any(|line| line.trim() == head)
            || [branch, &head].contains(&says(part.join("BISECT_START")).trim())
    };
    if has(common) {
        return Some(project.display().to_string());
    }
    let parts = std::fs::read_dir(common.join("worktrees")).into_iter().flatten().flatten();
    let part = parts.map(|part| part.path()).find(|part| is_folder(part) && has(part))?;
    let at = says(part.join("gitdir"));
    Some(at.trim().trim_end_matches("/.git").to_string())
}
