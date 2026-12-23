//! `std/conductor` 3 raced against 2 (card 860): 3 is 2 with the factory's
//! conductor saying once ever, in its own channel, what the factory is and
//! what it offers. Everything else 2 does, 3 is to do the same. And 4
//! raced against 3: 4 is 3 that looks again at what it owes once it
//! listens, and is to do here what 3 did. And 5 raced against 4: 5 is 4
//! that keeps its place's runs (`std/runs-kept`, card 1041), and is to do
//! here what 4 did and that besides. And 6 raced against 5: 6 is 5 that
//! answers an agent's long list of choices under no heading (card 1480,
//! played by `msglong.rs`), and is to do here, where no agent asks, what 5
//! did. And 7 raced against 6: 7 is 6 that keeps a word it could not say
//! in its channel as owed (`owedwords.rs` plays that), and is to do here,
//! where every word can be said, what 6 did. And 8 raced against 7: 8 is 7
//! that takes up what it owes a page at a time (`owedpages.rs` plays that),
//! and is to do here, where it owes less than a page, what 7 did. And 9
//! raced against 8: 9 is 8 whose factory's conductor gives a project whose
//! conductor failed one again at once (`conductoragain.rs` plays that), and
//! is to do here, where no conductor fails, what 8 did. And 10 raced against
//! 9: 10 is 9 that has a project's gates checked (`std/ready`, played by
//! `gated.rs`), and is to do here, where no row guards a column, what 9 did.
//!
//! The same work is played twice, each in a new factory of its own whose
//! every conductor is applied at the version raced (`Config::conductor_at`):
//! a project given its conductor; a process of it looked after from the
//! moment it is made; that process, having stood, failing at a later start
//! and told once, in the project's channel and to whoever applied it; and
//! a start after that, at which nothing more is told. A conductor is
//! applied by the factory alone, as itself, so the two ways are two
//! factories rather than two ways of one comparison. Counted and never
//! scored, and to come out the same but for what 3 adds: the greeting,
//! said once across both starts.
//!
//! The project is made once the factory's conductor listens: 3 and before
//! do not hear one made while their first run is under way, which is what
//! 4 puts right (`conductors.rs` plays that), and the race is of what each
//! does with the same work.

use serde_json::{Value, json};

use crate::Rig;
use crate::conductors::conducted;
use crate::watched::{its_text_gone, said_in_the_shop};

/// What one way came to: each conductor's version, and what was done.
async fn played(label: &str, version: Option<&str>) -> Value {
    let mut data = std::path::PathBuf::new();
    let mut rig = Rig::with(label, |config, _| {
        config.makes_owner = true;
        config.greets = true;
        config.conductor_at = version.map(str::to_string);
        data = config.data_dir.clone();
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    let first = conducted(&rig, "@").await["process"]["id"].as_str().unwrap().to_string();
    rig.event("instance.active", |event| event.source.instance.as_deref() == Some(first.as_str())).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    let shops = conducted(&rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    crate::projectbots::said_by_a_step(&rig, "shop", Some("shop"), "The shop is open.").await;
    let applied = rig
        .send("/api/apply", json!({ "source": crate::apart::COUNTER, "project": "shop", "wait": true }))
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let counter = applied["instance"].as_str().unwrap().to_string();
    let looked_after =
        rig.read(&format!("/api/processes/{counter}")).await["instance"]["supervisor"] == shops.as_str();

    // Having stood, it fails at the next start, and is told; and at the one after, nothing more is.
    rig.stop().await;
    its_text_gone(&data, &counter);
    let mark = rig.mark();
    rig.start().await;
    rig.event("process.told", |event| event.seq > mark && event.data["process"] == counter.as_str()).await;
    let again = rig.mark();
    rig.restart().await;
    let factorys = conducted(&rig, "@").await["process"]["id"].as_str().unwrap().to_string();
    rig.event("run.finished", |event| {
        event.seq > again
            && event.data["flow"] == "on.started"
            && event.source.instance.as_deref() == Some(factorys.as_str())
    })
    .await;
    conducted(&rig, "shop").await;

    let shops_now = conducted(&rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    let mut versions = Vec::new();
    for id in [&factorys, &shops_now] {
        versions.push(rig.read(&format!("/api/processes/{id}")).await["instance"]["version"].clone());
    }
    let told = rig.count_of("process.told").await;
    let let_be = rig.count_of("process.let_be").await;
    let said = said_in_the_shop(&rig, 0).await.len();
    let inbox = rig.read("/api/inbox?all=true").await;
    let told_to =
        inbox["lines"].as_array().unwrap().iter().filter(|line| line["about"] == counter.as_str()).count();
    let kept = conducted(&rig, "shop").await["looks_after"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["blueprint"].as_str().is_some_and(|name| name.starts_with("std/runs-kept")))
        .count();
    let query = journal::EventQuery { topics: "channel.message".into(), limit: 10_000, ..Default::default() };
    let offered = rig.said(query).await.iter().filter(|event| event.data["offers"].is_array()).count();
    json!({
        "versions": versions,
        "the shop has a conductor": !shops.is_empty(),
        "what it applied is looked after": looked_after,
        "told": told, "let be": let_be, "said in the shop": said, "told to whoever applied it": told_to,
        "offered": offered, "keeps its runs": kept,
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn version_three_does_what_version_two_did_and_greets_once_besides() {
    let two = played("api-conducted-2", Some(behaviours::conducts::BEFORE)).await;
    let three = played("api-conducted-3", Some(behaviours::conducts::THIRD)).await;
    assert_eq!(two["versions"], json!(["2", "2"]), "{two}");
    assert_eq!(three["versions"], json!(["3", "3"]), "{three}");
    for counted in [
        "the shop has a conductor",
        "what it applied is looked after",
        "told",
        "let be",
        "said in the shop",
        "told to whoever applied it",
    ] {
        assert_eq!(two[counted], three[counted], "`{counted}`: 2 came to {two}, 3 to {three}");
    }
    assert_eq!((two["told"].as_u64(), two["said in the shop"].as_u64()), (Some(1), Some(1)), "{two}");
    assert_eq!(
        (two["offered"].as_u64(), three["offered"].as_u64()),
        (Some(0), Some(1)),
        "2 {two}, 3 {three}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn version_four_does_what_version_three_did() {
    let three = played("api-conducted-3", Some(behaviours::conducts::THIRD)).await;
    let four = played("api-conducted-4", Some(behaviours::conducts::FOURTH)).await;
    assert_eq!(three["versions"], json!(["3", "3"]), "{three}");
    assert_eq!(four["versions"], json!(["4", "4"]), "{four}");
    let (mut three, mut four) = (three, four);
    for each in [&mut three, &mut four] {
        each.as_object_mut().unwrap().remove("versions");
    }
    assert_eq!(three, four, "3 came to {three}, 4 to {four}");
    assert_eq!((four["told"].as_u64(), four["offered"].as_u64()), (Some(1), Some(1)), "{four}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn version_five_does_what_version_four_did_and_keeps_its_places_runs_besides() {
    let four = played("api-conducted-4", Some(behaviours::conducts::FOURTH)).await;
    let five = played("api-conducted-5", Some(behaviours::conducts::FIFTH)).await;
    assert_eq!(four["versions"], json!(["4", "4"]), "{four}");
    assert_eq!(five["versions"], json!(["5", "5"]), "{five}");
    assert_eq!((four["keeps its runs"].as_u64(), five["keeps its runs"].as_u64()), (Some(0), Some(1)));
    let (mut four, mut five) = (four, five);
    for each in [&mut four, &mut five] {
        let each = each.as_object_mut().unwrap();
        each.remove("versions");
        each.remove("keeps its runs");
    }
    assert_eq!(four, five, "4 came to {four}, 5 to {five}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn version_eight_does_what_version_seven_did_where_it_owes_less_than_a_page() {
    let seven = played("api-conducted-7", Some(behaviours::conducts::SEVENTH)).await;
    let eight = played("api-conducted-8", Some(behaviours::conducts::EIGHTH)).await;
    assert_eq!(seven["versions"], json!(["7", "7"]), "{seven}");
    assert_eq!(eight["versions"], json!(["8", "8"]), "{eight}");
    let (mut seven, mut eight) = (seven, eight);
    for each in [&mut seven, &mut eight] {
        each.as_object_mut().unwrap().remove("versions");
    }
    assert_eq!(seven, eight, "7 came to {seven}, 8 to {eight}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn version_nine_does_what_version_eight_did_where_no_conductor_fails() {
    let eight = played("api-conducted-8", Some(behaviours::conducts::EIGHTH)).await;
    let nine = played("api-conducted-9", Some(behaviours::conducts::NINTH)).await;
    assert_eq!(eight["versions"], json!(["8", "8"]), "{eight}");
    assert_eq!(nine["versions"], json!(["9", "9"]), "{nine}");
    let (mut eight, mut nine) = (eight, nine);
    for each in [&mut eight, &mut nine] {
        each.as_object_mut().unwrap().remove("versions");
    }
    assert_eq!(eight, nine, "8 came to {eight}, 9 to {nine}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn version_seven_does_what_version_six_did_where_every_word_can_be_said() {
    let six = played("api-conducted-6", Some(behaviours::conducts::SIXTH)).await;
    let seven = played("api-conducted-7", Some(behaviours::conducts::SEVENTH)).await;
    assert_eq!(six["versions"], json!(["6", "6"]), "{six}");
    assert_eq!(seven["versions"], json!(["7", "7"]), "{seven}");
    let (mut six, mut seven) = (six, seven);
    for each in [&mut six, &mut seven] {
        each.as_object_mut().unwrap().remove("versions");
    }
    assert_eq!(six, seven, "6 came to {six}, 7 to {seven}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn version_six_does_what_version_five_did_where_no_agent_asks() {
    let five = played("api-conducted-5", Some(behaviours::conducts::FIFTH)).await;
    let six = played("api-conducted-6", Some(behaviours::conducts::SIXTH)).await;
    assert_eq!(five["versions"], json!(["5", "5"]), "{five}");
    assert_eq!(six["versions"], json!(["6", "6"]), "{six}");
    let (mut five, mut six) = (five, six);
    for each in [&mut five, &mut six] {
        each.as_object_mut().unwrap().remove("versions");
    }
    assert_eq!(five, six, "5 came to {five}, 6 to {six}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn version_ten_does_what_version_nine_did_where_no_row_guards_a_column() {
    let nine = played("api-conducted-9", Some(behaviours::conducts::NINTH)).await;
    let ten = played("api-conducted-10", Some(behaviours::conducts::TENTH)).await;
    assert_eq!(nine["versions"], json!(["9", "9"]), "{nine}");
    assert_eq!(ten["versions"], json!(["10", "10"]), "{ten}");
    let (mut nine, mut ten) = (nine, ten);
    for each in [&mut nine, &mut ten] {
        each.as_object_mut().unwrap().remove("versions");
    }
    assert_eq!(nine, ten, "9 came to {nine}, 10 to {ten}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn version_eleven_does_what_version_ten_did_where_no_fleet_needs_repair() {
    let mut ten = played("api-conducted-10", Some(behaviours::conducts::TENTH)).await;
    let mut eleven = played("api-conducted-11", None).await;
    assert_eq!(ten["versions"], json!(["10", "10"]), "{ten}");
    assert_eq!(eleven["versions"], json!(["11", "11"]), "{eleven}");
    for each in [&mut ten, &mut eleven] {
        each.as_object_mut().unwrap().remove("versions");
    }
    assert_eq!(ten, eleven, "10 came to {ten}, 11 to {eleven}");
}
