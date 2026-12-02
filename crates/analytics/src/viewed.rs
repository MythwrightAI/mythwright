//! Who looked at a table and its records: one row a viewer, a page and a
//! half hour (`page_views`, made with the studio's tables, in the journal
//! that keeps the project's records), however often they looked in it. A
//! page is the table itself (`record` empty) or one of its records.
//!
//! What is read of them is how many views, and how many viewers, per day,
//! and each viewer with how many views and when they last looked. A day
//! is the viewer's own: whoever asks says how far their clock is from
//! the factory's (`offset`), and nothing is kept per zone.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use rusqlite::{Connection, params};
use serde::Serialize;

/// How long one view lasts: a viewer who looks again in the same half
/// hour is not counted again.
pub const HALF_HOUR: i64 = 30 * 60 * 1000;
const DAY: i64 = 24 * 60 * 60 * 1000;

/// The half hour `ts` is in, as it is kept.
pub fn half_of(ts: i64) -> i64 {
    ts.div_euclid(HALF_HOUR)
}

/// One who looked, with how often and when last.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Viewer {
    pub viewer: String,
    /// By name, as they are called now: nothing until it is asked.
    pub who: String,
    pub views: i64,
    pub last: i64,
}

/// One day of views.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Day {
    /// `2026-11-30`, as the asker's clock has it.
    pub day: String,
    pub views: i64,
    pub viewers: i64,
}

/// Writes that `viewer` looked at the page at `ts`: whether it was the
/// first time in that half hour, which is when it is said.
pub fn keep(
    connection: &Connection,
    project: &str,
    collection: &str,
    record: &str,
    viewer: &str,
    ts: i64,
) -> rusqlite::Result<bool> {
    let written = connection.execute(
        "INSERT OR IGNORE INTO page_views (project, collection, half, viewer, record, ts) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![project, collection, half_of(ts), viewer, record, ts],
    )?;
    Ok(written == 1)
}

/// What is read of the views of a table and its records between `since`
/// and `until`, leaving out whoever is in `hidden`: everyone who looked,
/// who looked last first, and every day anybody did, oldest first, each
/// day as the asker's clock (`offset` from the factory's) has it.
pub fn read(
    connection: &Connection,
    project: &str,
    collection: &str,
    since: i64,
    until: i64,
    offset: i64,
    hidden: &HashSet<String>,
) -> rusqlite::Result<(Vec<Viewer>, Vec<Day>)> {
    let mut statement = connection.prepare_cached(
        "SELECT viewer, ts FROM page_views WHERE project = ?1 AND collection = ?2 AND half >= ?3 AND half <= ?4 \
         AND ts >= ?5 AND ts <= ?6",
    )?;
    let rows = statement
        .query_map(params![project, collection, half_of(since), half_of(until), since, until], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
    let mut viewers: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut days: BTreeMap<i64, (i64, BTreeSet<String>)> = BTreeMap::new();
    for row in rows {
        let (viewer, ts) = row?;
        if hidden.contains(&viewer) {
            continue;
        }
        let seen = viewers.entry(viewer.clone()).or_default();
        seen.0 += 1;
        seen.1 = seen.1.max(ts);
        let day = days.entry((ts + offset).div_euclid(DAY)).or_default();
        day.0 += 1;
        day.1.insert(viewer);
    }
    let mut viewers: Vec<Viewer> = viewers
        .into_iter()
        .map(|(viewer, (views, last))| Viewer { viewer, who: String::new(), views, last })
        .collect();
    viewers.sort_by(|a, b| b.last.cmp(&a.last).then_with(|| a.viewer.cmp(&b.viewer)));
    let days = days
        .into_iter()
        .map(|(day, (views, viewers))| Day {
            day: kernel::flags::day_of(day * DAY),
            views,
            viewers: viewers.len() as i64,
        })
        .collect();
    Ok((viewers, days))
}
