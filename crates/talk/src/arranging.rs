//! A project's new channel, put where each person keeps that project's
//! other channels in their own arrangement of the side panel.
//!
//! Somebody who moved a project's channels into a group of their own
//! looks for the next one there, whoever made it and from whatever door
//! (the client, the command line, a blueprint), and whether or not they
//! were there to see it. Arrangements are kept above this crate
//! (`people::arranged`, which this one knows nothing of), so what puts
//! the channel there is said by the studio ([`Channels::arranges_with`])
//! and done in the write that makes the channel: stopped anywhere, a
//! channel that is there is where its siblings are for everybody who
//! keeps them together, or it was never made.

use std::sync::Arc;

use rusqlite::params;

use crate::channels::{Channel, Channels};

/// A channel, and who may read it: nobody named where it is open to
/// everybody, else its members, each as an actor.
pub type Readable = (String, Option<Vec<String>>);

/// What puts a project's new channel where each person keeps its siblings
/// (`people::arranged::followed`): handed the write, the new channel and
/// who may read it, the project's other channels that are listed (neither
/// archived nor a conversation) and who may read each, and who made it.
pub type Arranging =
    dyn Fn(&mut journal::Writing<'_>, &Readable, &[Readable], &str) -> rusqlite::Result<()> + Send + Sync;

impl Channels {
    /// Says what puts a project's new channel where each person keeps its
    /// siblings, for every keeper of these channels. Said once; a second
    /// is not taken.
    pub fn arranges_with(&self, arranging: Arc<Arranging>) {
        let _ = self.arranging.set(arranging);
    }
}

/// Who may read `channel`, said as [`Readable`] says it.
fn readable(channel: &Channel) -> Readable {
    let within = channel.kept.then(|| channel.members.iter().map(|member| member.actor.clone()).collect());
    (channel.id.clone(), within)
}

/// Puts `made`, a project's new channel, where each person keeps that
/// project's other channels, in the write that makes it.
pub(crate) fn arranged(
    writing: &mut journal::Writing<'_>,
    made: &Channel,
    arranging: &Arranging,
    by: &str,
) -> rusqlite::Result<()> {
    let (Some(project), false) = (&made.project, made.conversation) else { return Ok(()) };
    let siblings: Vec<Readable> = {
        let transaction = writing.transaction();
        let mut listed = transaction.prepare(
            "SELECT id, kept FROM channels WHERE project = ?1 AND id != ?2 AND conversation = 0 AND archived IS NULL
             ORDER BY id",
        )?;
        let found: Vec<(String, bool)> = listed
            .query_map(params![project, made.id], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let mut within = transaction.prepare("SELECT member FROM channel_members WHERE channel = ?1")?;
        let mut siblings = Vec::new();
        for (id, kept) in found {
            let members = if kept {
                Some(within.query_map([&id], |row| row.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?)
            } else {
                None
            };
            siblings.push((id, members));
        }
        siblings
    };
    arranging(writing, &readable(made), &siblings, by)
}
