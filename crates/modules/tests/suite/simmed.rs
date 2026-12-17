//! A simulation's model held to its contract (card 1423): a queue whose model
//! keeps to it passes and replays its seed exactly across an engine started
//! afresh; one that reads the clock, draws `Math.random` or keeps state of its
//! own fails with a sentence saying which; one whose measures or what it says
//! must hold do not, fails; and one past its fuel or its memory is stopped and
//! said so.

use modules::simmed::{Asked, check};

/// A queue served one at a time: arrivals drawn from the seed, kept in the state.
const QUEUE: &str = r#"
var meta = {
  params: [{ name: "arrive", kind: "number", default: 0.4 }, { name: "serve", kind: "number", default: 0.5 }],
  measures: [{ name: "waiting", unit: "requests", min: 0 }, { name: "served", unit: "requests", min: 0 }],
};
function draw(state) {
  var next = (state.seed * 1103515245 + 12345) % 2147483648;
  return { seed: next, value: next / 2147483648 };
}
function init(params, seed) {
  return { step: 0, seed: seed, waiting: 0, served: 0, arrived: 0, arrive: params.arrive, serve: params.serve };
}
function step(state) {
  var s = JSON.parse(JSON.stringify(state));
  var a = draw(s); s.seed = a.seed;
  if (a.value < s.arrive) { s.waiting += 1; s.arrived += 1; }
  var b = draw(s); s.seed = b.seed;
  if (s.waiting > 0 && b.value < s.serve) { s.waiting -= 1; s.served += 1; }
  s.step += 1;
  return s;
}
function measures(state) { return { step: state.step, waiting: state.waiting, served: state.served }; }
function holds(state) { return state.arrived === state.waiting + state.served ? [] : ["every request that arrived is waiting or served"]; }
"#;

fn checked(source: &str, asked: Asked) -> modules::simmed::Checked {
    check(source, &asked)
}

fn with(old: &str, new: &str) -> String {
    assert!(QUEUE.contains(old), "{old}");
    QUEUE.replacen(old, new, 1)
}

#[test]
fn a_model_that_keeps_to_the_contract_passes_and_replays_its_seed_across_an_engine_started_afresh() {
    // Each step is three calls: past 20,000 the engine is started afresh, and the state handed in carries the run.
    let done = checked(QUEUE, Asked { seeds: vec![7], steps: 7_000, ..Asked::default() });
    assert!(done.passed(), "{:?}", done.reasons);
    assert!(done.calls > 40_000, "{} calls", done.calls);
    assert_eq!(done.ended[0]["step"], 7_000);
    let again = checked(QUEUE, Asked { seeds: vec![7], steps: 7_000, ..Asked::default() });
    assert_eq!(again.ended, done.ended, "the same seed gives the same measures");
    assert_eq!(done.params["arrive"], 0.4, "its parameters are its meta's defaults");
}

#[test]
fn a_model_that_reads_the_clock_or_draws_math_random_fails_with_a_sentence_saying_which() {
    let clock = checked(&with("s.step += 1;", "s.step += 1 + Date.now() * 0;"), Asked::default());
    assert!(
        clock.reasons.iter().any(|why| why.contains("it reads the clock (`Date.now`)")),
        "{:?}",
        clock.reasons
    );
    // And where it is reached through what a date is made by.
    for reached in [
        "Date.prototype.constructor.now()",
        "new (Date.prototype.constructor)().getTime()",
        "new (new Date(0).constructor)().getTime()",
    ] {
        let found =
            checked(&with("s.step += 1;", &format!("s.step += 1 + {reached} * 0;")), Asked::default());
        assert!(
            found.reasons.iter().any(|why| why.contains("it reads the clock")),
            "{reached}: {:?}",
            found.reasons
        );
    }
    let random = checked(
        &with("var a = draw(s);", "var a = { seed: s.seed, value: Math.random() };"),
        Asked::default(),
    );
    assert!(random.reasons.iter().any(|why| why.contains("`Math.random`")), "{:?}", random.reasons);
}

#[test]
fn a_model_that_keeps_state_of_its_own_fails_with_a_sentence() {
    let kept = with("function step(state) {", "var calls = 0;\nfunction step(state) {\n  calls += 1;");
    let kept = kept.replacen("s.step += 1;", "s.step += 1; s.waiting += calls % 2;", 1);
    let done = checked(&kept, Asked::default());
    assert!(done.reasons.iter().any(|why| why.contains("keeps nothing of its own")), "{:?}", done.reasons);
}

#[test]
fn measures_out_of_their_range_and_what_must_hold_and_does_not_fail_with_a_sentence() {
    let negative = with("s.waiting -= 1;", "s.waiting -= 2;");
    let done = checked(&negative, Asked::default());
    assert!(
        done.reasons.iter().any(|why| why.starts_with("`waiting` is at least 0, and at step")),
        "{:?}",
        done.reasons
    );
    assert!(
        done.reasons.iter().any(|why| why.contains("every request that arrived is waiting or served")),
        "{:?}",
        done.reasons
    );
    let missing = checked(&with("served: state.served }", "}"), Asked::default());
    assert!(
        missing.reasons.iter().any(|why| why.contains("`measures` says `served` as a number")),
        "{:?}",
        missing.reasons
    );
}

#[test]
fn a_model_past_its_fuel_or_its_memory_is_stopped_and_said_so() {
    let spins = with("s.step += 1;", "s.step += 1; while (s.step > 0) {}");
    let done = checked(&spins, Asked::default());
    assert!(done.reasons.iter().any(|why| why.starts_with("`step` was stopped")), "{:?}", done.reasons);
    let grows = with("s.step += 1;", "s.step += 1; var all = []; for (;;) all.push(new Array(1e6).fill(1));");
    let done = checked(&grows, Asked { fuel: u64::MAX / 4, ..Asked::default() });
    assert!(done.reasons.iter().any(|why| why.starts_with("`step` was stopped")), "{:?}", done.reasons);
}

#[test]
fn a_model_with_no_meta_or_that_does_not_load_is_refused_in_a_sentence() {
    let done = checked("function init() {}", Asked::default());
    assert!(done.reasons[0].starts_with("it does not load"), "{:?}", done.reasons);
    let bare = checked(&QUEUE.replacen("var meta", "var other", 1), Asked::default());
    assert!(bare.reasons[0].contains("it says no `meta`"), "{:?}", bare.reasons);
}

#[test]
fn a_sweep_runs_each_seed_of_each_set_of_parameters_once_and_the_same_twice() {
    let sweep: serde_json::Map<String, serde_json::Value> =
        serde_json::from_value(serde_json::json!({ "arrive": [0.2, 0.6] })).unwrap();
    let asked = Asked { seeds: vec![1, 2, 3], steps: 50, ..Asked::default() };
    let swept = modules::simmed::sweep(QUEUE, &asked, &sweep, 100).unwrap();
    assert_eq!(swept.rows.len(), 6, "a row for each seed of each set");
    assert_eq!(
        (swept.rows[0]["params"]["arrive"].clone(), swept.rows[0]["seed"].clone()),
        (0.2.into(), 1.into())
    );
    assert_eq!(swept.rows[5]["measures"]["step"], 50);
    let again = modules::simmed::sweep(QUEUE, &asked, &sweep, 100).unwrap();
    assert_eq!(again.rows, swept.rows, "the same seeds give the same table");
    let refused = modules::simmed::sweep(QUEUE, &asked, &sweep, 5).unwrap_err();
    assert!(refused.starts_with("the sweep is 6 runs"), "{refused}");
}
