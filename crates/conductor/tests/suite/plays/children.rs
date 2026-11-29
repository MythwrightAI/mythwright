//! What a behaviour starts and calls, stopped anywhere and started again:
//! something over at once, others quick, slow, failing and keeping
//! nothing, what runs under an environment and what it starts there, what
//! a failed instance had started, and a parent whose child ends before or
//! after its own steps.

use behaviour::{Hears, Shipped, View};
use serde_json::{Value, json};

use super::{asked, said, status};
use crate::anywhere::{Act, Does, Scenario, Seen, anywhere, once, then};
use crate::behaved::{add, gave, meta, setting, staged};
use crate::judged::{kept_nothing, rested};

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

fn start(key: &str, named: &str, with: Value) -> Value {
    one(key, "start", json!({ "blueprint": named, "as": key, "with": with }))
}

fn call(key: &str, named: &str, with: Value) -> Value {
    one(key, "call", json!({ "blueprint": named, "with": with }))
}

/// Starts what is over at once, and goes on.
fn spawns(view: &View) -> Value {
    let stages = [
        vec![start("kept", "test/instant", json!({}))],
        vec![one("after", "test.mark", json!({ "key": "after-spawn" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Calls one quick, one slow, one that fails, one that keeps nothing, and
/// starts one slow; and says what they gave.
fn family(view: &View) -> Value {
    let mut quick = call("q", "test/quick", json!({ "n": 21 }));
    quick["with"]["as"] = json!("the-quick");
    quick["labels"] = json!({ "way": "plain" });
    let failed = view.done("f").and_then(|done| done.why.clone()).is_some();
    let got = gave(view, "q").map_or(Value::Null, |q| q["doubled"].clone());
    let brief = gave(view, "b").map_or(Value::Null, |b| b["v"].clone());
    let stages = [
        vec![quick],
        vec![call("s", "test/slow", json!({}))],
        vec![call("f", "test/failing", json!({}))],
        vec![call("b", "test/brief", json!({}))],
        vec![start("spawned", "test/slow", json!({}))],
        vec![one("use", "test.echo", json!({ "got": got, "failed": failed, "brief": brief }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Doubles what it is handed.
fn quick(view: &View) -> Value {
    let n = view.about["n"].as_i64().unwrap_or(0);
    let doubled = gave(view, "double").map_or(Value::Null, |double| double["v"].clone());
    let stages = [vec![one("double", "test.echo", json!({ "v": n * 2 }))]];
    staged(view, &stages, json!({ "end": "done", "said": { "doubled": doubled } }))
}

/// Fails at what may not fail.
fn failing(view: &View) -> Value {
    let mut bad = one("bad", "test.fails", json!({ "message": "it could not" }));
    bad["must"] = json!(true);
    staged(view, &[vec![bad]], json!({ "end": "done" }))
}

/// Keeps nothing as it goes: says one, sleeps, says two.
fn brief(view: &View) -> Value {
    let v = gave(view, "two").map_or(Value::Null, |two| two["v"].clone());
    let stages = [
        vec![one("one", "test.echo", json!({ "v": 1 }))],
        vec![one("nap", "test.sleep", json!({ "for": "1m" }))],
        vec![one("two", "test.echo", json!({ "v": 2 }))],
    ];
    staged(view, &stages, json!({ "end": "done", "said": { "v": v } }))
}

/// Reads its environment, calls and starts what reads it too.
fn under(view: &View) -> Value {
    let env = &view.environment;
    let read = one("read", "test.echo", json!({ "name": env["name"], "api": env["vars"]["api"] }));
    let called = gave(view, "called").map_or(Value::Null, |called| called["name"].clone());
    let stages = [
        vec![read],
        vec![one("called", "call", json!({ "blueprint": "test/beneath", "as": "called" }))],
        vec![start("kept", "test/beneath", json!({}))],
    ];
    staged(view, &stages, json!({ "end": "done", "said": { "name": env["name"], "called": called } }))
}

/// Runs under none of its project's environments, and starts and calls
/// what it starts under the one it names.
fn targeted(view: &View) -> Value {
    let named = |key: &str, does: &str, environment: Option<&str>| {
        let mut with = json!({ "blueprint": "test/beneath", "as": key });
        if let Some(environment) = environment {
            with["environment"] = json!(environment);
        }
        one(key, does, with)
    };
    let name = |key: &str| gave(view, key).map_or(Value::Null, |out| out["name"].clone());
    let stages = [
        vec![one("read", "test.echo", json!({ "name": view.environment["name"] }))],
        vec![named("called", "call", Some("prod"))],
        vec![named("kept", "start", Some("prod"))],
        vec![named("same", "call", None)],
    ];
    staged(
        view,
        &stages,
        json!({ "end": "done", "said": { "called": name("called"), "same": name("same") } }),
    )
}

/// Reads the environment it runs under, and says it.
fn beneath(view: &View) -> Value {
    let name = gave(view, "read").map_or(Value::Null, |read| read["name"].clone());
    let stages = [vec![one("read", "test.echo", json!({ "name": view.environment["name"] }))]];
    staged(view, &stages, json!({ "end": "done", "said": { "name": name } }))
}

/// Starts what stays, sleeps, and fails over it while that is at work.
fn falls(view: &View) -> Value {
    let mut bad = one("bad", "test.fails", json!({ "message": "it could not" }));
    bad["must"] = json!(true);
    let stages = [
        vec![start("the-kid", "test/lasts", json!({}))],
        vec![one("nap", "test.sleep", json!({ "for": "1m" }))],
        vec![bad],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Stays; marks as it begins; and for each `lasts.go` sleeps long and
/// then marks. Marks as it is stopped.
fn lasts(view: &View) -> Value {
    let stages = match view.heard.is_null() {
        true => vec![vec![one("begin", "test.mark", json!({ "key": "lasts-began" }))]],
        false => vec![
            vec![one("long", "test.sleep", json!({ "for": "10m" }))],
            vec![one("after", "test.mark", json!({ "key": "lasts-went-on" }))],
        ],
    };
    staged(view, &stages, json!({ "end": "done" }))
}

/// Starts what is over at once, then waits to be told to go on.
fn ends_first(view: &View) -> Value {
    let stages = [
        vec![start("kept", "test/instant", json!({}))],
        vec![one("on", "wait", json!({ "event": "go.on" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Starts what waits to be told to go on.
fn ends_after(view: &View) -> Value {
    staged(view, &[vec![start("kept", "test/waiting", json!({}))]], json!({ "end": "done" }))
}

/// Waits to be told to go on.
fn waiting(view: &View) -> Value {
    staged(view, &[vec![one("wait", "wait", json!({ "event": "go.on" }))]], json!({ "end": "done" }))
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    add(shipped, meta("test/spawns", &["test.mark"], &["done"]), spawns);
    add(shipped, meta("test/family", &["test.echo"], &["done"]), family);
    let mut quicker = meta("test/quick", &["test.echo"], &["done"]);
    quicker.takes = vec![setting("n", "number", json!(1))];
    add(shipped, quicker, quick);
    add(shipped, meta("test/failing", &["test.fails"], &["done"]), failing);
    let mut briefly = meta("test/brief", &["test.echo", "test.sleep"], &["done"]);
    briefly.keeps_nothing = true;
    add(shipped, briefly, brief);
    add(shipped, meta("test/under", &["test.echo"], &["done"]), under);
    add(shipped, meta("test/targeted", &["test.echo"], &["done"]), targeted);
    add(shipped, meta("test/beneath", &["test.echo"], &["done"]), beneath);
    add(shipped, meta("test/falls", &["test.sleep", "test.fails"], &["done"]), falls);
    let mut lasting = meta("test/lasts", &["test.mark", "test.sleep"], &["done"]);
    lasting.hears =
        vec![Hears { name: Some("go".into()), on: "lasts.go".into(), outside: true, ..Hears::default() }];
    lasting.stops = vec![behaviour::Stop {
        does: "test.mark".into(),
        with: json!({ "key": "lasts-stopped" }).as_object().cloned().unwrap_or_default(),
        when: None,
    }];
    add(shipped, lasting, lasts);
    add(shipped, meta("test/ends-first", &[], &["done"]), ends_first);
    add(shipped, meta("test/ends-after", &[], &["done"]), ends_after);
    add(shipped, meta("test/waiting", &[], &["done"]), waiting);
}

#[tokio::test]
async fn what_a_behaviour_starts_is_started_once_though_its_steps_were_over_before_the_conductor_stopped() {
    let found = anywhere(Scenario::of("spawns", "behaviour:test/spawns@1").judged(rested)).await;
    let kept = "test/spawns@1[test/spawns] > test/instant@1[kept]";
    assert_eq!(found.usual["ended"][kept].as_array().map(Vec::len), Some(1), "{}", found.usual);
    assert_eq!(asked(&found, "after:test.mark"), 1);
    // Active for what it started alone, it is done once that has ended.
    assert_eq!(status(&found, "test/spawns@1[test/spawns]"), "done", "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn others_called_and_started_come_to_the_same_wherever_the_conductor_is_stopped() {
    let family = Scenario::of("family", "behaviour:test/family@1")
        .over("10m", "1m")
        .plain(&[("test/brief@1", &["one", "nap", "two"])])
        .judged(kept_nothing);
    let found = anywhere(family).await;
    let used = &found.usual["runs"]["test/family@1[test/family]"]["main"][0]["steps"]["use"]["gave"];
    assert_eq!(used, &json!({ "got": 42, "failed": true, "brief": 2 }), "{}", found.usual);
    found.held();
}

impl crate::Rig {
    /// Makes each environment a play applies something under, with one
    /// variable, `api`, before the play begins.
    pub async fn makes_environments(&self, acts: &[Act]) {
        for act in acts {
            if let Does::ApplyUnder(project, environment, ..) | Does::ApplyBeside(project, environment, ..) =
                &act.does
            {
                if self.engine.environment_of(project, environment).await.unwrap().is_some() {
                    continue;
                }
                let source = kernel::Source::actor(crate::user().actor());
                self.engine
                    .make_environment(project, environment, &crate::user(), source.clone())
                    .await
                    .unwrap();
                let api = kernel::fields(json!({ "api": format!("https://{environment}.example") }));
                let set = |held: &mut conductor::environs::Environment| held.set(&api, None);
                self.engine
                    .change_environment(project, environment, set, &crate::user(), source)
                    .await
                    .unwrap();
            }
        }
    }
}

#[tokio::test]
async fn what_runs_under_an_environment_and_what_it_starts_stay_under_it_wherever_the_conductor_is_stopped() {
    let mut under = Scenario::of("under", "behaviour:test/under@1").judged(rested);
    under.acts = vec![then(Does::ApplyUnder("shop", "prod", "behaviour:test/under@1", json!({})))];
    let found = anywhere(under).await;
    let read = &found.usual["runs"]["test/under@1[test/under]"]["main"][0];
    assert_eq!(read["outputs"], json!({ "name": "prod", "called": "prod" }), "{}", found.usual);
    assert_eq!(read["steps"]["read"]["gave"], json!({ "name": "prod", "api": "https://prod.example" }));
    for child in ["called", "kept"] {
        let child = format!("test/under@1[test/under] > test/beneath@1[{child}]");
        let gave = &found.usual["runs"][&child]["main"][0]["steps"]["read"]["gave"];
        assert_eq!(gave, &json!({ "name": "prod" }), "{child}: {}", found.usual);
    }
    assert_eq!(status(&found, "test/under@1[test/under]"), "done", "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn what_runs_under_none_starts_its_children_under_the_environment_its_decisions_name_wherever_the_conductor_is_stopped()
 {
    let mut targeted = Scenario::of("targeted", "behaviour:test/targeted@1").judged(rested);
    targeted.acts = vec![then(Does::ApplyBeside("shop", "prod", "behaviour:test/targeted@1", json!({})))];
    let found = anywhere(targeted).await;
    let read = &found.usual["runs"]["test/targeted@1[test/targeted]"]["main"][0];
    assert_eq!(read["outputs"], json!({ "called": "prod", "same": "" }), "{}", found.usual);
    assert_eq!(read["steps"]["read"]["gave"], json!({ "name": "" }));
    let kept = "test/targeted@1[test/targeted] > test/beneath@1[kept]";
    let gave = &found.usual["runs"][kept]["main"][0]["steps"]["read"]["gave"];
    assert_eq!(gave, &json!({ "name": "prod" }), "{}", found.usual);
    assert_eq!(status(&found, "test/targeted@1[test/targeted]"), "done", "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn what_a_failed_instance_started_is_stopped_as_anything_is_wherever_the_conductor_is_stopped() {
    let falling = Scenario::of("falls", "behaviour:test/falls@1")
        .and(then(Does::Say("lasts.go", json!({ "act": 1 }))))
        .over("2m", "1m");
    let found = anywhere(falling).await;
    let kid = "test/falls@1[test/falls] > test/lasts@1[the-kid]";
    assert_eq!(status(&found, "test/falls@1[test/falls]"), "failed", "{}", found.usual);
    assert_eq!(status(&found, kid), "stopped", "{}", found.usual);
    assert_eq!(asked(&found, ":test.mark (on_stop 0)"), 1, "what it does as it stops: {}", found.usual);
    let under_way = &found.usual["runs"][kid]["on.go"][0];
    assert_eq!(under_way["status"], "cancelled", "{}", found.usual);
    assert_eq!(said(&found, "instance.stopped"), 1);
    found.held();
}

#[tokio::test]
async fn a_parent_whose_child_ended_before_its_own_steps_is_done_wherever_the_conductor_is_stopped() {
    let child_over = |seen: &Seen| seen.said("instance.finished") > 0;
    let scenario = Scenario::of("ends-first", "behaviour:test/ends-first@1")
        .and(once(child_over, Does::Say("go.on", json!({ "act": "go" }))));
    let found = anywhere(scenario).await;
    let parent = "test/ends-first@1[test/ends-first]";
    assert_eq!(status(&found, parent), "done", "{}", found.usual);
    assert_eq!(found.usual["ended"][parent].as_array().map(Vec::len), Some(1), "{}", found.usual);
    // It was never active: nothing it started was alive as its steps ended.
    assert_eq!(said(&found, "instance.active"), 0, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_parent_whose_child_ends_after_its_own_steps_comes_to_rest_wherever_the_conductor_is_stopped() {
    let parent_active = |seen: &Seen| seen.said("instance.active") > 0;
    let scenario = Scenario::of("ends-after", "behaviour:test/ends-after@1")
        .and(once(parent_active, Does::Say("go.on", json!({ "act": "go" }))));
    let found = anywhere(scenario).await;
    let parent = "test/ends-after@1[test/ends-after]";
    assert_eq!(status(&found, parent), "done", "{}", found.usual);
    assert_eq!(found.usual["ended"][parent].as_array().map(Vec::len), Some(1), "{}", found.usual);
    assert_eq!(said(&found, "instance.active"), 1, "{}", found.usual);
    assert_eq!(status(&found, &format!("{parent} > test/waiting@1[kept]")), "done");
    found.held();
}
