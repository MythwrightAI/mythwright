//! What an item's merge follows up (`place.follows`), handed where the
//! branch was before the item's work went in (`since`, the `was` of
//! `place.merge`): the same answer as when it is looked for through the
//! branch's whole history, in every case there is, and on a branch of
//! two thousand merges, without reading through them.

use std::io::Write as _;
use std::path::Path;
use std::process::Stdio;
use std::time::Instant;

use serde_json::{Value, json};

use crate::Rig;
use crate::gathered::shop;
use crate::lanes::git;

/// How many merges of other items the branch has before these.
const MANY: usize = 2000;

/// `MANY` merges of other items put on `main` at once, each saying its
/// item and changing a file of its own (`git fast-import`, which writes
/// them in a moment), a minute apart and ending now.
fn many_merges(dir: &Path) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let mut stream = String::new();
    for k in 1..=MANY {
        let at = now - 60 * (MANY - k) as u64 - 60;
        let item = format!("old-{k}");
        let side = format!("{item}: its work\n");
        let message = format!("{item}: its work\n\nItem: {item}\n");
        let file = format!("old/{}.md", k % 50);
        let (side_mark, main_mark) = (2 * k, 2 * k + 1);
        // Main as the repository has it, for the first; then as this has made it.
        let main_was = if k == 1 { "refs/heads/main^0".to_string() } else { format!(":{}", main_mark - 2) };
        let change = format!("M 100644 inline {file}\ndata {}\n{item}\n\n", item.len() + 1);
        // The item's own commit, on a branch of its own cut from main.
        stream.push_str(&format!(
            "commit refs/heads/side\nmark :{side_mark}\ncommitter Ada <ada@example.com> {at} +0000\ndata {}\n{side}from {main_was}\n{change}",
            side.len(),
        ));
        // Its merge into main, main its first parent.
        let from = if k == 1 { "from refs/heads/main^0\n" } else { "" };
        stream.push_str(&format!(
            "commit refs/heads/main\nmark :{main_mark}\ncommitter Ada <ada@example.com> {at} +0000\ndata {}\n{message}{from}merge :{side_mark}\n{change}",
            message.len(),
        ));
    }
    // Through the suite's one place git is started (`lanes::asking`), so who commits is what the stream says.
    let mut import =
        crate::lanes::asking(dir).args(["fast-import", "--quiet"]).stdin(Stdio::piped()).spawn().unwrap();
    import.stdin.take().unwrap().write_all(stream.as_bytes()).unwrap();
    assert!(import.wait().unwrap().success());
    git(dir, &["branch", "-D", "side"]);
    git(dir, &["reset", "--quiet", "--hard", "main"]);
}

/// What one action came to (the run, with its step), and the git it
/// asked, a line each.
async fn asked(rig: &Rig, action: &str, with: Value) -> (Value, Vec<String>) {
    let source = format!(
        "blueprint: errand\npermissions: [shell]\nsteps:\n  go:\n    do: {action}\n    with: {with}\n"
    );
    let went = rig.send("/api/apply", json!({ "project": "shop", "source": source, "wait": true })).await;
    let run = went["run"].as_str().unwrap();
    let log = rig.read(&format!("/api/runs/{run}/steps/go/log")).await;
    let lines = log["lines"].as_array().cloned().unwrap_or_default();
    let gits = lines
        .iter()
        .filter_map(|line| line["text"].as_str())
        .filter(|text| text.starts_with("git "))
        .map(str::to_string)
        .collect();
    (went, gits)
}

/// What the one step of an action gave, which went as it should.
fn output(went: &Value) -> Value {
    let step = &went["finished"]["steps"][0];
    assert_eq!(step["status"], "ok", "{went}");
    step["output"].clone()
}

/// What `place.follows` answers for `item`, handed `since` or not, and
/// whether it looked through the branch's history for the item's merge.
async fn follows(rig: &Rig, item: &str, since: Option<&str>) -> (Value, bool) {
    let mut with = json!({ "item": item });
    if let Some(since) = since {
        with["since"] = json!(since);
    }
    let (went, gits) = asked(rig, "place.follows", with).await;
    let searched = gits.iter().any(|git| git.contains("--grep"));
    (output(&went), searched)
}

/// An item's branch cut from main with `file` saying `says`, merged as
/// `style`: where main was before it went in.
async fn merged(rig: &Rig, dir: &Path, item: &str, file: &str, says: &str, style: &str) -> String {
    let at = dir.join(".work");
    let branch = format!("lane/{item}");
    git(dir, &["worktree", "add", "--quiet", "-b", &branch, at.to_str().unwrap(), "main"]);
    std::fs::write(at.join(file), format!("{says}\n")).unwrap();
    git(&at, &["add", "-A"]);
    git(&at, &["commit", "--quiet", "-m", &format!("{item}: its work")]);
    git(dir, &["worktree", "remove", at.to_str().unwrap()]);
    let before = git(dir, &["rev-parse", "main"]).trim().to_string();
    let with = json!({ "item": item, "message": format!("{item}: its work"), "as": style });
    let (went, _) = asked(rig, "place.merge", with).await;
    let out = output(&went);
    assert_eq!(out["came"], "merged", "{out}");
    assert_eq!(out["was"], before.as_str(), "it says where main was before: {out}");
    before
}

#[tokio::test]
async fn an_items_merge_handed_where_the_branch_was_before_it_is_followed_up_as_it_is_found_through_all_of_it()
 {
    let rig = Rig::new().await;
    let (dir, _) = shop(&rig, &[]).await;
    many_merges(&dir);

    // Merged each way there is: the second changing again what the first
    // changed, and the fourth taking back the third's.
    let one = merged(&rig, &dir, "shop-1", "one.md", "one", "merge").await;
    let two = merged(&rig, &dir, "shop-2", "one.md", "one again", "squash").await;
    let three = merged(&rig, &dir, "shop-3", "three.md", "three", "rebase").await;
    let shop3 = git(&dir, &["log", "-1", "--format=%H", "--grep", "Item: shop-3", "main"]).trim().to_string();
    let at = dir.join(".work");
    git(&dir, &["worktree", "add", "--quiet", "-b", "lane/shop-4", at.to_str().unwrap(), "main"]);
    git(&at, &["revert", "--no-edit", &shop3]);
    git(&dir, &["worktree", "remove", at.to_str().unwrap()]);
    let four = git(&dir, &["rev-parse", "main"]).trim().to_string();
    let (went, _) = asked(&rig, "place.merge", json!({ "item": "shop-4", "message": "shop-4: undo" })).await;
    assert_eq!(output(&went)["was"], four.as_str(), "{went}");

    let cases = [("shop-1", &one), ("shop-2", &two), ("shop-3", &three), ("shop-4", &four)];
    for (item, was) in cases {
        let took = Instant::now();
        let (looked, searched) = follows(&rig, item, None).await;
        let unhanded = took.elapsed();
        assert!(searched, "{item}: unhanded, its merge is looked for through the branch");
        let took = Instant::now();
        let (handed, searched) = follows(&rig, item, Some(was)).await;
        println!("{item}: followed up in {:?} handed where main was, {unhanded:?} not", took.elapsed());
        assert_eq!(handed, looked, "{item}: the same answer handed or not");
        assert!(!searched, "{item}: handed, nothing is read through {MANY} merges");
    }
    let (two_follows, _) = follows(&rig, "shop-2", Some(&two)).await;
    assert_eq!(two_follows["again"], json!(["shop-1"]), "{two_follows}");
    let (four_follows, _) = follows(&rig, "shop-4", Some(&four)).await;
    assert_eq!(four_follows["reverts"], json!(["shop-3"]), "{four_follows}");
    assert_eq!(four_follows["again"], json!(["shop-3"]), "{four_follows}");

    // Handed where main was after its merge, the merge itself, or a commit
    // git does not have, it is looked for through all of it; handed one
    // main never had, among the newest of it. The same answer each time.
    let (looked, _) = follows(&rig, "shop-2", None).await;
    let merge = git(&dir, &["rev-parse", "main~2"]).trim().to_string();
    for since in [three.clone(), merge, "0".repeat(40)] {
        let (handed, searched) = follows(&rig, "shop-2", Some(&since)).await;
        assert_eq!((&handed, searched), (&looked, true), "since {since}");
    }
    let elsewhere = git(&dir, &["commit-tree", "-m", "nowhere", "main^{tree}"]).trim().to_string();
    for since in [elsewhere, one] {
        let (handed, searched) = follows(&rig, "shop-2", Some(&since)).await;
        assert_eq!((&handed, searched), (&looked, false), "since {since}");
    }

    // Something that is no commit's id is refused, and said why.
    let (went, _) = asked(&rig, "place.follows", json!({ "item": "shop-2", "since": "--all" })).await;
    assert_ne!(went["finished"]["status"], "ok", "{went}");
    assert!(went.to_string().contains("`since` is a commit"), "{went}");
}
