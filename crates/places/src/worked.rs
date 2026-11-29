//! What a piece of work changed on its own branch (`lane/<item>`), for
//! whoever is shown the item: the commits it has that the folder's branch
//! has not, git's summary of what they change, and, asked for, the change
//! itself. It only reads, and takes no turn, as the Git page does
//! ([`crate::seen`]).

use std::path::Path;

use kernel::Error;
use kernel::git::{self, Commit};
use serde::Serialize;

use crate::{BRANCHES, PATCH, bounded, seen};

/// What an item's branch has.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Worked {
    /// Its branch, by name (`lane/shop-4`).
    pub branch: String,
    /// Its commits that the folder's branch has not, newest first, at most fifty.
    pub commits: Vec<Commit>,
    /// What git says the work changes, file by file (`diff --stat`).
    pub stat: String,
    /// The change itself, where it was asked for: at most a megabyte, cut at a line.
    pub patch: String,
    /// Whether the change was longer than that.
    pub cut: bool,
}

/// What the item `item` changed in the repository `dir`, against what its
/// folder is on; nothing where it has no branch there, or `dir` is no
/// repository of its own. With `whole`, the change as well.
pub async fn worked(dir: &Path, item: &str, whole: bool) -> Result<Option<Worked>, Error> {
    if !seen::is_repository(dir) || item.is_empty() || item.starts_with('-') {
        return Ok(None);
    }
    let branch = format!("{BRANCHES}/{item}");
    let head = format!("refs/heads/{branch}");
    let (there, _, _) = seen::asked(dir, &["rev-parse", "--verify", "--quiet", &head], &[]).await?;
    if !there {
        return Ok(None);
    }
    let since = format!("HEAD..{head}");
    let commits = git::commits(&seen::answered(dir, git::COMMITS, &[&since]).await?);
    let against = format!("HEAD...{head}");
    let stat = seen::answered(dir, &["diff", "--stat", "--end-of-options"], &[&against]).await?;
    let (patch, cut) = match whole {
        true => bounded(seen::answered(dir, &["diff", "--end-of-options"], &[&against]).await?, PATCH),
        false => (String::new(), false),
    };
    Ok(Some(Worked { branch, commits, stat: stat.trim_end().to_string(), patch, cut }))
}
