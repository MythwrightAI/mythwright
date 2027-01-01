//! An item's work put into the branch the project's folder has checked
//! out (`place.merge`), and, where that is asked, what is done when it no
//! longer goes in: the project's branch is merged into the item's, in the
//! item's place, so that whoever works the item has files to put right
//! and nothing else.
//!
//! An agent behind a wall reads the repository's own files and does not
//! write them: it can neither begin a merge nor end one. So the merge is
//! begun here, from outside the wall, and where something conflicts it is
//! left under way, each file that conflicts marked as git marks it. What
//! whoever works the item then leaves is kept by the one commit that keeps
//! its work (`place.keep`), which is the end of that merge, and the item's
//! branch has the project's in its history: merged into the project's
//! afterwards, it goes in. Where nothing conflicts that way the merge is
//! made at once, and the item's branch is merged into the project's again
//! (what does not merge one way and does the other is so for how the
//! folder it is merged in says a file is merged, `.gitattributes`; or the
//! project's branch has moved since).
//!
//! Asked again after a stop, a merge of the project's branch as it is now,
//! under way in the item's place with files still to put right, is found
//! and answered as it was begun, and what was put right is kept; a merge
//! of anything else under way there is called off and begun again.

use std::path::Path;

use kernel::{Fields, git};
use runner::{ActionError, ActionResult};
use serde_json::json;

use super::exact::{Goes, seen_of};
use super::styled::{self, Style};
use super::{Place, Said, flag, follows, gathered, text};

/// How often at most the item's branch is brought up to date and merged
/// again, in one asking: more than once only where the project's branch
/// moved in between.
const AGAIN: usize = 3;

/// What putting the item's branch into the project's came to.
pub(super) enum Merged {
    Made(String),
    /// It no longer goes in: called off, and what git said.
    Conflict(String),
    /// Something else in the way: what git said, and why.
    Stuck(String, String),
}

/// What merging the project's branch into the item's place came to.
enum Brought {
    /// Made: the item's branch has the project's.
    Made,
    /// Under way, with these files to put right.
    Begun(Vec<String>),
    /// Not begun, and why.
    Not(String),
}

pub(super) async fn merge(it: &Place, args: &Fields) -> ActionResult {
    let came = |how: &str, said: &str, why: &str| {
        Ok(
            json!({ "came": how, "said": said, "why": why, "files": [], "begun": false, "branch": it.branch() }),
        )
    };
    let branch = it.branch();
    // One worked in the project itself has no branch of its own, and its
    // work is there already.
    // Unless a commit of it was looked at, which was there then.
    let seen = seen_of(args)?;
    let head = format!("refs/heads/{branch}");
    if seen.is_none() && !it.ask(&it.project, &["rev-parse", "--verify", "--quiet", &head]).await?.ok() {
        return match it.branch_lost(&it.item, &branch).await? {
            Some(why) => came("stuck", "", &why),
            None => came("nothing", "", ""),
        };
    }
    let _own = it.own_turn().await?;
    let style = Style::of(text(args, "as").as_deref())?;
    let message = text(args, "message").unwrap_or_else(|| branch.clone());
    // Its last line says which item, for whatever follows its work up
    // later (`place.follows`): long after the branch is gone.
    let item = format!("{}: {}", follows::ITEM, it.item);
    let bring = flag(args, "bring", false);
    let mut brought = 0;
    loop {
        // The repository's turn is held only while the project's folder is
        // looked at and merged into, and let go of while the project's
        // branch is brought into the item's place: what is in the way there
        // is looked at again each time it is taken.
        let turn = it.turn().await?;
        let way = in_the_way(it, style, &branch, seen.as_deref()).await?;
        // What goes in is said by its id where somebody looked at it, and is looked for with the turn held: whatever
        // the branch is given from here on is not in it (`exact`).
        let what = match &seen {
            None => branch.clone(),
            Some(seen) => match it.goes(style, &branch, seen).await? {
                Goes::In(commit) => commit,
                Goes::Later(answer) => return Ok(answer),
                Goes::Already { was, after } => {
                    let mut made = came("merged", "it went in already", "")?;
                    made["was"] = json!(was);
                    if !after.is_empty() {
                        let after = after.iter().map(|(id, says)| json!({ "commit": id, "subject": says }));
                        made["after"] = after.collect();
                    }
                    return Ok(made);
                }
            },
        };
        if let Some((said, why)) = way {
            return came("stuck", &said, &why);
        }
        // Merged or squashed, git itself refuses one that has nothing of the project's in it.
        if style == Style::Rebase
            && let Some(why) = it.shares_none(&what).await?
        {
            return came("stuck", "", &why);
        }
        // Where the project's branch is before the item's work goes in: what
        // follows it up later reads only what came after (`place.follows`).
        let was = it.ask(&it.project, &["rev-parse", "--verify", "--quiet", "HEAD"]).await?;
        let was = if was.ok() { was.out.trim().to_string() } else { String::new() };
        let merged = match style {
            Style::Merge => into_project(it, &message, &item, &what).await?,
            Style::Squash => styled::squash(it, &message, &item, &what).await?,
            Style::Rebase if seen.is_some() => styled::rebase_seen(it, &item, &what).await?,
            Style::Rebase => styled::rebase(it, &item, &what).await?,
        };
        drop(turn);
        let said = match merged {
            Merged::Made(said) => {
                let mut made = came("merged", &said, "")?;
                made["was"] = json!(was);
                return Ok(made);
            }
            Merged::Stuck(said, why) => return came("stuck", &said, &why),
            Merged::Conflict(said) if !bring => return came("conflict", &said, ""),
            Merged::Conflict(said) => said,
        };
        if brought == AGAIN {
            let why = format!(
                "{branch} was brought up to date with the project's branch {AGAIN} times, and the project's \
                 branch had moved on again each time"
            );
            return came("conflict", &said, &why);
        }
        brought += 1;
        match bring_up(it).await? {
            Brought::Made => it.note(&format!("{branch} has the project's branch now; it is merged again")),
            Brought::Begun(files) => {
                let branch = it.branch();
                // What git could not mark is said as such: nothing in it says that it clashed.
                let at = it.project.join(it.place());
                let unmarked: Vec<String> =
                    super::clashed::unmarkable(it, &at).await?.iter().map(|one| one.named()).collect();
                let mut came = json!({ "came": "conflict", "said": said, "why": "", "files": files, "begun": true, "branch": branch });
                if !unmarked.is_empty() {
                    came["unmarked"] = json!(unmarked);
                }
                return Ok(came);
            }
            Brought::Not(why) => {
                let why = format!(
                    "it no longer merges, and the project's branch could not be merged into {branch} where it \
                     was worked: {why}"
                );
                return came("conflict", &said, &why);
            }
        }
    }
}

/// What is in the project's folder that a merge into its branch would go
/// over, said and why, where there is anything; a merge of the item's own
/// branch a stop cut off is called off first, as is a squash of it: of the
/// branch as it is, or of the commit `seen` that it has moved on from since.
async fn in_the_way(
    it: &Place,
    style: Style,
    branch: &str,
    seen: Option<&str>,
) -> Result<Option<(String, String)>, ActionError> {
    let project = &it.project;
    let under_way = ["rev-parse", "--verify", "--quiet", "MERGE_HEAD"];
    // A merge already under way in the project's folder is somebody
    // else's, and is not this one's to call off. But for one of this
    // item's own branch: nobody else merges that, so it is this merge,
    // cut off before it was committed. It is called off, and made again.
    let theirs = it.ask(project, &under_way).await?;
    if theirs.ok() {
        let own =
            it.ask(project, &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{branch}")]).await?;
        let cut_off = own.ok() && own.out.trim() == theirs.out.trim()
            || match seen {
                Some(seen) => it.only_brought_up(theirs.out.trim(), seen).await?,
                None => false,
            };
        if !cut_off || !it.ask(project, &["merge", "--abort"]).await?.ok() {
            let why = "a merge is already under way in the project's folder: finish it, or call it off with \
                       `git merge --abort`";
            return Ok(Some((String::new(), why.to_string())));
        }
        it.note(
            "a merge of this branch was cut off before it was committed; it was called off and is made again",
        );
    }
    if style == Style::Squash {
        // What git wrote for it names each commit it was of, the one seen among them.
        styled::cut_off_squash(it, seen.unwrap_or(branch)).await?;
    }
    // What somebody has put forward in the project's folder and not
    // committed is theirs, and git would refuse to merge over it. It is
    // said in words of our own, and is also what tells, after a merge
    // that failed, that whatever is then put forward is that merge's.
    if it.ask(project, &["diff", "--cached", "--quiet"]).await?.is(1) {
        let why = "changes are put forward in the project's folder and not committed (`git status` shows them): \
                   commit them, or take them back with `git restore --staged .`";
        return Ok(Some((String::new(), why.to_string())));
    }
    Ok(None)
}

/// The item's branch merged into the project's, as a commit of its own;
/// where it does not go in, the project's files and index are as they
/// were.
async fn into_project(it: &Place, message: &str, item: &str, branch: &str) -> Result<Merged, ActionError> {
    let beside = it.beside().await?;
    let merged = merged_in(it, beside.as_deref().unwrap_or(&it.project), message, item, branch).await?;
    it.brought_in(beside, merged).await
}

/// What [`into_project`] does in the checkout of the project's branch at
/// `project`.
async fn merged_in(
    it: &Place,
    project: &Path,
    message: &str,
    item: &str,
    branch: &str,
) -> Result<Merged, ActionError> {
    let under_way = ["rev-parse", "--verify", "--quiet", "MERGE_HEAD"];
    let mut waited = git::Waited::default();
    loop {
        let asked = ["merge", "--no-ff", "--no-edit", "-m", message, "-m", item, branch];
        let mut merged = it.ask_once(project, &asked).await?;
        if merged.ok() {
            return Ok(Merged::Made(merged.out));
        }
        // It stopped with the merge under way. Where that is on a conflict
        // (something is left unmerged) the two do not go together, and it
        // is called off for whoever worked the item to put right.
        let conflict = it.ask(project, &under_way).await?.ok()
            && !it.ask(project, &["ls-files", "--unmerged"]).await?.out.trim().is_empty();
        // Whatever stopped it, the project's files and its index are put
        // back as they were. Git writes the merged files and then makes the
        // commit, and may be refused between the two (a lock another git
        // took just then, a commit it cannot sign): left so, the next
        // merge here would be refused for changes nobody made.
        if it.ask(project, &under_way).await?.ok() {
            it.ask(project, &["merge", "--abort"]).await?;
        } else if it.ask(project, &["diff", "--cached", "--quiet"]).await?.is(1) {
            it.note("the merge that failed had changed the project's files: they are put back as they were");
            it.ask(project, &["reset", "--quiet", "--merge", "HEAD"]).await?;
        }
        if conflict {
            return Ok(Merged::Conflict(merged.out));
        }
        // Refused a lock that another git holds, it is made again when
        // that git has had a moment, for as long as such a lock is waited
        // for. Anything else in the way is a person's to put right.
        if let Some(lock) = git::lock_met(&merged.err) {
            if !waited.spent() {
                it.waits_for(&lock, &mut waited).await?;
                continue;
            }
            merged.err = format!("{}\n{}", merged.err, git::lock_kept(&lock));
        }
        return Ok(Merged::Stuck(merged.out.clone(), merged.words()));
    }
}

/// The project's branch, as its folder has it checked out now, merged
/// into the item's place: made, or left under way where files conflict.
async fn bring_up(it: &Place) -> Result<Brought, ActionError> {
    let (project, place, branch) = (&it.project, it.place(), it.branch());
    let at = project.join(&place);
    let head = it.does(project, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
    let named = it.ask(project, &["rev-parse", "--abbrev-ref", "HEAD"]).await?;
    let onto = match named.out.trim() {
        name if named.ok() && name != "HEAD" => name.to_string(),
        _ => head.clone(),
    };
    if let Err(why) = it.ready().await? {
        return Ok(Brought::Not(why));
    }
    let under_way = ["rev-parse", "--verify", "--quiet", "MERGE_HEAD"];
    let was = it.ask(&at, &under_way).await?;
    if was.ok() {
        let files = unmerged(it, &at).await?;
        if was.out.trim() == head && !files.is_empty() {
            it.note(&format!("the merge of {onto} into {branch} begun before is under way still"));
            return Ok(Brought::Begun(files));
        }
        it.note(
            "a merge under way in its place is not of the project's branch as it is now: it is begun again",
        );
        it.ask(&at, &["merge", "--abort"]).await?;
    }
    let left = it.does(&at, &["status", "--porcelain", "--untracked-files=no"]).await?;
    if !left.out.trim().is_empty() {
        return Ok(Brought::Not(format!("{place} holds changes that were never committed")));
    }
    let message = format!("Merge {onto} into {branch}");
    if it.joined_beside(&at).await? {
        return bring_up_beside(it, &at, &head, &message).await;
    }
    let mut waited = git::Waited::default();
    loop {
        let mut merged: Said = it.ask_once(&at, &["merge", "--no-edit", "-m", &message, &head]).await?;
        if merged.ok() {
            return Ok(Brought::Made);
        }
        let files = unmerged(it, &at).await?;
        let begun = it.ask(&at, &under_way).await?.ok();
        if begun && !files.is_empty() {
            it.note(&format!("{onto} is being merged into {branch}, and {} conflict", files.join(", ")));
            return Ok(Brought::Begun(files));
        }
        // Whatever else stopped it, the place is put back as it was.
        if begun {
            it.ask(&at, &["merge", "--abort"]).await?;
        } else {
            it.ask(&at, &["reset", "--quiet", "--merge", "HEAD"]).await?;
        }
        if let Some(lock) = git::lock_met(&merged.err) {
            if !waited.spent() {
                it.waits_for(&lock, &mut waited).await?;
                continue;
            }
            merged.err = format!("{}\n{}", merged.err, git::lock_kept(&lock));
        }
        return Ok(Brought::Not(merged.words().trim().to_string()));
    }
}

/// The same where it is not to be merged in the item's place (`inside`): made
/// in a checkout beside it, and the item's branch then moved on to it. One
/// that conflicts is called off: nobody works beside the place to put it
/// right, and to have it under way in the place git would have to merge
/// there. Nothing is changed, and what is needed is said for a person.
async fn bring_up_beside(it: &Place, at: &Path, head: &str, message: &str) -> Result<Brought, ActionError> {
    let _turn = it.turn().await?;
    let tip = it.does(at, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
    let beside = it.aside(&tip).await?;
    let made = match gathered::merge(it, &beside, head, message, None).await? {
        Ok(()) => Ok(it.does(&beside, &["rev-parse", "HEAD"]).await?.out.trim().to_string()),
        Err((_, why)) => Err(why),
    };
    it.no_aside().await?;
    let made = match made {
        Ok(made) => made,
        Err(why) if why.is_empty() => {
            let old = it.too_old_for(at).await?;
            return Ok(Brought::Not(format!(
                "the two conflict, and that is not left to be put right there: {old}"
            )));
        }
        Err(why) => return Ok(Brought::Not(why.trim().to_string())),
    };
    let moved = it.ask(at, &["merge", "--quiet", "--ff-only", &made]).await?;
    Ok(if moved.ok() { Brought::Made } else { Brought::Not(moved.words().trim().to_string()) })
}

impl Place {
    /// The item's place, where it was worked: one tidied away, or that git
    /// was cut off making, is made again on its branch. Or why it could not be.
    pub(super) async fn ready(&self) -> Result<Result<std::path::PathBuf, String>, ActionError> {
        let (project, place, branch) = (&self.project, self.place(), self.branch());
        let at = project.join(&place);
        if let Some(kept) = self.half_made(&place).await? {
            self.retake(&place, &kept).await?;
        }
        if !self.ask(&at, &["rev-parse", "--show-prefix"]).await?.ok() {
            let made = self.add_worktree(&place, crate::turns::Onto::Branch(&branch)).await?;
            if !made.ok() {
                return Ok(Err(format!("its place {place} could not be made again ({})", made.words())));
            }
        }
        self.unlocked(&at).await?;
        Ok(Ok(at))
    }
}

/// The files a merge under way in `at` has left unmerged.
async fn unmerged(it: &Place, at: &Path) -> Result<Vec<String>, ActionError> {
    let said = it.ask(at, &["diff", "--name-only", "--diff-filter=U"]).await?;
    Ok(said.out.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_string).collect())
}

/// Of a merge under way in `at`, what git marked as conflicting and is
/// left in what is put forward to be committed: why, naming the files,
/// and the lines git says it is at. Nothing where none is left.
pub(super) async fn marked(it: &Place, at: &Path) -> Result<Option<(String, String)>, ActionError> {
    let checked = it.ask(at, &["diff", "--cached", "--check"]).await?;
    let lines: Vec<&str> =
        checked.out.lines().filter(|line| line.ends_with("leftover conflict marker")).collect();
    let mut files: Vec<&str> = lines.iter().filter_map(|line| line.split(':').next()).collect();
    files.dedup();
    if files.is_empty() {
        return Ok(None);
    }
    let why = format!("what git marked as conflicting is left in {}", files.join(", "));
    let said = format!(
        "{why}: put it right, keeping what both sides meant, and leave no marker\n{}",
        lines.join("\n")
    );
    Ok(Some((why, said)))
}
