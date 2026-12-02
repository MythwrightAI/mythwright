//! What an item's branch is called. As it always was, `lane/<item>`; or
//! the name whoever made its place said (`branch` of `place.make`, which a
//! stage fills from its row's template, card 721). A name of its own is
//! written down in the repository's own settings as the place is made
//! (`git config --local lane.<item>.branch`), never committed, so that
//! everything asked of the item afterwards (keeping, sending, merging,
//! clearing) finds its branch whatever is said then: a template changed
//! while the item is worked names the branches of items begun after it.
//! What was always called so is written nowhere, and is found as it was.

use conductor::ActionError;
use kernel::Fields;

use super::{BRANCHES, Place, text};

/// The branch an item's place has where nobody said otherwise.
pub(super) fn usual(item: &str) -> String {
    format!("{BRANCHES}/{item}")
}

/// Where the name of an item's own branch is kept.
fn key(item: &str) -> String {
    format!("{BRANCHES}.{item}.branch")
}

impl Place {
    /// The branch `item` has: the one written down for it, else as always.
    pub(super) async fn named_branch(&self, item: &str) -> Result<String, ActionError> {
        let kept = self.ask(&self.project, &["config", "--local", "--get", &key(item)]).await?;
        Ok(match kept.out.trim() {
            name if kept.ok() && !name.is_empty() => name.to_string(),
            _ => usual(item),
        })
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
        if self.branch() != usual(&self.item) {
            let kept = self.listed(&["config", "--local", &key(&self.item), &self.branch()]).await?;
            if !kept.ok() {
                return Err(ActionError::new(kept.why()));
            }
        }
        Ok(())
    }

    /// Forgets the name written down for `item`'s branch, once it is gone.
    pub(super) async fn forget_name(&self, item: &str) -> Result<(), ActionError> {
        if self.named_branch(item).await? != usual(item) {
            self.listed(&["config", "--local", "--remove-section", &format!("{BRANCHES}.{item}")]).await?;
        }
        Ok(())
    }
}
