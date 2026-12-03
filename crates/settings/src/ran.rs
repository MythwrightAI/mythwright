//! What each of a project's pipelines that run (a blueprint of its own,
//! or one its triggers name) came to, as its Pipelines page shows it in a
//! row: when it last began, how many times since a moment (the day's
//! start, as whoever asks has it), how many of those failed, and its
//! latest runs. A run of a pipeline is its own steps' run (`main`) of any
//! instance of it in the project, whoever began it: one applied by hand
//! and one its triggers called are both its runs.
//!
//! As far as [`MOST_READ`] runs of each are read, the latest first: a
//! pipeline that ran more often than that since the day began says that
//! many, as one that fills a table does (`fills::MOST_READ`).

use conductor::{Engine, InstanceFilter, RunStatus};
use kernel::Result;
use serde_json::{Map, Value, json};

/// How many of a pipeline's runs are read for what it came to.
const MOST_READ: usize = 500;
/// How many of a pipeline's instances are read, the latest made first.
const MOST_INSTANCES: usize = 200;
/// How many of its latest runs are handed back with it.
pub const LATEST: usize = 6;
/// What a pipeline's own steps' run is called by.
const MAIN: &str = "main";

/// For each of `names`, what its runs in `project` came to since `since`:
/// `{ "<name>": { "last", "today", "failed", "latest": [{ "run", "status", "started" }] } }`.
pub async fn tallies(engine: &Engine, project: &str, names: &[String], since: i64) -> Result<Value> {
    let mut said = Map::new();
    for name in names {
        if said.contains_key(name) {
            continue;
        }
        let filter = InstanceFilter {
            project: Some(project.to_string()),
            behaviour: Some(name.clone()),
            limit: MOST_INSTANCES,
            ..Default::default()
        };
        let mut instances = engine.instances(filter).await?;
        instances.sort_by_key(|one| std::cmp::Reverse(one.created));
        let mut runs = Vec::new();
        for one in &instances {
            if runs.len() >= MOST_READ {
                break;
            }
            let read = engine.runs(&one.id, MOST_READ - runs.len()).await?;
            runs.extend(read.into_iter().filter(|run| run.flow == MAIN));
        }
        runs.sort_by_key(|run| std::cmp::Reverse(run.started));
        let today: Vec<_> = runs.iter().filter(|run| run.started >= since).collect();
        let failed = today.iter().filter(|run| run.status == RunStatus::Failed).count();
        let latest: Vec<Value> = runs
            .iter()
            .take(LATEST)
            .map(|run| json!({ "run": run.id, "status": run.status, "started": run.started }))
            .collect();
        said.insert(
            name.clone(),
            json!({
                "last": runs.first().map(|run| run.started),
                "today": today.len(),
                "failed": failed,
                "latest": latest,
            }),
        );
    }
    Ok(Value::Object(said))
}
