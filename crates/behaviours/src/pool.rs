//! `std/pool`: a limited number work at once, and the rest wait their
//! turn and are told what for, as the shipped blueprint of the same name
//! does it (`blueprints/std/pool.bp`, version 8), decided in Rust.
//!
//! It stands, one for a stage's column, and is asked once for each thing
//! it hears, under the name the text's handler had (`asked`, `released`,
//! `ended`, …), one at a time. Who is given a place is worked out by
//! `pool.turn`, which is a step: it asks whether each that holds a place
//! is still there, and what it answered stands when a run is asked again
//! after the pool has kept what came of it. What it keeps is the text's
//! (`held`, `waiting`, `abouts`, `priorities`, `paused`), so a pool the
//! text kept is taken over where it is.
//!
//! The text's `on_update` (applied again with another `limit`, that it
//! gives another number of places is said) is done where the pool hears
//! that it was applied again (`changed`), by what it kept of its limit.

use behaviour::{Meta, View};
use serde_json::{Map, Value, json};

use crate::stage::{Handler, handler, heard, heard_or, its_own, kept};
use crate::stepped::{Did, Stands, Steps, ended, one_of, shown, takes};

pub const NAME: &str = "std/pool";
pub const VERSION: &str = "9";

fn heard_by() -> Vec<Handler> {
    let pool = || json!({ "pool": "${params.name}" });
    vec![
        handler("listening", "instance.active", json!({})).own(),
        handler("asked", "pool.asked", pool()),
        handler("released", "pool.released", pool()),
        handler("ended", "instance.finished", json!({})),
        handler("pause", "pool.pause", pool()).outside(),
        handler("resume", "pool.resume", pool()).outside(),
        handler("changed", "instance.updated", json!({})).own(),
        handler("fill", "pool.fill", pool()),
    ]
}

pub fn behaviour() -> Stands {
    let takes = takes(&[
        ("name", "text", None, "What the pool is called: what those who ask it say in `pool`."),
        (
            "project",
            "text",
            Some(json!("")),
            "Whose pool it is, where it is a project's: said with `pool.waiting`.",
        ),
        ("limit", "int", Some(json!(1)), "How many hold a place at once. 0 is as many as ask."),
        (
            "order",
            "text",
            Some(json!("first")),
            "Which of those waiting is given a place that is free: `first`, `last` or `priority`.",
        ),
    ]);
    let meta = Meta {
        name: NAME.into(),
        version: VERSION.into(),
        takes: one_of(takes, "order", &["first", "last", "priority"]),
        hears: heard_by().iter().map(Handler::hears).collect(),
        does: vec!["pool.turn".into()],
        ends: vec!["on".into()],
        one_at_a_time: true,
        carried: true,
        ..Meta::default()
    };
    Stands { meta, next }
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    let came = match view.by.as_str() {
        // As it is first there: the limit it gives places by, kept so that
        // applied again with another it can say so.
        "" => steps.must("begun", "set", json!({ "limit": steps.about("limit") })).map(|_| ()),
        "listening" => listening(&mut steps),
        "asked" => asked(&mut steps),
        "released" => released(&mut steps),
        "ended" => gone(&mut steps),
        "pause" => pause(&mut steps),
        "resume" => resume(&mut steps),
        "changed" => changed(&mut steps),
        "fill" => fill(&mut steps),
        _ => Some(()),
    };
    match came {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

/// What the pool keeps, as its text declares it: each with what it is
/// before anything is kept of it.
fn kept_of(steps: &Steps) -> Map<String, Value> {
    let mut all = Map::new();
    for (name, empty) in
        [("held", json!([])), ("waiting", json!([])), ("abouts", json!({})), ("priorities", json!({}))]
    {
        let kept = kept(steps, name);
        all.insert(name.into(), if kept.is_null() { empty } else { kept });
    }
    all.insert("paused".into(), json!(paused(steps)));
    all
}

/// Why no place is given for now; empty while places are given.
fn paused(steps: &Steps) -> String {
    shown(&kept(steps, "paused"))
}

fn name(steps: &Steps) -> Value {
    steps.about("name")
}

/// Asks `pool.turn` with what the pool keeps and `more`, as each of the
/// text's handlers asks it.
fn turn(steps: &mut Steps, more: Value) -> Option<Did> {
    let mut with = kept_of(steps);
    with.insert("limit".into(), steps.about("limit"));
    with.insert("order".into(), json!(steps.text("order")));
    if let Value::Object(more) = more {
        with.extend(more);
    }
    steps.must("turn", "pool.turn", Value::Object(with))
}

/// What `pool.turn` answered is kept.
fn keep(steps: &mut Steps, turned: &Did) -> Option<()> {
    let mut set = Map::new();
    for name in ["held", "waiting", "abouts", "priorities"] {
        set.insert(name.into(), turned.at(&format!("/{name}")).clone());
    }
    steps.must("kept", "set", Value::Object(set))?;
    Some(())
}

/// Each that was given a place is told so, one after another.
fn granted(steps: &mut Steps, turned: &Did) -> Option<()> {
    let given = turned.or("/granted", json!([])).as_array().cloned().unwrap_or_default();
    for (nth, item) in given.iter().enumerate() {
        let said = json!({
            "topic": "pool.granted", "pool": name(steps), "to": item["to"], "as": item["as"],
            "waited": item["waited"],
        });
        steps.must(&format!("granted-{nth}"), "emit", said)?;
    }
    Some(())
}

/// That `to` waits, and why, as the text says it.
fn waiting(steps: &Steps, to: &Value, about: &Value) -> Value {
    json!({
        "topic": "pool.waiting", "pool": name(steps), "project": steps.about("project"), "to": to,
        "about": about, "limit": steps.about("limit"), "why": paused(steps),
    })
}

/// Each that waits and holds no place is told what it waits for now.
fn waiters(steps: &mut Steps, turned: &Did, key: &str) -> Option<()> {
    let all = turned.or("/waiters", json!([])).as_array().cloned().unwrap_or_default();
    for (nth, item) in all.iter().enumerate() {
        let said = waiting(steps, &item["to"], &item["about"]);
        steps.must(&format!("{key}-{nth}"), "emit", said)?;
    }
    Some(())
}

/// It is listening: what asks from now is heard, with who holds a place
/// and who waits.
fn listening(steps: &mut Steps) -> Option<()> {
    if !its_own(steps) {
        return Some(());
    }
    let all = kept_of(steps);
    let said = json!({ "topic": "pool.listening", "pool": name(steps), "held": all["held"], "waiting": all["waiting"] });
    steps.must("listening", "emit", said)?;
    Some(())
}

/// Something asks for a place: it joins those waiting, and is given one
/// at once if there is one.
fn asked(steps: &mut Steps) -> Option<()> {
    // By an instance: a place is held by something that can end.
    if heard(steps, "/source/instance").is_null() {
        return Some(());
    }
    let more = json!({
        "asks": shown(heard(steps, "/source/instance")),
        "asks_as": heard_or(steps, "/data/as", json!("")),
        "about": heard_or(steps, "/data/about", json!("")),
        "priority": heard_or(steps, "/data/priority", json!("")),
    });
    let turned = turn(steps, more)?;
    keep(steps, &turned)?;
    granted(steps, &turned)?;
    told(steps, &turned)
}

/// Whoever has just asked, or given a place back, and now waits is told.
fn told(steps: &mut Steps, turned: &Did) -> Option<()> {
    if turned.holds("/waits") {
        let said = waiting(steps, turned.at("/who"), turned.at("/about"));
        steps.must("told", "emit", said)?;
    }
    Some(())
}

/// A place is given back by whoever held it, and goes to the next.
fn released(steps: &mut Steps) -> Option<()> {
    let more = json!({
        "gives_back": shown(heard(steps, "/source/instance")),
        "gives_back_as": heard_or(steps, "/data/as", json!("")),
    });
    let turned = turn(steps, more)?;
    keep(steps, &turned)?;
    granted(steps, &turned)?;
    told(steps, &turned)
}

/// Whoever held a place, or waited for one, has ended: its place is free.
fn gone(steps: &mut Steps) -> Option<()> {
    let who = heard(steps, "/source/instance").clone();
    let among = |list: &str| kept(steps, list).as_array().is_some_and(|all| all.contains(&who));
    // Whether it held or waited is read as the run begins, as the text's
    // `when` was: once what came of it is kept, it holds nothing.
    let begun = steps.view.done("turn").is_some();
    if !begun && (who.is_null() || !(among("held") || among("waiting"))) {
        return Some(());
    }
    let turned = turn(steps, json!({ "ended": shown(&who) }))?;
    keep(steps, &turned)?;
    granted(steps, &turned)
}

/// Told to give no places for now, with why: those waiting are told.
fn pause(steps: &mut Steps) -> Option<()> {
    let why = shown(&heard_or(steps, "/data/why", json!("")));
    let held = if why.is_empty() { "it was paused".to_string() } else { why };
    steps.must("hold", "set", json!({ "paused": held }))?;
    let turned = turn(steps, json!({}))?;
    waiters(steps, &turned, "say")?;
    let said = json!({ "topic": "pool.paused", "pool": name(steps), "why": paused(steps) });
    steps.must("everyone", "emit", said)?;
    Some(())
}

/// Told to go on: places are given again, as many as there are.
fn resume(steps: &mut Steps) -> Option<()> {
    steps.must("go", "set", json!({ "paused": "" }))?;
    let said = json!({ "topic": "pool.open", "pool": name(steps), "limit": steps.about("limit") });
    steps.must("everyone", "emit", said)?;
    steps.must("fill", "emit", json!({ "topic": "pool.fill", "pool": name(steps) }))?;
    Some(())
}

/// Applied again, with another limit perhaps: that it gives another
/// number of places is said, where it gives places, and the places there
/// now are are given out.
fn changed(steps: &mut Steps) -> Option<()> {
    if !its_own(steps) {
        return Some(());
    }
    let (was, now) = (kept(steps, "limit"), steps.about("limit"));
    if steps.view.done("limit").is_none() && !was.is_null() && was != now && paused(steps).is_empty() {
        let said = json!({ "topic": "pool.open", "pool": name(steps), "limit": now });
        steps.must("open", "emit", said)?;
    }
    steps.must("limit", "set", json!({ "limit": now }))?;
    steps.must("changed", "emit", json!({ "topic": "pool.fill", "pool": name(steps) }))?;
    Some(())
}

/// More than one place may have come free at once: each of those waiting
/// is given one while there is one, and the rest are told what for.
fn fill(steps: &mut Steps) -> Option<()> {
    let turned = turn(steps, json!({}))?;
    keep(steps, &turned)?;
    granted(steps, &turned)?;
    waiters(steps, &turned, "still")
}
