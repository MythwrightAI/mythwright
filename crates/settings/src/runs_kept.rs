//! How long a project keeps its runs whole, when its conductor packs
//! them, and after how long a packed run is deleted: the one row of its
//! table `runs-kept` (`typed::runs_kept`), mirrored in its `runs` settings
//! file and changed wherever a row is (a cell, the file,
//! `/api/projects/<project>/runs-whole` and `/runs-deleted`), each checked
//! as the model says.
//!
//! A project is given the table the first time its setting is written or
//! its file is asked for: until then every cell is the factory's, and no
//! project carries a table it never asked of.

use kernel::{Error, Principal, Result};
use serde_json::Value;
use studio::Studio;
use typed::runs_kept::{self, Deleted, ROW, Said, TABLE, Whole};

/// The project's setting as its row says it, and as it is unsaid where it has none.
pub async fn setting(studio: &Studio, project: &str) -> Result<Said> {
    Ok(row_of(studio, project).await?.map(|(said, _)| said).unwrap_or_default())
}

async fn row_of(studio: &Studio, project: &str) -> Result<Option<(Said, String)>> {
    if studio.collections.find(project, TABLE).await?.is_none() {
        return Ok(None);
    }
    let rows = studio.records.list(project, TABLE, &Principal::system()).await?;
    let row =
        rows.iter().find(|row| row.data.get("title").and_then(Value::as_str) == Some(ROW)).or(rows.first());
    Ok(row.map(|row| (runs_kept::of_row(&row.data), row.id.clone())))
}

/// Gives the project the table of the setting and its row, where it has
/// neither. What its row is.
pub async fn given(studio: &Studio, project: &str) -> Result<String> {
    let system = Principal::system();
    // A table made before it said when runs are deleted is declared again, with every field.
    let there = studio.collections.find(project, TABLE).await?;
    if there.is_none_or(|there| !there.fields.iter().any(|field| field.name == "deleted_days")) {
        let table = runs_kept::table();
        let declared =
            table.as_object().ok_or_else(|| Error::internal("the table of runs kept is no object"))?;
        let spec = studio::declared(declared, "settings")?;
        studio.collections.ensure(project, TABLE, spec, None, &system).await?;
    }
    if let Some((_, row)) = row_of(studio, project).await? {
        return Ok(row);
    }
    // Kept as its first row: two at once give it once.
    let row = studio.records.keep((project, TABLE, 1), runs_kept::first_row(), &system, None);
    Ok(row.await?.id)
}

/// Says for how long `project` keeps its runs whole, as whoever may change
/// the project, written to its row. What the setting is now.
pub async fn keep_whole(studio: &Studio, project: &str, whole: Whole, by: &Principal) -> Result<Said> {
    by.require("projects:write")?;
    studio.projects.get(project).await?;
    let row = given(studio, project).await?;
    let written = studio.records.update(&row, runs_kept::cells_of(whole), by, None).await?;
    Ok(runs_kept::of_row(&written.data))
}

/// Says after how long `project`'s packed runs are deleted, as whoever may
/// change the project: a span shorter than the factory's counts only where
/// its owner said it (`typed::runs_kept::Deleted::days`). What the setting
/// is now.
pub async fn keep_deleted(studio: &Studio, project: &str, deleted: &Deleted, by: &Principal) -> Result<Said> {
    by.require("projects:write")?;
    studio.projects.get(project).await?;
    let row = given(studio, project).await?;
    let written = studio.records.update(&row, runs_kept::cells_deleted(deleted), by, None).await?;
    Ok(runs_kept::of_row(&written.data))
}
