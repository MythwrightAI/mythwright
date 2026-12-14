//! A step still in hand of a run kept from its reader is handed to them
//! as an ended one is: which step, which action and how it stands, and
//! nothing of what it was handed (card 906).
//!
//! A behaviour's step keeps what it was decided as (its key, its action
//! and its `with`) while it is in hand, which is what it is taken up as
//! after a stop; once it has ended, only its key and action
//! (`runner::asked::Decided::kept`). Its `with` is made of what the run
//! heard: a record of a table kept private, a prompt. So to whoever may
//! not be told what set the run off it is cut as an ended step's is, by
//! every way a run is read; and nothing said of the step as it goes
//! carries it to them either.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::told::{RESTED, following, key, told_until_rested};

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
      fields: { title: { type: text, required: true }, went: { type: choice, of: [well, badly] } }
"#;

/// A blueprint of one's own that stands and hears a record changed,
/// notes what it heard in a step that ends at once, and waits, with what
/// it heard in what its wait was handed, for what is never said: so one
/// step has ended, keeping what it was handed (card 904), and one stays
/// in hand.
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
  var about = data.id + " " + now.title;
  return { do: [
    { key: "noted", do: "log", with: { message: about }, desired: { says: "noted " + about } },
    { key: "held", do: "wait", with: { event: "life.never", where: "event.data.about == '" + about + "'" } },
  ] };
}
"#;

/// What is of the private record and nowhere else: its id, and what it
/// was called as it changed.
const MARKED: [&str; 2] = ["life-moods-1", "quince"];

#[tokio::test]
async fn a_step_in_hand_is_handed_to_a_reader_its_run_is_kept_from_without_what_it_was_handed() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Life", "set_up": false })).await;
    let made = rig.send("/api/apply", json!({ "source": TABLE, "project": "life", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    rig.send("/api/blueprints", json!({ "source": HELD, "file": "held.js" })).await;
    let applied = rig
        .send("/api/apply", json!({ "blueprint": "held", "project": "life", "key": "held", "wait": true }))
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let instance = applied["instance"].as_str().unwrap().to_string();
    let fields = json!({ "fields": { "title": "Saturday", "went": "well" } });
    rig.send("/api/collections/life/moods/records", fields).await;

    // A person of the factory who was not given the journal, following
    // what is said, as the record is changed and the run's step waits.
    let member = key(&rig, kernel::principal::MEMBER_SCOPES).await;
    let to_the_member = following(&rig, &member).await;
    let mut waiting = rig.follow("step.waiting");
    let mut finished = rig.follow("step.finished");
    let change = json!({ "fields": { "title": "quince", "went": "badly" } });
    let (status, changed) =
        rig.call(Method::PATCH, "/api/records/life-moods-1", Some(&rig.token), Some(change)).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let waits = crate::soon("the step to wait", waiting.next()).await.unwrap();
    let run = waits.source.run.clone().expect("the step's run");
    loop {
        let ended = crate::soon("the noting step to end", finished.next()).await.unwrap();
        if ended.source.step.as_deref() == Some("noted") && ended.source.run.as_deref() == Some(run.as_str())
        {
            break;
        }
    }
    let journal = rig.node().app.journal.clone();
    let every: Vec<_> = journal.of_project("life").into_iter().chain([journal]).collect();
    for journal in &every {
        journal.emit(RESTED, kernel::Source::actor("system"), json!({})).await.unwrap();
    }

    // The owner reads both steps whole: what each was handed has the
    // record in it, the ended one's as it was kept as it ended.
    let whole = rig.read(&format!("/api/runs/{run}")).await;
    let step = named(&whole, "held");
    assert_eq!(step["status"], "running", "{whole}");
    assert!(step["decided"]["with"]["where"].as_str().unwrap().contains("life-moods-1 quince"), "{whole}");
    let noted = named(&whole, "noted");
    assert_eq!(noted["status"], "ok", "{whole}");
    assert_eq!(noted["decided"]["with"], json!({ "message": "life-moods-1 quince" }), "{whole}");
    // What it was meant to reach, in its blueprint's words, which name the record (card 904).
    assert_eq!(
        noted["track"],
        json!({ "track": "reached", "desired": "noted life-moods-1 quince", "stuck_at": null }),
        "{whole}"
    );

    let ask = |path: String| {
        let (rig, member) = (&rig, member.clone());
        async move { rig.call(Method::GET, &path, Some(&member), None).await }
    };
    let mut ways = Vec::new();
    for path in [
        format!("/api/runs/{run}"),
        format!("/api/runs?instance={instance}"),
        "/api/runs?limit=100".to_string(),
        "/api/runs?project=life&limit=100".to_string(),
        format!("/api/processes/{instance}"),
        "/api/projects/life/blueprints".to_string(),
    ] {
        let (status, read) = ask(path.clone()).await;
        assert_eq!(status, StatusCode::OK, "{path}: {read}");
        for marked in MARKED {
            assert!(!read.to_string().contains(marked), "`{marked}` is read by the member at {path}: {read}");
        }
        ways.push((path, read));
    }
    // Each way still says the run is there, kept from them; and where it
    // hands its steps (read alone), its step waiting, by which action, as
    // an ended step says itself. A list hands no steps.
    let of = |read: &Value| -> Option<Value> {
        let found = |runs: &Value| runs.as_array()?.iter().find(|one| one["id"] == run.as_str()).cloned();
        match read.get("runs") {
            Some(runs) => found(runs),
            None if read["id"] == run.as_str() => Some(read.clone()),
            None => {
                let blueprints = read["blueprints"].as_array()?;
                blueprints.iter().find_map(|one| found(&one["runs"]))
            }
        }
    };
    for (path, read) in &ways {
        let shown = of(read).unwrap_or_else(|| panic!("the run is handed to the member at {path}: {read}"));
        assert_eq!(shown["kept_from"], true, "{path}: {shown}");
        if shown.get("steps").is_none() && !path.ends_with(run.as_str()) {
            continue;
        }
        let step = named(&shown, "held");
        assert_eq!(step["status"], "running", "{path}: {shown}");
        assert_eq!(step["decided"], json!({ "key": "held", "do": "wait" }), "{path}: {shown}");
        let noted = named(&shown, "noted");
        assert_eq!(noted["decided"], json!({ "key": "noted", "do": "log" }), "{path}: {shown}");
        // Read alone, where it stands, and not its blueprint's words of what it was meant to reach.
        if path.ends_with(run.as_str()) {
            assert_eq!(
                noted["track"],
                json!({ "track": "reached", "desired": null, "stuck_at": null }),
                "{path}: {shown}"
            );
            assert_eq!(step["track"]["track"], "waiting", "{path}: {shown}");
        }
    }
    // Nor is the step's log theirs, or anything said of it as it went.
    let (status, log) = ask(format!("/api/runs/{run}/steps/held/log")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{log}");
    for event in told_until_rested(to_the_member, every.len()).await {
        for marked in MARKED {
            assert!(!event.to_string().contains(marked), "`{marked}` is told to the member: {event}");
        }
        assert_ne!(event["source"]["run"], run.as_str(), "the member is told of the kept run: {event}");
    }
}

/// The step of `run` called `name`.
fn named<'a>(run: &'a Value, name: &str) -> &'a Value {
    let steps = run["steps"].as_array().map(Vec::as_slice).unwrap_or_default();
    steps.iter().find(|step| step["step"] == name).unwrap_or_else(|| panic!("no step `{name}` in {run}"))
}
