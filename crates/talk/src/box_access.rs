//! What the owner of a box opens now, from memory even inside a write.
//! Take one snapshot for the whole list. A standalone journal may have no
//! people installed. Losing the journal itself must hide everything.
use journal::Journal;
use kernel::{Opens, Principal, PrincipalKind};

use crate::inbox::{Kind, Tell};
use crate::kept::Memory;

pub(crate) struct Access<'a> {
    pub memory: &'a Memory,
    pub owner: &'a str,
    pub journal: Journal,
    pub who: Principal,
}

impl Memory {
    pub(crate) fn access<'a>(&'a self, owner: &'a str, held: &[String]) -> Option<Access<'a>> {
        let journal = self.journal.get()?.upgrade()?;
        // Only a person or an agent has a box (`inbox::owns`): anybody else, a conductor among them, opens none.
        let (kind, id) = match owner.split_once(':')? {
            ("user", id) => (PrincipalKind::User, id),
            ("agent", id) => (PrincipalKind::Agent, id),
            _ => return None,
        };
        let who = Principal {
            kind,
            id: id.into(),
            name: id.into(),
            scopes: held.to_vec(),
            key: None,
            held_back: Vec::new(),
            opens: journal.opens_now(owner).unwrap_or(Opens::Every),
        };
        Some(Access { memory: self, owner, journal, who })
    }

    pub(crate) fn opens_record(&self, owner: &str, record: &str) -> bool {
        let Some(access) = self.access(owner, &[]) else { return false };
        access.who.opens.every()
            || self
                .records
                .get()
                .and_then(|records| records.takes(record))
                .is_some_and(|(project, _)| access.who.opens(&project))
    }

    /// Whether `tell` is put in its owner's box at all: of a record, a project or a channel they open now. What
    /// happens in a place while somebody is out of it is never told them. An invitation is kept all the same, and
    /// shown once they open the place ([`crate::inbox::passed_over`]).
    pub(crate) fn delivers(&self, tell: &Tell) -> bool {
        match tell.kind {
            Kind::Given => self.opens_record(&tell.owner, &tell.place),
            Kind::Decided if tell.why != "message" => self.opens_record(&tell.owner, &tell.place),
            Kind::Notice => {
                let project = tell.noticed.as_ref().and_then(|n| n.project.as_deref());
                self.access(&tell.owner, &[]).is_some_and(|access| access.opens(project))
            }
            // About an ask: what else is told says no project, and is told on purpose to whom it names.
            // One it is held to beside that (a row with a place of its own) is in its parts (`kernel::parts::opened`).
            Kind::Told if tell.project.is_some() => self.access(&tell.owner, &[]).is_some_and(|access| {
                access.opens(tell.project.as_deref()) && access.holds(tell.parts.as_ref())
            }),
            Kind::Named | Kind::Message | Kind::Decided => {
                // Only a conversation is told by a line of its own kind.
                let conversation = tell.kind == Kind::Message;
                self.access(&tell.owner, &[])
                    .is_some_and(|access| access.opens_channel(&tell.place, conversation))
            }
            _ => true,
        }
    }
}

impl Access<'_> {
    pub fn opens(&self, project: Option<&str>) -> bool {
        project.filter(|p| !p.is_empty()).is_none_or(|p| self.who.opens(p))
    }

    /// Whether they open what a line with these parts is held to beside its project.
    fn holds(&self, parts: Option<&serde_json::Value>) -> bool {
        parts.is_none_or(|parts| kernel::parts::opened(parts, &self.who.opens))
    }

    /// Whether they open the channel of this id as it is now ([`Journal::opens_channel`]). One the journal does not
    /// know is there for whoever opens everything, and a `conversation` for its people: it is not known yet in the
    /// write that begins it.
    pub fn opens_channel(&self, channel: &str, conversation: bool) -> bool {
        let known = self.journal.opens_channel(&self.who.opens, channel);
        known.unwrap_or(conversation)
    }

    /// Those of `lines` that are about an ask of a project the owner does not open now, or that are held to a place
    /// beside it they do not open. A line told before lines said their project says it in the part that shows the ask,
    /// which only a line about an ask begins with.
    pub fn asks_closed(
        &self,
        connection: &rusqlite::Connection,
        lines: &[String],
    ) -> rusqlite::Result<Vec<String>> {
        let mut asked = connection.prepare(
            "SELECT CASE WHEN ifnull(project, '') <> '' THEN project
                WHEN json_extract(parts, '$[0].kind') IN ('change', 'go', 'take')
                THEN json_extract(parts, '$[0].project') END, parts
             FROM inbox WHERE id = ?1 AND kind = 'told'",
        )?;
        let mut closed = Vec::new();
        for id in lines {
            let read = |row: &rusqlite::Row<'_>| Ok((row.get(0)?, row.get(1)?));
            let kept: Option<(Option<String>, Option<String>)> =
                journal::optional(asked.query_row([id], read))?;
            let (project, parts) = kept.unwrap_or_default();
            let parts = parts.and_then(|parts| serde_json::from_str(&parts).ok());
            if !self.opens(project.as_deref()) || !self.holds(parts.as_ref()) {
                closed.push(id.clone());
            }
        }
        Ok(closed)
    }

    pub fn reads_record(&self, record: &str) -> bool {
        self.memory.records.get().and_then(|records| records.takes(record)).is_some_and(|(project, takes)| {
            self.who.opens(&project) && crate::commented::reads(&self.who.scopes, &takes)
        })
    }
}
