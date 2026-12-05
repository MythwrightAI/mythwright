//! Where a step stands against the state it is meant to reach (card 904,
//! M1): its track, as a run's page says it. A function of plain values:
//! the step's row, what it was decided as (with what it is meant to reach,
//! `behaviour::desired::Desired`, where its behaviour said), how long the
//! same step usually takes, how many times that is too long, and now.
//!
//! It is worked out where a run is read whole, before what is kept from
//! a reader is taken away (`api`'s `handed`), so that a reader the run is
//! kept from is told the track and never the output it was judged by.

use behaviour::desired::{Desired, at};
use serde::Serialize;
use serde_json::Value;

use crate::{RunInfo, StepInfo, StepStatus};

/// How many of the same step's ended runs it takes for its usual time to be known.
pub const FEWEST_USUAL: usize = 5;
/// However short its usual time, a step is stuck no sooner than this.
pub const SOONEST_STUCK_MS: i64 = 10_000;

/// Where a step stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Track {
    /// It ended, and what it was meant to reach is in its output where it says what to look for.
    Reached,
    /// It ended, and what it says to look for is not in its output.
    NotReached,
    /// It runs, and is within its time.
    OnTrack,
    /// It runs past its time.
    Stuck,
    /// It runs, with no time of its own and too few runs before it to know its usual one.
    Running,
    /// It waits for a person or for something to be said: never stuck for how long that takes.
    Waiting,
    Failed,
    Skipped,
    Cancelled,
}

/// A step's track, with what it was meant to reach and when it is stuck.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Tracked {
    pub track: Track,
    /// What it is meant to reach, in words: its behaviour's, else the runner's own for its kind of step.
    pub desired: String,
    /// Whether those words are its behaviour's, which may name what its run heard.
    pub said: bool,
    /// When a step still running becomes stuck, in milliseconds since 1970; nothing where it never does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stuck_at: Option<i64>,
}

/// What the runner says a step is meant to reach where its behaviour said nothing, by what it does.
pub fn runners_own(does: &str) -> &'static str {
    match does {
        "wait" => "waiting",
        "call" => "the called run ended",
        "start" => "the process running",
        _ => "ended",
    }
}

/// What `decided` says the step is meant to reach, where it says.
pub fn desired_of(decided: Option<&Value>) -> Option<Desired> {
    serde_json::from_value(decided?.get("desired")?.clone()).ok()
}

/// How long the step `key` usually takes, from the runs read before: the
/// middle of the times it took where it ended well, once there are
/// [`FEWEST_USUAL`] of them.
pub fn usual(key: &str, earlier: &[RunInfo]) -> Option<i64> {
    let mut took: Vec<i64> = earlier
        .iter()
        .flat_map(|run| run.steps.iter())
        .filter(|step| step.step == key && step.status == StepStatus::Ok)
        .filter_map(|step| Some(step.finished? - step.started))
        .collect();
    if took.len() < FEWEST_USUAL {
        return None;
    }
    took.sort_unstable();
    Some(took[took.len() / 2])
}

/// Where `step` stands, decided as `decided`, at `now`.
pub fn tracked(
    step: &StepInfo,
    decided: Option<&Value>,
    usual: Option<i64>,
    stuck_after: u32,
    now: i64,
) -> Tracked {
    let desired = desired_of(decided);
    let does = decided.and_then(|decided| decided.get("do")).and_then(Value::as_str).unwrap_or_default();
    let (words, said) = match &desired {
        Some(desired) => (desired.says.clone(), true),
        None => (runners_own(does).to_string(), false),
    };
    let by = desired
        .as_ref()
        .and_then(|desired| desired.by.as_deref())
        .and_then(|by| kernel::duration::parse(by).ok());
    // A wait waits, unless its behaviour says by when it is to be over; one its behaviour says waits does.
    let waits = (does == "wait" && by.is_none()) || desired.as_ref().is_some_and(|desired| desired.waits);
    let stuck_at = match (by, usual) {
        (Some(by), _) => Some(step.started + i64::try_from(by).unwrap_or(i64::MAX)),
        (None, Some(usual)) => Some(step.started + (usual * i64::from(stuck_after)).max(SOONEST_STUCK_MS)),
        (None, None) => None,
    };
    let (track, stuck_at) = match step.status {
        StepStatus::Running if waits => (Track::Waiting, None),
        StepStatus::Running => match stuck_at {
            Some(at) if now < at => (Track::OnTrack, Some(at)),
            Some(at) => (Track::Stuck, Some(at)),
            None => (Track::Running, None),
        },
        StepStatus::Ok => {
            let check =
                desired.as_ref().map(|desired| desired.check.as_str()).filter(|check| !check.is_empty());
            match check {
                Some(path) if at(&step.output, path).is_none() => (Track::NotReached, None),
                _ => (Track::Reached, None),
            }
        }
        StepStatus::Failed => (Track::Failed, None),
        StepStatus::Skipped => (Track::Skipped, None),
        StepStatus::Cancelled => (Track::Cancelled, None),
    };
    Tracked { track, desired: words, said, stuck_at }
}

/// Sets each step of a run as it is handed (`handed`) with its track:
/// its behaviour's words of what it was meant to reach only where the run
/// is handed whole, since they may name what the run heard.
pub fn set(handed: &mut Value, tracks: Vec<(String, Tracked)>) {
    let whole = handed.get(crate::handed::KEPT_FROM).is_none();
    let Some(steps) = handed.get_mut("steps").and_then(Value::as_array_mut) else { return };
    for step in steps {
        let Some((_, one)) = tracks.iter().find(|(name, _)| step["step"] == name.as_str()) else { continue };
        let desired = match (one.said, whole) {
            (true, false) => Value::Null,
            _ => serde_json::json!(one.desired),
        };
        step["track"] =
            serde_json::json!({ "track": one.track, "desired": desired, "stuck_at": one.stuck_at });
    }
}
