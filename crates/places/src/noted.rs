//! What a move of a repository's branches says of the pieces of work in it
//! (`crate::branches`): that an item's branch was made, the commits it had
//! since, and which commits the project's own branch had that name an item.
//!
//! An agent commits in its own turn with its own git, a person from a
//! terminal, a merge through any door: each moves a branch, which is the
//! one moment all of them have in common. What is read here is read once,
//! as a move is said, by whoever keeps it ([`crate::seen::follow`]); it is
//! never read again to say the same.
//!
//! Only git is asked, and nothing is known of what an item is: a branch is
//! an item's by how its place is called ([`crate::branched`]), and a commit
//! names whatever in its words ends in a dash and a number (`shop-12`);
//! whether there is such a thing is for whoever asked.

use std::collections::BTreeMap;
use std::path::Path;

use kernel::git::Commit;

use crate::branches::{Heads, Moved};
use crate::{BRANCHES, branched, seen};

/// The most commits said one by one of one move of an item's branch: those before them are counted.
pub const MOST: usize = 20;

/// The most commits of one move of the project's own branch that are read for what they name.
const READ: &str = "--max-count=500";

/// What each commit is read in, with its whole message: where it begins, then what [`Commit`] holds and the rest of its words.
const FORMAT: &str = "--format=%x01%H%x00%an%x00%ae%x00%at%x00%P%x00%s%x00%B";

/// What a move of a branch says of an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Noted {
    /// Its branch was made.
    Branched { item: String, branch: String },
    /// Its branch had these commits since, the oldest first, with how many more there were before them.
    Committed { item: String, branch: String, commits: Vec<Commit>, more: usize },
    /// The project's own branch had these commits since, the newest first, whose words name the item.
    Landed { item: String, branch: String, commits: Vec<Commit> },
}

/// What the moves `moved` say of the items of the repository in `dir`, `was` being where every branch was before them.
/// What git cannot say is left out: nothing here is worth failing for.
pub async fn noted(dir: &Path, moved: &[Moved], was: &Heads) -> Vec<Noted> {
    let mut said = Vec::new();
    let on = match seen::asked(dir, &["symbolic-ref", "--short", "--quiet", "HEAD"], &[]).await {
        Ok((true, name, _)) => name.trim().to_string(),
        _ => String::new(),
    };
    let mut called = match seen::asked(dir, &["config", "--local", "--get-regexp"], &[&named_keys()]).await {
        Ok((true, listed, _)) => renamed(&listed),
        _ => BTreeMap::new(),
    };
    // What is written down of an item now stands over what its settings once said.
    called.extend(seen::common(dir).await.iter().flat_map(|common| branched::all_written(common)));
    let names: BTreeMap<String, String> = called.into_iter().map(|(item, branch)| (branch, item)).collect();
    // The project's own branch is what its folder is on, but where somebody works on an item in the folder itself: then
    // it is the one a repository usually has.
    let usual = || ["main", "master"].into_iter().find(|name| was.contains_key(*name)).unwrap_or_default();
    let own = if item_of(&on, &names).is_some() { usual().to_string() } else { on };
    // What the project's own branch had before any of this is no work of an item's.
    let before = was.get(&own).map(|at| format!("^{at}"));
    // What the project's own branch went on by since, where another moved too: one cut from it meanwhile begins with
    // work that landed there, which is another item's.
    let went = match moved.iter().find(|one| one.branch == own && !one.to.is_empty()) {
        Some(one) if moved.len() > 1 => {
            let asked = ["rev-list", "--first-parent", READ, &one.to];
            listed(dir, &asked.into_iter().chain(before.as_deref()).collect::<Vec<_>>()).await
        }
        _ => Vec::new(),
    };
    for one in moved.iter().filter(|one| !one.to.is_empty() && one.branch != own) {
        let Some(item) = item_of(&one.branch, &names) else { continue };
        if one.from.is_empty() {
            said.push(Noted::Branched { item: item.clone(), branch: one.branch.clone() });
        }
        let mut asked: Vec<String> =
            ["log", "--no-merges", READ, FORMAT].map(str::to_string).into_iter().collect();
        // Work replayed onto something newer (a rebase) is the work that was said already.
        match one.from.as_str() {
            "" => asked.push(one.to.clone()),
            from => {
                asked.extend(["--right-only".into(), "--cherry-pick".into(), format!("{from}...{}", one.to)])
            }
        }
        asked.extend(before.clone());
        if let Some(at) = cut(dir, &one.to, &went, before.as_deref()).await {
            asked.push(format!("^{at}"));
        }
        let mut commits: Vec<Commit> =
            read(dir, &asked).await.into_iter().map(|(commit, _)| commit).collect();
        let more = commits.len().saturating_sub(MOST);
        commits.truncate(MOST);
        commits.reverse();
        if !commits.is_empty() {
            said.push(Noted::Committed { item, branch: one.branch.clone(), commits, more });
        }
    }
    for one in moved.iter().filter(|one| one.branch == own && !one.from.is_empty() && !one.to.is_empty()) {
        let asked = ["log", READ, FORMAT].map(str::to_string);
        let asked: Vec<String> = asked.into_iter().chain([format!("{}..{}", one.from, one.to)]).collect();
        let mut landed: Vec<(String, Vec<Commit>)> = Vec::new();
        for (commit, words) in read(dir, &asked).await {
            for item in named(&words) {
                match landed.iter_mut().find(|(has, _)| *has == item) {
                    Some((_, commits)) if commits.len() >= MOST => {}
                    Some((_, commits)) => commits.push(commit.clone()),
                    None => landed.push((item, vec![commit.clone()])),
                }
            }
        }
        // The first that landed is said first.
        said.extend(landed.into_iter().rev().map(|(item, commits)| Noted::Landed {
            item,
            branch: own.clone(),
            commits,
        }));
    }
    said
}

/// The commits of what the folder is on whose words name `item`, the newest first, at most [`MOST`]: for one whose
/// branch is gone, or that never had one. Nothing in a repository with no commit, or in no repository.
pub async fn naming(dir: &Path, item: &str) -> Vec<Commit> {
    if item.is_empty() || !seen::is_repository(dir) {
        return Vec::new();
    }
    let asked = ["log", "--max-count=100", "--fixed-strings", FORMAT, "--grep"].map(str::to_string);
    let asked: Vec<String> = asked.into_iter().chain([item.to_string()]).collect();
    let found =
        read(dir, &asked).await.into_iter().filter(|(_, words)| named(words).iter().any(|one| one == item));
    found.map(|(commit, _)| commit).take(MOST).collect()
}

/// Where the branch at `tip` was cut from the project's own, or last caught up with it, of the commits that one `went` on
/// by, the newest first. Where it went on to `tip` itself the branch has nothing of its own: cut there with no commit yet,
/// or taken in with no merge, and then nothing says whose each commit is.
async fn cut(dir: &Path, tip: &str, went: &[String], before: Option<&str>) -> Option<String> {
    if went.is_empty() {
        return None;
    }
    let has = listed(dir, &["rev-list", READ, tip].into_iter().chain(before).collect::<Vec<_>>()).await;
    went.iter().find(|at| has.contains(*at)).cloned()
}

/// The commits git lists by their names alone.
async fn listed(dir: &Path, asked: &[&str]) -> Vec<String> {
    match seen::asked(dir, asked, &["--"]).await {
        Ok((true, listed, _)) => listed.lines().map(|line| line.trim().to_string()).collect(),
        _ => Vec::new(),
    }
}

/// The commits git lists, each with its whole message.
async fn read(dir: &Path, asked: &[String]) -> Vec<(Commit, String)> {
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    match seen::asked(dir, &asked, &["--"]).await {
        Ok((true, listed, _)) => commits(&listed),
        _ => Vec::new(),
    }
}

/// What git listed in [`FORMAT`]: each commit, and its message.
pub fn commits(listed: &str) -> Vec<(Commit, String)> {
    let one = |said: &str| {
        let (head, words) = said.rsplit_once('\0')?;
        Some((kernel::git::commits(head).into_iter().next()?, words.trim().to_string()))
    };
    listed.split('\u{1}').filter(|said| !said.is_empty()).filter_map(one).collect()
}

/// What a commit's words name, each once, in the order they are said: every word of letters, digits, dashes and
/// underscores that ends in a dash and a number. Nothing of one that takes another back, which lands nothing.
pub fn named(words: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    if words.starts_with("Revert \"") {
        return all;
    }
    for word in words.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_') {
        let fits = word.rsplit_once('-').is_some_and(|(stem, number)| {
            stem.starts_with(|c: char| c.is_alphanumeric())
                && (1..=9).contains(&number.len())
                && number.bytes().all(|c| c.is_ascii_digit())
        });
        if fits && !all.iter().any(|one| one == word) {
            all.push(word.to_string());
        }
    }
    all
}

/// The settings of the repository that once said what an item's branch is called, as git is asked for them.
fn named_keys() -> String {
    format!("^{BRANCHES}\\..*\\.branch$")
}

/// The branch of each item whose is called otherwise than always, by the item, of what git lists of [`named_keys`].
fn renamed(listed: &str) -> BTreeMap<String, String> {
    let one = |line: &str| {
        let (key, branch) = line.split_once(' ')?;
        let item = key.strip_prefix(BRANCHES)?.strip_prefix('.')?.strip_suffix(".branch")?;
        Some((item.to_string(), branch.trim().to_string()))
    };
    listed.lines().filter_map(one).collect()
}

/// The item whose branch `branch` is.
fn item_of(branch: &str, names: &BTreeMap<String, String>) -> Option<String> {
    let usual = || branch.strip_prefix(BRANCHES)?.strip_prefix('/').map(str::to_string);
    names.get(branch).cloned().or_else(usual).filter(|item| !item.is_empty())
}
