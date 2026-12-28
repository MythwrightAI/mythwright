//! What an item's merge follows up, as git has it: the work of other
//! items, merged before it into the project's own branch, that it reverts
//! or changes the files of again.
//!
//! Each merge `place.merge` makes ends in a line that says which item it
//! merged (a trailer, as git reads `Signed-off-by:`: [`ITEM`]), and so does
//! the one commit a squash makes, and the last of an item's commits a
//! rebase replays, with the commit they were replayed onto beside it
//! (`styled::ONTO`), which is where its work begins (card 721); so that
//! the item a commit came with is known long after its branch is gone. At
//! an item's merge what it brought is read back from git: each commit
//! that says it reverts another (`This reverts commit …`, as `git revert`
//! writes it) is taken back to the merge that brought that one in, and so
//! to its item; and each earlier merge within so many days that changed
//! any of the same files is an item whose files it changes again.
//!
//! Nothing is kept and nothing is changed: it is the same asked twice,
//! and asked again after the item's merge it finds that merge (the newest
//! that says the item) and answers what it answered.
//!
//! The item's merge is looked for first among what the branch has had
//! since a commit it was handed (`since`: where the branch was before the
//! item's work went in, as `place.merge` and `place.forward` answer it),
//! which is a few commits whatever the history; and only where it is not
//! there, through all of the branch's merges, newest first. Looked for
//! only so, it was read through every merge ever made at each merge (card
//! 509: 9 ms after 49 merges, 115 after 1,300, two seconds by the end of a
//! day of 30,000). A merge made by a
//! program from before this says no item, and nothing is said of it; nor
//! of what was put on the project's branch without a merge of an item's.
//! Nothing here knows what an item is or what any of this means.

use kernel::Fields;
use runner::{ActionError, ActionResult};
use serde_json::{Value, json};

use super::Place;

/// What the last line of a merge's commit is called, that says which item
/// it merged.
pub(super) const ITEM: &str = "Item";

/// How many of the merges within the days before an item's are looked
/// at, the newest first; and how many merges that may say the item are.
const LOOKED: &str = "1000";
const SAYING: &str = "20";

/// Days before an item's merge that an earlier one is looked at in, where
/// none are said.
const WITHIN: u64 = 14;

/// One item's work put into the project's own branch, by a merge, a
/// squash or a rebase: its (last) commit, when it was made, the item it
/// says it put in, what a rebase replayed it onto and the branch a squash
/// put in, and the files it changed against what the branch had before it.
pub(super) struct Merge {
    pub commit: String,
    at: i64,
    item: String,
    pub onto: String,
    pub squashed: String,
    /// Of a rebase of a commit somebody looked at: that commit, which the item's branch is left at.
    pub rebased: String,
    files: Vec<String>,
}

impl Merge {
    /// What the project's branch had before it: what it was replayed onto,
    /// or its first parent.
    pub fn before(&self) -> String {
        if self.onto.is_empty() { format!("{}^1", self.commit) } else { self.onto.clone() }
    }
}

/// The format a merge is read in: where it begins, its commit, its time,
/// its item, what it was replayed onto, and the branch it squashed or replayed.
fn format() -> String {
    let trailer = |key: &str| format!("%(trailers:key={key},valueonly,separator=%x2C)");
    format!(
        "--format=%x01%H%x00%ct%x00{}%x00{}%x00{}%x00{}",
        trailer(ITEM),
        trailer(super::styled::ONTO),
        trailer(super::styled::SQUASHED),
        trailer(super::styled::REBASED)
    )
}

/// The merges git listed in [`format`], with the files each changed.
fn merges(listed: &str) -> Vec<Merge> {
    let one = |read: &str| {
        let mut lines = read.lines();
        let mut head = lines.next()?.split('\0');
        let commit = head.next()?.trim().to_string();
        let at = head.next()?.trim().parse().ok()?;
        // One item: a merge that says two is taken as the first's.
        let mut first =
            || head.next().unwrap_or_default().split(',').next().unwrap_or_default().trim().to_string();
        let (item, onto, squashed, rebased) = (first(), first(), first(), first());
        let files = lines.map(str::trim).filter(|line| !line.is_empty()).map(str::to_string).collect();
        (!commit.is_empty()).then_some(Merge { commit, at, item, onto, squashed, rebased, files })
    };
    listed.split('\u{1}').filter_map(one).collect()
}

/// The commits that messages say they revert, as `git revert` writes it,
/// each once.
pub(super) fn reverted(messages: &str) -> Vec<String> {
    const SAYS: &str = "This reverts commit ";
    let mut all: Vec<String> = Vec::new();
    for (at, _) in messages.match_indices(SAYS) {
        let commit: String =
            messages[at + SAYS.len()..].chars().take_while(char::is_ascii_hexdigit).collect();
        if commit.len() >= 7 && !all.contains(&commit) {
            all.push(commit);
        }
    }
    all
}

/// The item whose merge brought `commit` into the project's own branch, as
/// far back as `before`: the commit itself where it is such a merge, and
/// else the first merge after it on that branch that has it.
async fn whose(it: &Place, commit: &str, before: &str) -> Result<Option<String>, ActionError> {
    let project = &it.project;
    let item =
        |listed: &str| merges(listed).into_iter().map(|merge| merge.item).find(|item| !item.is_empty());
    let itself = it.read(project, &["log", "--no-walk", &format(), commit, "--"]).await?;
    if itself.ok()
        && let Some(item) = item(&itself.out)
    {
        return Ok(Some(item));
    }
    let after = format!("{commit}..{before}");
    let brought = ["log", "--first-parent", "--ancestry-path", "--reverse", &format(), &after, "--"];
    let brought = it.read(project, &brought).await?;
    Ok(if brought.ok() { item(&brought.out) } else { None })
}

/// The newest merge on `onto` (the project's branch, `HEAD`) that says
/// the item, or squash or rebase: first among what `onto` has had since
/// `since`, where that is said, and else looked for through the whole of
/// it by its words, which may be in another's (`shop-1` in `shop-12`); and
/// then taken whole, with the files a rebase's commits changed together.
///
/// What `onto` has had since a commit is always the newest part of its
/// line of first parents (what is reachable from that commit is reachable
/// from each of its parents too), so the first there that says the item is
/// the newest on the whole line that does, whatever `since` is.
async fn newest(it: &Place, onto: &str, since: Option<&str>) -> Result<Option<Merge>, ActionError> {
    if let Some(since) = since {
        let after = format!("^{since}");
        let asked =
            ["log", "--first-parent", "-m", "--name-only", &format(), "-n", LOOKED, onto, &after, "--"];
        let found = it.read(&it.project, &asked).await?;
        let since_then = if found.ok() { merges(&found.out) } else { Vec::new() };
        if let Some(mut merge) = since_then.into_iter().find(|one| one.item == it.item) {
            replayed_files(it, &mut merge).await?;
            return Ok(Some(merge));
        }
        it.note(&format!(
            "{onto} has no merge of {} since {since}: it is looked for through all of it",
            it.item
        ));
    }
    let saying = format!("{ITEM}: {}", it.item);
    let asked = ["log", "--first-parent", "-m", "--name-only", &format(), "--fixed-strings"];
    let asked = [&asked[..], &["--grep", &saying, "-n", SAYING, onto, "--"]].concat();
    let found = it.read(&it.project, &asked).await?;
    let Some(mut merge) =
        merges(if found.ok() { &found.out } else { "" }).into_iter().find(|one| one.item == it.item)
    else {
        return Ok(None);
    };
    replayed_files(it, &mut merge).await?;
    Ok(Some(merge))
}

/// Of a rebase, the files all its commits changed, which its last alone does not say.
async fn replayed_files(it: &Place, merge: &mut Merge) -> Result<(), ActionError> {
    if !merge.onto.is_empty() {
        let changed =
            it.read(&it.project, &["diff", "--name-only", &merge.onto, &merge.commit, "--"]).await?;
        if changed.ok() {
            merge.files = changed
                .out
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_string)
                .collect();
        }
    }
    Ok(())
}

/// The newest merge, squash or rebase on the project's branch that says
/// the item, where there is one.
pub(super) async fn merge_of(it: &Place) -> Result<Option<Merge>, ActionError> {
    newest(it, "HEAD", None).await
}

/// A commit said by its id, as `since` is: nothing that git reads as an
/// option or a range.
fn a_commit(said: &str) -> bool {
    (4..=64).contains(&said.len()) && said.chars().all(|c| c.is_ascii_hexdigit())
}

/// What the item's merge follows up: the items whose work it reverts, and
/// those merged within `within` days before it whose files it changes
/// again. Nothing where the item has no merge that says it.
pub(super) async fn follows(it: &Place, args: &Fields) -> ActionResult {
    let within = args.get("within").and_then(Value::as_u64).unwrap_or(WITHIN);
    let none = || Ok(json!({ "merged": "", "reverts": [], "again": [] }));
    let project = &it.project;
    // A branch of its own an item was merged onto (`onto`), where one was:
    // the merge, and those before it, are that branch's.
    let onto = args.get("onto").and_then(Value::as_str).filter(|onto| !onto.trim().is_empty());
    let onto = match onto {
        Some(onto) if onto.starts_with('-') || onto.contains("..") => {
            return Err(ActionError::new(format!("`onto` is a branch, such as `train/c`: `{onto}` is not")));
        }
        Some(onto) => onto,
        None => "HEAD",
    };
    let since = args.get("since").and_then(Value::as_str).map(str::trim).filter(|since| !since.is_empty());
    if let Some(since) = since.filter(|since| !a_commit(since)) {
        return Err(ActionError::new(format!(
            "`since` is a commit, by its id, as `place.merge` answers `was`: `{since}` is not"
        )));
    }
    let Some(merged) = newest(it, onto, since).await? else { return none() };
    let before = merged.before();

    let brought =
        it.read(project, &["log", "--format=%B", &format!("{before}..{}", merged.commit), "--"]).await?;
    let mut reverts: Vec<String> = Vec::new();
    for commit in reverted(if brought.ok() { &brought.out } else { "" }) {
        if let Some(item) = whose(it, &commit, &before).await?
            && item != it.item
            && !reverts.contains(&item)
        {
            reverts.push(item);
        }
    }

    // Those merged within the days before it, as far back as git keeps
    // them in order: no more is read than that.
    let days = i64::try_from(within.saturating_mul(86_400)).unwrap_or(i64::MAX);
    let since = format!("--since=@{}", merged.at.saturating_sub(days).max(0));
    let asked = ["log", "--first-parent", "-m", "--name-only", &format(), &since, "-n", LOOKED];
    let earlier = it.read(project, &[&asked[..], &[before.as_str(), "--"]].concat()).await?;
    let mut again: Vec<String> = Vec::new();
    for mut one in merges(if earlier.ok() && within > 0 { &earlier.out } else { "" }) {
        replayed_files(it, &mut one).await?;
        let shares = one.files.iter().any(|file| merged.files.contains(file));
        if shares && !one.item.is_empty() && one.item != it.item && !again.contains(&one.item) {
            again.push(one.item);
        }
    }
    it.note(&format!(
        "{} reverts the work of {} items, and changes again the files of {}",
        merged.commit,
        reverts.len(),
        again.len()
    ));
    Ok(json!({ "merged": merged.commit, "reverts": reverts, "again": again }))
}
