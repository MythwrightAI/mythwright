//! An item's work put into the project's branch as somebody looked at it
//! (`seen` of `place.merge` and `place.gather`): that one commit, and
//! nothing its branch was given after it, however late.
//!
//! What goes in is said to git by the commit's id and never by the branch's
//! name, and where the branch is is read in the repository's own turn, right
//! before. A branch that has moved on is answered as `later`, with which
//! commits came after, and nothing is merged: whoever looked looks again.
//!
//! One thing may have come after. Where the work no longer merges, the
//! project's branch is merged into the item's (`merged::bring_up`), and the
//! branch is then at that merge, which has nothing of the item's but the
//! commit seen. It is known by what it is and not by who says so, for a stop
//! may fall right after it: a merge of something the project's branch has,
//! whose files are what git makes of the two when it merges them again. That
//! is made beside the item's place, in a checkout of its own
//! ([`Place::aside`]), so one that somebody put anything else into is not
//! taken for it.
//!
//! Asked again after a stop, what went in already is found by the item's
//! last merge, which has the commit it put in as its second parent or says
//! it in its last lines (`Squashed:`, `Rebased:`), and is answered as merged
//! though the branch has moved on since.

use std::path::PathBuf;

use kernel::Fields;
use kernel::looked::{self, SEEN};
use runner::{ActionError, ActionResult};
use serde_json::{Value, json};

use super::styled::Style;
use super::{Place, UNDER, checkout, follows};

/// How many merges of the project's branch, one on another, are followed back to the commit seen.
const BACK: usize = 12;
/// How many of the commits that came after are named; the rest are counted.
const NAMED: usize = 5;

/// What the commit seen comes to as it is about to go in.
pub(super) enum Goes {
    /// This commit goes in: the one seen, or it with the project's branch merged into it.
    In(String),
    /// It went in already: where the project's branch was before it, and what came after it and did not.
    Already { was: String, after: Vec<(String, String)> },
    /// The branch has moved on, or is gone: nothing is merged, and this is answered.
    Later(Value),
}

/// The commit an action is told was looked at, where it is told one.
pub(super) fn seen_of(args: &Fields) -> Result<Option<String>, ActionError> {
    // Handed on as a param that was not said, it is an empty text.
    let said = args.get(SEEN).filter(|said| said.as_str() != Some(""));
    looked::named(said).map_err(|err| ActionError::new(err.message))
}

impl Place {
    /// The commit `branch` is at, where there is such a branch.
    pub(super) async fn tip_of(&self, branch: &str) -> Result<Option<String>, ActionError> {
        let head = format!("refs/heads/{branch}^{{commit}}");
        let tip = self.ask(&self.project, &["rev-parse", "--verify", "--quiet", &head]).await?;
        Ok(tip.ok().then(|| tip.out.trim().to_string()))
    }

    /// What of the item's goes in where `seen` was looked at: asked in the repository's turn, right before it does.
    pub(super) async fn goes(&self, style: Style, branch: &str, seen: &str) -> Result<Goes, ActionError> {
        let tip = self.tip_of(branch).await?;
        let stands = match &tip {
            Some(tip) => self.only_brought_up(tip, seen).await?,
            None => false,
        };
        if let Some(tip) = tip.as_ref().filter(|_| stands) {
            // A rebase leaves the item's branch as it was, so only its own last commit says that it went in.
            if style == Style::Rebase
                && let Some(was) = self.went_in(seen).await?
            {
                return Ok(Goes::Already { was, after: Vec::new() });
            }
            return Ok(Goes::In(tip.clone()));
        }
        let after = match &tip {
            Some(tip) => self.after(seen, tip).await?,
            None => Vec::new(),
        };
        if let Some(was) = self.went_in(seen).await? {
            return Ok(Goes::Already { was, after });
        }
        // Everything there is, what came after included, is in the project's branch by some other way.
        if self.holds("HEAD", seen).await? && after.is_empty() {
            let was = self.does(&self.project, &["rev-parse", "HEAD"]).await?.out.trim().to_string();
            return Ok(Goes::Already { was, after });
        }
        Ok(Goes::Later(self.later(branch, seen, tip.as_deref()).await?))
    }

    /// Nothing merged, the item's branch being elsewhere than at `seen`: what is answered.
    pub(super) async fn later(&self, branch: &str, seen: &str, tip: Option<&str>) -> ActionResult {
        let after = match tip {
            Some(tip) => self.after(seen, tip).await?,
            None => Vec::new(),
        };
        let named: Vec<String> =
            after.iter().take(NAMED).map(|(id, says)| format!("{} {says}", looked::short(id))).collect();
        let more = match after.len().saturating_sub(NAMED) {
            0 => String::new(),
            more => format!(", and {more} more"),
        };
        let came = match after.len() {
            1 => format!("one commit came after it: {}", named.join(", ")),
            many => format!("{many} commits came after it: {}{more}", named.join(", ")),
        };
        let why = match tip {
            None => format!("{branch} is no longer there"),
            Some(tip) if after.is_empty() => {
                format!("{branch} was moved to {}, which does not have it", looked::short(tip))
            }
            Some(tip) if !self.holds(tip, seen).await? => {
                format!("{branch} was written anew and no longer has it; {came}")
            }
            Some(_) => came,
        };
        self.note(&format!("{} was looked at, and nothing is merged: {why}", looked::short(seen)));
        let after: Vec<Value> =
            after.iter().map(|(id, says)| json!({ "commit": id, "subject": says })).collect();
        Ok(json!({
            "came": "later", "said": "", "why": why, "files": [], "begun": false, "branch": branch,
            SEEN: seen, "tip": tip.unwrap_or_default(), "after": after,
        }))
    }

    /// The commits `tip` has that neither `seen` nor the project's branch has, newest first: each by its id, with
    /// its first line.
    async fn after(&self, seen: &str, tip: &str) -> Result<Vec<(String, String)>, ActionError> {
        let not = format!("^{seen}");
        let listed =
            self.read(&self.project, &["log", "--format=%H%x00%s", tip, &not, "^HEAD", "--"]).await?;
        let one = |line: &str| line.split_once('\0').map(|(id, says)| (id.to_string(), says.to_string()));
        Ok(if listed.ok() { listed.out.lines().filter_map(one).collect() } else { Vec::new() })
    }

    /// Whether `commit` has `other` in its history, or is it.
    async fn holds(&self, commit: &str, other: &str) -> Result<bool, ActionError> {
        Ok(self.ask(&self.project, &["merge-base", "--is-ancestor", other, commit]).await?.ok())
    }

    /// Where the project's branch was before the item's last merge, squash or rebase, where that put `seen` in.
    async fn went_in(&self, seen: &str) -> Result<Option<String>, ActionError> {
        let Some(merge) = follows::merge_of(self).await? else { return Ok(None) };
        let put = match [&merge.squashed, &merge.rebased].into_iter().find(|put| !put.is_empty()) {
            Some(put) => put.clone(),
            None => {
                let second = format!("{}^2", merge.commit);
                let second = self.ask(&self.project, &["rev-parse", "--verify", "--quiet", &second]).await?;
                if !second.ok() {
                    return Ok(None);
                }
                second.out.trim().to_string()
            }
        };
        if !self.only_brought_up(&put, seen).await? {
            return Ok(None);
        }
        // Taken back since, it is not there any more.
        let (says, since) =
            (format!("This reverts commit {}", merge.commit), format!("{}..HEAD", merge.commit));
        let back = ["log", "-1", "--format=%H", "--fixed-strings", "--grep", &says, &since, "--"];
        if !self.ask(&self.project, &back).await?.out.trim().is_empty() {
            return Ok(None);
        }
        let before = self.does(&self.project, &["rev-parse", &merge.before()]).await?;
        Ok(Some(before.out.trim().to_string()))
    }

    /// Whether `commit` is `seen`, or that with nothing but the project's branch merged into it.
    pub(super) async fn only_brought_up(&self, commit: &str, seen: &str) -> Result<bool, ActionError> {
        // Followed back first, which costs a read each, and merged again only once it is known to lead there.
        let (mut at, mut merges) = (commit.to_string(), Vec::new());
        while at != seen {
            if merges.len() == BACK {
                return Ok(false);
            }
            let read = self.ask(&self.project, &["log", "-1", "--format=%P", &at, "--"]).await?;
            let parents: Vec<&str> = read.out.split_whitespace().collect();
            let [first, second] = parents[..] else { return Ok(false) };
            if !read.ok() || !self.holds("HEAD", second).await? {
                return Ok(false);
            }
            merges.push((at.clone(), first.to_string(), second.to_string()));
            at = first.to_string();
        }
        for (merge, first, second) in &merges {
            if !self.merges_to(first, second, merge).await? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether git, merging `second` into `first` again, comes to the files `merge` has.
    async fn merges_to(&self, first: &str, second: &str, merge: &str) -> Result<bool, ActionError> {
        let at = self.aside(first).await?;
        let made = self.ask(&at, &["merge", "--quiet", "--no-edit", "-m", "Merged again", second]).await?;
        let same = made.ok() && {
            let again = self.does(&at, &["rev-parse", "HEAD^{tree}"]).await?;
            let there = self.does(&self.project, &["rev-parse", &format!("{merge}^{{tree}}")]).await?;
            again.out.trim() == there.out.trim()
        };
        self.no_aside().await?;
        Ok(same)
    }

    /// Where a commit of the item's is checked out by itself, from the top of the project: beside its place, for
    /// what is worked out here while whoever works the item may be at work there.
    fn aside_at(&self) -> String {
        format!("{UNDER}/{}--{SEEN}", self.item)
    }

    /// `commit` checked out there, on no branch, in place of whatever a stop left. Asked in the item's own turn and
    /// the repository's.
    pub(super) async fn aside(&self, commit: &str) -> Result<PathBuf, ActionError> {
        self.ignored().await;
        checkout::detached(self, &self.aside_at(), commit).await
    }

    /// And taken away again: what was made there is nobody's work.
    pub(super) async fn no_aside(&self) -> Result<(), ActionError> {
        let at = self.aside_at();
        if !self.listed(&["worktree", "remove", "--force", &at]).await?.ok() {
            let _ = tokio::fs::remove_dir_all(self.project.join(&at)).await;
            self.listed(&["worktree", "prune"]).await?;
        }
        Ok(())
    }
}
