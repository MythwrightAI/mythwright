//! Lines of inboxes that go with what they opened: a channel taken away, a
//! comment deleted. Each owner is told which of theirs went, in the write
//! that takes it away.

use journal::Writing;
use kernel::Result;
use rusqlite::params;

use crate::Inbox;
use crate::inbox::{Kind, passed_over};

impl Inbox {
    /// Takes away every line that opens `place`, in the write that takes
    /// the place away and before anything of the place is gone, and
    /// tells each owner which of theirs went: of the lines they were
    /// shown, so that somebody the place was kept from is told nothing
    /// of it going. How many lines went.
    pub(crate) fn forget_place(&self, writing: &mut Writing<'_>, place: &str) -> rusqlite::Result<usize> {
        let transaction = writing.transaction();
        let mut of_place = transaction
            .prepare("SELECT owner, id, kind, why FROM inbox WHERE place = ?1 ORDER BY owner, rowid")?;
        let found: Vec<(String, String, bool)> = of_place
            .query_map([place], |row| {
                let of_channel = Kind::parse(&row.get::<_, String>(2)?).of_channel(&row.get::<_, String>(3)?);
                Ok((row.get(0)?, row.get(1)?, of_channel))
            })?
            .collect::<rusqlite::Result<_>>()?;
        if found.is_empty() {
            return Ok(0);
        }
        // Told of as the channel is where all of an owner's are of what was said there. Somebody with another, an
        // invitation to it, knows of the channel by that, and hears that it went.
        let mut owners: Vec<(String, bool, Vec<String>)> = Vec::new();
        for (owner, id, said) in &found {
            match owners.last_mut() {
                Some((last, all_said, lines)) if last == owner => {
                    *all_said &= said;
                    lines.push(id.clone());
                }
                _ => owners.push((owner.clone(), *said, vec![id.clone()])),
            }
        }
        // Which of them each owner was shown, asked while the place is
        // still there to be asked of.
        for (owner, _, lines) in &mut owners {
            let held = self.held(transaction, owner)?;
            let over = passed_over(transaction, &self.memory, owner, &held, lines)?;
            lines.retain(|id| !over.contains(id));
        }
        crate::raised::forget(transaction, "place = ?1", place)?;
        transaction.execute("DELETE FROM inbox WHERE place = ?1", [place])?;
        for (owner, said, lines) in owners.iter().filter(|(_, _, lines)| !lines.is_empty()) {
            let channel = said.then_some(place);
            self.said_in(writing, "inbox.away", owner, lines, Some(place), channel)?;
        }
        Ok(found.len())
    }

    /// Takes away the lines of the comment said on `record` at `seq`, which
    /// was deleted: those of whom it named, that of whoever follows the
    /// record where it is all the line was raised for, and what waits for a
    /// digest of it. Each owner is told which of theirs went. How many lines.
    pub async fn forget_comment(&self, record: &str, seq: u64) -> Result<usize> {
        let (inbox, record, seq) = (self.clone(), record.to_string(), seq as i64);
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let found: Vec<(String, String)> = transaction
                .prepare(
                    "SELECT owner, id FROM inbox WHERE place = ?1
                       AND ((kind = 'commented' AND about = CAST(?2 AS TEXT))
                            OR (kind = 'followed' AND said_by = CAST(?2 AS TEXT) AND count = 1))",
                )?
                .query_map(params![record, seq], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?;
            transaction
                .execute("DELETE FROM follow_changes WHERE record = ?1 AND seq = ?2", params![record, seq])?;
            for (owner, id) in &found {
                transaction.execute("DELETE FROM saved_lines WHERE line = ?1", [id])?;
                crate::raised::forget(transaction, "id = ?1", id)?;
                transaction.execute("DELETE FROM inbox WHERE id = ?1", [id])?;
                inbox.said_of(writing, "inbox.away", owner, std::slice::from_ref(id), Some(&record))?;
            }
            Ok(found.len())
        });
        Ok(wrote.await?.0)
    }
}
