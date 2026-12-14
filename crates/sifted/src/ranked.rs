//! What is found, ranked against each other as the settings say: how well
//! the index says each answers (what something is called and what it
//! says weighed as `weight.title` and `weight.body` say, there), times
//! what its kind counts for, times what the project being looked at
//! counts for where it is that project's, times how lately it changed.
//!
//! The same for every index. Where a second index is kept beside the
//! words one (one that finds by meaning), what each finds is blended
//! here: each ranked by its own score, put together by rank (reciprocal
//! rank, each weighed by a setting of its own), then held to the rest as
//! below.

use crate::index::Found;
use crate::tuning::Tuning;

/// How much more something changed at `updated` counts, where it is now
/// `now`: as much more again as `recent` says when it is new, halved for
/// every `half_life` since; nothing more where when it changed is not known.
pub fn lately(tuning: &Tuning, updated: i64, now: i64) -> f64 {
    if updated <= 0 || tuning.half_life == 0 {
        return 1.0;
    }
    let age = (now - updated).max(0) as f64;
    1.0 + tuning.recent * 0.5f64.powf(age / tuning.half_life as f64)
}

/// What one found counts for, all told.
pub fn score(found: &Found, tuning: &Tuning, here: Option<&str>, now: i64) -> f64 {
    let ours = here.is_some_and(|here| found.hit.project.as_deref() == Some(here));
    found.score.max(0.0)
        * tuning.kind(&found.hit.kind)
        * if ours { tuning.here } else { 1.0 }
        * lately(tuning, found.updated, now)
}

/// `found`, the best first; of two that count the same, in the order the
/// index gave them.
pub fn ranked(found: Vec<Found>, tuning: &Tuning, here: Option<&str>, now: i64) -> Vec<Found> {
    ranked_by(found, |one| one, tuning, here, now)
}

/// `items`, each counted by what `found` says of it, the best first; of two
/// that count the same, in the order given.
pub fn ranked_by<T>(
    items: Vec<T>,
    found: impl Fn(&T) -> &Found,
    tuning: &Tuning,
    here: Option<&str>,
    now: i64,
) -> Vec<T> {
    let mut scored: Vec<(f64, usize, T)> = items
        .into_iter()
        .enumerate()
        .map(|(at, one)| (score(found(&one), tuning, here, now), at, one))
        .collect();
    scored.sort_by(|(one, at, _), (other, other_at, _)| other.total_cmp(one).then(at.cmp(other_at)));
    scored.into_iter().map(|(_, _, one)| one).collect()
}
