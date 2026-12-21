//! A project's tests as the gate that ships (`std/tests`), laid in by the fleet where the project names its test
//! command: a card goes on to review only once they pass, goes back with the owner's words and what they printed
//! where they fail, is run again where the machine cut them off, and waits for a place where another card's tests
//! are running. Played with stand-ins for the agents, whose worker says every test passes whatever came of them.

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, given, rig_told, shop};
use crate::lanes::{move_card, moved};

/// A fleet whose project names `tests` as its test command (none, where it is empty), with so many workers who
/// each say all the tests pass.
async fn named(tests: &str, workers: u64) -> Rig {
    let (rig, _) = rig_told(|config| {
        let does = ["swallow", "append", "CHANGES.md", "changed", "say", "All 85 tests pass."];
        config.adapters.push(("boaster".into(), crate::standin::argv(&does)));
    })
    .await;
    let with = json!({ "tests": tests, "agents": [
        { "title": "worker", "role": "worker", "count": workers, "adapter": "boaster" },
        { "title": "reviewer", "role": "reviewer", "count": 0, "adapter": "critic", "permission": "read" },
    ] });
    shop(&rig, with).await;
    rig
}

async fn rows(rig: &Rig, table: &str) -> Vec<Value> {
    let all = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    all["records"].as_array().cloned().unwrap_or_default().iter().map(|row| row["data"].clone()).collect()
}

/// What each run of the gate came to, oldest first, as its table keeps them.
async fn results(rig: &Rig) -> Vec<String> {
    let mut all = rows(rig, "test-runs").await;
    all.sort_by_key(|row| row["title"].as_str().unwrap_or_default().to_string());
    all.iter().map(|row| row["result"].as_str().unwrap_or_default().to_string()).collect()
}

#[tokio::test]
async fn a_project_that_names_its_test_command_is_given_the_gate_and_one_that_names_none_has_no_row() {
    let rig = named("cargo test", 1).await;
    let gate = rows(&rig, "segments").await;
    assert_eq!(gate.len(), 1, "{gate:?}");
    let cells = |names: &[&str]| names.iter().map(|name| gate[0][*name].clone()).collect::<Vec<_>>();
    assert_eq!(
        cells(&["does", "stage", "order", "guards", "command", "record_to", "at_once"]),
        [
            json!("std/tests"),
            json!("work"),
            json!(25),
            json!("review"),
            json!("cargo test"),
            json!("test-runs"),
            json!(1)
        ]
    );
    let none = named("", 1).await;
    assert!(rows(&none, "segments").await.is_empty(), "no command named, no gate");
}

#[tokio::test]
async fn a_card_whose_tests_fail_goes_back_to_its_worker_with_the_owners_words_and_goes_on_once_they_pass() {
    let fails_once = crate::standin::line(&["fewer", "CHANGES.md", "2", "3 of 85 failed"]);
    let rig = named(&fails_once, 1).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", 0).await;
    let worked = given(&rig, "shop-worker-1").await;
    assert_eq!(worked.len(), 2, "given back once");
    assert!(
        worked[1].contains("Tests must be passing") && worked[1].contains("3 of 85 failed"),
        "{}",
        worked[1]
    );
    assert_eq!(results(&rig).await, ["failed", "passed"]);
}

#[tokio::test]
async fn a_run_the_machine_cut_off_is_run_again_and_does_not_count_against_the_card() {
    let rig = named("", 1).await;
    let cut = rig.dir.join("cut-once").to_string_lossy().into_owned();
    let command = crate::standin::line(&["first", &cut, "137"]);
    let tests = json!({ "title": "Tests", "stage": "work", "order": 25, "does": "std/tests", "command": command,
        "guards": "review", "record_to": "test-runs" });
    crate::fleets::add_row(&rig, "segments", tests).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", 0).await;
    assert_eq!(given(&rig, "shop-worker-1").await.len(), 1, "never given back for what the machine did");
    assert_eq!(results(&rig).await, ["cut", "passed"]);
    assert_eq!(card(&rig, &id).await["status"], "review");
}

#[tokio::test]
async fn two_cards_whose_tests_are_due_at_once_take_the_one_place_in_turn() {
    let rig = named("", 2).await;
    let hold = rig.dir.join("tests-hold");
    crate::hold(&hold);
    let command = crate::standin::line(&["held", &hold.to_string_lossy(), "tests"]);
    let tests = json!({ "title": "Tests", "stage": "work", "order": 25, "does": "std/tests", "command": command,
        "at_once": 1 });
    crate::fleets::add_row(&rig, "segments", tests).await;
    let (one, two) = (add(&rig, "Add a cart", &[]).await, add(&rig, "Add a till", &[]).await);
    let before = rig.mark();
    move_card(&rig, &one, "ready", None).await;
    move_card(&rig, &two, "ready", None).await;
    // Whichever came second waits for the place the first holds while its tests run.
    let waited = rig
        .event("pool.waiting", move |event| event.seq > before && event.data["pool"] == "shop:tests")
        .await;
    let waiting = waited.data["about"].as_str().unwrap_or_default().to_string();
    assert!([&one, &two].contains(&&waiting), "{}", waited.data);
    crate::let_go("the first card's tests to be running", &hold).await;
    crate::let_go("the second card's tests to be running", &hold).await;
    for id in [&one, &two] {
        moved(&rig, id, "review", 0).await;
    }
}
