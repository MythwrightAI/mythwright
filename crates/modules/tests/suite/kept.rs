//! The factory's keeper of behaviours: each version a row written with
//! what is said of it, the current one asked by name, and all of it found
//! again by a keeper opened on the same journal, as after a restart.

use std::sync::Arc;

use behaviour::{Behaviours, Kind, Loads};
use journal::{EventQuery, Journal};
use kernel::{ManualClock, Principal};
use modules::{Kept, Loader, Loading};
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

    let loaded = said(&journal, "blueprint.loaded").await;
    assert_eq!(loaded.len(), 2, "{loaded:?}");
    assert_eq!(loaded[0]["kind"], json!("script"));
    let current = said(&journal, "blueprint.current").await;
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
    assert!(refused.contains("the blueprint was not loaded: it is not JavaScript"), "{refused}");
    let mine = REVIEW_JS.replace("name: \"review\",", "name: \"std/review\",");
    let refused = kept.load(Kind::Script, &mine, &who).await.unwrap_err().to_string();
    assert!(refused.contains("`std/review` is no blueprint that ships here"), "{refused}");
    assert_eq!(said(&journal, "blueprint.loaded").await.len(), 1);

    let refused = kept.make_current("review", "8", &who).await.unwrap_err().to_string();
    assert!(refused.contains("`review` has no version 8 kept; it has 7"), "{refused}");
    let refused = kept.find("council", None).err().unwrap();
    assert!(refused.contains("no blueprint called `council` is kept here"), "{refused}");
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

/// What ships, as the keeper is told it: one behaviour, `std/review` at
/// version 12, the review that is the suite's own under that name.
fn ships() -> Arc<dyn Behaviours> {
    let shipped = REVIEW_JS.replace("name: \"review\",", "name: \"std/review\", version: \"12\",");
    let mut all = behaviour::Shipped::new();
    all.add(modules::Loader::new().load(Kind::Script, &shipped).unwrap());
    Arc::new(all)
}

/// No words handed beside a text.
static NO_WORDS: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();

fn loading<'a>(source: &'a str, who: &'a Principal, project: Option<&'a str>) -> Loading<'a> {
    Loading { kind: Kind::Script, source, by: who, project, name: None, vouch: &|_| Ok(()), words: &NO_WORDS }
}

#[tokio::test]
async fn a_projects_own_under_a_name_that_ships_is_found_for_that_project_alone_until_it_is_taken_away() {
    let journal = journal().await;
    let kept = Arc::new(Kept::open(journal.clone(), Arc::new(Loader::new())).await.unwrap());
    kept.ships(ships());
    let among = behaviour::Among(vec![kept.clone() as Arc<dyn Behaviours>, ships()]);
    let who = Principal::system();
    let mine = REVIEW_JS.replace("name: \"review\",", "name: \"std/review\",");
    let loaded = kept.load_in(loading(&mine, &who, Some("shop"))).await.unwrap();
    assert_eq!((loaded.project.as_deref(), loaded.replaces.as_deref()), (Some("shop"), Some("12")));
    let version = loaded.version.clone();

    // The project's own for what begins there; what ships everywhere else.
    let found =
        |project: Option<&str>| among.find_for(project, "std/review", None).unwrap().meta().version.clone();
    assert_eq!(found(Some("shop")), version);
    assert_eq!(found(Some("till")), "12");
    assert_eq!(found(None), "12");
    // A version is found by whoever asks, whichever project it is of.
    assert_eq!(among.find("std/review", Some(&version)).unwrap().meta().version, version);
    assert_eq!(among.find("std/review", Some("12")).unwrap().meta().version, "12");
    assert!(among.loaded("std/review", &version) && !among.loaded("std/review", "12"));
    assert!(among.ships("std/review", "12") && !among.ships("std/review", &version));
    let missing = among.find("std/review", Some("99")).err().unwrap();
    assert!(
        missing.contains("there is no version 99 of the blueprint `std/review`; there is 12"),
        "{missing}"
    );
    assert_eq!(kept.list_own("shop")[0]["current"], json!(version));
    assert!(kept.list_own("till").is_empty() && kept.list().is_empty(), "nothing is the factory's");

    // Found again after a restart.
    let restarted = Kept::open(journal.clone(), Arc::new(Loader::new())).await.unwrap();
    assert_eq!(restarted.find_for(Some("shop"), "std/review", None).unwrap().meta().version, version);

    // Taken away: what begins in the project finds what ships, and the version is kept for what runs it.
    let was = kept.remove(Some("shop"), "std/review", &who).await.unwrap();
    assert_eq!(was, version);
    assert_eq!(found(Some("shop")), "12");
    assert_eq!(among.find("std/review", Some(&version)).unwrap().meta().version, version);
    let removed = said(&journal, "blueprint.removed").await;
    assert_eq!(removed[0]["project"], json!("shop"));
    assert_eq!(removed[0]["now"], json!("12"));
    let restarted = Kept::open(journal.clone(), Arc::new(Loader::new())).await.unwrap();
    assert!(restarted.list_own("shop").is_empty());
    let refused = kept.remove(Some("shop"), "std/review", &who).await.unwrap_err().to_string();
    assert!(refused.contains("`shop` has no blueprint of its own called `std/review`"), "{refused}");
    let loaded = said(&journal, "blueprint.loaded").await;
    assert_eq!((loaded[0]["project"].clone(), loaded[0]["replaces"].clone()), (json!("shop"), json!("12")));
}

#[tokio::test]
async fn a_behaviour_under_a_name_that_ships_is_refused_at_a_version_that_ships_or_by_whoever_vouches() {
    let journal = journal().await;
    let kept = Kept::open(journal.clone(), Arc::new(Loader::new())).await.unwrap();
    kept.ships(ships());
    let who = Principal::system();
    let twelve = REVIEW_JS.replace("name: \"review\",", "name: \"std/review\", version: \"12\",");
    let refused = kept.load_in(loading(&twelve, &who, Some("shop"))).await.unwrap_err().to_string();
    assert!(refused.contains("`std/review` ships at version 12, and a version is one text"), "{refused}");
    let mine = REVIEW_JS.replace("name: \"review\",", "name: \"std/review\",");
    let called = Loading { name: Some("std/work"), ..loading(&mine, &who, Some("shop")) };
    let refused = kept.load_in(called).await.unwrap_err().to_string();
    assert!(
        refused.contains("the text calls itself `std/review`, and it was to be loaded as `std/work`"),
        "{refused}"
    );
    let vouch = |_: &behaviour::Meta| Err(kernel::Error::denied("not you"));
    let refused =
        kept.load_in(Loading { vouch: &vouch, ..loading(&mine, &who, None) }).await.unwrap_err().to_string();
    assert!(refused.contains("not you"), "{refused}");
    // The factory's own under the name, for every project that has none of its own.
    let factory = kept.load_in(loading(&mine, &who, None)).await.unwrap();
    assert_eq!(kept.find_for(Some("till"), "std/review", None).unwrap().meta().version, factory.version);
    assert!(said(&journal, "blueprint.loaded").await.len() == 1, "nothing refused was kept");
}

/// Whoever hears that a version is current (a test, the runner, a person's
/// page) and asks for it at once is given that version, never the one
/// before: what is held of the rows is changed before anybody is told.
#[tokio::test]
async fn whoever_is_told_a_version_is_current_or_taken_away_finds_it_so_at_once() {
    let journal = journal().await;
    let kept = Arc::new(Kept::open(journal.clone(), Arc::new(Loader::new())).await.unwrap());
    let who = Principal::system();
    let first = kept.load_in(loading(REVIEW_JS, &who, Some("shop"))).await.unwrap();
    let mut heard = journal.follow_every(journal.now(), "blueprint.current,blueprint.removed");

    // Loaded again, changed, by another task.
    let again = {
        let kept = kept.clone();
        tokio::spawn(async move {
            let (changed, who) = (REVIEW_JS.replace("\"good\"", "\"fine\""), Principal::system());
            kept.load_in(loading(&changed, &who, Some("shop"))).await.unwrap()
        })
    };
    let told = heard.next().await.unwrap();
    assert_eq!(told.topic, "blueprint.current");
    let now = told.data["version"].as_str().map(str::to_string);
    assert_ne!(now.as_deref(), Some(first.version.as_str()));
    assert_eq!(kept.own_of("shop", "review"), now, "told it is current, it is not yet");
    assert_eq!(again.await.unwrap().version, now.unwrap());

    // Made current again, by another task.
    let back = {
        let (kept, version) = (kept.clone(), first.version.clone());
        tokio::spawn(async move {
            kept.make_current_in(Some("shop"), "review", &version, &Principal::system()).await
        })
    };
    let told = heard.next().await.unwrap();
    assert_eq!(told.data["version"], json!(first.version));
    assert_eq!(kept.own_of("shop", "review").as_deref(), Some(first.version.as_str()));
    back.await.unwrap().unwrap();

    // Taken away, by another task.
    let gone = {
        let kept = kept.clone();
        tokio::spawn(async move { kept.remove(Some("shop"), "review", &Principal::system()).await })
    };
    let told = heard.next().await.unwrap();
    assert_eq!(told.topic, "blueprint.removed");
    assert_eq!(kept.own_of("shop", "review"), None, "told it is taken away, it is there still");
    gone.await.unwrap().unwrap();
}
