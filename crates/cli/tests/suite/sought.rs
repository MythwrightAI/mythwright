//! `search` from the terminal: filters typed among the words, a word typed
//! wrong tried as the nearest and said so, and the settings read and changed.

use crate::Rig;

#[tokio::test]
async fn a_search_from_the_terminal_says_its_filters_its_near_words_and_its_settings() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["apply", "std/board", "--project", "shop"]).await.ok();
    rig.run(&["board", "add", "shop", "Checkout page", "--label", "ui"]).await.ok();
    rig.run(&["board", "add", "shop", "Refund checkout"]).await.ok();
    let search = &rig.node.as_ref().unwrap().app.studio.search;
    search.catch_up().await.unwrap();

    let found = rig.run(&["search", "checkout", "label:ui"]).await.ok();
    assert!(found.contains("card  Checkout page"), "{found}");
    assert!(!found.contains("Refund"), "{found}");
    let found = rig.run(&["search", "checkout", "-refund", "--kind", "card"]).await.ok();
    assert!(found.contains("Checkout page") && !found.contains("Refund"), "{found}");

    let near = rig.run(&["search", "chekout ", "kind:card"]).await.ok();
    assert!(near.starts_with("Showing results for checkout\n"), "{near}");
    assert!(near.contains("Checkout page") && near.contains("Refund checkout"), "{near}");
    let within = rig.run(&["search", "checkout", "--in", "shop", "--kind", "card"]).await.ok();
    assert!(within.contains("Checkout page") && within.contains("Refund checkout"), "{within}");
    let none = rig.run(&["search", "zzzqqq"]).await.ok();
    assert_eq!(none.trim(), "nothing found");
    let passed = rig.run(&["search", "checkout", "before:soon"]).await.ok();
    assert!(passed.contains("(passed over: `before:soon` says no day"), "{passed}");

    let settings = rig.run(&["search", "--settings"]).await.ok();
    assert!(settings.starts_with("index kept: fts5"), "{settings}");
    assert!(settings.contains("weight.title = 6\n"), "{settings}");
    let set = rig.run(&["search", "--set", "weight.title=8", "--set", "typos=off"]).await.ok();
    assert!(set.contains("weight.title = 8  (default 6)"), "{set}");
    assert!(set.contains("typos = false  (default true)"), "{set}");
    let near = rig.run(&["search", "chekout ", "kind:card"]).await.ok();
    assert_eq!(near.trim(), "nothing found", "words typed wrong are no longer tried");
    let back = rig.run(&["search", "--set", "typos=default"]).await.ok();
    assert!(back.contains("typos = true\n"), "{back}");
    let wrong = rig.run(&["search", "--set", "weight.title=lots"]).await;
    assert_ne!(wrong.code, 0);
    assert!(wrong.err.contains("`weight.title` is a number"), "{}", wrong.err);
}
