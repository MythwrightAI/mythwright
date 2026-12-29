//! An item's merge taken back (`place.revert`): as a commit of its own on
//! the branch the project's folder has checked out, which says which item
//! (git's `Revert "<the merge's subject>"`, which begins with the item)
//! and which merge, and only where nothing put there since depends on it.
//!
//! The merge is the newest on the branch's first parents that says the
//! item ([`follows::ITEM`]). What it changed is taken back as `git revert`
//! takes a merge back (`-m 1`, against what the branch had before it), and
//! a squash's one commit as any commit; a rebase's commits together, each
//! file they changed put back as it was before them (card 721). Either
//! way its message says `This reverts commit …` and what follows work up
//! (`place.follows`) reads it as it reads any revert.
//!
//! Something put on the branch since that changes any file the merge
//! changed may rest on it, and taking the merge back from under it would
//! leave it broken or not go at all. That is refused, naming what since
//! changes which files: whoever asked decides what becomes of it. Nothing
//! is changed when it is refused.
//!
//! Asked again, a merge that has been taken back is found taken back, and
//! nothing is done again. A revert of this merge that git was cut off in
//! the middle of is called off and made again; a revert or a merge of
//! anything else under way in the project's folder is somebody else's,
//! and is in the way.

use kernel::Fields;
use runner::{ActionError, ActionResult};
use serde_json::json;

use super::merged::Merged;
use super::{Place, follows, styled};

/// How many of the commits since the merge are read for what depends on it.
const LOOKED: &str = "1000";

pub(super) async fn revert(it: &Place, _args: &Fields) -> ActionResult {
    let came = |how: &str, merge: &str, commit: &str, why: &str, by: Vec<String>| {
        Ok(json!({ "came": how, "merge": merge, "commit": commit, "why": why, "by": by }))
    };
    let project = &it.project;
    let Some(merged) = follows::merge_of(it).await? else {
        return came("nothing", "", "", "", Vec::new());
    };
    let (merge, before) = (merged.commit.clone(), merged.before());
    let _turn = it.turn().await?;
    let since = format!("{merge}..HEAD");

    // Taken back already: the commit that says it reverts this merge.
    let reverts = format!("This reverts commit {merge}");
    let found = ["log", "--first-parent", "--format=%H", "--fixed-strings", "--grep", &reverts, &since, "--"];
    let found = it.ask(project, &found).await?;
    if let Some(commit) = found.out.lines().map(str::trim).find(|line| found.ok() && !line.is_empty()) {
        it.note(&format!("{merge} was taken back already, by {commit}"));
        return came("reverted", &merge, commit, "", Vec::new());
    }

    // A revert of this merge cut off before it was committed is this one,
    // and is called off and made again. Anything else under way is not.
    let reverting = it.ask(project, &["rev-parse", "--verify", "--quiet", "REVERT_HEAD"]).await?;
    if reverting.ok() && reverting.out.trim() == merge {
        it.note(
            "a revert of this merge was cut off before it was committed; it is called off and made again",
        );
        it.ask(project, &["revert", "--abort"]).await?;
    }
    for (head, what) in
        [("REVERT_HEAD", "a revert"), ("MERGE_HEAD", "a merge"), ("CHERRY_PICK_HEAD", "a cherry-pick")]
    {
        if it.ask(project, &["rev-parse", "--verify", "--quiet", head]).await?.ok() {
            let why = format!(
                "{what} is already under way in the project's folder: finish it, or call it off (`git status` says \
                 how)"
            );
            return came("stuck", &merge, "", &why, Vec::new());
        }
    }
    // What the merge changed, and what since changes any of it.
    let changed = it.does(project, &["diff", "--name-only", &before, &merge, "--"]).await?;
    let changed: Vec<&str> = changed.out.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    if it.ask(project, &["diff", "--cached", "--quiet"]).await?.is(1) {
        // Of a rebase's, what its taking back put forward before a stop
        // cut it off is that, and is committed.
        if !merged.onto.is_empty() && taking_back(it, &before, &changed).await? {
            return committed(it, &merge).await;
        }
        let why = "changes are put forward in the project's folder and not committed (`git status` shows them): \
                   commit them, or take them back with `git restore --staged .`";
        return came("stuck", &merge, "", why, Vec::new());
    }
    // Asked to take back nothing, git shows a status instead, and that one looks into a repository inside.
    if changed.is_empty() {
        let why =
            format!("the merge of {} ({}) changed no file, so nothing is taken back", it.item, short(&merge));
        return came("stuck", &merge, "", &why, Vec::new());
    }
    let format =
        format!("--format=%x01%h%x00%(trailers:key={},valueonly,separator=%x2C)%x00%s", follows::ITEM);
    let listed = ["log", "--first-parent", "-m", "--name-only", &format, "-n", LOOKED, &since, "--"];
    let listed = it.read(project, &listed).await?;
    let mut by: Vec<String> = Vec::new();
    let mut shared: Vec<String> = Vec::new();
    for one in listed.out.split('\u{1}').filter(|_| listed.ok()) {
        let mut lines = one.lines();
        let Some(head) = lines.next() else { continue };
        let mut head = head.split('\0');
        let (commit, item, subject) = (head.next().unwrap_or_default(), head.next(), head.next());
        let files: Vec<&str> = lines.map(str::trim).filter(|file| changed.contains(file)).collect();
        if files.is_empty() {
            continue;
        }
        let item = item.unwrap_or_default().split(',').next().unwrap_or_default().trim();
        let named = match item {
            "" => format!("{commit} ({})", subject.unwrap_or_default().trim()),
            item => item.to_string(),
        };
        if !by.contains(&named) {
            by.push(named);
        }
        for file in files {
            if !shared.iter().any(|kept| kept == file) {
                shared.push(file.to_string());
            }
        }
    }
    if !by.is_empty() {
        let why = format!(
            "the merge of {} ({}) is not taken back: {} put on the branch since change{} {} again, and taking it \
             back would take what {} rest{} on from under {}; take {} back first, or put it right by hand",
            it.item,
            short(&merge),
            by.join(", "),
            if by.len() == 1 { "s" } else { "" },
            shared.join(", "),
            if by.len() == 1 { "that" } else { "they" },
            if by.len() == 1 { "s" } else { "" },
            if by.len() == 1 { "it" } else { "them" },
            if by.len() == 1 { "that" } else { "those" },
        );
        return came("refused", &merge, "", &why, by);
    }

    // A rebase's commits are taken back together: each file they changed
    // as it was before them, which nothing since has changed.
    if !merged.onto.is_empty() {
        let mut restore = vec!["restore", "--staged", "--worktree"];
        let source = format!("--source={before}");
        restore.extend([source.as_str(), "--"]);
        restore.extend(changed.iter().copied());
        let restored = it.ask(project, &restore).await?;
        if !restored.ok() {
            it.ask(project, &["reset", "--quiet", "--merge", "HEAD"]).await?;
            return came("stuck", &merge, "", &restored.words(), Vec::new());
        }
        return committed(it, &merge).await;
    }
    // A merge is taken back against what the branch had before it; a squash is one commit.
    let parents = it.does(project, &["rev-list", "--parents", "-n", "1", &merge]).await?;
    let mut revert = vec!["revert", "--no-edit"];
    if parents.out.split_whitespace().count() > 2 {
        revert.extend(["-m", "1"]);
    }
    revert.push(&merge);
    // In a folder that holds a repository git is too old to be kept out of, it is made beside it (`inside`).
    if it.joined_beside(project).await? {
        let head = it.does(project, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
        let beside = it.aside(&head).await?;
        let reverted = it.ask(&beside, &revert).await?;
        let made = it.does(&beside, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
        it.no_aside().await?;
        let why = match reverted.ok() {
            false => reverted.words(),
            true => match styled::moved_on(it, &made).await? {
                Merged::Made(_) => return came("reverted", &merge, &made, "", Vec::new()),
                Merged::Stuck(_, why) | Merged::Conflict(why) => why,
            },
        };
        return came("stuck", &merge, "", &why, Vec::new());
    }
    let reverted = it.ask(project, &revert).await?;
    if !reverted.ok() {
        // Whatever stopped it, the project's files are put back as they were.
        if it.ask(project, &["rev-parse", "--verify", "--quiet", "REVERT_HEAD"]).await?.ok() {
            it.ask(project, &["revert", "--abort"]).await?;
        } else {
            it.ask(project, &["reset", "--quiet", "--merge", "HEAD"]).await?;
        }
        return came("stuck", &merge, "", &reverted.words(), Vec::new());
    }
    let commit = it.does(project, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
    it.note(&format!("the merge of {} ({}) is taken back by {commit}", it.item, short(&merge)));
    came("reverted", &merge, &commit, "", Vec::new())
}

/// Whether what is put forward in the project's folder is the taking back
/// of a rebase's commits: those files, each as it was before them.
async fn taking_back(it: &Place, before: &str, changed: &[&str]) -> Result<bool, ActionError> {
    let put = it.ask(&it.project, &["diff", "--cached", "--name-only"]).await?;
    let mut put: Vec<&str> = put.out.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    put.sort_unstable();
    let mut wanted = changed.to_vec();
    wanted.sort_unstable();
    let mut asked = vec!["diff", "--cached", "--quiet", before, "--"];
    asked.extend(changed.iter().copied());
    Ok(put == wanted && it.ask(&it.project, &asked).await?.ok())
}

/// The taking back of a rebase's commits, put forward, made a commit that
/// says which, as `git revert` says it.
async fn committed(it: &Place, merge: &str) -> ActionResult {
    let subject = it.does(&it.project, &["log", "-1", "--format=%s", merge]).await?;
    let title = format!("Revert \"{}\"", subject.out.trim());
    let says = format!("This reverts commit {merge}, and the commits of {} before it.", it.item);
    let made = it.ask(&it.project, &["commit", "--quiet", "-m", &title, "-m", &says]).await?;
    if !made.ok() {
        it.ask(&it.project, &["reset", "--quiet", "--merge", "HEAD"]).await?;
        return Ok(json!({ "came": "stuck", "merge": merge, "commit": "", "why": made.words(), "by": [] }));
    }
    let commit = it.does(&it.project, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
    it.note(&format!("the merge of {} ({}) is taken back by {commit}", it.item, short(merge)));
    Ok(json!({ "came": "reverted", "merge": merge, "commit": commit, "why": "", "by": [] }))
}

fn short(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
}
