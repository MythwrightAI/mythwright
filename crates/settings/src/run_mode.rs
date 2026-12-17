//! How a project runs its work: the one row of its table `run-mode`
//! (`typed::run_mode`, card 1426), mirrored in its `process` settings file
//! and changed wherever a row is (a cell, the file, `project mode`,
//! `/api/projects/<project>/run-mode`), each checked as the model says.
//!
//! A project is given the table the first time its mode is written or its
//! file is asked for: until then it runs under the default, Autopilot.

use kernel::{Error, Principal, Result};
use studio::Studio;
use typed::run_mode::{self, ROW, TABLE};

/// Gives the project the table of its mode and its row, where it has neither. What its row is.
pub async fn given(studio: &Studio, project: &str) -> Result<String> {
    let system = Principal::system();
    if studio.collections.find(project, TABLE).await?.is_none() {
        let table = run_mode::table();
        let declared =
            table.as_object().ok_or_else(|| Error::internal("the table of a run mode is no object"))?;
        let spec = studio::declared(declared, "settings")?;
        studio.collections.ensure(project, TABLE, spec, None, &system).await?;
    }
    let rows = studio.records.list(project, TABLE, &system).await?;
    let row = rows.iter().find(|row| row.data.get("title").and_then(serde_json::Value::as_str) == Some(ROW));
    if let Some(row) = row.or(rows.first()) {
        return Ok(row.id.clone());
    }
    // Kept as its first row: two at once give it once.
    let row = studio.records.keep((project, TABLE, 1), run_mode::first_row(), &system, None);
    Ok(row.await?.id)
}

/// Says how `project` runs its work, as whoever may change the project, written to its row. What it is now.
pub async fn keep(studio: &Studio, project: &str, mode: &str, by: &Principal) -> Result<&'static str> {
    by.require("projects:write")?;
    studio.projects.get(project).await?;
    let row = given(studio, project).await?;
    let mut cells = serde_json::Map::new();
    cells.insert("mode".into(), serde_json::Value::from(mode));
    studio.records.update(&row, cells, by, None).await?;
    studio.run_mode(project).await
}
