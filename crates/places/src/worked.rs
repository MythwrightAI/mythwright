//! What a piece of work changed on its own branch (`lane/<item>`, or as
//! its place was made, `crate::branched`), for
//! whoever is shown the item: the commits it has that the folder's branch
//! has not, git's summary of what they change, and, asked for, the change
//! itself. It only reads, and takes no turn, as the Git page does
//! ([`crate::seen`]).

use std::path::Path;

use kernel::Error;
use kernel::git::{self, Commit};
use serde::Serialize;

use crate::{PATCH, bounded, branched, seen};

/// What an item's branch has.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Worked {
    /// Its branch, by name (`lane/shop-4`).
    pub branch: String,
    /// What the folder is on, by name (`main`), which the rest is said against; nothing where it is on no branch.
    pub onto: Option<String>,
    /// The commit its branch was at as all of this was read, by its whole id: what somebody shown it looked at.
    pub head: String,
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
/// repository of its own. With `whole`, the change as well. Where the
/// branch is, is asked once, and the rest is asked of that commit by its
/// id: one made meanwhile is in none of it.
pub async fn worked(dir: &Path, item: &str, whole: bool) -> Result<Option<Worked>, Error> {
    let Some((branch, head)) = branch_of(dir, item).await? else { return Ok(None) };
    let since = format!("HEAD..{head}");
    let commits = git::commits(&seen::answered(dir, git::COMMITS, &[&since]).await?);
    let against = format!("HEAD...{head}");
    let stat = seen::answered(dir, &["diff", "--stat", "--end-of-options"], &[&against]).await?;
    let (patch, cut) = match whole {
        true => bounded(seen::answered(dir, &["diff", "--end-of-options"], &[&against]).await?, PATCH),
        false => (String::new(), false),
    };
    let (named, onto, _) = seen::asked(dir, &["symbolic-ref", "--short", "--quiet", "HEAD"], &[]).await?;
    let onto = Some(onto.trim().to_string()).filter(|onto| named && !onto.is_empty());
    Ok(Some(Worked { branch, onto, head, commits, stat: stat.trim_end().to_string(), patch, cut }))
}

/// The commit the item's branch is at now, by its whole id, where it has a branch in `dir`.
pub async fn tip(dir: &Path, item: &str) -> Result<Option<String>, Error> {
    Ok(branch_of(dir, item).await?.map(|(_, tip)| tip))
}

/// The item's branch, by its name, and the commit it is at, by its whole id, where it has one in `dir`.
async fn branch_of(dir: &Path, item: &str) -> Result<Option<(String, String)>, Error> {
    if !seen::is_repository(dir) || item.is_empty() || item.starts_with('-') {
        return Ok(None);
    }
    // Called as its place was made where that was not as always (`branched`).
    let branch = match seen::common(dir).await.and_then(|common| branched::written(&common, item)) {
        Some(name) => name,
        None => {
            let key = branched::key(item);
            let (named, kept, _) = seen::asked(dir, &["config", "--local", "--get"], &[&key]).await?;
            match kept.trim() {
                name if named && !name.is_empty() => name.to_string(),
                _ => branched::usual(item),
            }
        }
    };
    let head = format!("refs/heads/{branch}^{{commit}}");
    let (there, tip, _) = seen::asked(dir, &["rev-parse", "--verify", "--quiet", &head], &[]).await?;
    Ok(there.then(|| (branch, tip.trim().to_string())))
}

/// The file at `path` as it stands at the tip of the item's branch (card 983): what a card's review draws rendered,
/// read at most a megabyte, cut at a line. Nothing where the item has no branch, or the branch no such file. A path is
/// of the repository, as git names it in a change: never one that leaves it or begins as a flag does.
pub async fn file_at(dir: &Path, item: &str, path: &str) -> Result<Option<(String, bool)>, Error> {
    let fits = !path.is_empty()
        && !path.starts_with(['/', '-'])
        && !path.split('/').any(|part| part.is_empty() || part == "." || part == "..");
    if !fits {
        return Err(Error::invalid(format!(
            "`{path}` is no file of the repository: say it as the change names it"
        )));
    }
    let Some((_, head)) = branch_of(dir, item).await? else { return Ok(None) };
    let (there, text, _) =
        seen::asked(dir, &["show", "--end-of-options"], &[&format!("{head}:{path}")]).await?;
    Ok(there.then(|| bounded(text, PATCH)))
}
