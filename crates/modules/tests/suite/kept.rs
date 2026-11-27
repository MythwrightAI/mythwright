//! The factory's keeper of behaviours: each version a row written with
//! what is said of it, the current one asked by name, and all of it found
//! again by a keeper opened on the same journal, as after a restart.

use std::sync::Arc;

use behaviour::{Behaviours, Kind};
use journal::{EventQuery, Journal};
use kernel::{ManualClock, Principal};
use modules::{Kept, Loader};
use serde_json::json;

use crate::REVIEW_JS;

async fn journal() -> Journal {
    Journal::memory(Arc::new(ManualClock::new())).await.unwrap()
}

async fn said(journal: &Journal, topics: &str) -> Vec<serde_json::Value> {
    let query = EventQuery { topics: topics.into(), ..Default::default() };
    journal.read(query).await.unwrap().into_iter().map(|event| event.data).collect()
}

#[tokio::test]
async fn a_loaded_behaviour_is_kept_as_a_version_made_current_and_found_again_after_a_restart() {
    let journal = journal().await;
    let kept = Kept::open(journal.clone(), Arc::new(Loader::new())).await.unwrap();
    let who = Principal::system();
    let first = kept.load(Kind::Script, REVIEW_JS, &who).await.unwrap();
    assert!(first.new);
    assert_eq!(first.name, "review");
    let again = kept.load(Kind::Script, REVIEW_JS, &who).await.unwrap();
    assert!(!again.new, "the same text under its version is nothing new");
    let changed = REVIEW_JS.replace("\"good\"", "\"fine\"");
    let second = kept.load(Kind::Script, &changed, &who).await.unwrap();
    assert_ne!(second.version, first.version);

    let loaded = said(&journal, "behaviour.loaded").await;
    assert_eq!(loaded.len(), 2, "{loaded:?}");
    assert_eq!(loaded[0]["kind"], json!("script"));
    let current = said(&journal, "behaviour.current").await;
    assert_eq!(current.len(), 2);
    assert_eq!(current[1]["was"], json!(first.version));

    let versions = kept.versions("review").unwrap();
    assert_eq!(versions.len(), 2);
    assert_eq!(versions[1]["current"], json!(true));
    assert!(versions[0].get("source").is_none(), "a version is listed without its text");
    let asked = kept.ask("review", None, &crate::got("fine")).await.unwrap();
    assert_eq!(asked["answer"]["end"], json!("passed"), "the current one answers: {asked}");
    let asked = kept.ask("review", Some(&first.version), &crate::got("fine")).await.unwrap();
    assert_eq!(asked["answer"]["end"], json!("failed"), "a version named is that version: {asked}");

    kept.make_current("review", &first.version, &who).await.unwrap();
    let restarted = Kept::open(journal.clone(), Arc::new(Loader::new())).await.unwrap();
    assert_eq!(restarted.list()[0]["current"], json!(first.version));
    let found = restarted.find("review", None).unwrap();
    assert_eq!(found.meta().version, first.version);
    assert_eq!(restarted.find("review", Some(&second.version)).unwrap().meta().version, second.version);
    assert_eq!(restarted.source("review", Some(&second.version)).unwrap(), changed);
}

#[tokio::test]
async fn what_cannot_be_kept_is_refused_with_a_sentence_and_nothing_is_written() {
    let journal = journal().await;
    let kept = Kept::open(journal.clone(), Arc::new(Loader::new())).await.unwrap();
    let who = Principal::system();
    let versioned = REVIEW_JS.replace("name: \"review\",", "name: \"review\", version: \"7\",");
    kept.load(Kind::Script, &versioned, &who).await.unwrap();
    let other = versioned.replace("\"good\"", "\"fine\"");
    let refused = kept.load(Kind::Script, &other, &who).await.unwrap_err().to_string();
    assert!(refused.contains("`review` is kept at version 7 with another text"), "{refused}");
    let refused = kept.load(Kind::Script, "function next(", &who).await.unwrap_err().to_string();
    assert!(refused.contains("the behaviour was not loaded: it is not JavaScript"), "{refused}");
    let mine = REVIEW_JS.replace("name: \"review\",", "name: \"std/review\",");
    let refused = kept.load(Kind::Script, &mine, &who).await.unwrap_err().to_string();
    assert!(refused.contains("a name with one is the program's own (`std/…`)"), "{refused}");
    assert_eq!(said(&journal, "behaviour.loaded").await.len(), 1);

    let refused = kept.make_current("review", "8", &who).await.unwrap_err().to_string();
    assert!(refused.contains("`review` has no version 8 kept; it has 7"), "{refused}");
    let refused = kept.find("council", None).err().unwrap();
    assert!(refused.contains("no behaviour called `council` is kept here"), "{refused}");
    let asked = kept
        .ask(
            "review",
            None,
            &json!({ "done": [{ "key": "card", "do": "board.get", "status": "failed", "why": "gone" }] }),
        )
        .await
        .unwrap();
    assert!(asked["refused"].as_str().unwrap().contains("it would wait for ever"), "{asked}");
}
