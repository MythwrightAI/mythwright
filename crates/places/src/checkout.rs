//! A build's checkout (`place.checkout`, card 914): the branch or commit a
//! builder builds, checked out by itself, with no branch of its own, as a
//! worktree of the project at `.builds/<item>`, in place of whatever was
//! there. A builder said it with `git worktree` commands of its own in a
//! `shell` step, outside every turn the daemon's own gits take, and its
//! adding could meet a card's place being made in the same list of
//! worktrees (card 908). Asked here, it takes the repository's turn, as
//! what writes in the project's own folder does, and holds the list of
//! worktrees only for each git that writes it.

use std::path::PathBuf;

use kernel::Fields;
use kernel::git::BUILDS;
use runner::{ActionError, ActionResult};
use serde_json::json;

use super::{Place, text};

/// The branch or commit `commit` checked out, detached, at `.builds/<item>`; what was there before taken away first.
pub(super) async fn checkout(it: &Place, args: &Fields) -> ActionResult {
    let Some(commit) = text(args, "commit").filter(|commit| !commit.trim().is_empty()) else {
        return Err(ActionError::new(
            "`commit` is what is checked out: a branch, such as `main`, or a commit",
        ));
    };
    // A word that git would read as one of its own options is no branch and no commit.
    if commit.starts_with('-') {
        return Err(ActionError::new(format!("`{commit}` is no branch and no commit")));
    }
    let project = &it.project;
    if !it.ask(project, &["rev-parse", "--verify", "--quiet", "HEAD"]).await?.ok() {
        return Err(ActionError::new(
            "the project is no repository with history, so there is nothing to check out: make its first commit",
        ));
    }
    let at = format!("{BUILDS}/{}", it.item);
    // The folder is what a wall holds, so that nobody else puts anything in the checkout before it is filled.
    if hosting::repository::builds_of(project).is_none() {
        return Err(ActionError::new(format!(
            "`{BUILDS}` in the project is not a folder of its own, so nothing is checked out in it: take away what \
             is there (a link, or a file)"
        )));
    }
    let _turn = it.turn().await?;
    let here = detached(it, &at, &commit).await?;
    let head = it.ask(&here, &["rev-parse", "HEAD"]).await?;
    Ok(json!({ "dir": at, "commit": head.out.trim() }))
}

/// `commit` checked out on no branch in a worktree at `at`, from the top of the project, in place of whatever was
/// there; the folder it is in. Asked in the repository's turn.
pub(super) async fn detached(it: &Place, at: &str, commit: &str) -> Result<PathBuf, ActionError> {
    let project = &it.project;
    // What git knows of worktrees whose folders are gone, and the one checked out here before, taken away.
    it.listed(&["worktree", "prune"]).await?;
    let _ = it.listed(&["worktree", "remove", "--force", at]).await?;
    if tokio::fs::metadata(project.join(at)).await.is_ok() {
        let gone = tokio::fs::remove_dir_all(project.join(at)).await;
        gone.map_err(|err| ActionError::new(format!("`{at}` could not be cleared to check out in: {err}")))?;
    }
    // Added with nothing checked out, which is all the list is held for, and its files checked out after.
    let added = it.listed(&["worktree", "add", "--force", "--detach", "--no-checkout", at, commit]).await?;
    if !added.ok() {
        return Err(ActionError::new(format!(
            "`{commit}` could not be checked out at `{at}`: {}",
            added.why()
        )));
    }
    let here = project.join(at);
    let filled = it.ask(&here, &["reset", "--hard", "--quiet", "--no-recurse-submodules"]).await?;
    if !filled.ok() {
        return Err(ActionError::new(format!(
            "`{at}` could not be filled with `{commit}`: {}",
            filled.why()
        )));
    }
    Ok(here)
}
