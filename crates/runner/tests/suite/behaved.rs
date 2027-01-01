//! Runs a behaviour decides, with behaviours written here in Rust: what
//! is begun of an answer, what a behaviour is shown, how a run ends, and
//! what a failed asking does. Stopped anywhere, each is played
//! ([`crate::plays`], `asked`).

use std::sync::{Arc, LazyLock};

use behaviour::{Behaviour, Behaviours, Failed, Hears, Meta, Setting, Shipped, View};
use runner::{Engine, RunStatus};
use serde_json::{Value, json};

use crate::Rig;
mod loans;

/// A behaviour of this suite: what it says of itself, and its `next`.
pub(crate) struct Rule {
    meta: Meta,
    next: fn(&View) -> Value,
}

impl Behaviour for Rule {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        let view: View = serde_json::from_value(view.clone()).map_err(|err| Failed(err.to_string()))?;
        if view.about.get("throws").and_then(Value::as_bool) == Some(true) {
            return Err(Failed("its `next` threw: there was nothing to read".into()));
        }
        if view.about.get("panics").and_then(Value::as_bool) == Some(true) {
            panic!("index out of bounds");
        }
        Ok((self.next)(&view))
    }
}

pub(crate) fn meta(name: &str, does: &[&str], ends: &[&str]) -> Meta {
    Meta {
        name: name.into(),
        version: "1".into(),
        takes: Vec::new(),
        does: does.iter().map(|one| one.to_string()).collect(),
        ends: ends.iter().map(|one| one.to_string()).collect(),
        ..Meta::default()
    }
}

pub(crate) fn setting(name: &str, kind: &str, default: Value) -> Setting {
    Setting {
        name: name.into(),
        kind: kind.into(),
        default: Some(default),
        sentence: String::new(),
        label: String::new(),
        choices: Vec::new(),
        optional: false,
        offers: None,
        offers_in: Vec::new(),
        words: Default::default(),
    }
}

/// What a decision `key` gave, where it ended.
pub(crate) fn gave<'a>(view: &'a View, key: &str) -> Option<&'a Value> {
    view.done(key).and_then(|done| done.ended())
}

/// Whether the decision `key` is over, well or badly.
pub(crate) fn over(view: &View, key: &str) -> bool {
    view.done(key).is_some_and(|done| done.status != behaviour::DoneStatus::InHand)
}

/// What a behaviour that does `stages` one after another answers: every
/// decision of the stages up to the first that is not all over, or `end`
/// where every one is.
pub(crate) fn staged(view: &View, stages: &[Vec<Value>], end: Value) -> Value {
    let mut all = Vec::new();
    for stage in stages {
        all.extend(stage.iter().cloned());
        if !stage.iter().all(|decision| over(view, decision["key"].as_str().unwrap_or_default())) {
            return json!({ "do": all });
        }
    }
    end
}

/// Marks once, and ends with what it was given back.
fn one(view: &View) -> Value {
    match gave(view, "mark") {
        Some(out) => json!({ "end": "done", "said": { "marked": out["marked"] } }),
        None => json!({ "do": [{ "key": "mark", "do": "test.mark", "with": { "key": view.about["say"] } }] }),
    }
}

/// Three marks at once; then, with what they gave, one more; then ends.
fn several(view: &View) -> Value {
    let three = ["a", "b", "c"].map(|key| json!({ "key": key, "do": "test.mark", "with": { "key": key } }));
    if !["a", "b", "c"].iter().all(|key| gave(view, key).is_some()) {
        return json!({ "do": three });
    }
    match gave(view, "last") {
        Some(_) => json!({ "end": "done", "said": { "decided": view.done.len() } }),
        None => {
            let mut all = three.to_vec();
            all.push(json!({ "key": "last", "do": "test.mark", "with": { "key": "last" } }));
            json!({ "do": all })
        }
    }
}

/// Waits for `go.now`, then ends with what it heard.
fn waits(view: &View) -> Value {
    match gave(view, "wait") {
        Some(out) => json!({ "end": "done", "said": { "heard": out["event"]["data"]["word"] } }),
        None => json!({ "do": [{ "key": "wait", "do": "wait", "with": { "event": "go.now" } }] }),
    }
}

/// Calls `test/instant` and ends with what it gave.
fn calls(view: &View) -> Value {
    match gave(view, "child") {
        Some(out) => json!({ "end": "done", "said": { "child": out } }),
        None => {
            let with = json!({ "blueprint": "test/instant", "as": "kid" });
            json!({ "do": [{ "key": "child", "do": "call", "with": with }] })
        }
    }
}

/// Calls without naming what, and ends with why that did not go.
fn calls_nothing(view: &View) -> Value {
    match view.done("child") {
        None => json!({ "do": [{ "key": "child", "do": "call", "with": { "as": "kid" } }] }),
        Some(done) if done.status == behaviour::DoneStatus::InHand => json!({ "do": [] }),
        Some(done) => json!({ "end": "done", "said": { "why": done.why.clone() } }),
    }
}

/// Echoes once and ends with what it echoed: what `test/calls` calls.
fn instant(view: &View) -> Value {
    match gave(view, "one") {
        Some(out) => json!({ "end": "done", "said": { "v": out["v"] } }),
        None => json!({ "do": [{ "key": "one", "do": "test.echo", "with": { "v": 1 } }] }),
    }
}

/// Stands, and for each `ping.said` to it says `pong.said` and sets what it
/// heard last.
fn stands(view: &View) -> Value {
    if view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let word = &view.heard["data"]["word"];
    match (gave(view, "pong"), gave(view, "kept")) {
        (Some(_), Some(_)) => json!({ "end": "done" }),
        _ => json!({ "do": [
            { "key": "pong", "do": "emit", "with": { "topic": "pong.said", "word": word, "kept": view.kept.get("last") } },
            { "key": "kept", "do": "set", "with": { "last": word } },
        ] }),
    }
}

/// Stands, its runs one at a time, and is carried over where it is applied
/// again at another version: for each `ping.said` it sleeps a minute and
/// then sets what it heard last.
fn carried(view: &View) -> Value {
    if view.heard.is_null() {
        return json!({ "end": "done" });
    }
    match (gave(view, "held"), gave(view, "kept")) {
        (Some(_), Some(_)) => json!({ "end": "done" }),
        (None, _) => json!({ "do": [{ "key": "held", "do": "test.sleep", "with": { "for": "1m" } }] }),
        (Some(_), None) => {
            json!({ "do": [{ "key": "kept", "do": "set", "with": { "last": view.heard["data"]["word"] } }] })
        }
    }
}

/// Stands, and for each `poke.said` waits at the gate it names (one kept
/// across a restart), where it names one, then marks what it says.
fn pokes(view: &View) -> Value {
    if view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let said = &view.heard["data"];
    if let Some(gate) = said["gate"].as_str()
        && gave(view, "held").is_none()
    {
        return json!({ "do": [{ "key": "held", "do": "test.durable", "with": { "name": gate } }] });
    }
    match gave(view, "mark") {
        Some(_) => json!({ "end": "done" }),
        None => json!({ "do": [{ "key": "mark", "do": "test.mark", "with": { "key": said["mark"] } }] }),
    }
}

/// Marks, and fails the run where the mark failed; otherwise ends.
fn tolerates(view: &View) -> Value {
    match view.done("odd") {
        None => json!({ "do": [{ "key": "odd", "do": "test.fails", "with": {} }] }),
        Some(done) if done.status == behaviour::DoneStatus::InHand => json!({ "do": [] }),
        Some(done) if done.why.is_some() => json!({ "do": [
            { "key": "odd", "do": "test.fails", "with": {} },
            { "key": "say", "do": "fail", "with": { "message": format!("it said: {}", done.why.clone().unwrap_or_default()) } },
        ] }),
        Some(_) => json!({ "end": "done" }),
    }
}

/// Waits at a gate and then ends.
fn gated(view: &View) -> Value {
    match gave(view, "gate") {
        Some(_) => json!({ "end": "done" }),
        None => json!({ "do": [{ "key": "gate", "do": "test.gate", "with": { "name": "held" } }] }),
    }
}

/// Marks each of `count` keys as one decision over a list, and ends with
/// how many it marked, and how many decisions that took.
fn marks(view: &View) -> Value {
    let count = view.about["count"].as_u64().unwrap_or(0);
    let each: Vec<Value> = (0..count).map(|at| json!({ "key": format!("m-{at}") })).collect();
    match gave(view, "marks") {
        Some(out) => json!({ "end": "done", "said": {
            "marked": out.as_array().map_or(0, Vec::len),
            "last": out.as_array().and_then(|all| all.last()).cloned(),
            "decided": view.done.len(),
        } }),
        None => {
            json!({ "do": [{ "key": "marks", "do": "test.mark", "with": { "key": "unsaid" }, "each": each }] })
        }
    }
}

/// Says `item.said` for each of four, and ends with how many it said.
fn says(view: &View) -> Value {
    let each: Vec<Value> = (0..4).map(|n| json!({ "n": n })).collect();
    match gave(view, "says") {
        Some(out) => json!({ "end": "done", "said": { "said": out.as_array().map_or(0, Vec::len) } }),
        None => {
            json!({ "do": [{ "key": "says", "do": "emit", "with": { "topic": "item.said" }, "each": each }] })
        }
    }
}

/// For each of three items, marks it and then, for all but the second,
/// marks it again as told; ends with what each item gave.
fn hears(view: &View) -> Value {
    let item = |at: u64| {
        let mut decisions =
            vec![json!({ "key": "mark", "do": "test.mark", "with": { "key": format!("a-{at}") } })];
        if at != 1 {
            decisions.push(json!({ "key": "told", "do": "test.mark", "with": { "key": format!("b-{at}") } }));
        }
        Value::Array(decisions)
    };
    match gave(view, "hear") {
        Some(out) => json!({ "end": "done", "said": { "heard": out } }),
        None => {
            json!({ "do": [{ "key": "hear", "do": "each", "each": (0..3).map(item).collect::<Vec<_>>(), "must": true }] })
        }
    }
}

/// Waits a long while and for `go.now` at once, and ends with what it
/// heard as soon as it hears it, the long wait still in hand: ending, it
/// calls that off.
fn either(view: &View) -> Value {
    match gave(view, "wait") {
        Some(out) => json!({ "end": "done", "said": { "heard": out["event"]["data"]["word"] } }),
        None => json!({ "do": [
            { "key": "long", "do": "wait", "with": { "for": "100h" } },
            { "key": "wait", "do": "wait", "with": { "event": "go.now" } },
        ] }),
    }
}

/// Answers what cannot be read.
fn nonsense(_: &View) -> Value {
    json!({ "do": [{ "key": "r2", "do": "agent.tsk" }] })
}

/// The behaviours of this suite.
pub fn behaviours() -> Shipped {
    let mut shipped = Shipped::new();
    let mut said = |meta: Meta, next: fn(&View) -> Value| shipped.add(Arc::new(Rule { meta, next }));
    let mut first = meta("test/one", &["test.mark"], &["done"]);
    first.takes = vec![
        setting("say", "text", json!("hello")),
        setting("throws", "flag", json!(false)),
        setting("panics", "flag", json!(false)),
    ];
    said(first, one);
    said(meta("test/several", &["test.mark"], &["done"]), several);
    said(meta("test/waits", &[], &["done"]), waits);
    said(meta("test/calls", &[], &["done"]), calls);
    said(meta("test/calls-nothing", &[], &["done"]), calls_nothing);
    said(meta("test/instant", &["test.echo"], &["done"]), instant);
    let mut standing = meta("test/stands", &[], &["done"]);
    standing.takes = vec![setting("to", "text", json!("me")), setting("throws", "flag", json!(false))];
    standing.hears = vec![Hears {
        on: "ping.said".into(),
        matches: json!({ "to": "${params.to}" }).as_object().cloned().unwrap_or_default(),
        turn: None,
        scope: None,
        ..Hears::default()
    }];
    let mut parent = meta("test/parent", &[], &["done"]);
    parent.hears = standing.hears.clone();
    parent.takes = standing.takes.clone();
    said(parent, |view| match gave(view, "child") {
        Some(_) => json!({"end":"done"}),
        None => json!({"do":[{"key":"child","do":"call","with":{"blueprint":"test/stands","as":"kid"}}]}),
    });
    said(standing, stands);
    let mut carrying = meta("test/carried", &["test.sleep"], &["done"]);
    carrying.hears = vec![Hears { on: "ping.said".into(), ..Hears::default() }];
    (carrying.one_at_a_time, carrying.carried) = (true, true);
    said(carrying.clone(), carried);
    // The same at the version after it, which one at the first is carried over to.
    said(Meta { version: "2".into(), ..carrying }, carried);
    said(meta("test/tolerates", &["test.fails"], &["done"]), tolerates);
    let mut poked = meta("test/pokes", &["test.durable", "test.mark"], &["done"]);
    poked.hears = vec![Hears { on: "poke.said".into(), ..Hears::default() }];
    said(poked, pokes);
    loans::add(&mut said);
    said(meta("test/gated", &["test.gate"], &["done"]), gated);
    said(meta("test/nonsense", &[], &["done"]), nonsense);
    let mut marking = meta("test/marks", &["test.mark"], &["done"]);
    marking.takes = vec![setting("count", "int", json!(4))];
    said(marking, marks);
    said(meta("test/hears", &["test.mark"], &["done"]), hears);
    said(meta("test/says", &[], &["done"]), says);
    said(meta("test/either", &[], &["done"]), either);
    let mut forgets = meta("test/forgets", &["test.mark"], &["done"]);
    forgets.keeps_nothing = true;
    said(forgets, several);
    let mut forgets_held = meta("test/forgets-held", &["test.gate"], &["done"]);
    forgets_held.keeps_nothing = true;
    said(forgets_held, gated);
    crate::plays::behaviours(&mut shipped);
    crate::spared::behaviours(&mut shipped);
    crate::holders::behaviours(&mut shipped);
    crate::named::behaviours(&mut shipped);
    crate::ownstep::behaviours(&mut shipped);
    crate::partgone::behaviours(&mut shipped);
    crate::says::behaviours(&mut shipped);
    shipped
}

/// Adds the behaviour `meta` says, whose `next` is `next`, to `shipped`.
pub(crate) fn add(shipped: &mut Shipped, meta: Meta, next: fn(&View) -> Value) {
    let named = meta.named();
    assert!(!shipped.all().any(|one| one.meta().named() == named), "two blueprints of the suite are {named}");
    shipped.add(Arc::new(Rule { meta, next }));
}

/// Hands `engine` the behaviours of this suite, as the node hands its own.
pub fn install(engine: &Engine) {
    // Made once for all of them: each is a `meta` and a function, and a play makes a conductor for each of its plays.
    static SUITES: LazyLock<Shipped> = LazyLock::new(behaviours);
    let found: Arc<dyn Behaviours> = Arc::new(crate::named::Kept(loans::WithLocal(SUITES.clone())));
    engine.set_behaviours(found);
    engine.set_compared(crate::plays::compared::stand_in());
    crate::plays::steps::elsewhere(engine);
    crate::plays::supervised::install(engine);
}

/// What an instance of the behaviour `name` keeps as its source.
pub fn source(name: &str) -> String {
    format!("behaviour:{name}@1")
}

#[tokio::test]
async fn a_behaviour_is_asked_what_is_next_and_its_decision_is_done_as_a_step_keyed_by_its_key() {
    let rig = Rig::new().await;
    let run = rig.run(&source("test/one"), json!({ "say": "hi" })).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    assert_eq!(run.outputs, json!({ "marked": "hi" }));
    assert_eq!(rig.shared.count("hi"), 1);
    let mark = crate::step(&run, "mark");
    // Ended, its record keeps its key, its action and what it was handed (card 904), and no more.
    assert_eq!(mark.decided, Some(json!({ "key": "mark", "do": "test.mark", "with": { "key": "hi" } })));
    let ended = rig.events("run.finished").await;
    assert!(ended.iter().any(|event| event.data["ended"] == "done"), "{ended:?}");
}

#[tokio::test]
async fn a_call_that_names_no_behaviour_is_refused_saying_so_and_what_a_decision_says_instead() {
    let rig = Rig::new().await;
    let run = rig.run(&source("test/calls-nothing"), json!({})).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    let why = run.outputs["why"].as_str().unwrap_or_default();
    assert!(why.contains("`child` names no blueprint to call") && why.contains("\"blueprint\""), "{why}");
    assert!(!why.contains("there is no blueprint called"), "{why}");
}

#[tokio::test]
async fn what_is_decided_together_is_in_hand_together_and_only_what_is_new_is_begun_again() {
    let rig = Rig::new().await;
    let run = rig.run(&source("test/several"), json!({})).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    assert_eq!(run.outputs, json!({ "decided": 4 }));
    let counted: Vec<u64> = ["a", "b", "c", "last"].iter().map(|key| rig.shared.count(key)).collect();
    assert_eq!(counted, [1, 1, 1, 1]);
    let steps: Vec<&str> = run.steps.iter().map(|step| step.step.as_str()).collect();
    assert_eq!(steps.len(), 4, "{steps:?}");
}

#[tokio::test]
async fn a_decision_that_failed_is_shown_to_the_behaviour_which_decides_what_that_comes_to() {
    let rig = Rig::new().await;
    let run = rig.run(&source("test/tolerates"), json!({})).await;
    assert_eq!(run.status, RunStatus::Failed);
    let error = run.error.unwrap_or_default();
    assert!(error.contains("it said:") && !error.contains("it answered"), "{error}");
}

#[tokio::test]
async fn an_asking_that_throws_panics_or_answers_nonsense_fails_the_run_with_the_sentence() {
    let rig = Rig::new().await;
    let cases = [
        (source("test/one"), json!({ "throws": true }), "its `next` threw: there was nothing to read"),
        (source("test/one"), json!({ "panics": true }), "its `next` failed: index out of bounds"),
        (
            source("test/nonsense"),
            json!({}),
            "`agent.tsk` is no action `test/nonsense` may decide; it may decide: emit",
        ),
    ];
    for (source, params, says) in cases {
        let run = rig.run(&source, params).await;
        assert_eq!(run.status, RunStatus::Failed);
        let error = run.error.unwrap_or_default();
        assert!(error.contains(says), "{error}");
    }
}

#[tokio::test]
async fn a_behaviour_that_is_not_there_cannot_be_applied_and_says_so() {
    let rig = Rig::new().await;
    let refused = rig.engine.apply(rig.request(&source("test/gone"), json!({}))).await.err().unwrap();
    assert!(refused.message.contains("there is no blueprint called `test/gone`"), "{}", refused.message);
}

#[tokio::test]
async fn a_run_taken_up_with_an_asking_due_the_third_time_running_is_failed_and_not_asked_again() {
    let mut rig = Rig::new().await;
    let applied = rig.engine.apply(rig.request(&source("test/gated"), json!({}))).await.unwrap();
    let run = applied.run.clone().unwrap();
    rig.reached("held").await;
    // As a daemon left it that went down twice while it was being asked:
    // nothing of it in hand, and twice counted.
    let id = run.clone();
    rig.journal
        .db()
        .call(move |db| {
            db.execute("DELETE FROM steps WHERE run = ?1", [&id])?;
            db.execute("UPDATE runs SET asked_again = 2 WHERE id = ?1", [&id])
        })
        .await
        .unwrap();
    rig.restart().await;
    let ended = rig.soon("the run to end", rig.engine.wait_run(&run)).await.unwrap();
    assert_eq!(ended.status, RunStatus::Failed);
    let error = ended.error.unwrap_or_default();
    assert!(error.contains("it was being asked when the daemon stopped, three times running"), "{error}");
}

#[tokio::test]
async fn a_run_taken_up_with_an_asking_due_is_asked_again_and_counted_afresh_once_it_answered() {
    let mut rig = Rig::new().await;
    let applied = rig.engine.apply(rig.request(&source("test/gated"), json!({}))).await.unwrap();
    let run = applied.run.clone().unwrap();
    rig.reached("held").await;
    let id = run.clone();
    rig.journal
        .db()
        .call(move |db| {
            db.execute("DELETE FROM steps WHERE run = ?1", [&id])?;
            db.execute("UPDATE runs SET asked_again = 1 WHERE id = ?1", [&id])
        })
        .await
        .unwrap();
    rig.restart().await;
    rig.reached("held").await;
    rig.open("held");
    let ended = rig.soon("the run to end", rig.engine.wait_run(&run)).await.unwrap();
    assert_eq!(ended.status, RunStatus::Ok, "{:?}", ended.error);
    let id = run.clone();
    let counted: i64 = rig
        .journal
        .db()
        .call(move |db| db.query_row("SELECT asked_again FROM runs WHERE id = ?1", [&id], |row| row.get(0)))
        .await
        .unwrap();
    assert_eq!(counted, 0);
}

#[tokio::test]
async fn a_behaviour_that_keeps_nothing_writes_its_decisions_with_its_end_and_is_stopped_where_a_start_finds_it()
 {
    let mut rig = Rig::new().await;
    let run = rig.run(&source("test/forgets"), json!({})).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    assert_eq!((run.outputs.clone(), run.steps.len()), (json!({ "decided": 4 }), 4));
    // Nothing was said of its decisions as each was made.
    let began = rig.events("step.started").await;
    assert!(!began.iter().any(|event| event.source.run.as_deref() == Some(run.id.as_str())), "{began:?}");

    // Found alive by a conductor that starts, it is over, with its run.
    let applied = rig.engine.apply(rig.request(&source("test/forgets-held"), json!({}))).await.unwrap();
    let held = applied.run.clone().unwrap();
    rig.reached("held").await;
    rig.restart().await;
    let ended = rig.soon("the run to end", rig.engine.wait_run(&held)).await.unwrap();
    assert_eq!(ended.status, RunStatus::Cancelled, "{:?}", ended.error);
    let error = ended.error.unwrap_or_default();
    assert!(error.contains("it keeps nothing across a restart"), "{error}");
    // Nobody started it but whoever applied it: they may start it again.
    assert!(error.contains("start it again with") && error.contains("apply test/forgets-held`"), "{error}");
    assert!(!error.contains("apply it to run it"), "{error}");
}

#[tokio::test]
async fn what_is_done_for_each_of_a_thousand_is_one_decision_and_each_is_done_once_in_order() {
    let rig = Rig::new().await;
    let run = rig.run(&source("test/marks"), json!({ "count": 1000 })).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    let said = json!({ "marked": 1000, "last": { "marked": "m-999" }, "decided": 1 });
    assert_eq!(run.outputs, said);
    let counted: Vec<u64> = (0..1000).map(|at| rig.shared.count(&format!("m-{at}"))).collect();
    assert!(counted.iter().all(|count| *count == 1), "{counted:?}");
    assert_eq!(rig.shared.count("unsaid"), 0, "an item's own `key` is said over the decision's `with`");
    // One step, and once it has ended what it was decided as is kept cut to what the factory keeps (card 904):
    // its key, its action and the list it was done for, the largest elements cut first, the list still a list.
    assert_eq!(run.steps.len(), 1);
    let kept = crate::step(&run, "marks").decided.clone().expect("what it was decided as");
    assert_eq!((&kept["key"], &kept["do"]), (&json!("marks"), &json!("test.mark")));
    let each = kept["each"].as_array().expect("the list it was done for, kept as a list");
    assert_eq!(each.len(), 1000, "no element taken away, only cut");
    assert!(
        kept.to_string().len() <= journal::letgo::RECEIVED_KEPT + 64,
        "{} bytes kept",
        kept.to_string().len()
    );
}

#[tokio::test]
async fn the_decisions_of_each_item_of_a_list_are_done_one_after_another_and_one_it_leaves_out_is_passed_over()
 {
    let rig = Rig::new().await;
    let run = rig.run(&source("test/hears"), json!({})).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    let heard = json!([
        { "mark": { "marked": "a-0" }, "told": { "marked": "b-0" } },
        { "mark": { "marked": "a-1" }, "told": null },
        { "mark": { "marked": "a-2" }, "told": { "marked": "b-2" } },
    ]);
    assert_eq!(run.outputs, json!({ "heard": heard }));
    for key in ["a-0", "b-0", "a-1", "a-2", "b-2"] {
        assert_eq!(rig.shared.count(key), 1, "{key}");
    }
    assert_eq!(rig.shared.count("b-1"), 0);
}

#[tokio::test]
async fn a_run_in_hand_of_one_that_takes_turns_ends_after_a_restart_and_then_it_is_carried_over() {
    let mut rig = Rig::new().await;
    let since = rig.clock.sleep_count();
    let lane = rig.apply(&source("test/carried"), json!({})).await.instance;
    rig.event("instance.active", |event| event.source.instance.as_deref() == Some(lane.as_str())).await;
    let ping = json!({ "word": "first" });
    rig.journal.emit("ping.said", kernel::Source::default(), ping).await.unwrap();
    rig.soon("the run it heard to sleep", rig.clock.sleeps_started(since + 1)).await;
    let asked = rig.apply("behaviour:test/carried@2", json!({})).await;
    let waiting = rig.engine.run(asked.run.as_ref().unwrap()).await.unwrap();
    assert_eq!((waiting.flow.as_str(), waiting.status), ("on_update", RunStatus::Running));

    // Stopped with the run in hand and the carrying waiting for it: the
    // run is taken up, ends on the text it began with, and then the
    // instance is carried over.
    rig.restart().await;
    rig.advance_after(since + 1, 1, "1m").await;
    assert_eq!(rig.finished(&asked).await.status, RunStatus::Ok);
    let is = rig.instance(&lane).await;
    assert_eq!((is.source.as_str(), is.state["last"].clone()), ("behaviour:test/carried@2", json!("first")));
    let ended = rig.events("run.finished").await;
    let heard =
        ended.iter().find(|event| event.data["flow"] == "on.heard-1").expect("the run it heard ended");
    assert_eq!(heard.data["status"], "ok", "{:?}", heard.data);
}

#[tokio::test]
async fn an_update_that_fails_after_one_that_failed_goes_back_to_what_is_running_as_the_first_did() {
    let rig = Rig::new().await;
    let first = rig.run(&source("test/stands"), json!({ "to": "me" })).await;
    assert_eq!(first.status, RunStatus::Ok, "{:?}", first.error);
    let applied = rig.apply(&source("test/stands"), json!({ "to": "me" })).await;
    let id = applied.instance.clone();
    // Twice running, as a second change comes before the first is put right.
    for to in ["you", "them"] {
        let failed = rig.apply(&source("test/stands"), json!({ "to": to, "throws": true })).await;
        let ended = rig.finished(&failed).await;
        assert_eq!(ended.status, RunStatus::Failed, "{to}");
        let now = rig.engine.process(&id).await.unwrap();
        assert_eq!(now.status, runner::InstanceStatus::Active, "{to}: {:?}", now.error);
        assert_eq!(
            (now.params["to"].as_str(), now.params["throws"].as_bool()),
            (Some("me"), Some(false)),
            "{to}"
        );
    }
    assert_eq!(rig.events("instance.update_failed").await.len(), 2);
    assert!(rig.events("instance.failed").await.is_empty());
    // And it still does what it did: it answers what is said to it.
    let worked = rig.run(&source("test/stands"), json!({ "to": "you" })).await;
    assert_eq!(worked.status, RunStatus::Ok, "{:?}", worked.error);
    assert_eq!(rig.engine.process(&id).await.unwrap().params["to"], "you");
}

#[tokio::test]
async fn what_is_said_while_a_handler_takes_up_its_run_after_a_restart_is_waited_for_until_it_has_done_with_it()
 {
    let mut rig = Rig::new().await;
    let pokes = rig.apply(&source("test/pokes"), json!({})).await.instance;
    rig.event("instance.active", |event| event.source.instance.as_deref() == Some(pokes.as_str())).await;
    let held = json!({ "gate": "taken-up", "mark": "first" });
    rig.journal.emit("poke.said", kernel::Source::default(), held).await.unwrap();
    rig.reached("taken-up").await;

    // Started again with that run in hand: the handler takes it up, and
    // waits at its gate, before it listens again. The instance is active,
    // and what is said to it now is its: whoever waits for that to be done
    // with is not answered while the handler has yet to come to it.
    rig.restart().await;
    let poke = json!({ "mark": "second" });
    let said = rig.journal.emit("poke.said", kernel::Source::default(), poke).await.unwrap();
    let handled = rig.engine.handled(&rig.journal, &said);
    tokio::pin!(handled);
    let answered = tokio::select! {
        biased;
        () = &mut handled => true,
        () = std::future::ready(()) => false,
    };
    assert!(!answered, "answered with the handler not yet listening, and the poke not yet heard");
    rig.open("taken-up");
    rig.soon("what heard the poke to have done with it", handled).await;
    assert_eq!((rig.shared.count("first"), rig.shared.count("second")), (1, 1));
}

#[tokio::test]
async fn a_restriction_survives_a_failed_handover_and_only_an_authorized_force_releases_it() {
    let mut rig = Rig::new().await;
    let mut request = rig.request(&source("test/stands"), json!({"to":"me"}));
    request.labels.insert("_shipped_only".into(), "true".into());
    let first = rig.engine.apply(request).await.unwrap();
    assert_eq!(rig.finished(&first).await.status, RunStatus::Ok);
    let id = &first.instance;
    let mut narrow = crate::user();
    narrow.scopes = vec!["run:test/stands".into()];
    let forced = rig
        .engine
        .apply_again_by_caller(id, narrow.clone(), (true, false), Default::default())
        .await
        .unwrap();
    assert_eq!(rig.finished(&forced).await.status, RunStatus::Ok);
    assert!(rig.instance(id).await.labels.contains_key("_shipped_only"));
    let changed = kernel::fields(json!({"throws":true}));
    let tried = rig.engine.apply_again_by_caller(id, crate::user(), (true, false), changed).await.unwrap();
    assert_eq!(rig.finished(&tried).await.status, RunStatus::Failed);
    rig.restart().await;
    let kept = rig.instance(id).await;
    assert_eq!(kept.principal, narrow);
    assert!(kept.labels.contains_key("_shipped_only"));
    let forced =
        rig.engine.apply_again_by_caller(id, crate::user(), (true, false), Default::default()).await.unwrap();
    assert_eq!(rig.finished(&forced).await.status, RunStatus::Ok);
    rig.restart().await;
    let now = rig.instance(id).await;
    assert_eq!(now.principal, crate::user());
    assert!(!now.labels.contains_key("_shipped_only"));
}

#[tokio::test]
async fn a_forced_refresh_as_the_recorded_holder_keeps_the_tree_restricted() {
    let rig = Rig::new().await;
    let mut request = rig.request(&source("test/parent"), json!({"to":"me"}));
    request.principal.scopes = vec!["projects:begin".into(), "blueprints:run".into()];
    request.labels.insert("_shipped_only".into(), "blueprints:run".into());
    let first = rig.engine.apply(request.clone()).await.unwrap();
    assert_eq!(rig.finished(&first).await.status, RunStatus::Ok);
    let id = &first.instance;
    let child = rig
        .engine
        .processes(Default::default())
        .await
        .unwrap()
        .into_iter()
        .find(|p| p.parent.as_ref() == Some(id))
        .unwrap();
    assert!(child.labels.contains_key("_shipped_only"));
    let recorded = rig.instance(id).await.principal;
    let refreshed = rig.engine.apply_again(id, recorded, true, false).await.unwrap();
    assert_eq!(rig.finished(&refreshed).await.status, RunStatus::Ok);
    assert!(rig.instance(id).await.labels.contains_key("_shipped_only"));
    assert!(rig.instance(&child.id).await.labels.contains_key("_shipped_only"));

    request.force = true;
    request.labels.clear();
    let repeated = rig.engine.apply(request).await.unwrap();
    assert_eq!(rig.finished(&repeated).await.status, RunStatus::Ok);
    assert!(rig.instance(id).await.labels.contains_key("_shipped_only"));
    assert!(rig.instance(&child.id).await.labels.contains_key("_shipped_only"));
}
