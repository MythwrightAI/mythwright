//! A project given back from the Trash takes back the channels its forgetting made its workspace's own (card 1483),
//! in the write that gives it back: what forgetting it did to them is undone as one, beside its place
//! ([`crate::forget_project`] answers which they were, and its entry in the Trash keeps them).

use journal::{Writing, optional};
use kernel::Source;
use rusqlite::params;
use serde_json::json;

use crate::takes;

/// Gives a project given back from the Trash the channels its forgetting made the workspace's own (`channels`, by
/// their ids, card 1483), in the write that gives it back: each still there and still no project's is the project's
/// again and no workspace's own, said as any placing is. One removed since stays where it is (in the Trash, or gone),
/// and one somebody gave to another project since stays that project's.
pub fn restore_channels(
    writing: &mut Writing<'_>,
    project: &str,
    channels: &[String],
    by: &Source,
) -> rusqlite::Result<()> {
    for channel in channels {
        let transaction = writing.transaction();
        let found: Option<(String, bool)> = optional(transaction.query_row(
            "SELECT name, kept FROM channels WHERE id = ?1 AND project IS NULL",
            [channel],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ))?;
        let Some((name, kept)) = found else { continue };
        transaction.execute("UPDATE channels SET project = ?2 WHERE id = ?1", params![channel, project])?;
        transaction.execute("DELETE FROM workspace_channels WHERE channel = ?1", [channel])?;
        let source = by.clone().taking(takes(channel, kept).as_deref());
        let said = json!({ "channel": channel, "name": name, "project": project, "workspace": null });
        writing.say_here("channel.placed", source, said)?;
    }
    Ok(())
}
