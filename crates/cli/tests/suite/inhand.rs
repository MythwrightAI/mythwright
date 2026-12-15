//! `run` and `logs` of a run kept from whoever asks, while a step of it is
//! still in hand: the step is there, waiting, by which action, and nothing
//! of what it was handed is printed (card 906; the API's ways are played
//! in its suite's `toldinhand.rs`).

use crate::Rig;

/// A table kept to those who hold `private:journal`.
const TABLE: &str = r#"
blueprint: moods
permissions: [projects, records]
steps:
  moods:
    do: collection.ensure
    with:
      name: moods
      reads: private:journal
      fields: { title: { type: text, required: true } }
"#;

/// Stands, hears a record changed and waits for what is never said,
/// with what it heard in what its wait was handed.
const HELD: &str = r#"
var meta = {
  name: "held",
  hears: [{ name: "changed", on: "record.updated", where: { project: "life" } }],
  ends: ["held"],
};
function next(view) {
  if (view.by !== "changed") return { end: "held" };
  var data = (view.heard || {}).data || {};
  var now = data.now || {};
  return { do: [{ key: "held", do: "wait", with: {
    event: "life.never", where: "event.data.about == '" + data.id + " " + now.title + "'",
  } }] };
}
"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_step_in_hand_of_a_run_kept_from_whoever_asks_is_printed_without_what_it_was_handed() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Life"]).await.ok();
    let (table, held) = (rig.dir.join("moods.bp"), rig.dir.join("held.js"));
    std::fs::write(&table, TABLE).unwrap();
    std::fs::write(&held, HELD).unwrap();
    rig.run(&["apply", table.to_str().unwrap(), "--project", "life"]).await.ok();
    rig.run(&["blueprint", "load", held.to_str().unwrap()]).await.ok();
    let applied = rig.run(&["apply", "held", "--project", "life", "--key", "held", "--json"]).await.ok();
    let applied: serde_json::Value = serde_json::from_str(&applied).unwrap();
    let instance = applied["instance"].as_str().unwrap_or_else(|| panic!("{applied}")).to_string();
    rig.run(&["record", "add", "life", "moods", "title=Saturday"]).await.ok();

    let journal = &rig.node.as_ref().unwrap().app.journal;
    let mut waiting = journal.follow_every(Default::default(), "step.waiting");
    rig.run(&["record", "set", "life-moods-1", "title=quince"]).await.ok();
    let waits = crate::soon("the step to wait", waiting.next()).await.unwrap();
    let run = waits.source.run.clone().expect("the step's run");
    // The owner reads what it was handed.
    let whole = rig.run(&["run", &run, "--json"]).await.ok();
    assert!(whole.contains("life-moods-1 quince"), "{whole}");

    let made = rig.run(&["key", "reader", "--scope", "projects", "--scope", "blueprints"]).await.ok();
    let token = made.lines().next().unwrap().to_string();
    for asked in [
        vec!["run", &run],
        vec!["run", &run, "--json"],
        vec!["runs", "--process", &instance, "--json"],
        vec!["logs", &run],
        vec!["logs", &run, "--json"],
    ] {
        let printed = rig.run(&[asked.as_slice(), &["--token", &token]].concat()).await.ok();
        for marked in ["life-moods-1", "quince"] {
            assert!(!printed.contains(marked), "`{marked}` is printed by `{}`: {printed}", asked.join(" "));
        }
        // Each still says the run, or its step.
        assert!(printed.contains(&run) || printed.contains("held"), "`{}`: {printed}", asked.join(" "));
    }
    let shown = rig.run(&["run", &run, "--token", &token]).await.ok();
    assert!(shown.contains("(wait)") && shown.contains("running"), "{shown}");
    assert!(shown.contains("is kept from you"), "{shown}");
}
