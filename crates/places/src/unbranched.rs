//! Whether an item's place may be taken away without losing the name of
//! anything committed there.
//!
//! Git removes a clean worktree whatever it has checked out. Where that is
//! no branch (as an agent stopped part way through a rebase leaves it), a
//! commit made there is named by that worktree alone, and goes with it:
//! the commit is left named by no branch and no reflog. So a place is taken
//! away only where it is as the factory made it: listed among the
//! repository's worktrees, with the item's own branch checked out, at that
//! branch's tip. Anything else is kept, for a person, with why in a
//! sentence. Each action asks this again from its start, so one that a
//! restart cut off asks it again before it removes anything.

use std::path::Path;

use runner::ActionError;

use crate::Place;

impl Place {
    /// Why the item's place at `place` may not be taken away, in a
    /// sentence; nothing where it stands on the item's own branch, at its
    /// tip. Asked under the item's own turn, before anything is removed.
    pub(crate) async fn unbranched(&self, place: &str) -> Result<Option<String>, ActionError> {
        let branch = self.branch();
        // With the list held: another item's place being made or taken away
        // at the same moment is a worktree git cannot read, and the list
        // with it.
        let listed = self.worktrees().await?;
        if !listed.ok() {
            return Ok(Some(format!(
                "the repository's worktrees could not be listed to see what {place} has checked out ({}); a \
                 person looks at it",
                listed.why()
            )));
        }
        let here = [Some(self.project.clone()), kernel::whole::whole(&self.project).ok()];
        let ours = |at: &str| here.iter().flatten().any(|project| Path::new(at) == project.join(place));
        // Each worktree is a paragraph: where it is, its commit, then its
        // branch or that it has none.
        let Some(entry) = listed.out.split("\n\n").find(|entry| {
            entry.lines().next().and_then(|line| line.strip_prefix("worktree ")).is_some_and(ours)
        }) else {
            return Ok(Some(format!(
                "{place} is not among the repository's worktrees, so what it holds is not known to be anywhere \
                 else; a person looks at it"
            )));
        };
        let said = |key: &str| entry.lines().find_map(|line| line.strip_prefix(key)).map(str::trim);
        let tip = said("HEAD ").unwrap_or_default();
        let short = tip.get(..9).unwrap_or(tip);
        let checked_out = said("branch ");
        let wanted = format!("refs/heads/{branch}");
        match checked_out {
            None => {
                return Ok(Some(format!(
                    "{place} is on no branch, at {short}: a commit made there may be named by that place \
                     alone (as a rebase stopped part way leaves it), so it is left for a person, who keeps it on \
                     a branch or finishes what was begun there"
                )));
            }
            Some(other) if other != wanted => {
                let other = other.strip_prefix("refs/heads/").unwrap_or(other);
                return Ok(Some(format!(
                    "{place} has the branch {other} checked out and not {branch}, so it is left for a person"
                )));
            }
            Some(_) => {}
        }
        let known = self.ask(&self.project, &["rev-parse", "--verify", "--quiet", &wanted]).await?;
        if known.out.trim() != tip {
            return Ok(Some(format!(
                "{place} is at {short}, which is not where {branch} is, so it is left for a person"
            )));
        }
        Ok(None)
    }
}
