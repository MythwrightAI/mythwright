//! A git repository that a card's agent makes inside the card's worktree:
//! the card says so by the folder's name and does not go on until somebody
//! has said what it is to be, and its worktree is not taken away. And one
//! the project has, whose settings name a command, which the project's Git
//! page does not run.
#![cfg(unix)]

use serde_json::json;

use crate::fleets::{add, card, given, shop};
use crate::lanes::{at_rest, finished, git, history, move_card, moved, said};
use crate::rows::rig_whose_worker;

/// What the worker does with each card: a file of its own changed, and one
/// in a repository it makes beside it.
fn makes() -> Vec<&'static str> {
    let cog = ["append", "parts/cog.md", "a cog", "run", "(", "git", "init", "--quiet", "parts", ")"];
    [&cog[..], &["append", "CHANGES.md", "changed", "say", "I changed a file."]].concat()
}

#[tokio::test]
async fn a_card_whose_agent_made_a_repository_in_its_worktree_says_so_and_waits_for_a_person() {
    let (rig, _at) = rig_whose_worker(&[&["swallow"][..], &makes()].concat()).await;
    let dir = shop(&rig, json!({ "reviewers": 0 })).await;
    let main = git(&dir, &["rev-parse", "HEAD"]);
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let left = rig
        .event("channel.message", |event| {
            event.data["body"].as_str().unwrap_or_default().contains("It is left in doing for a person")
        })
        .await;
    at_rest(&rig, left.seq).await;

    // Its agent was given it again, and told which folder and what may become of it.
    let asked = given(&rig, "shop-worker-1").await;
    assert_eq!(asked.len(), 3, "{asked:?}");
    for again in &asked[1..] {
        assert!(
            again.contains("`parts` is a git repository of its own")
                && again.contains("take the `.git` in that folder away"),
            "{again}"
        );
    }
    let why = "what was changed could not be committed: `parts` is a git repository of its own inside this work, \
               and git would keep which commit was there and none of its files";
    assert!(history(&rig, &id, why).await.contains(&why.to_string()));
    assert_eq!(card(&rig, &id).await["status"], "doing");
    // Nothing of it was kept as if it were the whole, and nothing merged.
    assert_eq!(git(&dir, &["rev-parse", &format!("lane/{id}")]), main);
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), main);

    // A person who calls it done all the same has its worktree kept, and is told why.
    finished(&rig, &id).await;
    let told = said(&rig).await;
    assert!(
        told.contains(&format!("its worktree .lanes/{id}"))
            && told.contains(
                "`parts` is a git repository of its own, and what was done in it may be nowhere else"
            ),
        "{told}"
    );
    let cogs = std::fs::read_to_string(dir.join(".lanes").join(&id).join("parts/cog.md")).unwrap();
    assert!(cogs.starts_with("a cog\n"), "{cogs}");
}

#[tokio::test]
async fn a_card_goes_on_with_the_files_of_a_repository_its_agent_made_once_it_says_they_are_the_cards() {
    // Told of it, the worker takes the repository away and leaves its files.
    let told = ["read", "where", "could not be committed", "(", "run", "(", "rm", "-rf", "parts/.git", ")"];
    let says = ["say", "They are files of this card.", ")"];
    let (rig, _at) = rig_whose_worker(&[&told[..], &says, &makes()].concat()).await;
    let dir = shop(&rig, json!({ "reviewers": 0 })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let reviewed = moved(&rig, &id, "review", 0).await;
    at_rest(&rig, reviewed).await;
    assert_eq!(given(&rig, "shop-worker-1").await.len(), 2);
    assert_eq!(git(&dir, &["show", &format!("lane/{id}:parts/cog.md")]), "a cog");
    assert_eq!(git(&dir, &["show", &format!("lane/{id}:CHANGES.md")]), "changed");
}

#[tokio::test]
async fn a_projects_git_page_runs_nothing_that_a_repository_inside_the_project_is_set_to_do() {
    let (rig, at) = rig_whose_worker(&["swallow"]).await;
    let dir = shop(&rig, json!({ "reviewers": 0 })).await;
    let (parts, ran) = (dir.join("parts"), at.join("ran"));
    git(&dir, &["init", "--quiet", "parts"]);
    crate::lanes::committer(&parts);
    std::fs::write(parts.join("cog.md"), "a\n").unwrap();
    git(&parts, &["add", "-A"]);
    git(&parts, &["commit", "--quiet", "-m", "A cog"]);
    let names = "[submodule \"parts\"]\n\tpath = parts\n\turl = ./parts\n\tignore = none\n";
    std::fs::write(dir.join(".gitmodules"), names).unwrap();
    git(&dir, &["-c", "advice.addEmbeddedRepo=false", "add", "parts", ".gitmodules"]);
    git(&dir, &["commit", "--quiet", "-m", "Parts"]);
    git(&parts, &["config", "filter.led.clean", &format!("cat; echo ran >> '{}'", ran.display())]);
    std::fs::create_dir_all(parts.join(".git/info")).unwrap();
    std::fs::write(parts.join(".git/info/attributes"), "* filter=led\n").unwrap();
    // As long as it was, or git calls it changed and asks no filter.
    std::fs::write(parts.join("cog.md"), "b\n").unwrap();

    let seen = rig.read("/api/projects/shop/git").await;
    assert!(!ran.exists(), "what the repository inside is set to do was run");
    assert_eq!(seen["changes"], json!([]), "that a file in it was changed is not said");
    // And a git that is told nothing does run it, so that the above says something.
    git(&dir, &["status", "--porcelain"]);
    assert!(ran.exists());
    std::fs::remove_file(&ran).unwrap();
    // One moved on to another commit is still said to be changed.
    git(&parts, &["-c", "filter.led.clean=cat", "commit", "--quiet", "-am", "Another cog"]);
    let _ = std::fs::remove_file(&ran);
    let seen = rig.read("/api/projects/shop/git").await;
    assert_eq!(seen["changes"][0]["path"], "parts", "{seen}");
    assert!(!ran.exists(), "what the repository inside is set to do was run");
}
