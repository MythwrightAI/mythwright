//! The other ways an item's branch is put into the project's than a merge
//! of its own (`as` of `place.merge`, card 721): as one commit with the
//! message asked (`squash`), or its commits replayed onto the project's
//! branch in the item's place and the project's branch then moved on to
//! them (`rebase`). Either one that does not go in is called off and
//! answered as a merge that conflicts is: the project's branch is merged
//! into the item's for whoever works it to put right ([`super::merged`]).
//!
//! What follows an item's work up afterwards (`place.follows`, `place.revert`,
//! `place.clear`) finds it by the lines its last commit ends in, as it finds
//! a merge: `Item: <item>`, and `Squashed: <the branch as it was>` of a
//! squash, or `Onto: <what it was replayed onto>` of a rebase, which says
//! where the item's commits begin.

use std::path::{Path, PathBuf};

use kernel::git;
use runner::ActionError;

use super::merged::Merged;
use super::{Place, Said, follows};

/// What the last line of a squash says: the commit of the item's branch it put in.
pub(super) const SQUASHED: &str = "Squashed";
/// And of a rebase: the commit the item's commits were replayed onto.
pub(super) const ONTO: &str = "Onto";
/// And of a rebase of a commit somebody looked at ([`rebase_seen`]): that commit, which the item's branch is left at.
pub(super) const REBASED: &str = "Rebased";

/// How an item's branch is put into the project's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    Merge,
    Squash,
    Rebase,
}

impl Style {
    pub(super) fn of(said: Option<&str>) -> Result<Style, ActionError> {
        match said.unwrap_or("merge") {
            "" | "merge" => Ok(Style::Merge),
            "squash" => Ok(Style::Squash),
            "rebase" => Ok(Style::Rebase),
            other => Err(ActionError::new(format!(
                "`as` is how the item's branch goes in: `merge` (a merge commit), `squash` (one commit) or \
                 `rebase` (its commits replayed onto the project's branch); `{other}` is none of them"
            ))),
        }
    }
}

/// Of a squash a stop cut off before its commit: what it put forward in
/// the project's folder is taken back, so that it is made again. Known by
/// what git wrote for its commit, which names the branch's last commit.
pub(super) async fn cut_off_squash(it: &Place, branch: &str) -> Result<(), ActionError> {
    let Some(written) = squash_message(it).await? else { return Ok(()) };
    let tip = it.ask(&it.project, &["rev-parse", "--verify", "--quiet", branch]).await?;
    let said = tokio::fs::read_to_string(&written).await.unwrap_or_default();
    if tip.ok() && said.contains(&format!("commit {}", tip.out.trim())) {
        it.note(
            "a squash of this branch was cut off before it was committed; it is taken back and made again",
        );
        it.ask(&it.project, &["reset", "--quiet", "--merge", "HEAD"]).await?;
        let _ = tokio::fs::remove_file(&written).await;
    }
    Ok(())
}

/// Where git keeps the message of a squash under way, where there is one.
async fn squash_message(it: &Place) -> Result<Option<PathBuf>, ActionError> {
    let path = it.ask(&it.project, &["rev-parse", "--git-path", "SQUASH_MSG"]).await?;
    let written = it.project.join(path.out.trim());
    Ok((path.ok() && tokio::fs::try_exists(&written).await.unwrap_or(false)).then_some(written))
}

/// The item's branch put into the project's as one commit, saying
/// `message`; where it does not go in, the project's files and index are
/// as they were.
pub(super) async fn squash(
    it: &Place,
    message: &str,
    item: &str,
    branch: &str,
) -> Result<Merged, ActionError> {
    let tip = it.does(&it.project, &["rev-parse", branch]).await?.out.trim().to_string();
    let last = format!("{item}\n{SQUASHED}: {tip}");
    let beside = it.beside().await?;
    let squashed = squash_in(it, beside.as_deref().unwrap_or(&it.project), message, &last, branch).await?;
    it.brought_in(beside, squashed).await
}

/// What [`squash`] does in the checkout of the project's branch at `project`.
async fn squash_in(
    it: &Place,
    project: &Path,
    message: &str,
    last: &str,
    branch: &str,
) -> Result<Merged, ActionError> {
    let mut waited = git::Waited::default();
    loop {
        let squashed = it.ask_once(project, &["merge", "--squash", branch]).await?;
        let mut said = match squashed.ok() {
            // Nothing put forward is nothing to put in: it had gone in already.
            true if it.ask(project, &["diff", "--cached", "--quiet"]).await?.ok() => {
                forget_message(it).await?;
                return Ok(Merged::Made(squashed.out));
            }
            true => it.ask_once(project, &["commit", "--quiet", "-m", message, "-m", last]).await?,
            false => squashed,
        };
        if said.ok() {
            return Ok(Merged::Made(said.out));
        }
        let conflict = !it.ask(project, &["ls-files", "--unmerged"]).await?.out.trim().is_empty();
        // Whatever stopped it, the project's files and index are put back.
        it.ask(project, &["reset", "--quiet", "--merge", "HEAD"]).await?;
        forget_message(it).await?;
        if conflict {
            return Ok(Merged::Conflict(said.out));
        }
        if let Some(lock) = git::lock_met(&said.err) {
            if !waited.spent() {
                it.waits_for(&lock, &mut waited).await?;
                continue;
            }
            said.err = format!("{}\n{}", said.err, git::lock_kept(&lock));
        }
        return Ok(Merged::Stuck(said.out.clone(), said.words()));
    }
}

/// What git wrote for a squash's commit, taken away once it is not made:
/// a person's next commit there would be begun with it.
async fn forget_message(it: &Place) -> Result<(), ActionError> {
    if let Some(written) = squash_message(it).await? {
        let _ = tokio::fs::remove_file(written).await;
    }
    Ok(())
}

/// The item's commits replayed onto the project's branch in the item's
/// place, its last commit made to end in the lines that say which item and
/// onto what, and the project's branch moved on to them.
pub(super) async fn rebase(it: &Place, item: &str, branch: &str) -> Result<Merged, ActionError> {
    let project = &it.project;
    // Nothing of its own that the project's branch has not: nothing to put in.
    if it.ask(project, &["merge-base", "--is-ancestor", branch, "HEAD"]).await?.ok() {
        return Ok(Merged::Made(format!("{branch} has nothing the project's branch has not")));
    }
    let onto = it.does(project, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
    let at = match it.ready().await? {
        Ok(at) => at,
        Err(why) => return Ok(Merged::Stuck(String::new(), why)),
    };
    // A replay a stop cut off is this one's: nobody else replays in the
    // item's place. It is called off, and made again.
    let replaying = it.ask(&at, &["rev-parse", "--git-path", "rebase-merge"]).await?;
    if replaying.ok() && tokio::fs::try_exists(at.join(replaying.out.trim())).await.unwrap_or(false) {
        it.note("a replay of this branch was cut off; it is called off and made again");
        it.ask(&at, &["rebase", "--abort"]).await?;
    }
    // A merge left for whoever works it to finish is theirs still: it is
    // said as the conflict it is (`bring_up` finds it under way).
    if it.ask(&at, &["rev-parse", "--verify", "--quiet", "MERGE_HEAD"]).await?.ok() {
        return Ok(Merged::Conflict(String::new()));
    }
    // Nor in a place that holds a repository git is too old to be kept out of (`inside`): beside it then, as of a
    // commit somebody looked at, and the item's branch is left as it is. Nor where git asks the filters of each commit
    // (`filtered`): it ends in the middle at one that fails, with files there that it does not call off.
    if it.joined_beside(&at).await? || it.joins_through_filters(&at).await? {
        let tip = it.does(project, &["rev-parse", branch]).await?.out.trim().to_string();
        return rebase_seen(it, item, &tip).await;
    }
    // Where the item's branch has the project's already (it was brought up
    // to date for a conflict), there is nothing to replay.
    let has = it.ask(project, &["merge-base", "--is-ancestor", &onto, branch]).await?;
    if has.is(1) {
        match replayed(it, &at, &onto).await? {
            Ok(()) => {}
            Err(stopped) => return Ok(stopped),
        }
    } else if !has.ok() {
        return Ok(Merged::Stuck(has.out.clone(), has.words()));
    }
    said_of(it, &at, item, &onto, None).await?;
    moved_on(it, branch).await
}

/// The same of the commit `seen` that somebody looked at, or that with the project's branch merged into it: its
/// commits are replayed beside the item's place and not in it, where whoever works the item may commit meanwhile, and
/// the project's branch is moved on to what that came to. The item's branch and its place are left as they are; the
/// last commit says which it was made of, by which it is known afterwards that it went in (`place.clear`).
pub(super) async fn rebase_seen(it: &Place, item: &str, seen: &str) -> Result<Merged, ActionError> {
    let project = &it.project;
    if it.ask(project, &["merge-base", "--is-ancestor", seen, "HEAD"]).await?.ok() {
        return Ok(Merged::Made(format!("{} has nothing the project's branch has not", it.branch())));
    }
    // A merge left in the item's place for whoever works it to finish is theirs still, as in `rebase`.
    let place = project.join(it.place());
    if it.ask(&place, &["rev-parse", "--verify", "--quiet", "MERGE_HEAD"]).await?.ok() {
        return Ok(Merged::Conflict(String::new()));
    }
    let onto = it.does(project, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
    let at = it.aside(seen).await?;
    let merged = replayed_aside(it, &at, item, (seen, &onto)).await;
    it.no_aside().await?;
    merged
}

/// What [`rebase_seen`] does in the checkout it made for it.
async fn replayed_aside(
    it: &Place,
    at: &Path,
    item: &str,
    (seen, onto): (&str, &str),
) -> Result<Merged, ActionError> {
    let has = it.ask(&it.project, &["merge-base", "--is-ancestor", onto, seen]).await?;
    if has.is(1) {
        if let Err(stopped) = replayed(it, at, onto).await? {
            return Ok(stopped);
        }
    } else if !has.ok() {
        return Ok(Merged::Stuck(has.out.clone(), has.words()));
    }
    let replayed = it.does(at, &["rev-parse", "HEAD"]).await?;
    // Each of them is in the project's branch already, by another commit: git leaves such a one out, and the last
    // commit there is not the item's to say anything of.
    if replayed.out.trim() == onto {
        return Ok(Merged::Made(format!("{} has nothing the project's branch has not", it.branch())));
    }
    said_of(it, at, item, onto, Some(seen)).await?;
    let made = it.does(at, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
    moved_on(it, &made).await
}

/// The project's branch moved on to `to`, which was made from where it is.
pub(super) async fn moved_on(it: &Place, to: &str) -> Result<Merged, ActionError> {
    let project = &it.project;
    let mut waited = git::Waited::default();
    loop {
        let mut moved = it.ask_once(project, &["merge", "--quiet", "--ff-only", to]).await?;
        if moved.ok() {
            return Ok(Merged::Made(moved.out));
        }
        match git::lock_met(&moved.err) {
            Some(lock) if !waited.spent() => it.waits_for(&lock, &mut waited).await?,
            Some(lock) => {
                moved.err = format!("{}\n{}", moved.err, git::lock_kept(&lock));
                return Ok(Merged::Stuck(moved.out.clone(), moved.words()));
            }
            None => return Ok(Merged::Stuck(moved.out.clone(), moved.words())),
        }
    }
}

/// The item's commits replayed onto `onto` in its place `at`; or, where
/// they do not go, called off and what that came to.
async fn replayed(it: &Place, at: &Path, onto: &str) -> Result<Result<(), Merged>, ActionError> {
    let mut waited = git::Waited::default();
    loop {
        let mut replayed: Said = it.ask_once(at, &["rebase", "--quiet", onto]).await?;
        if replayed.ok() {
            return Ok(Ok(()));
        }
        let under_way = it.ask(at, &["rev-parse", "--verify", "--quiet", "REBASE_HEAD"]).await?.ok();
        let conflict = !it.ask(at, &["ls-files", "--unmerged"]).await?.out.trim().is_empty();
        // Whatever stopped it, its place is put back as it was.
        if under_way || conflict {
            it.ask(at, &["rebase", "--abort"]).await?;
        }
        if conflict {
            return Ok(Err(Merged::Conflict(replayed.out)));
        }
        match git::lock_met(&replayed.err) {
            Some(lock) if !waited.spent() => it.waits_for(&lock, &mut waited).await?,
            Some(lock) => {
                replayed.err = format!("{}\n{}", replayed.err, git::lock_kept(&lock));
                return Ok(Err(Merged::Stuck(replayed.out.clone(), replayed.words())));
            }
            None => return Ok(Err(Merged::Stuck(replayed.out.clone(), replayed.words()))),
        }
    }
}

/// The last of the item's commits made to end in the lines that say which
/// item it is and what its commits were replayed onto, where it does not;
/// and, where they are of a commit somebody looked at, which (`seen`).
async fn said_of(
    it: &Place,
    at: &Path,
    item: &str,
    onto: &str,
    seen: Option<&str>,
) -> Result<(), ActionError> {
    let read = format!(
        "--format=%(trailers:key={},valueonly,separator=%x2C)%x00%(trailers:key={ONTO},valueonly,separator=%x2C)",
        follows::ITEM
    );
    let said = it.does(at, &["log", "-1", &read]).await?;
    if seen.is_none() && said.out.trim() == format!("{}\0{onto}", it.item) {
        return Ok(());
    }
    // What an earlier replay ended it with is said again as it is now.
    let message = it.read(at, &["log", "-1", "--format=%B"]).await?;
    let mut message = message.out.trim_end();
    let ours =
        |line: &str| [follows::ITEM, ONTO, REBASED].iter().any(|key| line.starts_with(&format!("{key}: ")));
    if let Some((before, last)) = message.rsplit_once("\n\n")
        && last.lines().all(ours)
    {
        message = before.trim_end();
    }
    let mut last = format!("{item}\n{ONTO}: {onto}");
    if let Some(seen) = seen {
        last.push_str(&format!("\n{REBASED}: {seen}"));
    }
    it.does(at, &["commit", "--amend", "--quiet", "--allow-empty", "-m", message, "-m", &last]).await?;
    Ok(())
}
