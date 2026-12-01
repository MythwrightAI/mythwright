//! A design's history and its named versions (D8), kept in the factory's
//! journal beside a page's revisions (`kernel::topics::STEPS`).
//!
//! **History.** The project's files are written to its folder as they are
//! (and are in its git as the rest are); what the factory itself keeps of a
//! design file saved through it is each change, whole, who saved it and
//! through what (a blueprint's instance: a designer's card accepted,
//! `design.land`), and when. A person's run of saves of one file, each
//! within [`RUN_MS`] of the last, is one change of the history, as a page's
//! sitting is one revision: a frame dragged across a screen is not a
//! hundred. What another program writes into the folder is not here:
//! nobody knows who did it.
//!
//! **Versions.** A design named as a version keeps every file of the
//! design whole as it was then, so that it is opened, compared and
//! restored from what it says alone, whatever the history has since.

use journal::Journal;
use kernel::{Error, Result, Source};
use projects::Projects;
use rusqlite::params;
use serde_json::{Map, Value, json};

/// The last change of a file: its number, what it held, who saved it, through what, and when.
type Last = (i64, Option<String>, Option<String>, Option<String>, i64);
/// A version's row: its name, the change it stands at, its files, who named it, when, and what it was restored from.
type Named = (String, i64, String, Option<String>, i64, Option<String>);

/// How long after a person's last save of a file another of theirs is the same change of its history.
pub const RUN_MS: i64 = 60_000;
/// The most changes the history is read back as at once.
pub const MOST_READ: i64 = 500;
/// The most characters a version's name is.
pub const MOST_NAME: usize = 120;

/// Keeps a change of the design file `path` of `project` (`text`; nothing where it was taken away), as `source` says
/// who saved it and through what. A save that holds what the last change of the file held is no change.
pub async fn keep(
    journal: &Journal,
    project: &str,
    path: &str,
    text: Option<&str>,
    source: &Source,
) -> Result<()> {
    let (project, path, text) = (project.to_string(), path.to_string(), text.map(str::to_string));
    let (by, through, now) = (source.actor.clone(), source.instance.clone(), journal.now_ms());
    journal
        .db()
        .call(move |connection| {
            let transaction = journal::whole(connection)?;
            let last: Option<Last> =
                journal::optional(transaction.query_row(
                    "SELECT nth, text, by, through, at FROM design_revisions WHERE project = ?1 AND path = ?2
                     ORDER BY nth DESC LIMIT 1",
                    params![project, path],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
                ))?;
            let newest: i64 = transaction.query_row(
                "SELECT coalesce(max(nth), 0) FROM design_revisions WHERE project = ?1",
                [&project],
                |row| row.get(0),
            )?;
            match last {
                Some((_, held, ..)) if held == text => {}
                // The same person's next save of the file, nothing of anybody else's between: the same change.
                Some((nth, _, was_by, was_through, at))
                    if nth == newest && was_by == by && was_through == through && now - at <= RUN_MS =>
                {
                    transaction.execute(
                        "UPDATE design_revisions SET text = ?3, at = ?4 WHERE project = ?1 AND nth = ?2",
                        params![project, nth, text, now],
                    )?;
                }
                _ => {
                    transaction.execute(
                        "INSERT INTO design_revisions (project, nth, path, text, by, through, at, began)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
                        params![project, newest + 1, path, text, by, through, now],
                    )?;
                }
            }
            transaction.commit()
        })
        .await
}

/// A change of the history as it is listed: everything but what the file held.
pub async fn changes(journal: &Journal, project: &str, path: Option<&str>) -> Result<Vec<Value>> {
    let (project, path) = (project.to_string(), path.map(str::to_string));
    journal
        .db()
        .call(move |connection| {
            let mut asked = connection.prepare(
                "SELECT nth, path, text IS NULL, by, through, at, began FROM design_revisions
                 WHERE project = ?1 AND (?2 IS NULL OR path = ?2) ORDER BY nth DESC LIMIT ?3",
            )?;
            asked
                .query_map(params![project, path, MOST_READ], |row| {
                    Ok(json!({
                        "nth": row.get::<_, i64>(0)?, "path": row.get::<_, String>(1)?, "removed": row.get::<_, bool>(2)?,
                        "by": row.get::<_, Option<String>>(3)?, "through": row.get::<_, Option<String>>(4)?,
                        "at": row.get::<_, i64>(5)?, "began": row.get::<_, i64>(6)?,
                    }))
                })?
                .collect()
        })
        .await
}

/// What the file of a change held: nothing where it was taken away, or there is no such change.
pub async fn held(journal: &Journal, project: &str, nth: i64) -> Result<Option<(String, Option<String>)>> {
    let project = project.to_string();
    journal
        .db()
        .call(move |connection| {
            journal::optional(connection.query_row(
                "SELECT path, text FROM design_revisions WHERE project = ?1 AND nth = ?2",
                params![project, nth],
                |row| Ok((row.get(0)?, row.get(1)?)),
            ))
        })
        .await
}

/// Every file of the project's design as it is now, by its path, in the order a library is written in.
pub async fn files_now(projects: &Projects, project: &str) -> Result<Vec<(String, String)>> {
    let mut files = Vec::new();
    for entry in projects.tree(project).await? {
        if entry.dir || crate::file_of(&entry.path).is_none() {
            continue;
        }
        if let Ok(text) = projects.read(project, &entry.path).await {
            files.push((entry.path, text));
        }
    }
    files.sort_by_key(|(path, _)| crate::library::order(path));
    Ok(files)
}

/// What a version may be called: something, on one line, and not too long.
pub fn name_said(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::invalid("a version is called something: say what (`Before checkout redesign`)"));
    }
    if name.contains(['\n', '\r']) || name.chars().count() > MOST_NAME {
        return Err(Error::invalid(format!(
            "a version's name is one line of {MOST_NAME} characters at most, and `{}` is not",
            name.chars().take(40).collect::<String>()
        )));
    }
    Ok(name.to_string())
}

/// Names the design as it is (`files`) a version, in a write under way: refused where the project has one of that
/// name already. `restored` is the version it was restored from, where it was.
pub fn name_in(
    transaction: &rusqlite::Connection,
    (project, name): (&str, &str),
    files: &[(String, String)],
    (by, at, restored): (Option<&str>, i64, Option<&str>),
) -> rusqlite::Result<bool> {
    let nth: i64 = transaction.query_row(
        "SELECT coalesce(max(nth), 0) FROM design_revisions WHERE project = ?1",
        [project],
        |row| row.get(0),
    )?;
    let kept: Map<String, Value> = files.iter().map(|(path, text)| (path.clone(), json!(text))).collect();
    let added = transaction.execute(
        "INSERT OR IGNORE INTO design_versions (project, name, nth, files, by, at, restored)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![project, name, nth, Value::Object(kept).to_string(), by, at, restored],
    )?;
    Ok(added > 0)
}

/// The project's versions, the newest first: each its name, who named it and when, the change of the history it
/// stands at, what it was restored from, and its files' paths.
pub async fn versions(journal: &Journal, project: &str) -> Result<Vec<Value>> {
    let project = project.to_string();
    let rows: Vec<Named> = journal
        .db()
        .call(move |connection| {
            let mut asked = connection.prepare(
                "SELECT name, nth, files, by, at, restored FROM design_versions WHERE project = ?1
                 ORDER BY at DESC, nth DESC",
            )?;
            asked
                .query_map([&project], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?))
                })?
                .collect()
        })
        .await?;
    Ok(rows
        .into_iter()
        .map(|(name, nth, files, by, at, restored)| {
            let paths: Vec<String> = serde_json::from_str::<Map<String, Value>>(&files)
                .map(|files| files.keys().cloned().collect())
                .unwrap_or_default();
            json!({ "name": name, "nth": nth, "by": by, "at": at, "restored": restored, "paths": paths })
        })
        .collect())
}

/// A version's files, by their paths, where the project has a version of that name.
pub async fn version(journal: &Journal, project: &str, name: &str) -> Result<Option<Vec<(String, String)>>> {
    let (project, name) = (project.to_string(), name.to_string());
    let files: Option<String> = journal
        .db()
        .call(move |connection| {
            journal::optional(connection.query_row(
                "SELECT files FROM design_versions WHERE project = ?1 AND name = ?2",
                params![project, name],
                |row| row.get(0),
            ))
        })
        .await?;
    Ok(files.map(|files| {
        let mut files: Vec<(String, String)> = serde_json::from_str::<Map<String, Value>>(&files)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(path, text)| Some((path, text.as_str()?.to_string())))
            .collect();
        files.sort_by_key(|(path, _)| crate::library::order(path));
        files
    }))
}

/// Puts the design back as `files` say it was (a version's): each file that is otherwise now written as it was, each
/// design file the version has not taken away into the Trash, as `who`, kept in the history as theirs. Checked
/// together first as the file route checks a write, and refused in its sentence, nothing written, where it would not
/// check now. What was written, and what was taken away.
pub async fn restore(
    projects: &Projects,
    project: &str,
    files: &[(String, String)],
    who: &kernel::Principal,
) -> Result<(Vec<String>, Vec<String>)> {
    let now = files_now(projects, project).await?;
    let held = |path: &str| now.iter().find(|(there, _)| there == path).map(|(_, text)| text.as_str());
    let changed: Vec<(String, String)> =
        files.iter().filter(|(path, text)| held(path) != Some(text.as_str())).cloned().collect();
    crate::library::Library::of(projects, project).await.check_all(&changed).map_err(|(path, why)| {
        Error::invalid(format!("`{path}` as the version has it would not be right now: {why}"))
    })?;
    let source = Source::actor(who.actor());
    let mut written = Vec::new();
    for (path, text) in &changed {
        projects.write(project, path, text, who).await?;
        keep(projects.journal(), project, path, Some(text), &source).await?;
        written.push(path.clone());
    }
    let mut removed = Vec::new();
    for (path, _) in now.iter().rev().filter(|(path, _)| !files.iter().any(|(kept, _)| kept == path)) {
        projects.delete(project, path, who).await?;
        keep(projects.journal(), project, path, None, &source).await?;
        removed.push(path.clone());
    }
    Ok((written, removed))
}
