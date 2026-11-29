//! The search made of parts, as the studio opens it: its sources, another
//! index dropped in for FTS5, parts of words, words typed wrong, each
//! filter, the settings changing the order, and somebody who may read
//! little still handed a full page.

#[path = "../../../search/tests/suite/memory.rs"]
mod memory;

use std::sync::{Arc, Mutex};

use kernel::{Event, Principal, PrincipalKind};
use serde_json::{Map, Value, json};
use studio::search::{Asked, Changes, Entry, Pending, Seeking, Source};
use studio::{Hit, Search};

use crate::{Rig, ada};

async fn seeded() -> Rig {
    let rig = Rig::new().await;
    let studio = &rig.studio;
    rig.board("Riverside Shop").await;
    let by = ada();
    let write =
        |path: &'static str, text: &'static str| studio.projects.write("riverside-shop", path, text, &by);
    write("docs/checkout.md", "# Checkout\n\nThe checkout flow charges the card and then reserves stock.\n")
        .await
        .unwrap();
    write("docs/tokyo.md", "東京都に住む人のための手引き\n").await.unwrap();
    studio.channels.create("riverside-shop", Some("riverside-shop"), "", &ada()).await.unwrap();
    studio
        .channels
        .post("riverside-shop", &ada(), "Should checkout reserve stock before charging?", None)
        .await
        .unwrap();
    let labels = vec!["ui".to_string()];
    studio
        .board
        .add("riverside-shop", "Checkout page", "Build the page customers pay on.", None, labels, &ada())
        .await
        .unwrap();
    rig
}

async fn finding(search: &Search, text: &str) -> studio::search::Finding {
    let seeking = Seeking { text: text.into(), limit: 50, correct: true, ..Seeking::default() };
    search.find(seeking, None).await.unwrap()
}

async fn kinds(search: &Search, text: &str) -> Vec<String> {
    let mut kinds: Vec<String> = finding(search, text).await.hits.into_iter().map(|hit| hit.kind).collect();
    kinds.sort();
    kinds
}

fn said(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

#[tokio::test]
async fn each_kind_the_search_holds_is_a_source_and_another_is_added() {
    let rig = seeded().await;
    let search = &rig.studio.search;
    let names: Vec<&str> = search.sources().iter().map(|source| source.name()).collect();
    assert_eq!(names, ["files", "messages", "cards", "own"]);

    /// Notes kept by a test: put in on a full pass, and as `note.made` says.
    struct Notes(Mutex<Vec<(String, String)>>);
    impl Source for Notes {
        fn name(&self) -> &'static str {
            "notes"
        }
        fn holds(&self, kind: &str) -> bool {
            kind == "note"
        }
        fn prefix(&self) -> &'static str {
            "note:"
        }
        fn hears(&self) -> &'static [&'static str] {
            &["note.made"]
        }
        fn everything(&self) -> Asked<'_, Vec<Pending>> {
            let all = self.0.lock().unwrap().clone();
            Box::pin(async move { Ok(all.iter().map(|(id, text)| Pending::ready(note(id, text))).collect()) })
        }
        fn heard<'a>(&'a self, event: &'a Event) -> Asked<'a, Changes> {
            let id = event.data["id"].as_str().unwrap_or_default().to_string();
            let text = event.data["text"].as_str().unwrap_or_default().to_string();
            Box::pin(async move { Ok(Changes::put(vec![Pending::ready(note(&id, &text))])) })
        }
        fn readable<'a>(&'a self, who: &'a Principal, hits: &'a [Hit]) -> Asked<'a, Vec<bool>> {
            Box::pin(async move { Ok(vec![who.can("notes"); hits.len()]) })
        }
    }
    fn note(id: &str, text: &str) -> Entry {
        Entry {
            reference: format!("note:{id}"),
            stamp: text.into(),
            kind: "note".into(),
            title: text.into(),
            body: text.into(),
            link: json!({}),
            ..Entry::default()
        }
    }
    search.add_source(Arc::new(Notes(Mutex::new(vec![("1".into(), "a quince checkout".into())]))));
    search.reindex().await.unwrap();
    assert_eq!(kinds(search, "quince").await, ["note"]);
    // Kept current from what it hears.
    rig.journal.kv_set("search", "cursor", &json!(rig.journal.last_seq())).await.unwrap();
    rig.journal
        .emit("note.made", kernel::Source::actor("system"), json!({ "id": "2", "text": "a medlar" }))
        .await
        .unwrap();
    search.catch_up().await.unwrap();
    assert_eq!(kinds(search, "medlar").await, ["note"]);
    // And read by whoever it says may read it.
    let reads = |scopes: &[&str]| Principal { kind: PrincipalKind::User, ..crate::agent("nell", scopes) };
    let asked = || Seeking { text: "quince".into(), limit: 10, ..Seeking::default() };
    assert_eq!(search.find(asked(), Some(&reads(&["notes"]))).await.unwrap().hits.len(), 1);
    assert!(search.find(asked(), Some(&reads(&["search"]))).await.unwrap().hits.is_empty());
}

#[tokio::test]
async fn an_index_kept_in_memory_is_chosen_by_a_setting_and_finds_what_fts5_finds() {
    let rig = seeded().await;
    let search = &rig.studio.search;
    search.reindex().await.unwrap();
    let before = kinds(search, "checkout").await;
    assert_eq!(before, ["card", "file", "message"]);

    search.offer_index(memory::NAME, memory::Memory::making());
    let refused = search.tune(said(json!({ "index": "elsewhere" })), &ada()).await.unwrap_err();
    assert!(refused.message.contains("there is no index called `elsewhere` here"), "{refused}");
    let mut indexed = rig.journal.follow(rig.journal.last_seq(), "search.indexed");
    search.tune(said(json!({ "index": "memory" })), &ada()).await.unwrap();
    assert_eq!(search.index().name(), "memory");
    indexed.next().await.unwrap();
    assert_eq!(kinds(search, "checkout").await, before);
    assert_eq!(kinds(search, "chec").await, before, "a word's beginning");
    let tuned = rig.events("search.tuned").await;
    assert_eq!(tuned.last().unwrap().data["changed"], json!({ "index": "memory" }));
    // Kept: a factory started again takes it where it is offered.
    assert_eq!(rig.journal.kv_get("search", "settings").await.unwrap(), Some(json!({ "index": "memory" })));
}

#[tokio::test]
async fn parts_of_words_and_words_written_with_no_spaces_are_found_where_the_setting_says() {
    let rig = seeded().await;
    let search = &rig.studio.search;
    search.reindex().await.unwrap();
    assert_eq!(
        kinds(search, "eckou").await.len(),
        3,
        "a part of a word, in the card, the file and the message"
    );
    assert_eq!(kinds(search, "京都").await, ["file"]);
    assert_eq!(kinds(search, "手引き").await, ["file"]);
    search.tune(said(json!({ "analysis": "words" })), &ada()).await.unwrap();
    assert!(kinds(search, "eckou").await.is_empty());
    assert!(kinds(search, "京都").await.is_empty());
    assert_eq!(kinds(search, "東京").await, ["file"], "a word's beginning is found among words still");
    search.tune(said(json!({ "analysis": null })), &ada()).await.unwrap();
    assert_eq!(kinds(search, "京都").await, ["file"]);
}

#[tokio::test]
async fn a_word_typed_wrong_is_tried_as_the_word_nearest_it_and_the_answer_says_so() {
    let rig = seeded().await;
    let search = &rig.studio.search;
    search.reindex().await.unwrap();
    let mut said_as = rig.journal.follow(rig.journal.last_seq(), "search.searched");
    let found = finding(search, "chekout ").await;
    assert_eq!(found.instead.as_deref(), Some("checkout"));
    assert_eq!(found.hits.len(), 3);
    let searched = said_as.next().await.unwrap();
    assert_eq!((searched.data["near"].as_bool(), searched.data["found"].as_u64()), (Some(true), Some(3)));
    assert!(!searched.is_durable(), "what was searched is said, not kept");
    // As it is typed: a beginning typed wrong.
    let found = finding(search, "stock chekou").await;
    assert_eq!((found.instead.as_deref(), found.hits.len()), (Some("stock checkout"), 2));
    // Words that find something are not tried as others; nor short ones.
    let found = finding(search, "checkout").await;
    assert_eq!(found.instead, None);
    assert!(finding(search, "chk").await.hits.is_empty());
    // Nor where the setting says not.
    search.tune(said(json!({ "typos": false })), &ada()).await.unwrap();
    let found = finding(search, "chekout ").await;
    assert_eq!((found.instead, found.hits.len()), (None, 0));
}

#[tokio::test]
async fn a_search_is_held_to_each_filter_it_says() {
    let rig = seeded().await;
    let studio = &rig.studio;
    let search = &studio.search;
    studio.projects.create("Depot", None, &ada()).await.unwrap();
    studio.projects.write("depot", "checkout.txt", "a checkout at the depot", &ada()).await.unwrap();
    let nell = Principal { kind: PrincipalKind::User, ..crate::agent("nell", &["*"]) };
    studio.channels.post("riverside-shop", &nell, "checkout is broken again", None).await.unwrap();
    search.reindex().await.unwrap();
    let hits = |text: &'static str| async move {
        let mut found: Vec<(String, String)> =
            finding(search, text).await.hits.into_iter().map(|hit| (hit.kind, hit.title)).collect();
        found.sort();
        found
    };
    let pair = |kind: &str, title: &str| (kind.to_string(), title.to_string());
    assert_eq!(hits("checkout kind:card").await, [pair("card", "Checkout page · draft")]);
    assert_eq!(hits("checkout kind:message kind:card").await.len(), 3);
    assert_eq!(hits("checkout project:depot").await, [pair("file", "checkout.txt")]);
    assert_eq!(hits("checkout by:nell").await, [pair("message", "#riverside-shop · nell")]);
    assert_eq!(hits("checkout by:ada kind:message").await, [pair("message", "#riverside-shop · Ada")]);
    assert_eq!(hits("label:ui").await, [pair("card", "Checkout page · draft")]);
    assert_eq!(hits("checkout status:draft").await, [pair("card", "Checkout page · draft")]);
    assert_eq!(hits("checkout path:docs/*").await, [pair("file", "docs/checkout.md")]);
    assert_eq!(hits("\"reserves stock\"").await, [pair("file", "docs/checkout.md")]);
    assert_eq!(hits("checkout -stock -page kind:message").await, [pair("message", "#riverside-shop · nell")]);
    assert_eq!(hits("checkout after:1d").await.len(), 5, "everything was written just now");
    assert!(hits("checkout before:1d").await.is_empty());
    assert!(hits("checkout before:2000-01-01").await.is_empty());
    assert_eq!(hits("checkout after:2000-01-01 kind:file").await.len(), 2);
}

#[tokio::test]
async fn the_settings_weigh_what_is_found_and_change_its_order() {
    let rig = seeded().await;
    let search = &rig.studio.search;
    search.reindex().await.unwrap();
    let order = || async {
        finding(search, "checkout").await.hits.into_iter().map(|hit| hit.kind).collect::<Vec<_>>()
    };
    // The card and the file are called by the word; the message only says it.
    assert_eq!(order().await.last().map(String::as_str), Some("message"));
    search.tune(said(json!({ "kind.message": 50 })), &ada()).await.unwrap();
    assert_eq!(order().await.first().map(String::as_str), Some("message"));
    search.tune(said(json!({ "kind.message": null, "kind.file": 50 })), &ada()).await.unwrap();
    assert_eq!(order().await.first().map(String::as_str), Some("file"));
    // The project looked at counts for more.
    let studio = &rig.studio;
    studio.projects.create("Depot", None, &ada()).await.unwrap();
    studio.projects.write("depot", "notes.txt", "checkout", &ada()).await.unwrap();
    search.tune(said(json!({ "kind.file": null, "weight.here": 100 })), &ada()).await.unwrap();
    search.reindex().await.unwrap();
    let here =
        Seeking { text: "checkout".into(), here: Some("depot".into()), limit: 10, ..Seeking::default() };
    assert_eq!(search.find(here, None).await.unwrap().hits[0].project.as_deref(), Some("depot"));
}

#[tokio::test]
async fn somebody_who_may_read_little_is_still_handed_as_many_as_there_are_up_to_the_limit() {
    let rig = Rig::new().await;
    let studio = &rig.studio;
    let person = |id: &str| Principal {
        kind: PrincipalKind::User,
        ..crate::agent(id, &["channels", "projects", "search"])
    };
    let (mira, nell) = (person("mira"), person("nell"));
    let open = studio.channels.create("plans", None, "", &mira).await.unwrap();
    let kept = studio.channels.create_kept("Pay review", None, "", &mira).await.unwrap();
    for n in 0..10 {
        studio.channels.post(&open.id, &mira, &format!("zebra {n} in the open"), None).await.unwrap();
    }
    // Said after, so found first: none of it Nell's to read.
    for n in 0..300 {
        studio.channels.post(&kept.id, &mira, &format!("zebra {n} kept"), None).await.unwrap();
    }
    let search = &studio.search;
    search.reindex().await.unwrap();
    let asked = || Seeking { text: "zebra".into(), limit: 10, ..Seeking::default() };
    let theirs = search.find(asked(), Some(&mira)).await.unwrap().hits;
    assert!(theirs.iter().all(|hit| hit.link["channel"] == kept.id.as_str()), "the latest first");
    let hers = search.find(asked(), Some(&nell)).await.unwrap().hits;
    assert_eq!(hers.len(), 10, "every one she may read");
    assert!(hers.iter().all(|hit| hit.link["channel"] == open.id.as_str()));
    // As far as the setting says, and no further.
    search.tune(said(json!({ "most_read": 100 })), &ada()).await.unwrap();
    assert!(search.find(asked(), Some(&nell)).await.unwrap().hits.is_empty());
}
