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
//! text kept is taken over where it is; and who asked for each place held
//! by a name (`owners`), which a pool kept before is taken to have none of.
//!
//! What asks it and gives places back comes from other trees by design (a
//! merge of any card), so it is held to who said it (card 1645, decision
//! 0052): said by no instance, it is not heard; and a place held by a name
//! is asked for again, or given back, only by the instance that asked for
//! it or something started under it, which `pool.turn` works out.
//!
//! The text's `on_update` (applied again with another `limit`, that it
//! gives another number of places is said) is done where the pool hears
//! that it was applied again (`changed`), by what it kept of its limit.

use behaviour::{Meta, View};
use serde_json::{Map, Value, json};

use crate::stage::{Handler, handler, heard, heard_or, its_own, kept};
use crate::stepped::{Did, Stands, Steps, ended, one_of, shown, takes};

pub const NAME: &str = "std/pool";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str =
    "Lets a limited number work at once, the rest waiting their turn and told what for.";
pub const VERSION: &str = "11";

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
        description: DESCRIPTION.into(),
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

/// Before 11, giving back a place never withdrew a queued request.
pub fn was() -> [Stands; 2] {
    ["9", "10"].map(|version| {
        let mut was = behaviour();
        was.meta.version = version.into();
        was.next = |view| decide(view, false);
        was
    })
}

pub fn next(view: &View) -> Value {
    decide(view, true)
}

fn decide(view: &View, withdrawals: bool) -> Value {
    let mut steps = Steps::new(view);
    let came = match view.by.as_str() {
        // As it is first there: the limit it gives places by, kept so that
        // applied again with another it can say so.
        "" => steps.must("begun", "set", json!({ "limit": steps.about("limit") })).map(|_| ()),
        "listening" => listening(&mut steps),
        "asked" => asked(&mut steps),
        "released" => released(&mut steps, withdrawals),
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
    for (name, empty) in [
        ("held", json!([])),
        ("waiting", json!([])),
        ("abouts", json!({})),
        ("priorities", json!({})),
        ("owners", json!({})),
        ("refused", json!({})),
    ] {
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
    for name in ["held", "waiting", "abouts", "priorities", "owners", "refused"] {
        set.insert(name.into(), turned.at(&format!("/{name}")).clone());
    }
    steps.must("kept", "set", Value::Object(set))?;
    Some(())
}

/// Each that was given a place is told so, one after another, as one
/// decision however many there are (`granted`), as the text's step over
/// them was: a pool that gives three hundred places at once tells each.
/// A place held by a name says whose it is (`for`): only that one takes it.
fn granted(steps: &mut Steps, turned: &Did) -> Option<()> {
    let given = listed(turned, "/granted");
    let said = |item: &Value| {
        let mut said = json!({ "to": item["to"], "as": item["as"], "waited": item["waited"] });
        if !item["for"].is_null() {
            said["for"] = item["for"].clone();
        }
        said
    };
    let with = json!({ "topic": "pool.granted", "pool": name(steps) });
    told_each(steps, "granted", with, given.iter().map(said).collect())
}

/// What `pool.turn` gave at `path`, as a list.
fn listed(turned: &Did, path: &str) -> Vec<Value> {
    turned.or(path, json!([])).as_array().cloned().unwrap_or_default()
}

/// `with` said for each of `items`, as one decision `key`. A run begun
/// where each was said in a decision of its own (`key-0`, `key-1`, …, as
/// the version before decided them) goes on so, so that taken up across
/// the upgrade it says none twice.
fn told_each(steps: &mut Steps, key: &str, with: Value, items: Vec<Value>) -> Option<()> {
    if steps.view.done(&format!("{key}-0")).is_some() {
        for (nth, item) in items.into_iter().enumerate() {
            steps.must(&format!("{key}-{nth}"), "emit", over(&with, item))?;
        }
        return Some(());
    }
    if !items.is_empty() {
        steps.must_each(key, "emit", with, items)?;
    }
    Some(())
}

/// `item` said over `with`.
fn over(with: &Value, item: Value) -> Value {
    let mut all = with.as_object().cloned().unwrap_or_default();
    all.extend(item.as_object().cloned().unwrap_or_default());
    Value::Object(all)
}

/// That `to` waits, and why, as the text says it.
fn waiting(steps: &Steps, to: &Value, about: &Value) -> Value {
    over(&waits(steps), json!({ "to": to, "about": about }))
}

/// What is said of each that waits, but who and what about.
fn waits(steps: &Steps) -> Value {
    json!({
        "topic": "pool.waiting", "pool": name(steps), "project": steps.about("project"),
        "limit": steps.about("limit"), "why": paused(steps),
    })
}

/// Each that waits and holds no place is told what it waits for now, as
/// one decision however many wait (`key`).
fn waiters(steps: &mut Steps, turned: &Did, key: &str) -> Option<()> {
    let all = listed(turned, "/waiters");
    let said = |item: &Value| json!({ "to": item["to"], "about": item["about"] });
    let with = waits(steps);
    told_each(steps, key, with, all.iter().map(said).collect())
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
    told(steps, &turned)?;
    refusals(steps, &turned)
}

/// An ask by a name another asked for is said to whoever asked, naming whose
/// the name is (`pool.refused`); and each that was refused a name that is
/// free now is told so (`pool.freed`), once, to ask again itself: nothing is
/// handed to it, and nobody else is told (card 1645).
fn refusals(steps: &mut Steps, turned: &Did) -> Option<()> {
    let down = turned.at("/turned_down");
    if down.is_object() {
        let mut said = json!({ "topic": "pool.refused", "pool": name(steps) });
        said.as_object_mut()?.extend(down.as_object().cloned().unwrap_or_default());
        steps.must("turned_down", "emit", said)?;
    }
    let freed = listed(turned, "/freed");
    let with = json!({ "topic": "pool.freed", "pool": name(steps) });
    told_each(steps, "freed", with, freed)
}

/// Whoever has just asked, or given a place back, and now waits is told.
fn told(steps: &mut Steps, turned: &Did) -> Option<()> {
    if turned.holds("/waits") {
        let said = waiting(steps, turned.at("/who"), turned.at("/about"));
        steps.must("told", "emit", said)?;
    }
    Some(())
}

/// A place is given back by whoever held it, and goes to the next. Said by
/// no instance, it is not heard, as an ask by none never was: whoever may
/// say the topic from outside would otherwise free a card's place while it
/// is worked and have the next card set to work beside it (card 1645).
fn released(steps: &mut Steps, withdrawals: bool) -> Option<()> {
    if heard(steps, "/source/instance").is_null() {
        return Some(());
    }
    let mut more = json!({
        "gives_back": shown(heard(steps, "/source/instance")),
        "gives_back_as": heard_or(steps, "/data/as", json!("")),
    });
    if withdrawals && let Some(name) = heard(steps, "/data/withdraw").as_str().filter(|name| !name.is_empty())
    {
        more["gives_back_as"] = json!(name);
        more["withdraw"] = json!(true);
    }
    let turned = turn(steps, more)?;
    keep(steps, &turned)?;
    granted(steps, &turned)?;
    told(steps, &turned)?;
    refusals(steps, &turned)
}

/// Whoever held a place, or waited for one, has ended: its place is free.
fn gone(steps: &mut Steps) -> Option<()> {
    let who = heard(steps, "/source/instance").clone();
    let among = |list: &str| kept(steps, list).as_array().is_some_and(|all| all.contains(&who));
    // Or it asked for a place by a name: that name holds and waits for nothing now.
    let asked = kept(steps, "owners").as_object().is_some_and(|all| all.values().any(|by| *by == who));
    let refused = kept(steps, "refused").as_object().is_some_and(|all| {
        all.values().any(|list| list.as_array().is_some_and(|askers| askers.contains(&who)))
    });
    // Whether it held or waited is read as the run begins, as the text's
    // `when` was: once what came of it is kept, it holds nothing.
    let begun = steps.view.done("turn").is_some();
    if !begun && (who.is_null() || !(among("held") || among("waiting") || asked || refused)) {
        return Some(());
    }
    let turned = turn(steps, json!({ "ended": shown(&who) }))?;
    keep(steps, &turned)?;
    granted(steps, &turned)?;
    refusals(steps, &turned)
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
    waiters(steps, &turned, "still")?;
    refusals(steps, &turned)
}
