//! A process's steps laid out a flow at a time, with what each came to in
//! its last runs (`runs::laid`, card 904): a table of cases, each a
//! layout and the runs read, newest first.

use std::collections::BTreeMap;

use behaviour::laidout::LaidOut;
use runs::StepStatus::{self, Failed, Ok, Running, Skipped};
use runs::laid::{MOST_LEARNED, flows};

use crate::{run, step};

/// A run of `flow` whose steps came to `steps`, in the order they began.
fn ran(id: &str, flow: &str, steps: &[(&str, StepStatus)]) -> runs::RunInfo {
    let steps = steps
        .iter()
        .map(|(key, status)| runs::StepInfo { step: key.to_string(), ..step(id, 1, *status) })
        .collect();
    runs::RunInfo { flow: flow.into(), steps, ..run(id, "fill") }
}

fn laid(flow: &str, keys: &[(&str, &str)]) -> BTreeMap<String, Vec<LaidOut>> {
    let steps =
        keys.iter().map(|(key, says)| LaidOut { key: key.to_string(), says: says.to_string() }).collect();
    [(flow.to_string(), steps)].into_iter().collect()
}

#[test]
fn a_laid_out_flow_counts_each_step_ended_failed_or_never_decided() {
    let layout = laid(
        "heard",
        &[("contract", "read the contract"), ("had", "find the row by its key"), ("row", "write the row")],
    );
    let runs = vec![
        ran("r3", "on.heard", &[("contract", Ok), ("row", Failed)]),
        ran("r2", "on.heard", &[("contract", Ok), ("had", Ok), ("row", Ok)]),
        ran("r1", "main", &[("contract", Ok), ("table", Ok)]),
    ];
    let read = flows(&layout, &runs);
    assert_eq!(read.len(), 2, "{read:?}");
    let heard = &read[0];
    assert_eq!(
        (heard.flow.as_str(), heard.laid_out, heard.housekeeping, heard.runs),
        ("heard", true, false, 2)
    );
    let came: Vec<(&str, &str, usize, usize, usize)> = heard
        .steps
        .iter()
        .map(|one| (one.key.as_str(), one.says.as_str(), one.ended, one.failed, one.not_run))
        .collect();
    assert_eq!(
        came,
        vec![
            ("contract", "read the contract", 2, 0, 0),
            ("had", "find the row by its key", 1, 0, 1),
            ("row", "write the row", 1, 1, 0)
        ]
    );
    // Its own steps, laid out nowhere, are its housekeeping, learned from the run.
    let main = &read[1];
    assert_eq!((main.flow.as_str(), main.laid_out, main.housekeeping, main.runs), ("main", false, true, 1));
    assert_eq!(main.steps.iter().map(|one| one.key.as_str()).collect::<Vec<_>>(), ["contract", "table"]);
}

#[test]
fn a_flow_nothing_lays_out_is_learned_in_the_order_its_steps_first_began_oldest_run_first() {
    let runs = vec![
        ran("r2", "main", &[("build", Ok), ("deploy", Running), ("told", Skipped)]),
        ran("r1", "main", &[("checkout", Ok), ("build", Failed)]),
    ];
    let read = flows(&BTreeMap::new(), &runs);
    let main = &read[0];
    assert!(!main.laid_out && !main.housekeeping, "a blueprint that lays out nothing has no housekeeping");
    let came: Vec<(&str, usize, usize, usize)> =
        main.steps.iter().map(|one| (one.key.as_str(), one.ended, one.failed, one.not_run)).collect();
    assert_eq!(came, vec![("checkout", 1, 0, 1), ("build", 1, 1, 0), ("deploy", 0, 0, 1), ("told", 0, 0, 2)]);
}

#[test]
fn a_dashed_key_stands_for_each_key_it_begins_and_the_worst_of_them_is_what_it_came_to() {
    let layout = laid("main", &[("run-", "start what fills")]);
    let runs = vec![ran("r1", "main", &[("run-shop-fills-1", Ok), ("run-shop-fills-2", Failed)])];
    let step = &flows(&layout, &runs)[0].steps[0];
    assert_eq!((step.ended, step.failed, step.not_run), (0, 1, 0));
}

#[test]
fn past_so_many_learned_keys_the_rest_are_counted_and_not_drawn() {
    let keys: Vec<String> = (0..MOST_LEARNED + 3).map(|n| format!("step-{n}")).collect();
    let steps: Vec<(&str, StepStatus)> = keys.iter().map(|key| (key.as_str(), Ok)).collect();
    let read = flows(&BTreeMap::new(), &[ran("r1", "main", &steps)]);
    assert_eq!((read[0].steps.len(), read[0].more), (MOST_LEARNED, 3));
}
