//! A comment's words removed after housekeeping took the events that said
//! them (`journal::Journal::prune_events`): a removal carries what it
//! erases (`topics::comments`, `served::removed`), so every run that kept
//! the words is cleared of them all the same, and so is whatever copied
//! what such a run said on; and once nothing is owed, nothing holds them.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;
use served::removed::{Removed, Stop};

use crate::Rig;
use crate::removedwords::{Said, answers, change, delete, files, gone, rig, said, seq};

/// Waits on what a comment set off, and holds it once it comes.
const HANDED: &str = r#"
blueprint: handed-it
permissions: [records]
on:
  start:
    event: test.start
    steps:
      waited: { do: wait, with: { event: record.commented } }
"#;

/// Hears what a run said on, and goes on once it is told to.
const WAITS_ON_IT: &str = r#"
blueprint: waits-on-what-was-heard
permissions: [records]
on:
  heard:
    event: test.heard
    steps:
      waited: { do: wait, with: { event: test.go } }
"#;

/// Takes every event housekeeping may take from every journal: all but
/// the newest of each.
async fn prune(rig: &Rig) {
    for journal in rig.node().app.journal.every() {
        journal.prune_events(journal.now_ms() + 1, 1).await.unwrap();
    }
    let every = journal::EventQuery { limit: 100_000, ..Default::default() };
    let left = rig.said(every).await;
    let commented = left.iter().filter(|event| event.topic == "record.commented").count();
    assert!(commented <= 1, "housekeeping took the comments' events: {commented} are left");
}

/// Says `body` on the card and waits for what it sets off to have said it
/// on twice (`HEARS`): its number.
async fn comment(it: &Said, body: &str) -> u64 {
    let mark = it.rig.mark();
    it.rig.send(&format!("/api/records/{}/comments", it.card), json!({ "body": body })).await;
    let heard = body.to_string();
    let again = move |event: &kernel::Event| {
        event.data["words"].as_str().is_some_and(|words| words.contains(heard.as_str()))
    };
    it.rig.event("test.again", move |event| event.seq > mark && again(event)).await;
    // Its line of the card's history is written as the journal is read after it (`studio::history`), so it is waited
    // for by its words: by their count, the comments before it were already enough.
    loop {
        let mark = it.rig.mark();
        let lines = said(&it.rig, &it.card, 1).await;
        if let Some(line) = lines.iter().rev().find(|line| line["data"]["body"] == body) {
            return seq(line);
        }
        it.rig.event("collection.history", move |event| event.seq > mark).await;
    }
}

/// The runs whose page shows `words`.
async fn runs_holding(rig: &Rig, words: &str) -> Vec<String> {
    let runs = rig.read("/api/runs?limit=500").await;
    let mut found = Vec::new();
    for run in runs["runs"].as_array().into_iter().flatten() {
        let id = run["id"].as_str().unwrap_or_default();
        if rig.read(&format!("/api/runs/{id}")).await.to_string().contains(words) {
            found.push(id.to_string());
        }
    }
    found
}

/// Waits for the removal of the comment said at `comment` to be owed no more.
async fn settled(rig: &Rig, comment: u64) {
    rig.event("comment.settled", move |event| event.data["comment"] == comment).await;
}

/// Stops the factory and finds `words` in none of its files.
async fn in_no_file(it: &mut Said, words: &[&str]) {
    it.rig.stop().await;
    for one in words {
        assert_eq!(files(&it.rig.dir, one), Vec::<PathBuf>::new(), "{one} is in no file once it is settled");
    }
}

#[tokio::test]
async fn a_comment_removed_after_its_events_were_pruned_is_cleared_from_every_run_that_kept_it_or_what_was_said_on()
 {
    let mut it = rig("api-erased-pruned", true).await;
    let applied =
        it.rig.send("/api/apply", json!({ "source": HANDED, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let mark = it.rig.mark();
    let (status, emitted) = it.rig.post("/api/emit/test.start", json!({})).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{emitted}");
    let waiting = it.rig.event("step.waiting", |event| event.seq > mark).await;
    let handed = waiting.source.run.clone().expect("a step that waits says its run");
    let mut ended = it.rig.follow_after(it.rig.mark(), "run.finished");
    // Begun by it, said on by that (`test.heard`), copied by a third, and handed it by a `wait`.
    let at = comment(&it, "PRUNEDQ said").await;
    tokio::time::timeout(Duration::from_secs(60), async {
        while ended.next().await.unwrap().source.run.as_deref() != Some(handed.as_str()) {}
    })
    .await
    .expect("the run handed the comment ends");
    let holding = runs_holding(&it.rig, "PRUNEDQ").await;
    assert!(holding.contains(&handed) && holding.len() >= 3, "{holding:?}");
    prune(&it.rig).await;

    let (status, deleted) = delete(&it.rig, &it.rig.token, &it.card, at, "").await;
    assert_eq!(status, reqwest::StatusCode::OK, "{deleted}");
    settled(&it.rig, at).await;
    assert_eq!(runs_holding(&it.rig, "PRUNEDQ").await, Vec::<String>::new());
    gone(&it, "PRUNEDQ").await;
    in_no_file(&mut it, &["PRUNEDQ"]).await;
}

#[tokio::test]
async fn a_comment_edited_and_then_removed_after_its_events_were_pruned_is_cleared_of_its_first_words_and_its_last()
 {
    let mut it = rig("api-erased-edited", true).await;
    let owner = it.rig.token.clone();
    let at = comment(&it, "EDITFIRSTQ said").await;
    let (status, edited) = change(&it.rig, &owner, &it.card, at, json!({ "body": "EDITLASTQ said" })).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{edited}");
    assert!(!runs_holding(&it.rig, "EDITFIRSTQ").await.is_empty(), "the runs keep its first words");
    prune(&it.rig).await;

    let body = json!({ "body": "nothing to see", "redact": true });
    let (status, redacted) = change(&it.rig, &owner, &it.card, at, body).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{redacted}");
    settled(&it.rig, at).await;
    for words in ["EDITFIRSTQ", "EDITLASTQ"] {
        gone(&it, words).await;
    }
    in_no_file(&mut it, &["EDITFIRSTQ", "EDITLASTQ"]).await;
}

#[tokio::test]
async fn a_comment_redacted_and_then_deleted_after_its_events_were_pruned_keeps_what_the_first_removal_found()
{
    let mut it = rig("api-erased-twice", false).await;
    let owner = it.rig.token.clone();
    let applied =
        it.rig.send("/api/apply", json!({ "source": WAITS_ON_IT, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let mark = it.rig.mark();
    let at = comment(&it, "TWICEQ said").await;
    it.rig.event("step.waiting", |event| event.seq > mark).await;
    prune(&it.rig).await;

    // The first removal finds the run under way only through the run that said the words on to it: it is left.
    let body = json!({ "body": "not that", "redact": true });
    let (status, redacted) = change(&it.rig, &owner, &it.card, at, body).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{redacted}");
    let app = &it.rig.node().app;
    let removed = Removed::of(&app.journal, &app.studio, &app.agents, &app.engine);
    let look = removed.look(false, &mut Stop::default()).await.unwrap();
    drop(removed);
    assert_eq!(runs_holding(&it.rig, "TWICEQ").await.len(), 1, "only the run under way holds it");
    let (status, deleted) = delete(&it.rig, &owner, &it.card, at, "").await;
    assert_eq!(status, reqwest::StatusCode::OK, "{deleted}");

    let mark = it.rig.mark();
    let (status, emitted) = it.rig.post("/api/emit/test.go", json!({})).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{emitted}");
    it.rig.event("run.finished", |event| event.seq > mark).await;
    it.rig.config.removes = true;
    it.rig.restart().await;
    settled(&it.rig, at).await;
    gone(&it, "TWICEQ").await;
    assert!(look.waiting, "the first look waited for the run under way");
    in_no_file(&mut it, &["TWICEQ"]).await;
}

/// Takes `erase` from every removal owed, as a program from before wrote one.
async fn as_before(rig: &Rig) {
    for journal in rig.node().app.journal.every() {
        journal
            .db()
            .call(|connection| {
                connection.execute(
                    "UPDATE kv SET value = json_remove(value, '$.erase') WHERE namespace = 'comments.owed'",
                    [],
                )
            })
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn a_removal_owed_from_before_removals_carried_their_words_still_clears_the_runs_that_copied_the_comment()
 {
    let mut it = rig("api-erased-before", false).await;
    let owner = it.rig.token.clone();
    let once = comment(&it, "BEFOREQ one").await;
    let twice = comment(&it, "BEFORETWOQ two").await;
    let (status, _) = delete(&it.rig, &owner, &it.card, once, "").await;
    assert_eq!(status, reqwest::StatusCode::OK);
    let (status, _) =
        change(&it.rig, &owner, &it.card, twice, json!({ "body": "other", "redact": true })).await;
    assert_eq!(status, reqwest::StatusCode::OK);
    as_before(&it.rig).await;
    prune(&it.rig).await;
    // Removed a second time by this program, over what a program from before owed.
    let (status, _) = delete(&it.rig, &owner, &it.card, twice, "").await;
    assert_eq!(status, reqwest::StatusCode::OK);

    it.rig.config.removes = true;
    it.rig.restart().await;
    for comment in [once, twice] {
        settled(&it.rig, comment).await;
    }
    for words in ["BEFOREQ", "BEFORETWOQ"] {
        gone(&it, words).await;
        assert_eq!(answers(&it, &owner, words).await, Vec::<String>::new(), "{words}");
    }
    in_no_file(&mut it, &["BEFOREQ", "BEFORETWOQ"]).await;
}

/// Every Rust file under `dir`.
fn sources(dir: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| entry.path());
    entries
        .flat_map(|path| match path.is_dir() {
            true => sources(&path),
            false => vec![path],
        })
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .collect()
}

/// Whether `text` names where removals are owed: by its word, or by the
/// name `topics::comments` gives it.
fn names_owed(text: &str) -> bool {
    if text.contains("comments.owed") || text.contains("comments::OWED") {
        return true;
    }
    text.match_indices("comments::{").any(|(at, _)| {
        let used = &text[at..];
        let used = &used[..used.find('}').unwrap_or(used.len())];
        used.split(|one: char| !one.is_alphanumeric() && one != '_').any(|word| word == "OWED")
    })
}

#[test]
fn only_what_removes_a_comments_words_reads_where_a_removal_keeps_them_and_a_copy_names_it() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let mut naming = Vec::new();
    for file in std::fs::read_dir(&crates).unwrap().flatten().flat_map(|one| sources(&one.path().join("src")))
    {
        if names_owed(&std::fs::read_to_string(&file).unwrap()) {
            naming.push(file.strip_prefix(&crates).unwrap().to_string_lossy().replace('\\', "/"));
        }
    }
    naming.sort();
    // Written by the one, read by the other, and kept whole by a copy of the factory, which reads nothing of it. A
    // change of a project's id names it for the project it says alone, and reads no words either.
    assert_eq!(
        naming,
        [
            "folders/src/renamed/kept.rs",
            "folders/src/studio_copy.rs",
            "served/src/removed.rs",
            "topics/src/comments.rs"
        ]
    );
}
