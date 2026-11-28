//! What a behaviour starts or calls that is written down and not yet
//! begun when the conductor stops: begun once, by whichever of the
//! conductor's start and the step that asked comes to it first, and the
//! other finds it begun; one that cannot be begun fails once; and one
//! that took what a call handed it runs its steps once for that call.
//! Each order is made by what a start has to do before it comes to the
//! child: what stays and listens for so many things, started first.

use behaviour::{Hears, Meta, Shipped, View};
use serde_json::{Value, json};

use super::{asked, said, status};
use crate::anywhere::{Scenario, anywhere};
use crate::behaved::{add, gave, meta, setting, staged};
use crate::judged::kept_nothing;

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

/// How many amounts of what a start has to do are played, from one
/// thing listened for.
const AMOUNTS: usize = 32;

/// How many amounts past the one at which the step first comes before
/// the start there have to be, for the start to have come to the child
/// at every answer of the database while the steps the step began were
/// under way, their last included.
const WHILE_UNDER_WAY: usize = 20;

/// How many things what stays listens for in the plays that are not of
/// every amount: a start has much to do for each before it comes to what
/// was written after them.
const A_GREAT_DEAL: usize = 24;

/// Starts `many` of what listens for `listens` things, and lets them come
/// to rest.
fn crowded(many: usize, listens: usize) -> Vec<Vec<Value>> {
    let started = (1..=many)
        .map(|at| one(&format!("w-{at}"), "start", json!({ "behaviour": format!("test/listens@{listens}") })))
        .collect();
    vec![started, vec![one("rest", "test.sleep", json!({ "for": "1m" }))]]
}

/// Starts two that stay and lets them come to rest, and then calls one and
/// starts another, so that a start comes to those two after it has done
/// all it does for the rest.
fn crowd(view: &View) -> Value {
    let mut stages = crowded(2, A_GREAT_DEAL);
    let got = gave(view, "q").map_or(Value::Null, |q| q["doubled"].clone());
    stages.extend([
        vec![one(
            "q",
            "call",
            json!({ "behaviour": "test/doubles", "as": "the-called", "with": { "n": 21 } }),
        )],
        vec![one("s", "start", json!({ "behaviour": "test/napping", "as": "the-started" }))],
        vec![one("use", "test.echo", json!({ "got": got }))],
    ]);
    staged(view, &stages, json!({ "end": "done" }))
}

/// Calls what cannot be begun, and starts another such, lets each be and
/// goes on; behind two that stay where `behind`.
fn asks(view: &View, behind: bool) -> Value {
    let mut stages = if behind { crowded(2, A_GREAT_DEAL) } else { Vec::new() };
    let failed = |key: &str| view.done(key).is_some_and(|done| done.why.is_some());
    stages.extend([
        vec![one("before", "test.mark", json!({ "key": "before" }))],
        vec![one("called", "call", json!({ "behaviour": "test/geared", "as": "the-called" }))],
        vec![one("between", "test.mark", json!({ "key": "between" }))],
        vec![one("left", "start", json!({ "behaviour": "test/geared", "as": "the-started" }))],
        vec![one("after", "test.echo", json!({ "called": failed("called"), "left": failed("left") }))],
    ]);
    staged(view, &stages, json!({ "end": "done" }))
}

/// Behind `many` that stay and have come to rest, calls what stays, and
/// calls it again handing it something else: an update of what the first
/// call made.
fn recalls(view: &View, many: usize, listens: usize) -> Value {
    let mut stages = crowded(many, listens);
    let doubled = |key: &str| gave(view, key).map_or(Value::Null, |out| out["doubled"].clone());
    let call = |key: &str, n: u64| {
        one(key, "call", json!({ "behaviour": "test/twice", "as": "the-child", "with": { "n": n } }))
    };
    stages.extend([
        vec![call("first", 1)],
        vec![call("second", 21)],
        vec![one("use", "test.echo", json!({ "was": doubled("first"), "got": doubled("second") }))],
    ]);
    staged(view, &stages, json!({ "end": "done" }))
}

/// Doubles what it is handed, and marks.
fn doubles(view: &View) -> Value {
    let n = view.about["n"].as_i64().unwrap_or(0);
    let doubled = gave(view, "double").map_or(Value::Null, |double| double["v"].clone());
    let stages = [
        vec![one("double", "test.echo", json!({ "v": n * 2 }))],
        vec![one("mark", "test.mark", json!({ "key": "doubled" }))],
    ];
    staged(view, &stages, json!({ "end": "done", "said": { "doubled": doubled } }))
}

/// The same, and stays.
fn twice(view: &View) -> Value {
    match view.heard.is_null() {
        true => doubles(view),
        false => json!({ "end": "done" }),
    }
}

/// Takes a while, and marks.
fn naps(view: &View) -> Value {
    let stages = [
        vec![one("nap", "test.sleep", json!({ "for": "1m" }))],
        vec![one("done", "test.mark", json!({ "key": "napped" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Stays, marking as it begins, and passes by all it hears.
fn listens(view: &View) -> Value {
    match view.heard.is_null() {
        true => staged(
            view,
            &[vec![one("begin", "test.mark", json!({ "key": "waits-began" }))]],
            json!({ "end": "done" }),
        ),
        false => json!({ "end": "done" }),
    }
}

/// `test/recalls` at each version is behind so many that listen for so
/// much: at 0, two that listen for a great deal; at each amount from 1,
/// one that listens for that many things.
macro_rules! recalls_behind {
    ($($at:literal),*) => {
        [$((concat!($at), (|view: &View| recalls(view, 1, $at)) as fn(&View) -> Value)),*]
    };
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    add(shipped, meta("test/crowd", &["test.sleep", "test.echo"], &["done"]), crowd);
    add(shipped, meta("test/asks-it", &["test.mark", "test.echo"], &["done"]), |view| asks(view, false));
    add(shipped, meta("test/asks-behind", &["test.mark", "test.echo", "test.sleep"], &["done"]), |view| {
        asks(view, true)
    });
    let mut doubling = meta("test/doubles", &["test.echo", "test.mark"], &["done"]);
    doubling.takes = vec![setting("n", "number", json!(1))];
    add(shipped, doubling.clone(), doubles);
    let mut twicer = Meta { name: "test/twice".into(), ..doubling };
    twicer.hears = vec![Hears { on: "twice.poke".into(), outside: true, ..Hears::default() }];
    add(shipped, twicer, twice);
    add(shipped, meta("test/napping", &["test.sleep", "test.mark"], &["done"]), naps);
    let recalling = meta("test/recalls", &["test.sleep", "test.echo"], &["done"]);
    add(shipped, recalling.clone(), |view| recalls(view, 2, A_GREAT_DEAL));
    let behind = recalls_behind!(
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
        28, 29, 30, 31, 32
    );
    for (version, next) in behind {
        add(
            shipped,
            Meta { name: "test/recalls-behind".into(), version: version.into(), ..recalling.clone() },
            next,
        );
    }
    for listens_for in 1..=AMOUNTS {
        let mut listening = meta("test/listens", &["test.mark"], &["done"]);
        listening.version = listens_for.to_string();
        listening.hears = (1..=listens_for)
            .map(|n| Hears {
                name: Some(format!("h{n:03}")),
                on: format!("waits.h{n:03}"),
                outside: true,
                ..Hears::default()
            })
            .collect();
        add(shipped, listening, listens);
    }
}

#[tokio::test]
async fn a_child_with_no_run_yet_is_begun_once_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("crowd", "behaviour:test/crowd@1").over("3m", "1m")).await;
    let used = &found.usual["runs"]["test/crowd@1[test/crowd]"]["main"][0]["steps"]["use"]["gave"];
    assert_eq!(used, &json!({ "got": 42 }), "{}", found.usual);
    assert_eq!(asked(&found, "mark:test.mark"), 1, "what was called ran its steps once: {}", found.usual);
    assert_eq!(asked(&found, "done:test.mark"), 1, "and so did what was started: {}", found.usual);
    assert_eq!(asked(&found, "begin:test.mark"), 2);
    found.held();
    // And it was held where it is there to be: with the step first.
    found.came_by_the_step("test/doubles@1", "first");
    found.came_by_the_step("test/napping@1", "first");
}

#[tokio::test]
async fn a_child_that_cannot_be_begun_fails_once_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("asks", "behaviour:test/asks-it@1").judged(kept_nothing)).await;
    let after = &found.usual["runs"]["test/asks-it@1[test/asks-it]"]["main"][0]["steps"]["after"]["gave"];
    assert_eq!(after, &json!({ "called": true, "left": true }), "{}", found.usual);
    assert_eq!(said(&found, "instance.failed"), 2, "each fails, and says so once: {}", found.usual);
    assert_eq!(status(&found, "test/asks-it@1[test/asks-it]"), "done", "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_child_that_cannot_be_begun_fails_once_where_the_step_that_asked_comes_to_it_first() {
    let asking =
        Scenario::of("asks-behind", "behaviour:test/asks-behind@1").over("3m", "1m").judged(kept_nothing);
    let found = anywhere(asking).await;
    let after =
        &found.usual["runs"]["test/asks-behind@1[test/asks-behind]"]["main"][0]["steps"]["after"]["gave"];
    assert_eq!(after, &json!({ "called": true, "left": true }), "{}", found.usual);
    assert_eq!(said(&found, "instance.failed"), 2, "each fails, and says so once: {}", found.usual);
    assert_eq!(status(&found, "test/asks-behind@1[test/asks-behind]"), "active", "{}", found.usual);
    found.held();
    // In `asks` the start is always first; here the step is.
    found.came_by_the_step("test/geared@1", "first");
}

/// An update is two writes as well: the text and what it is handed are
/// written as taken, and then the run of its steps. A conductor stopped
/// between them starts with an instance that is owed those steps, and
/// the `call` that asked, where it came first, was told that nothing had
/// changed and handed what the steps gave the time before.
#[tokio::test]
async fn a_child_that_took_what_a_call_handed_it_and_has_no_run_yet_runs_its_steps_once_for_the_call() {
    let found = anywhere(Scenario::of("recalls", "behaviour:test/recalls@1").over("3m", "1m")).await;
    let used = &found.usual["runs"]["test/recalls@1[test/recalls]"]["main"][0]["steps"]["use"]["gave"];
    assert_eq!(used, &json!({ "was": 2, "got": 42 }), "{}", found.usual);
    assert_eq!(asked(&found, "mark:test.mark"), 2, "its steps ran once for each call: {}", found.usual);
    found.held();
    found.came_by_the_step("test/twice@1", "again");
}

/// Whichever of the two comes second finds the steps the first began
/// under way, or over, and there is a moment between: the one in which
/// they end. Whoever came then read an instance that was starting, and
/// then a run that was over, and took it to be owed its steps again
/// (`Store::standing` reads the two as one now). No stop is at that
/// moment, which is one answer of the database wide; what comes to it
/// is the right amount for a start to have to do. So the same thing is
/// played for every amount from one thing listened for, the database
/// answered a turn at a time ([`crate::stepped`]), each amount bringing
/// the start to the child one answer later: stopped where the child is
/// written down and not begun, and where it has taken what the second
/// call handed it. Among the amounts the start comes first, and then the
/// step does, and then the start comes at each answer while the steps
/// are under way and after.
#[tokio::test]
async fn whoever_comes_to_it_second_as_its_steps_end_does_not_have_them_run_again() {
    let (mut first, mut again) = (None, None);
    let (mut start_first, mut start_again) = (false, false);
    for many in 1..=AMOUNTS {
        let source: &'static str =
            Box::leak(format!("behaviour:test/recalls-behind@{many}").into_boxed_str());
        let recalls = Scenario::of("recalls", source).over("3m", "1m").only(|place| {
            place.behaviour == "test/twice@1"
                && matches!(place.topic.as_str(), "instance.started" | "instance.updated")
        });
        let found = anywhere(recalls).await;
        let run = format!("test/recalls-behind@{many}[test/recalls-behind]");
        let used = &found.usual["runs"][&run]["main"][0]["steps"]["use"]["gave"];
        assert_eq!(used, &json!({ "was": 2, "got": 42 }), "listening for {many}: {}", found.usual);
        eprintln!("listening for {many}:");
        found.held();
        let by = |who: &str, owed: &str| {
            let key = ("test/twice@1".to_string(), who.to_string(), owed.to_string());
            found.begun.get(&key).copied().unwrap_or(0)
        };
        start_first |= by("start", "first") > 0;
        start_again |= by("start", "again") > 0;
        if by("step", "first") > 0 {
            first.get_or_insert(many);
        }
        if by("step", "again") > 0 {
            again.get_or_insert(many);
        }
    }
    // Both orders were played, and the amounts went on long enough past
    // where the step first came first: or this has held nothing of the
    // moment it is there for, however it came out.
    for (owed, start, step) in [("first", start_first, first), ("again", start_again, again)] {
        assert!(start, "its steps ({owed}): in no amount did the conductor's start come to `twice` first");
        let Some(step) = step else {
            panic!(
                "its steps ({owed}): in none of {AMOUNTS} amounts did the step that asked for `twice` come to it \
                 before the conductor's start did: play more amounts"
            );
        };
        assert!(
            AMOUNTS - step >= WHILE_UNDER_WAY,
            "its steps ({owed}): the step first came before the start with {step} things listened for, and \
             only {} amounts were played past that, where {WHILE_UNDER_WAY} are to be: the start has not come \
             to `twice` at every answer while its steps were under way. Play more amounts.",
            AMOUNTS - step
        );
    }
}
