//! What a run's steps waited for and heard (`runs::handed::Places`, card
//! 1845): who reads the run whole is asked of each such event as of what
//! set it off, so an event missed here is one told to whoever may not hear
//! it. Read from the steps whole, as a run read alone or packed is, and
//! from what a list of runs reads of them (`Store::acted_in`): the two say
//! the same.

use kernel::{Event, Source};
use runs::handed::{Places, places, places_of, retold};
use runs::{RunInfo, StepInfo, StepStatus};
use serde_json::{Value, json};

use crate::{instance, kept, put, run, step};

/// A message of a channel kept to its members, as a wait is handed it.
fn said(word: &str) -> Event {
    Event {
        seq: 7,
        ts: 5,
        topic: "channel.message".into(),
        source: Source::actor("user:ben").taking(Some("member:ch_few")),
        data: json!({ "channel": "ch_few", "project": "shop", "body": word }),
    }
}

/// What a wait gives that heard `word`.
fn heard(word: &str) -> Value {
    json!({ "timed_out": false, "event": said(word), "place": { "in": "shop", "seq": 7 } })
}

/// What a wait gives that heard nothing in its time.
fn gave_up() -> Value {
    json!({ "timed_out": true, "event": null })
}

/// Each step by what it shows: its action (none for a row that says none), what it gave, and which words were heard
/// of it, or nothing where what was heard cannot be read.
type Case = (&'static str, Option<&'static str>, Value, Option<&'static [&'static str]>);

fn cases() -> Vec<Case> {
    let torn =
        json!({ "timed_out": false, "event": { "topic": "channel.message", "data": { "body": "bullace" } } });
    vec![
        ("a wait that heard", Some("wait"), heard("quince"), Some(&["quince"])),
        ("a wait that timed out", Some("wait"), gave_up(), Some(&[])),
        ("a wait whose answer expired", Some("wait"), json!({ "expired": true, "event": null }), Some(&[])),
        ("a wait for a while", Some("wait"), json!({ "timed_out": false, "waited_ms": 5 }), Some(&[])),
        (
            "a wait for what it started, which hands on its outputs by its own words",
            Some("wait"),
            json!({ "timed_out": false, "ended": { "kid": "done" }, "gave": [heard("quince")] }),
            Some(&[]),
        ),
        ("a wait still in hand", Some("wait"), Value::Null, Some(&[])),
        (
            "a wait for each of a list",
            Some("wait"),
            json!([heard("quince"), gave_up(), heard("medlar")]),
            Some(&["quince", "medlar"]),
        ),
        (
            "waits among the decisions done for each of a list",
            Some("each"),
            json!([{ "said": heard("quince"), "noted": { "seq": 3 } }, { "said": gave_up() }, { "said": heard("sloe") }]),
            Some(&["quince", "sloe"]),
        ),
        (
            "waits under keys that a path into what was given has to escape",
            Some("each"),
            json!([{ "a/b": heard("quince"), "a~1b": heard("medlar") }]),
            Some(&["quince", "medlar"]),
        ),
        (
            "the same, failed after the wait: what its item gave",
            Some("each"),
            json!({ "said": heard("quince"), "noted": null }),
            Some(&["quince"]),
        ),
        ("a wait's own row within an item in hand", None, heard("quince"), Some(&["quince"])),
        (
            "a row that says no action and gives no wait's words",
            None,
            json!({ "event": "opened" }),
            Some(&[]),
        ),
        ("another action's own `event`", Some("test.ask"), heard("quince"), Some(&[])),
        ("an event that cannot be read", Some("wait"), torn.clone(), None),
        ("an event that is only a word", Some("wait"), json!({ "event": "quince" }), None),
        ("one that cannot be read among a list's", Some("wait"), json!([heard("quince"), torn]), None),
    ]
}

/// The step a case is of, called by its place among them.
fn as_step(at: usize, does: Option<&str>, gave: &Value) -> StepInfo {
    let status = if gave.is_null() { StepStatus::Running } else { StepStatus::Ok };
    StepInfo {
        step: format!("step-{at}"),
        output: gave.clone(),
        decided: does.map(|does| json!({ "key": format!("step-{at}"), "do": does, "with": {} })),
        ..step(&format!("run-{at}"), 1, status)
    }
}

/// The words of what was heard.
fn words(places: &Places) -> Vec<&str> {
    places.heard.iter().filter_map(|event| event.data["body"].as_str()).collect()
}

#[test]
fn what_a_wait_heard_is_among_a_runs_places_with_its_data_and_one_that_cannot_be_read_is_not_nothing_heard() {
    for (at, (what, does, gave, expected)) in cases().into_iter().enumerate() {
        let found = places_of([&as_step(at, does, &gave)]);
        assert_eq!(found.unread, expected.is_none(), "{what}: {found:?}");
        assert_eq!(found.why, None, "{what}: the run's own steps are read");
        let Some(expected) = expected else { continue };
        assert_eq!(words(&found), expected, "{what}");
        for (event, word) in found.heard.iter().zip(expected) {
            assert_eq!(event, &said(word), "{what}: the event is as it was heard, what it takes with it");
        }
    }
}

/// What `gave` is with `word` said in place of what each of `heard` said, in the order they come in it.
fn said_anew(gave: &Value, heard: &[&str]) -> Value {
    let text = heard.iter().fold(gave.to_string(), |text, word| {
        text.replace(&format!(r#""body":"{word}""#), &format!(r#""body":"{word} told""#))
    });
    serde_json::from_str(&text).unwrap()
}

/// Has each event `run` keeps told as its body and `told`, and says which were asked about, in order.
fn retell(run: &mut RunInfo) -> Vec<String> {
    let asked = std::cell::RefCell::new(Vec::new());
    retold(run, |event| {
        let body = event.data["body"].as_str().unwrap().to_string();
        let mut data = event.data.clone();
        data["body"] = json!(format!("{body} told"));
        asked.borrow_mut().push(body);
        Some(data)
    });
    asked.into_inner()
}

#[test]
fn each_event_a_wait_gave_is_told_anew_once_and_nothing_else_a_step_gave_is_touched() {
    for (at, (what, does, gave, expected)) in cases().into_iter().enumerate() {
        let before = RunInfo { steps: vec![as_step(at, does, &gave)], ..run("run-1", "one") };
        let mut after = before.clone();
        let mut asked = retell(&mut after);
        // Of a list with one that cannot be read, that one is left as it is and the others are told.
        let heard: &[&str] = expected.unwrap_or(if gave.is_array() { &["quince"] } else { &[] });
        asked.sort();
        let mut each = heard.to_vec();
        each.sort();
        assert_eq!(asked, each, "{what}");
        assert_eq!(after.steps[0].output, said_anew(&gave, heard), "{what}");
        // And what tells nothing anew leaves the run as it was.
        let mut same = before.clone();
        retold(&mut same, |_| None);
        assert_eq!(json!(same), json!(before), "{what}");
    }
}

#[test]
fn the_event_that_set_a_run_off_is_told_anew_where_one_did() {
    let set_off = json!({
        "seq": 7, "topic": "channel.message", "source": said("quince").source, "data": said("quince").data,
    });
    let mut told = RunInfo { event: set_off.clone(), ..run("run-1", "one") };
    assert_eq!(retell(&mut told), ["quince"]);
    let mut expected = set_off;
    expected["data"]["body"] = json!("quince told");
    assert_eq!(told.event, expected);
    // The run of an instance's own steps was set off by nothing.
    let mut own = run("run-1", "one");
    let before = json!(own);
    assert!(retell(&mut own).is_empty());
    assert_eq!(json!(own), before);
}

#[test]
fn a_wait_that_failed_after_it_heard_or_was_passed_over_is_read_by_what_it_gave() {
    for status in [StepStatus::Failed, StepStatus::Cancelled] {
        let failed = StepInfo { status, ..as_step(0, Some("wait"), &heard("quince")) };
        assert_eq!(words(&places_of([&failed])), ["quince"], "{status:?}");
    }
    let skipped = StepInfo { status: StepStatus::Skipped, ..as_step(0, Some("wait"), &Value::Null) };
    assert_eq!(places_of([&skipped]), Places::default());
}

#[tokio::test]
async fn what_a_list_of_runs_says_was_heard_is_what_each_run_read_whole_says() {
    let (_journal, store) = kept().await;
    store.insert_process(instance("one"), None, Vec::new()).await.unwrap();
    let mut ids = Vec::new();
    for (at, (_, does, gave, _)) in cases().into_iter().enumerate() {
        let id = format!("run-{at}");
        store.insert_run(run(&id, "one")).await.unwrap();
        put(&store, as_step(at, does, &gave)).await;
        ids.push(id);
    }
    let listed = store.acted_in(ids.clone()).await.unwrap();
    for (id, (what, _, _, expected)) in ids.iter().zip(cases()) {
        let whole = places(&store.run(id).await.unwrap().unwrap());
        let of_the_list = places_of(listed.iter().filter(|step| step.run == *id));
        assert_eq!(of_the_list, whole, "{what}");
        assert_eq!((whole.unread, &whole.why), (expected.is_none(), &None), "{what}");
        assert!(expected.is_none_or(|expected| words(&whole) == expected), "{what}: {whole:?}");
    }
}

#[tokio::test]
async fn a_list_of_runs_reads_no_more_of_what_any_other_step_gave_than_the_names_of_its_places() {
    let (_journal, store) = kept().await;
    store.insert_process(instance("one"), None, Vec::new()).await.unwrap();
    let gave =
        json!({ "id": "m1", "channel": "general", "body": "quince", "timed_out": false, "event": "opened" });
    let rows = [
        // Whatever it calls what it gave.
        ("run-0", Some("channel.post"), gave),
        // A wait that heard nothing, and a list of decisions with no wait among them.
        ("run-1", Some("wait"), json!({ "timed_out": false, "ended": {}, "gave": [{ "body": "quince" }] })),
        ("run-2", Some("each"), json!([{ "said": { "body": "quince", "event": "opened" } }])),
    ];
    for (at, (id, does, gave)) in rows.iter().enumerate() {
        store.insert_run(run(id, "one")).await.unwrap();
        put(&store, as_step(at, *does, gave)).await;
    }
    let read = store.acted_in(rows.iter().map(|(id, ..)| id.to_string()).collect()).await.unwrap();
    assert_eq!(read.len(), rows.len());
    for step in read {
        assert!(!step.output.to_string().contains("quince"), "{}: {}", step.run, step.output);
    }
}
