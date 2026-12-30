//! A stop by name told what to leave be (`unless`): what is alive under
//! the name is asked as it is found, and one started under the name after
//! the stop was asked for, which says so of itself, is left running.
//!
//! The order is forced: the stop waits at a gate after it was decided,
//! and the one it was asked about is ended and another started under its
//! name meanwhile, as a round ends and a new one is begun for the same
//! piece of work while whoever saw it moved away is still deciding.

use behaviour::{Hears, Shipped, View};
use runner::{InstanceStatus, ProcessFilter, ProcessInfo};
use serde_json::{Value, json};

use crate::Rig;
use crate::behaved::{add, meta, setting, source, staged};

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

fn heard(name: &str, on: &str) -> Hears {
    Hears { name: Some(name.into()), on: on.into(), outside: true, ..Hears::default() }
}

/// Stays; begins a kid under one name, told which `count` it was begun
/// for; and as it is told that the count moved on, waits at a gate and
/// then stops the kid, unless that kid was begun for this count or a later.
fn keeper(view: &View) -> Value {
    let data = &view.heard["data"];
    let each = match view.by.as_str() {
        "begin" => vec![vec![one(
            "kid",
            "start",
            json!({ "blueprint": "test/spared", "as": "kid", "with": { "count": data["count"] } }),
        )]],
        "away" => {
            let mut stop = json!({ "instance": "kid", "missing_ok": true });
            if !data["unless"].is_null() {
                stop["unless"] = data["unless"].clone();
            }
            let mut stopped = one("stopped", "stop", stop);
            stopped["must"] = json!(true);
            vec![vec![one("held", "test.gate", json!({ "name": "away" }))], vec![stopped]]
        }
        _ => Vec::new(),
    };
    staged(view, &each, json!({ "end": "done" }))
}

/// Stays, saying which count it was begun for.
fn kept(view: &View) -> Value {
    staged(view, &[], json!({ "end": "done" }))
}

pub(crate) fn behaviours(shipped: &mut Shipped) {
    let mut reach = meta("test/reach", &["test.reach"], &["done"]);
    reach.hears = vec![heard("check", "memory.reach.check")];
    add(shipped, reach, |view| {
        staged(view, &[vec![one("read", "test.reach", json!({}))]], json!({"end":"done"}))
    });
    let mut keeping = meta("test/sparing", &["test.gate"], &["done"]);
    keeping.hears = vec![heard("begin", "sparing.begin"), heard("away", "sparing.away")];
    add(shipped, keeping, keeper);
    let mut kid = meta("test/spared", &[], &["done"]);
    kid.takes = vec![setting("count", "int", json!(-1))];
    kid.hears = vec![heard("poke", "spared.poke")];
    add(shipped, kid, kept);
}

/// The kid alive under the keeper, once it is the one begun for `count`.
pub(crate) async fn kid(rig: &Rig, keeper: &str, count: i64) -> ProcessInfo {
    let filter =
        ProcessFilter { parent: Some(keeper.into()), live_only: true, limit: 10, ..Default::default() };
    rig.soon(&format!("the kid begun for {count}"), async {
        let mut begun = rig.follow("instance.active");
        loop {
            let alive = rig.engine.processes(filter.clone()).await.unwrap();
            // Begun, and not only being begun: what is asked of it after is asked of one that runs.
            let begun_for =
                |kid: &ProcessInfo| kid.params["count"] == count && kid.status == InstanceStatus::Active;
            if let Some(kid) = alive.into_iter().find(begun_for) {
                return kid;
            }
            begun.next().await.unwrap();
        }
    })
    .await
}

/// The one that stops, once it hears.
async fn sparing(rig: &Rig) -> String {
    let id = rig.apply(&source("test/sparing"), json!({})).await.instance;
    rig.event("instance.active", |event| event.source.instance.as_deref() == Some(id.as_str())).await;
    id
}

pub(crate) async fn say(rig: &Rig, topic: &str, data: Value) {
    rig.journal.emit(topic, kernel::Source::actor("user:ada"), data).await.unwrap();
}

/// What the keeper's stop came to, once its run of `away` begun after
/// `mark` is over.
async fn stopped(rig: &Rig, keeper: &str, mark: u64) -> Value {
    let over = rig
        .event("run.finished", |event| {
            event.seq > mark
                && event.source.instance.as_deref() == Some(keeper)
                && event.data["flow"] == "on.away"
        })
        .await;
    let run = rig.engine.run(over.source.run.as_deref().unwrap()).await.unwrap();
    assert_eq!(run.status, runner::RunStatus::Ok, "{:?}", run.error);
    crate::step(&run, "stopped").output.clone()
}

/// The kid begun for `count` alive, the keeper told the count moved on
/// and held as it is about to stop it, told `unless`; meanwhile that kid
/// ends and another is begun under the name for the count it was told of.
/// The two kids, and what the stop came to once it went on.
async fn interleaved(
    rig: &Rig,
    keeper: &str,
    count: i64,
    unless: Value,
) -> (ProcessInfo, ProcessInfo, Value) {
    say(rig, "sparing.begin", json!({ "count": count })).await;
    let first = kid(rig, keeper, count).await;
    let mark = rig.mark();
    say(rig, "sparing.away", json!({ "unless": unless })).await;
    rig.event("test.reached", |event| event.seq > mark && event.data["gate"] == "away").await;
    rig.engine.stop(&first.id).await.unwrap();
    say(rig, "sparing.begin", json!({ "count": count + 1 })).await;
    let second = kid(rig, keeper, count + 1).await;
    assert_ne!(first.id, second.id);
    rig.open("away");
    let came = stopped(rig, keeper, mark).await;
    (first, second, came)
}

#[tokio::test]
async fn a_stop_by_name_leaves_be_what_was_begun_under_the_name_since_it_was_asked_for_where_that_says_so() {
    let rig = Rig::new().await;
    let keeper = sparing(&rig).await;
    // Told what leaves a kid begun for the count it moved on to be, the
    // kid begun since is left running.
    let (_, second, came) = interleaved(&rig, &keeper, 4, json!({ "param": "count", "at_least": 5 })).await;
    assert_eq!(came, json!({ "instance": second.id, "stopped": false, "left": true }));
    assert_eq!(rig.instance(&second.id).await.status, InstanceStatus::Active, "the kid begun since runs on");
    rig.engine.stop(&second.id).await.unwrap();

    // Told nothing of it, as a stop always was, the stop asked for a kid
    // that ended stops the one begun since in its place.
    let (_, second, came) = interleaved(&rig, &keeper, 6, Value::Null).await;
    assert_eq!(came, json!({ "instance": second.id, "stopped": true }));
    assert_eq!(rig.instance(&second.id).await.status, InstanceStatus::Stopped);
}

#[tokio::test]
async fn a_stop_by_name_stops_what_it_finds_where_that_does_not_say_what_leaves_it_be() {
    let rig = Rig::new().await;
    let keeper = sparing(&rig).await;
    say(&rig, "sparing.begin", json!({ "count": 4 })).await;
    let first = kid(&rig, &keeper, 4).await;
    say(&rig, "sparing.away", json!({ "unless": { "param": "count", "at_least": 5 } })).await;
    rig.reached("away").await;
    rig.open("away");
    let came = stopped(&rig, &keeper, 0).await;
    assert_eq!(came, json!({ "instance": first.id, "stopped": true }));
    assert_eq!(rig.instance(&first.id).await.status, InstanceStatus::Stopped);

    // Nor does one that says nothing of it, or a stop told nothing to leave be.
    for unless in [json!({ "label": "count", "is": "5" }), Value::Null] {
        say(&rig, "sparing.begin", json!({ "count": 5 })).await;
        let kid = kid(&rig, &keeper, 5).await;
        let mark = rig.mark();
        say(&rig, "sparing.away", json!({ "unless": unless })).await;
        rig.event("test.reached", |event| event.seq > mark && event.data["gate"] == "away").await;
        rig.open("away");
        rig.event("instance.stopped", |event| event.source.instance.as_deref() == Some(kid.id.as_str()))
            .await;
        assert_eq!(rig.instance(&kid.id).await.status, InstanceStatus::Stopped, "{unless}");
    }
}

#[tokio::test]
async fn a_stop_told_to_leave_be_what_cannot_be_compared_fails_saying_what_it_takes() {
    let rig = Rig::new().await;
    let keeper = sparing(&rig).await;
    say(&rig, "sparing.away", json!({ "unless": { "param": "count", "below": "many" } })).await;
    rig.reached("away").await;
    rig.open("away");
    let over = rig
        .event("run.finished", |event| {
            event.source.instance.as_deref() == Some(keeper.as_str()) && event.data["flow"] == "on.away"
        })
        .await;
    let run = rig.engine.run(over.source.run.as_deref().unwrap()).await.unwrap();
    let why = run.error.unwrap_or_default();
    assert!(why.contains("`unless` compares `below` with a number"), "{why}");
}

#[tokio::test]
async fn an_instance_requires_its_project_even_without_a_route() {
    let rig = Rig::new().await;
    let mut request = rig.request(&source("test/stands"), json!({"to":"me"}));
    request.project = Some("b".into());
    let mut outside = crate::user();
    outside.opens = kernel::Opens::project("a");
    request.principal = outside.clone();
    let engine = &rig.engine;
    assert!(engine.apply(request.clone()).await.is_err());
    request.principal = crate::user();
    let applied = engine.apply(request.clone()).await.unwrap();
    rig.finished(&applied).await;
    let id = &applied.instance;
    request.principal = outside.clone();
    assert!(engine.apply(request).await.is_err());
    assert!(engine.apply_again(id, outside.clone(), true, true).await.is_err());
    assert!(engine.label(id, &["mine".into()], &[], &outside).await.is_err());
    assert!(engine.stop_by(id, &outside).await.is_err());
    assert!(engine.process(id).await.unwrap().status.is_live());
    engine.stop_by(id, &crate::user()).await.unwrap();
}

#[tokio::test]
async fn hidden_project_parameter_is_missing() {
    let rig = Rig::new().await;
    for project in ["b", "absent"] {
        let mut request = rig.request(&source("test/stands"), json!({"project":project}));
        request.principal.opens = kernel::Opens::project("a");
        let error = rig.engine.apply(request).await.err().unwrap();
        assert_eq!(error.message, format!("there is no project `{project}`"));
    }
}

/// One of `behaviour` applied in `a` by somebody who opens it, and what
/// they open now, which the test may change.
pub(crate) async fn begun(behaviour: &str) -> (Rig, String, std::sync::Arc<std::sync::Mutex<kernel::Opens>>) {
    use std::sync::{Arc, Mutex};
    let rig = Rig::new().await;
    let current = Arc::new(Mutex::new(kernel::Opens::project("a")));
    let lookup = current.clone();
    rig.journal.opened_with(journal::Opened {
        actor: Arc::new(move |_| {
            let opens = lookup.lock().unwrap().clone();
            crate::late::held();
            opens
        }),
        process: Arc::new(|_| None),
    });
    let mut request = rig.request(&source(behaviour), json!({}));
    request.project = Some("a".into());
    request.principal.opens = kernel::Opens::project("a");
    let applied = rig.engine.apply(request).await.unwrap();
    rig.finished(&applied).await;
    (rig, applied.instance, current)
}

/// Records `id` and what is under it without their project, as an earlier
/// version did, and starts the conductor again.
pub(crate) async fn planted(rig: &mut Rig, id: &str) {
    rig.engine.halt();
    rig.engine.halted().await;
    let target = id.to_string();
    let mut by = crate::user();
    by.opens = kernel::Opens::nothing();
    let saved = serde_json::to_string(&by).unwrap();
    rig.journal
        .db()
        .call(move |db| {
            let sql = "UPDATE instances SET principal=?1, supervisor='parent' WHERE id=?2";
            assert_eq!(db.execute(sql, [&saved, &target])?, 1);
            db.execute("UPDATE instances SET principal=?1 WHERE parent=?2", [&saved, &target])
        })
        .await
        .unwrap();
    rig.restart().await;
    assert!(!rig.instance(id).await.principal.opens("a"));
}

async fn recorded(old: bool) -> (Rig, String, std::sync::Arc<std::sync::Mutex<kernel::Opens>>) {
    let (mut rig, id, current) = begun("test/reach").await;
    if old {
        planted(&mut rig, &id).await;
    }
    (rig, id, current)
}

/// What it can reach as it is told to look, by an event of the factory's own, which is heard whatever it opens.
async fn reach(rig: &Rig, id: &str) -> Value {
    let mark = rig.mark();
    say(rig, "memory.reach.check", json!({})).await;
    let event = rig
        .event("run.finished", |e| {
            e.seq > mark && e.source.instance.as_deref() == Some(id) && e.data["flow"] == "on.check"
        })
        .await;
    let run = rig.engine.run(event.source.run.as_deref().unwrap()).await.unwrap();
    crate::step(&run, "read").output.clone()
}

#[tokio::test]
async fn recorded_holder_after_restart() {
    let (rig, id, _) = recorded(true).await;
    assert_eq!(reach(&rig, &id).await["a"], true);
}

#[tokio::test]
async fn recorded_holder_restores_steps() {
    let (rig, id, _) = recorded(true).await;
    let row = rig.instance(&id).await;
    assert!(rig.engine.restore_steps(&row, "parent").await.unwrap().is_some());
}

#[tokio::test]
async fn recorded_holder_gains_a_project() {
    let (rig, id, current) = recorded(false).await;
    assert_eq!(reach(&rig, &id).await["b"], false);
    if let kernel::Opens::Only { projects, .. } = &mut *current.lock().unwrap() {
        projects.insert("b".into());
    }
    assert_eq!(reach(&rig, &id).await["b"], true);
}

#[tokio::test]
async fn recorded_holder_loses_a_project() {
    let (rig, id, current) = recorded(true).await;
    assert_eq!(reach(&rig, &id).await["a"], true);
    *current.lock().unwrap() = kernel::Opens::nothing();
    assert_eq!(reach(&rig, &id).await["a"], false);
    let row = rig.instance(&id).await;
    assert!(rig.engine.restore_steps(&row, "parent").await.is_err());
}
