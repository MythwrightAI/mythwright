//! What happened to a card's code, as lines of its history
//! (`api::coded`): its branch made, each commit on it, and where it landed,
//! each said once as the branch that says it moves, however it was moved;
//! nothing of a word that is no card's; what moved while the daemon was
//! away said as it is back; and a card whose branch is gone shown the
//! commits that name it.

use std::path::Path;

use places::branches::{Heads, Moved};
use places::noted::{Noted, commits, named, noted};
use serde_json::{Value, json};

use crate::Rig;
use crate::lanes::git;

/// Git, as somebody who is called `who`.
fn by(dir: &Path, who: &str, args: &[&str]) -> String {
    let (name, email) = (format!("user.name={who}"), format!("user.email={who}@example.com"));
    git(dir, &[&["-c", name.as_str(), "-c", email.as_str()], args].concat())
}

fn commit(dir: &Path, who: &str, file: &str, words: &str) -> String {
    std::fs::write(dir.join(file), words).unwrap();
    git(dir, &["add", file]);
    by(dir, who, &["commit", "--quiet", "-m", words]);
    git(dir, &["rev-parse", "HEAD"])
}

/// The lines of code in a card's history, once there are `count`.
async fn lines(rig: &Rig, card: &str, count: usize) -> Vec<Value> {
    crate::soon("the lines of a card's code", async {
        loop {
            let mark = rig.mark();
            let history = rig.read(&format!("/api/records/{card}/history")).await;
            let all = history["history"].as_array().unwrap().iter();
            let code: Vec<Value> = all
                .filter(|line| {
                    let topic = line["topic"].as_str().unwrap();
                    ["card.branched", "card.committed", "card.landed"].contains(&topic)
                })
                .cloned()
                .collect();
            assert!(code.len() <= count, "more than {count}: {code:?}");
            if code.len() == count {
                return code;
            }
            rig.event("collection.history", |event| event.seq > mark).await;
        }
    })
    .await
}

fn says(lines: &[Value]) -> Vec<&str> {
    lines.iter().map(|line| line["said"].as_str().unwrap()).collect()
}

/// Where the shop's branches are, once that is kept: what moves from then on is said.
async fn followed(rig: &Rig, commit: &str) {
    let journal = rig.node().app.journal.of(Some("shop"));
    crate::soon("the shop's branches to be followed", async {
        loop {
            let kept = journal
                .kv_get(places::branches::NAMESPACE, &places::branches::noted_key("shop"))
                .await
                .unwrap();
            if kept.is_some_and(|kept| kept["main"] == commit) {
                return;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
}

#[tokio::test]
async fn a_cards_branch_its_commits_and_where_they_landed_are_lines_of_its_history_each_once() {
    let mut rig = Rig::owned(Rig::with("api-coded", |_, _| {}).await).await;
    let dir = rig.dir.join("shop");
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "--quiet", "-b", "main", "."]);
    let first = commit(&dir, "ada", "README.md", "A shop");
    rig.send("/api/projects", json!({ "name": "Shop", "path": dir, "set_up": false })).await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    for title in ["Sell mugs", "Sell hats"] {
        rig.send("/api/board/shop/items", json!({ "title": title })).await;
    }
    followed(&rig, &first).await;

    // Somebody works on it by hand, on a branch called as a card's is.
    git(&dir, &["switch", "--quiet", "-c", "lane/shop-1"]);
    let made = lines(&rig, "shop-1", 1).await;
    assert_eq!(says(&made), ["its branch lane/shop-1 was made"]);
    let one = commit(&dir, "builder", "mugs.md", "Blue mugs");
    let two = commit(&dir, "builder", "mugs.md", "Red mugs too");
    let worked = lines(&rig, "shop-1", 3).await;
    let said = [
        format!("builder committed {}: Blue mugs", &one[..7]),
        format!("builder committed {}: Red mugs too", &two[..7]),
    ];
    assert_eq!(says(&worked[1..]), [said[0].as_str(), said[1].as_str()]);
    assert_eq!(worked[2]["data"]["commit"], two.as_str());
    assert_eq!(worked[2]["who"], "the factory", "by whom is what git says, and never whose act it was");

    // The same work replayed onto something newer is not said again.
    git(&dir, &["switch", "--quiet", "main"]);
    let other = commit(&dir, "ada", "hats.md", "Hats, which is shop-2 and no utf-8, nor shop-99");
    let hats = lines(&rig, "shop-2", 1).await;
    assert_eq!(says(&hats), [format!("it landed on main as {}", &other[..7])]);
    git(&dir, &["switch", "--quiet", "lane/shop-1"]);
    by(&dir, "builder", &["rebase", "--quiet", "main"]);
    let three = commit(&dir, "builder", "till.md", "A till (shop-1)");
    assert_eq!(
        says(&lines(&rig, "shop-1", 4).await)[3],
        format!("builder committed {}: A till (shop-1)", &three[..7])
    );

    // Merged by hand while the daemon is away, it is said as the daemon is back, once, with how many name it.
    rig.stop().await;
    git(&dir, &["switch", "--quiet", "main"]);
    by(&dir, "ada", &["merge", "--quiet", "--no-ff", "-m", "Merge shop-1: Sell mugs", "lane/shop-1"]);
    let merged = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["branch", "--quiet", "-D", "lane/shop-1"]);
    rig.start().await;
    let landed = lines(&rig, "shop-1", 5).await;
    assert_eq!(says(&landed)[4], format!("it landed on main as {}, the last of 2 commits", &merged[..7]));
    assert_eq!(landed[4]["data"]["commits"].as_array().unwrap().len(), 2);
    // Taken back, it lands nothing.
    by(&dir, "ada", &["revert", "--no-edit", "-m", "1", "HEAD"]);
    commit(&dir, "ada", "hats.md", "Green hats (shop-2)");
    lines(&rig, "shop-2", 2).await;
    lines(&rig, "shop-1", 5).await;

    // Its branch gone, its work is found by what names it; asked for alone.
    let shown = rig.read("/api/board/items/shop-1/diff?named=true").await;
    assert!(shown["worked"].is_null(), "{shown}");
    let subjects: Vec<&str> =
        shown["named"].as_array().unwrap().iter().map(|one| one["subject"].as_str().unwrap()).collect();
    assert_eq!(subjects, ["Merge shop-1: Sell mugs", "A till (shop-1)"]);
    assert!(rig.read("/api/board/items/shop-1/diff").await.get("named").is_none());
}

#[test]
fn a_commit_names_what_ends_in_a_dash_and_a_number_whole_and_once_and_one_that_takes_back_names_nothing() {
    assert_eq!(
        named("Mugs (shop-12), and lane/shop-12.\n\nItem: till-of-shop-3"),
        ["shop-12", "till-of-shop-3"]
    );
    assert_eq!(named("utf-8 x-1a -5 shop- shop-1234567890"), ["utf-8"]);
    assert!(named("Revert \"Mugs (shop-12)\"\n\nThis reverts commit abc.").is_empty());
}

#[test]
fn what_git_lists_is_read_with_each_commits_whole_message() {
    let listed =
        "\u{1}aa\0Ada\0ada@x\x0010\0bb\0Mugs\0Mugs\n\nItem: shop-1\n\u{1}bb\0Bo\0bo@x\x005\0\0Hats\0Hats\n";
    let read = commits(listed);
    assert_eq!(read.len(), 2);
    assert_eq!((read[0].0.commit.as_str(), read[0].0.at), ("aa", 10_000));
    assert_eq!(read[0].1, "Mugs\n\nItem: shop-1");
    assert_eq!((read[1].0.author.as_str(), read[1].1.as_str()), ("Bo", "Hats"));
}

#[tokio::test]
async fn a_branch_called_otherwise_is_its_items_and_one_of_no_item_says_nothing() {
    let rig = Rig::new().await;
    let dir = rig.dir.join("called");
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "--quiet", "-b", "main", "."]);
    let from = commit(&dir, "ada", "README.md", "A shop");
    git(&dir, &["config", "--local", "lane.shop-7.branch", "feature/mugs"]);
    git(&dir, &["switch", "--quiet", "-c", "feature/mugs"]);
    let to = commit(&dir, "bo", "mugs.md", "Mugs");
    let was = Heads::from([("main".to_string(), from.clone())]);
    let made = |branch: &str| Moved { branch: branch.into(), from: String::new(), to: to.clone() };
    // Also where the project's own folder is on it, which makes it no branch of the project's own.
    let said = noted(&dir, &[made("feature/mugs"), made("feature/other")], &was).await;
    assert_eq!(said[0], Noted::Branched { item: "shop-7".into(), branch: "feature/mugs".into() });
    let Noted::Committed { commits, more: 0, .. } = &said[1] else { panic!("{said:?}") };
    assert_eq!((said.len(), commits.len(), commits[0].subject.as_str()), (2, 1, "Mugs"));
}

/// Whether a line of a card's history says what happened to its code as its branches moved: a test that reads what the
/// fleet did of a card leaves those out, since they come as git is seen to move and in no order with the rest.
pub fn of_its_code(line: &str) -> bool {
    (line.starts_with("its branch ") && line.ends_with(" was made"))
        || line.contains(" committed ")
        || line.starts_with("it landed on ")
}

#[tokio::test]
async fn a_branch_cut_from_work_that_landed_while_the_daemon_was_away_has_its_own_commits_and_no_others() {
    let mut rig = Rig::owned(Rig::with("api-coded-cut", |_, _| {}).await).await;
    let dir = rig.dir.join("shop");
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "--quiet", "-b", "main", "."]);
    let first = commit(&dir, "ada", "README.md", "A shop");
    rig.send("/api/projects", json!({ "name": "Shop", "path": dir, "set_up": false })).await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    for title in ["Sell mugs", "Sell hats", "Sell caps"] {
        rig.send("/api/board/shop/items", json!({ "title": title })).await;
    }
    followed(&rig, &first).await;

    // The first is worked and merged, and the second is cut from what that made, worked and merged too;
    // the third is cut from both, and nothing is done on it yet.
    rig.stop().await;
    let mut kept = Vec::new();
    for (card, file, subject) in [("shop-1", "mugs.md", "Blue mugs"), ("shop-2", "hats.md", "Green hats")] {
        let branch = format!("lane/{card}");
        git(&dir, &["switch", "--quiet", "-c", &branch]);
        kept.push(commit(&dir, "builder", file, subject));
        git(&dir, &["switch", "--quiet", "main"]);
        by(&dir, "ada", &["merge", "--quiet", "--no-ff", "-m", &format!("Merge {card}"), &branch]);
    }
    git(&dir, &["branch", "--quiet", "lane/shop-3"]);
    rig.start().await;
    assert_eq!(says(&lines(&rig, "shop-3", 1).await), ["its branch lane/shop-3 was made"]);
    for (card, commit, subject) in [("shop-1", &kept[0], "Blue mugs"), ("shop-2", &kept[1], "Green hats")] {
        let all = lines(&rig, card, 3).await;
        assert_eq!(
            says(&all)[..2],
            [
                format!("its branch lane/{card} was made"),
                format!("builder committed {}: {subject}", &commit[..7])
            ],
            "{card}: {all:?}"
        );
    }
}
