//! A git filter of the person's that did not change a file of a card, as it
//! failed, as the agent's own git went on without it, or as nobody set it up:
//! the card says which file and filter, and what a person can do, and waits for
//! them. Its agent is not asked to put that right, since one way on is to have
//! no filter. And the factory's own application project, where a file that one
//! failed for is not committed either.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::Rig;
use crate::fleets::{add, card, given, shop};
use crate::lanes::{at_rest, git, history, move_card, moved};
use crate::rows::{pool_is_free, rig_whose_worker};
use crate::shaped::{application, beside, new_factory};

/// Fails, having read all it was handed, and says nothing.
const FAILS: &str = "cat > /dev/null; exit 1";

/// Has the filter do what it is there for.
const MENDED: &str = "sed s/changed/gone/";

/// What a worker does that changes a file, and says so.
const CHANGES: [&str; 6] = ["swallow", "append", "CHANGES.md", "changed", "say", "I changed a file."];

/// A shop whose `CHANGES.md` is for the filter `secrets`, of which nothing is set.
async fn filtered(rig: &Rig) -> PathBuf {
    let dir = shop(rig, json!({ "reviewers": 0 })).await;
    std::fs::write(dir.join(".gitattributes"), "CHANGES.md filter=secrets\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "--quiet", "-m", "What is filtered"]);
    dir
}

/// A card given to its agent, which was asked once and left it for a person,
/// each of `says` said on it: the card.
async fn left_for_a_person(rig: &Rig, says: &[&str]) -> String {
    let id = add(rig, "Add a cart", &[]).await;
    move_card(rig, &id, "ready", None).await;
    let of_the_card = id.clone();
    let unkept = rig.event("card.unkept", move |event| event.data["card"] == of_the_card.as_str()).await;
    let why = unkept.data["why"].as_str().unwrap();
    for says in ["`CHANGES.md`", "`secrets`"].iter().chain(says) {
        assert!(why.contains(says), "{says}: {why}");
    }
    let left = rig
        .event("channel.message", |event| {
            event.data["body"].as_str().unwrap_or_default().contains("could not be committed")
        })
        .await;
    let body = left.data["body"].as_str().unwrap();
    assert!(body.contains(why) && body.ends_with("It is left in doing for a person."), "{body}");
    at_rest(rig, left.seq).await;

    // The card says it, it stands where it was worked, and its agent was asked once.
    let line = format!("what was changed could not be committed: {why}");
    assert!(history(rig, &id, &line).await.contains(&line));
    assert_eq!(card(rig, &id).await["status"], "doing");
    pool_is_free(rig).await;
    assert_eq!(given(rig, "shop-worker-1").await.len(), 1);
    id
}

/// Given out again by a person, the card goes on, and no commit of its branch
/// has the file as it was.
async fn goes_on(rig: &Rig, dir: &Path, id: &str) {
    let now = rig.mark();
    move_card(rig, id, "ready", None).await;
    moved(rig, id, "review", now).await;
    let branch = format!("lane/{id}");
    assert_eq!(git(dir, &["show", &format!("{branch}:CHANGES.md")]), "gone\ngone");
    assert_eq!(git(dir, &["log", &branch, "--format=%s", "-S", "changed", "--", "CHANGES.md"]), "");
}

#[tokio::test]
async fn a_card_with_a_file_its_filter_fails_for_waits_for_a_person_and_goes_on_once_that_is_mended() {
    let (rig, _at) = rig_whose_worker(&CHANGES).await;
    let dir = filtered(&rig).await;
    git(&dir, &["config", "filter.secrets.clean", FAILS]);
    let main = git(&dir, &["rev-parse", "HEAD"]);
    let ways =
        ["Nothing was committed", "Mend the filter", "`.gitattributes`", "filter.secrets.required false"];
    let id = left_for_a_person(&rig, &ways).await;
    assert_eq!(git(&dir, &["rev-parse", &format!("lane/{id}")]), main, "nothing of it was committed");
    git(&dir, &["config", "filter.secrets.clean", MENDED]);
    goes_on(&rig, &dir, &id).await;
}

#[tokio::test]
async fn a_card_with_a_file_whose_filter_nobody_set_up_waits_for_a_person_and_goes_on_once_that_is_done() {
    let (rig, _at) = rig_whose_worker(&CHANGES).await;
    let dir = filtered(&rig).await;
    let main = git(&dir, &["rev-parse", "HEAD"]);
    let ways =
        ["no command for it", "Set the filter up", "`.gitattributes`", "filter.secrets.required false"];
    let id = left_for_a_person(&rig, &ways).await;
    assert_eq!(git(&dir, &["rev-parse", &format!("lane/{id}")]), main, "nothing of it was committed");
    git(&dir, &["config", "filter.secrets.clean", MENDED]);
    goes_on(&rig, &dir, &id).await;
}

/// The agent commits its work itself, and its git does not get to the filter until `there` is in the card's folder.
#[tokio::test]
async fn a_card_whose_agent_committed_a_file_without_its_filter_waits_until_that_commit_is_written_again() {
    let reached = format!("filter.secrets.clean=test -e there && {MENDED}");
    let adds = ["run", "(", "git", "-c", &reached, "add", "-A", ")"];
    let commits = ["run", "(", "git", "commit", "--quiet", "-m", "By the agent", ")"];
    let does = [&CHANGES[..4], &adds[..], &commits[..], &CHANGES[4..]].concat();
    let (rig, _at) = rig_whose_worker(&does).await;
    let dir = filtered(&rig).await;
    // The factory's git gets to it.
    git(&dir, &["config", "filter.secrets.clean", MENDED]);
    let id =
        left_for_a_person(&rig, &["history", "`git add --renormalize .`", "begin the branch anew"]).await;

    let lane = dir.join(".lanes").join(&id);
    assert_eq!(git(&lane, &["show", "HEAD:CHANGES.md"]), "changed", "the factory rewrote nothing");
    git(&lane, &["add", "--renormalize", "."]);
    git(&lane, &["commit", "--quiet", "--amend", "--no-edit"]);
    std::fs::write(lane.join("there"), "").unwrap();
    goes_on(&rig, &dir, &id).await;
}

/// A part of the application project as a program from before shipped it, and
/// the daemon started again, which writes it as it ships now.
async fn upgraded(rig: &mut Rig, beside: &Path, part: &Path, was: &str) {
    let now = rig.mark();
    rig.stop().await;
    for at in [beside, part] {
        std::fs::write(at, was).unwrap();
    }
    rig.start().await;
    rig.event("part.updated", move |event| event.seq > now).await;
}

#[tokio::test]
async fn a_part_of_the_factorys_own_that_a_filter_fails_for_is_not_committed_as_it_is() {
    const PART: &str = "prompts/lane-round/new.md";
    let mut rig = new_factory().await;
    let (application, folder) = application(&rig).await;
    let (beside, part) = (beside(&rig, &application).join(PART), folder.join(PART));
    let ships = std::fs::read_to_string(&part).unwrap();
    let was = format!("Old words.\n{ships}");
    // The part is as it was in the last commit of the folder.
    git(&folder, &["init", "--quiet", "."]);
    crate::lanes::committer(&folder);
    std::fs::write(&part, &was).unwrap();
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "--quiet", "-m", "As it was"]);
    let tip = git(&folder, &["rev-parse", "HEAD"]);
    std::fs::create_dir_all(folder.join(".git/info")).unwrap();
    std::fs::write(folder.join(".git/info/attributes"), format!("{PART} filter=secrets\n")).unwrap();

    git(&folder, &["config", "filter.secrets.clean", FAILS]);
    for nth in ["first", "second"] {
        upgraded(&mut rig, &beside, &part, &was).await;
        assert_eq!(std::fs::read_to_string(&part).unwrap(), ships, "it is written, the {nth} time");
        assert_eq!(git(&folder, &["rev-parse", "HEAD"]), tip, "it was committed the {nth} time");
        assert_eq!(git(&folder, &["diff", "--cached", "--name-only"]), "", "put forward the {nth} time");
    }

    git(&folder, &["config", "filter.secrets.clean", "sed 's/^Please take/Kindly take/'"]);
    upgraded(&mut rig, &beside, &part, &was).await;
    assert_eq!(git(&folder, &["rev-parse", "HEAD~1"]), tip);
    let kept = git(&folder, &["show", &format!("HEAD:{PART}")]);
    assert!(kept.starts_with("Kindly take this card."), "{kept}");
}
