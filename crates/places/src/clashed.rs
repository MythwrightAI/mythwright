//! A clash git cannot mark: in a file it does not merge line by line (a
//! picture, or what `.gitattributes` says is not to be merged so), or in
//! one a side took away. Git leaves such a file as the item's branch had
//! it, with nothing in it to say that it clashed, so a file nobody touched
//! looks put right. Each one is found by what git left unmerged before
//! anything is put forward, and is settled only where it was changed from
//! what the item's branch had: still as that, which it is to be is not
//! said, and the work is not kept. Where the item's branch is to stay, a
//! person says so with git itself (`git add` the file), which leaves it
//! merged.

use std::collections::BTreeMap;
use std::path::Path;

use runner::ActionError;

use super::Place;

/// A file a merge under way left unmerged that git could not mark.
pub(super) struct Unmarked {
    pub path: String,
    /// One side took it away.
    pub removed: bool,
}

impl Unmarked {
    /// As whoever works it is told it.
    pub fn named(&self) -> String {
        match self.removed {
            true => format!("{} (one side took it away)", self.path),
            false => self.path.clone(),
        }
    }
}

/// The files a merge under way in `at` left unmerged that git wrote no
/// marks into, in the order git lists them.
pub(super) async fn unmarkable(it: &Place, at: &Path) -> Result<Vec<Unmarked>, ActionError> {
    // `-z` puts every entry on one line of what is kept, however many there are.
    let listed = it.ask(at, &["ls-files", "-u", "-z"]).await?;
    let mut stages: BTreeMap<String, BTreeMap<u8, String>> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    for entry in listed.out.split('\0').filter(|entry| !entry.is_empty()) {
        let Some((head, path)) = entry.split_once('\t') else { continue };
        let mut fields = head.split_whitespace();
        let (_, blob, stage) = (fields.next(), fields.next(), fields.next());
        let (Some(blob), Some(Ok(stage))) = (blob, stage.map(str::parse::<u8>)) else { continue };
        if !stages.contains_key(path) {
            order.push(path.to_string());
        }
        stages.entry(path.to_string()).or_default().insert(stage, blob.to_string());
    }
    let mut found = Vec::new();
    for path in order {
        let of = &stages[&path];
        let (Some(ours), Some(theirs)) = (of.get(&2), of.get(&3)) else {
            found.push(Unmarked { path, removed: true });
            continue;
        };
        if not_merged_by_line(it, at, &path, ours, theirs).await? {
            found.push(Unmarked { path, removed: false });
        }
    }
    Ok(found)
}

/// Whether git merges `path` other than line by line: as `.gitattributes`
/// says (`-merge`, `binary`, `merge=binary`), or as what either side holds
/// is no text to it.
async fn not_merged_by_line(
    it: &Place,
    at: &Path,
    path: &str,
    ours: &str,
    theirs: &str,
) -> Result<bool, ActionError> {
    let attr = it.ask(at, &["check-attr", "merge", "--", path]).await?;
    let said = attr.out.rsplit(": ").next().unwrap_or_default().trim();
    if said == "unset" || said == "binary" {
        return Ok(true);
    }
    // Two blobs compared by count: git says `-` for each count of what it takes for no text.
    let counted = it.ask(at, &["diff", "--numstat", ours, theirs]).await?;
    Ok(counted.out.lines().any(|line| line.starts_with("-\t-\t")))
}

/// Of `unmarked`, those still as the item's branch had them in `at`: which
/// each is to be is not said.
pub(super) async fn unsettled(
    it: &Place,
    at: &Path,
    unmarked: &[Unmarked],
) -> Result<Vec<String>, ActionError> {
    let mut left = Vec::new();
    for one in unmarked {
        let stage = |side: u8| format!(":{side}:{}", one.path);
        let ours = it.ask(at, &["rev-parse", "--verify", "--quiet", &stage(2)]).await?;
        let ours = ours.ok().then(|| ours.out.trim().to_string());
        let theirs = it.ask(at, &["rev-parse", "--verify", "--quiet", &stage(3)]).await?;
        let theirs = theirs.ok().then(|| theirs.out.trim().to_string());
        // What git left in the file as the merge stopped: the item's branch's, or the other's where that took it away.
        let left_by_git = ours.or(theirs);
        let now = match at.join(&one.path).is_file() {
            true => Some(it.does(at, &["hash-object", "--", &one.path]).await?.out.trim().to_string()),
            false => None,
        };
        if left_by_git == now {
            left.push(one.named());
        }
    }
    Ok(left)
}

/// Why the work is not kept while `left` is unsettled, and what whoever
/// works it is told.
pub(super) fn refused(left: &[String]) -> (String, String) {
    let files = left.join(", ");
    let why = format!(
        "{files} clashed with the project's branch and cannot be marked, and is still as git left it: which it is \
         to be is not said"
    );
    let said = format!(
        "{why}. Write each as it is to be (the project's is `git show MERGE_HEAD:<file>`, this branch's `git show \
         HEAD:<file>`), or take it away where that is what is to be; where it is to stay as it is, leave it, and a \
         person says so"
    );
    (why, said)
}
