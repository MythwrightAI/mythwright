//! What whoever worked an item left, kept as a commit on its branch
//! (`place.keep`): the end of a merge begun for them where one is under
//! way, but never on a branch that is gone (`gone`), nor with a clash left
//! unsaid (`clashed`), a marker git left (`merged::marked`), a repository
//! made in there that nobody said is to be one (`inside`), or a file that a
//! filter was to change and did not (`filtered`).

use kernel::Fields;
use runner::{ActionError, ActionResult};
use serde_json::json;

use super::{Place, clashed, flag, inside, merged, text};

/// What the agent changed is kept as a commit on its branch, if it
/// left any of it uncommitted. The commit is the agent's; whoever git is
/// configured as committed it.
pub(super) async fn keep(it: &Place, args: &Fields) -> ActionResult {
    let nowhere = || {
        it.note("no worktree of its own; nothing to commit for it");
        Ok(json!({ "placed": false, "committed": false, "at": "", "unkept": "", "said": "", "named": true }))
    };
    let Some(dir) = text(args, "dir") else { return nowhere() };
    let at = it.within(&dir)?;
    let placed = it.ask(&at, &["rev-parse", "--show-prefix"]).await?;
    // 128 is no such directory.
    if placed.is(128) {
        return nowhere();
    }
    let _turn = it.own_turn().await?;
    if !placed.ok() {
        return Err(ActionError::new(placed.why()));
    }
    if dir == it.place() {
        it.unlocked(&at).await?;
    }
    // Whoever did the work may not be let to put that right, so it is not theirs to be asked for.
    if let Some(why) = it.branch_gone(&at, &dir).await? {
        return Err(ActionError::new(why));
    }
    let unkept = |why: String, said: &str, named: bool| {
        if !flag(args, "unkept_ok", false) {
            return Err(ActionError::new(why));
        }
        it.note("what was left could not be committed");
        Ok(
            json!({ "placed": true, "committed": false, "at": "", "unkept": why, "said": said.trim(), "named": named }),
        )
    };
    // A merge begun in its place for whoever worked it (`place.merge`) is
    // ended by this commit, whether or not anything is left to commit; but
    // not with a clash git could not mark still as the item's branch had
    // it, which says nothing of which it is to be: found before anything is
    // put forward, which would take it for settled.
    let merging = it.ask(&at, &["rev-parse", "--verify", "--quiet", "MERGE_HEAD"]).await?.ok();
    if merging {
        let unmarked = clashed::unmarkable(it, &at).await?;
        let left = clashed::unsettled(it, &at, &unmarked).await?;
        if !left.is_empty() {
            let (why, said) = clashed::refused(&left);
            return unkept(why, &said, true);
        }
    }
    // A repository made in there would be kept as the commit it is at, and
    // its files lost: whoever did the work says first what it is to be.
    let inside = it.inside(&at, &placed.out).await?;
    let undecided = it.undecided(&inside).await?;
    if !undecided.is_empty() {
        let (why, said) = inside::refused(&undecided);
        return unkept(why, &said, true);
    }
    // Everything the agent left is put forward; whether that is anything
    // is what git answers with: 1 is that there is something to commit.
    if let Err(said) = it.put_forward(&inside).await? {
        return unkept(
            said.lines().last().unwrap_or("git could not put it forward").to_string(),
            &said,
            true,
        );
    }
    // Nor with what git marked as conflicting still in it, which is theirs to put right.
    if merging && let Some((why, said)) = merged::marked(it, &at).await? {
        return unkept(why, &said, true);
    }
    // Nor with a file as it is that a filter was to change, whoever put it forward or committed it: so it is asked
    // where nothing is left to commit too.
    it.all_went_through(&inside.top, merging).await?;
    let staged = it.ask(&at, &["diff", "--cached", "--quiet"]).await?;
    let committed = match staged.code {
        Some(0) if !merging => {
            it.note("nothing left uncommitted");
            false
        }
        Some(0 | 1) => {
            // The item's title and the agent's name are an argument each,
            // so that nothing written on an item is run. The address is
            // nobody's: `.invalid` can never be a real one.
            let by = text(args, "by").unwrap_or_else(|| "agent".to_string());
            let author = format!("--author={by} <{by}@agents.invalid>");
            let message = text(args, "message").unwrap_or_else(|| it.item.clone());
            let made = it.ask(&at, &["commit", "--quiet", &author, "-m", &message]).await?;
            if !made.ok() {
                // Whoever did the work can put right what is in the work's
                // way, and cannot tell git who commits here: which it is,
                // is said, so that nobody is asked for what is not theirs.
                let named = it.ask(&at, &["var", "GIT_COMMITTER_IDENT"]).await?.ok();
                return unkept(made.why(), &made.words(), named);
            }
            it.note("committed what was left uncommitted");
            true
        }
        _ => return Err(ActionError::new(staged.why())),
    };
    let head = it.does(&at, &["rev-parse", "--short", "HEAD"]).await?;
    it.note(&format!("{} is at {}", it.branch(), head.out.trim()));
    Ok(
        json!({ "placed": true, "committed": committed, "at": head.out.trim(), "unkept": "", "said": "", "named": true }),
    )
}
