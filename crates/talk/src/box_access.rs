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

    // Assignments and channel lines can come directly through Inbox::tell_in.
    pub(crate) fn delivers(&self, connection: &rusqlite::Connection, tell: &Tell) -> rusqlite::Result<bool> {
        match tell.kind {
            Kind::Given => return Ok(self.opens_record(&tell.owner, &tell.place)),
            Kind::Decided if tell.why != "message" => return Ok(self.opens_record(&tell.owner, &tell.place)),
            Kind::Notice => {
                let project = tell.noticed.as_ref().and_then(|n| n.project.as_deref());
                return Ok(self.access(&tell.owner, &[]).is_some_and(|access| access.opens(project)));
            }
            Kind::Named | Kind::Message | Kind::Decided | Kind::Invited => (),
            _ => return Ok(true),
        }
        let Some(access) = self.access(&tell.owner, &[]) else { return Ok(false) };
        if access.who.opens.every() {
            return Ok(true);
        }
        let channel = journal::optional(connection.query_row(
            "SELECT project FROM channels WHERE id=?1",
            [&tell.place],
            |row| row.get::<_, Option<String>>(0),
        ))?;
        Ok(channel.is_some_and(|project| access.opens(project.as_deref())))
    }
}

impl Access<'_> {
    pub fn opens(&self, project: Option<&str>) -> bool {
        project.filter(|p| !p.is_empty()).is_none_or(|p| self.who.opens(p))
    }

    pub fn reads_record(&self, record: &str) -> bool {
        self.memory.records.get().and_then(|records| records.takes(record)).is_some_and(|(project, takes)| {
            self.who.opens(&project) && crate::commented::reads(&self.who.scopes, &takes)
        })
    }
}
