//! For how many days a project's runs stay whole before they are packed:
//! the factory owner's setting beside how long logs are kept
//! (`journal::letgo::Keeping::runs_whole`), 90 unless said, or a
//! project's own, said by whoever may change the project and kept beside
//! the project's runs (`crate::beside::RUNS_WHOLE`).

use journal::Journal;
use kernel::{Error, Result};
use serde_json::{Value, json};

use super::DAY_MS;
use crate::beside::RUNS_WHOLE;

/// What a project said, as it is kept: `days`, 0 for always.
fn key(project: &str) -> String {
    format!("{}\nwhole", super::as_said(project))
}

/// For how many days the runs of `project` stay whole: none for always.
/// The project's own where it said one, the owner's otherwise.
pub async fn whole_days(factory: &Journal, project: &str) -> Result<Option<u32>> {
    match own_whole_days(factory, project).await? {
        Some(said) => Ok(said),
        None => Ok(factory.logs_kept().await.runs_whole()),
    }
}

/// What `project` itself said: nothing where it said nothing, and none in
/// it for always.
pub async fn own_whole_days(factory: &Journal, project: &str) -> Result<Option<Option<u32>>> {
    let kept =
        factory.of(Some(project).filter(|one| !one.is_empty())).kv_get(RUNS_WHOLE, &key(project)).await?;
    Ok(kept
        .and_then(|kept| kept["days"].as_u64())
        .map(|days| u32::try_from(days).ok().filter(|days| *days > 0)))
}

/// Says for how many days `project`'s runs stay whole: `days`, 0 for
/// always, or nothing to go by the owner's again. Whoever asks has been
/// let change the project.
pub async fn keep_whole_days(factory: &Journal, project: &str, days: Option<u32>, by: &str) -> Result<()> {
    if let Some(days) = days.filter(|days| *days > journal::letgo::MOST_DAYS) {
        return Err(Error::invalid(format!(
            "a run is kept whole for {} days at most, and {days} is more; or say `always`, or `usual` for the factory's",
            journal::letgo::MOST_DAYS
        )));
    }
    let journal = factory.of(Some(project).filter(|one| !one.is_empty()));
    match days {
        Some(days) => {
            let said: Value = json!({ "days": days, "by": by, "at": journal.now_ms() });
            journal.kv_set(RUNS_WHOLE, &key(project), &said).await
        }
        None => {
            let key = key(project);
            journal.write(move |writing| writing.forget(RUNS_WHOLE, &key)).await.map(|_| ())
        }
    }
}

/// The moment before which a run that ended is packed, kept whole for
/// `days`: the start of the day that many days before `now`'s.
pub fn cut(now: i64, days: u32) -> i64 {
    now.div_euclid(DAY_MS) * DAY_MS - i64::from(days) * DAY_MS
}
