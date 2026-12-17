//! What is landed is the commit that was tested, and no other (card 1563): `place.forward` handed a commit moves the
//! project's branch to that commit alone, and a train hands it the one its gates ran on.

use std::path::Path;

use serde_json::json;

use crate::Rig;
use crate::gathered::{asked, shop};
use crate::lanes::git;
use crate::merging::{cards, chain, holds, rig, stage, work};

fn at(dir: &Path, named: &str) -> String {
    git(dir, &["rev-parse", named]).trim().to_string()
}

/// One commit more in the train's own place, as anybody who may write in the project's folder can make it.
fn moved_on(dir: &Path) -> String {
    let place = dir.join(".lanes/train-1");
    git(
        &place,
        &[
            "-c",
            "user.name=Ada",
            "-c",
            "user.email=ada@example.com",
            "commit",
            "--quiet",
            "--allow-empty",
            "-m",
            "late",
        ],
    );
    at(&place, "HEAD")
}

/// `shop-1` gathered as `train-1` onto `onto`, made from `main` where it is not there: the commit that was gathered.
async fn gathered(rig: &Rig, onto: &str) -> String {
    let with = json!({ "item": "train-1", "items": ["shop-1"], "onto": onto, "start": "main" });
    let came = asked(rig, "place.gather", with).await;
    assert_eq!(came["came"], "gathered", "{came}");
    came["commit"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_branch_is_brought_forward_to_the_commit_that_was_tested_or_not_at_all() {
    // Each way there is to move one: made now, moved with nobody on it, and moved in the project's folder.
    for (onto, there) in [("made", false), ("release", true), ("main", true)] {
        let rig = Rig::new().await;
        let (dir, _) = shop(&rig, &[("shop-1", "one.md", "one")]).await;
        let was = at(&dir, "main");
        if onto == "release" {
            git(&dir, &["branch", "release", "main"]);
        }
        let tested = gathered(&rig, onto).await;
        assert_eq!(tested, at(&dir, "lane/train-1"));
        let late = moved_on(&dir);
        let forward = json!({ "item": "train-1", "onto": onto, "make": true, "commit": tested });
        let refused = asked(&rig, "place.forward", forward.clone()).await;
        assert_eq!(refused["came"], "stuck", "{onto}: {refused}");
        let why = refused["why"].as_str().unwrap();
        for said in ["lane/train-1 was at", "when it was tested and is at", "which nobody tested", onto] {
            assert!(why.contains(said), "{onto}: {why}");
        }
        let now = git(&dir, &["branch", "--list", onto, "--format=%(objectname)"]).trim().to_string();
        assert_eq!(now, if there { was.as_str() } else { "" }, "{onto} is where it was");

        // Back where it was tested, it is landed; asked again it says the same, wherever the branch has gone since.
        git(&dir.join(".lanes/train-1"), &["reset", "--quiet", "--hard", &tested]);
        for _ in 0..2 {
            let landed = asked(&rig, "place.forward", forward.clone()).await;
            assert_eq!(landed["came"], "forwarded", "{onto}: {landed}");
            assert_eq!(at(&dir, onto), tested);
            moved_on(&dir);
        }
        assert_ne!(at(&dir, onto), late);
    }
}

#[tokio::test]
async fn a_tested_commit_is_not_landed_where_its_place_has_something_else_checked_out_or_its_branch_is_gone()
{
    let rig = Rig::new().await;
    let (dir, _) = shop(&rig, &[("shop-1", "one.md", "one")]).await;
    let was = at(&dir, "main");
    let tested = gathered(&rig, "main").await;
    let forward = json!({ "item": "train-1", "onto": "main", "commit": tested });
    let place = dir.join(".lanes/train-1");
    // The branch is where it was, and what a command ran on there is not.
    git(&place, &["checkout", "--quiet", "--detach", "main"]);
    let refused = asked(&rig, "place.forward", forward.clone()).await;
    assert!(refused["why"].as_str().unwrap().contains(".lanes/train-1 was at"), "{refused}");
    git(&dir, &["branch", "--quiet", "-D", "lane/train-1"]);
    let refused = asked(&rig, "place.forward", forward).await;
    assert_eq!(refused["came"], "stuck", "{refused}");
    assert!(refused["why"].as_str().unwrap().contains("the branch it was on is gone"), "{refused}");
    assert_eq!(at(&dir, "main"), was);
}

/// A whole train whose branch has one commit more by the time its gates have passed: here the gates' own command makes
/// it, as a formatter that commits would. Nothing is landed, and each card is told why. (That one whose branch did not
/// move lands is `merging.rs`'s.)
#[tokio::test]
async fn a_train_whose_branch_moved_after_its_gates_lands_nothing_and_says_why() {
    let (rig, _) = rig().await;
    let late = "git -c user.name=Ada -c user.email=ada@example.com commit --quiet --allow-empty -m late";
    let train =
        json!({ "merges": "std/merge-train", "size": 2, "wait": "1h", "into": "release", "gates": late });
    let stages = json!([work("review"), stage("review", "done", train)]);
    let dir = chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    let main = at(&dir, "HEAD");
    let ids = cards(&rig, &["One", "Two"]).await;
    for id in &ids {
        let left = rig.event("train.left", |event| event.data["card"] == id.as_str()).await;
        let said = left.data["said"].as_str().unwrap();
        assert!(said.contains("when it was tested and is at"), "{said}");
    }
    assert_eq!(holds(&dir, "release"), Vec::<String>::new());
    assert_eq!(at(&dir, "HEAD"), main);
    assert_eq!(rig.count_of("train.landed").await, 0);
}
