//! A card passed and sent back from a terminal by the commit that was
//! looked at (`--seen`): `board diff` says it with the command that passes
//! exactly that, and both commands are refused, with both commits, once
//! the card's branch has moved on.

use std::path::Path;

use crate::{Rig, asking};

fn git(dir: &Path, args: &[&str]) -> String {
    let ran = asking(dir).args(args).output().unwrap();
    assert!(ran.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&ran.stderr));
    String::from_utf8_lossy(&ran.stdout).trim().to_string()
}

/// `file` committed on the card's branch, with the project's own checked out again after: the commit.
fn worked(dir: &Path, file: &str) -> String {
    git(dir, &["checkout", "--quiet", "lane/shop-1"]);
    std::fs::write(dir.join(file), "changed\n").unwrap();
    git(dir, &["add", file]);
    git(dir, &["commit", "--quiet", "-m", file]);
    let made = git(dir, &["rev-parse", "HEAD"]);
    git(dir, &["checkout", "--quiet", "main"]);
    made
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_card_is_passed_or_sent_back_from_the_terminal_only_at_the_commit_that_was_looked_at() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let dir = rig.project("shop");
    git(&dir, &["init", "--quiet", "-b", "main", "."]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    git(&dir, &["commit", "--quiet", "--allow-empty", "-m", "first"]);
    git(&dir, &["branch", "lane/shop-1"]);
    rig.run(&["apply", "std/board", "--project", "shop"]).await.ok();
    // Nobody to look at what is worked: a person passes it, which merges it.
    let stages = r#"stages=[{"title":"work","column":"ready","does":"work","role":"worker","pass":"review"},{"title":"review","column":"review","does":"review","role":"reviewer","pass":"done","fail":"doing","merge":true}]"#;
    let fleet = ["apply", "std/fleet", "--project", "shop", "--param", "project=shop"];
    rig.run(&[&fleet[..], &["--param", "agents=[]", "--param", stages]].concat()).await.ok();
    rig.run(&["board", "add", "shop", "Add a cart"]).await.ok();
    rig.run(&["board", "move", "shop-1", "review"]).await.ok();

    let seen = worked(&dir, "cart.md");
    let diff = rig.run(&["board", "diff", "shop-1"]).await.ok();
    let passes = |commit: &str| format!("`{} board approve shop-1 --seen {commit}`", brand::CLI);
    assert!(diff.contains(&format!("read at {seen}")) && diff.contains(&passes(&seen)), "{diff}");

    let later = worked(&dir, "later.md");
    let approve = ["board", "approve", "shop-1", "--seen", &seen];
    let back = ["board", "move", "shop-1", "doing", "--note", "It is wrong.", "--seen", &seen];
    for asked in [&approve[..], &back[..]] {
        let refused = rig.run(asked).await;
        assert!(
            refused.code != 0 && refused.err.contains(&seen[..10]) && refused.err.contains(&later[..10]),
            "{asked:?}: {} {}",
            refused.out,
            refused.err
        );
    }
    let history = rig.run(&["board", "history", "shop-1"]).await.ok();
    assert!(!history.contains("approved it") && !history.contains("It is wrong."), "{history}");
    assert!(!dir.join("cart.md").exists() && !dir.join("later.md").exists());

    // Looked at again, it is passed as it is now, and merged.
    let diff = rig.run(&["board", "diff", "shop-1"]).await.ok();
    assert!(diff.contains(&passes(&later)), "{diff}");
    let approved = rig.run(&["board", "approve", "shop-1", "--seen", &later]).await.ok();
    assert!(approved.starts_with("shop-1 is approved, and went to done"), "{approved}");
    crate::fleets::event(&rig, "card.merged", |event| event.data["card"] == "shop-1").await;
    assert!(dir.join("cart.md").exists() && dir.join("later.md").exists());
    // Passed, it waits for nobody.
    let again = rig.run(&["board", "approve", "shop-1"]).await;
    assert!(again.code != 0 && again.err.contains("it is in done"), "{} {}", again.out, again.err);
}
