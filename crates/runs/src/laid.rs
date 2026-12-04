//! A process's steps laid out, a flow at a time, with how often each came
//! to what in its last runs (card 904): what its page's Steps tab, and the
//! row of steps over a run, are drawn from.
//!
//! A flow its blueprint lays out (`behaviour::Meta::steps`) is drawn as
//! the blueprint says it. A flow it does not lay out is learned from the
//! runs: each step key in the order it first began, oldest run first, at
//! most [`MOST_LEARNED`]. Where the blueprint lays out any flow, those it
//! does not are its housekeeping.

use std::collections::BTreeMap;

use behaviour::laidout::{LaidOut, MAIN, stands_for};
use serde::Serialize;

use crate::{RunInfo, StepStatus};

/// How many steps of a flow nothing lays out are learned, at most.
pub const MOST_LEARNED: usize = 12;

/// One flow's steps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Flow {
    /// `main`, or what it hears, by name.
    pub flow: String,
    /// Its blueprint lays it out; else it was learned from the runs.
    pub laid_out: bool,
    /// Its blueprint lays out other flows and not this one.
    pub housekeeping: bool,
    /// How many of the runs read were of it.
    pub runs: usize,
    pub steps: Vec<Counted>,
    /// Keys learned past [`MOST_LEARNED`], not drawn.
    pub more: usize,
}

/// One step of a flow, with what it came to in the runs read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Counted {
    pub key: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub says: String,
    /// Runs in which it ended well, failed, and was never decided.
    pub ended: usize,
    pub failed: usize,
    pub not_run: usize,
}

/// Which flow a run is of, by the name its steps are laid out under.
pub fn flow_of(run: &RunInfo) -> String {
    run.flow.strip_prefix("on.").unwrap_or(&run.flow).to_string()
}

/// What a laid out step came to in one run: how the steps it stands for
/// stand, worst first.
pub fn came_to(laid: &str, run: &RunInfo) -> Option<StepStatus> {
    let mine = run.steps.iter().filter(|step| stands_for(laid, &step.step));
    let mut worst: Option<StepStatus> = None;
    for step in mine {
        let rank = |status: &StepStatus| match status {
            StepStatus::Failed => 4,
            StepStatus::Running => 3,
            StepStatus::Cancelled => 2,
            StepStatus::Ok => 1,
            StepStatus::Skipped => 0,
        };
        if worst.as_ref().is_none_or(|was| rank(&step.status) > rank(was)) {
            worst = Some(step.status);
        }
    }
    worst
}

fn counted(key: &str, says: &str, runs: &[&RunInfo]) -> Counted {
    let mut one = Counted { key: key.to_string(), says: says.to_string(), ended: 0, failed: 0, not_run: 0 };
    for run in runs {
        match came_to(key, run) {
            Some(StepStatus::Ok) => one.ended += 1,
            Some(StepStatus::Failed) => one.failed += 1,
            None | Some(StepStatus::Skipped) => one.not_run += 1,
            Some(_) => {}
        }
    }
    one
}

/// Each flow's steps, laid out by `laid` or learned from `runs` (newest
/// first, as a process's runs are read), with what each came to.
pub fn flows(laid: &BTreeMap<String, Vec<LaidOut>>, runs: &[RunInfo]) -> Vec<Flow> {
    let mut of: BTreeMap<String, Vec<&RunInfo>> = BTreeMap::new();
    for run in runs.iter().rev() {
        of.entry(flow_of(run)).or_default().push(run);
    }
    let mut flows = Vec::new();
    for (flow, steps) in laid {
        let mine = of.remove(flow).unwrap_or_default();
        let steps = steps.iter().map(|one| counted(&one.key, &one.says, &mine)).collect();
        flows.push(Flow {
            flow: flow.clone(),
            laid_out: true,
            housekeeping: false,
            runs: mine.len(),
            steps,
            more: 0,
        });
    }
    let mut learned: Vec<Flow> = of
        .into_iter()
        .map(|(flow, mine)| {
            let mut keys: Vec<&str> = Vec::new();
            for run in &mine {
                for step in &run.steps {
                    if !keys.contains(&step.step.as_str()) {
                        keys.push(&step.step);
                    }
                }
            }
            let more = keys.len().saturating_sub(MOST_LEARNED);
            let steps = keys.iter().take(MOST_LEARNED).map(|key| counted(key, "", &mine)).collect();
            Flow { flow, laid_out: false, housekeeping: !laid.is_empty(), runs: mine.len(), steps, more }
        })
        .collect();
    // Its own steps first, then the rest by how often they ran.
    learned.sort_by_key(|one| (one.flow != MAIN, std::cmp::Reverse(one.runs)));
    flows.extend(learned);
    flows
}
