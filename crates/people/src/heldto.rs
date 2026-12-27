//! An agent opens no more than whoever made it (card 1517, decision 0012).
//!
//! What an agent opens is given as it is made (`Membered::made_slot`).
//! A local approval names just the project, with no maker to follow.
//! An ordinary slot made by someone who opens everything is `whole` in every workspace, as
//! every agent was before any was held; made by anybody else it is so only
//! where they are, and that it was is kept ([`HELD`]), so that a workspace
//! made later takes it in only with them ([`joins`]). Nothing here touches
//! an agent that was there before: which of those open more than their
//! maker is listed (`GET /api/members/wider`), and theirs to narrow who
//! manage the factory.

use std::collections::{BTreeMap, BTreeSet};

use kernel::Principal;

use crate::membered::{Opener, Reach};

/// A workspace made later takes an agent with its maker (`{"by": <actor>}`).
/// A local place (`{"project_only": true}`) follows nobody. Only an absent row is unrestricted.
pub const HELD: &str = "identity.members.held";

/// Where an agent being made is `whole` (card 1517).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whole {
    /// Named on the project alone, including when new workspaces are made.
    ProjectOnly,
    /// In every workspace: whoever makes it opens everything.
    Everywhere,
    /// In these alone, where `by`, who makes it, is.
    Where { workspaces: BTreeSet<String>, by: String },
}

/// A present row without a maker never matches a workspace member.
fn held(connection: &rusqlite::Connection) -> rusqlite::Result<BTreeMap<String, Option<String>>> {
    let mut asked =
        connection.prepare("SELECT key, json_extract(value, '$.by') FROM kv WHERE namespace = ?1")?;
    let all = asked.query_map([HELD], |row| Ok((row.get(0)?, row.get(1)?)))?;
    all.collect()
}

/// Start with unrestricted slots and follow chains of makers who join the workspace.
/// A project-only slot has no maker, so the chain stops there.
pub(crate) fn joins(
    connection: &rusqlite::Connection,
    slots: Vec<String>,
    whole: &mut BTreeSet<String>,
) -> rusqlite::Result<()> {
    let held = held(connection)?;
    let (mut waits, free): (Vec<String>, Vec<String>) =
        slots.into_iter().partition(|slot| held.contains_key(slot));
    whole.extend(free.into_iter().map(|slot| format!("agent:{slot}")));
    loop {
        let (with, without): (Vec<String>, Vec<String>) = waits
            .into_iter()
            .partition(|slot| matches!(held.get(slot), Some(Some(by)) if whole.contains(by)));
        waits = without;
        if with.is_empty() {
            return Ok(());
        }
        whole.extend(with.into_iter().map(|slot| format!("agent:{slot}")));
    }
}

impl Opener {
    /// Where an agent `maker` makes is `whole`: everywhere, where they open everything, and otherwise in the workspaces
    /// they are `whole` in themselves and in no other, so that it never opens more than they do (card 1517).
    pub fn whole_of(&self, maker: &Principal) -> Whole {
        if maker.opens.every() {
            return Whole::Everywhere;
        }
        let actor = maker.actor();
        let groups: Vec<String> = self.groups().of(&actor).into_iter().map(|group| group.id).collect();
        let kept = self.membered().kept();
        let mut workspaces: BTreeSet<String> = kept.workspaces.keys().cloned().collect();
        workspaces.retain(|one| {
            maker.opens.workspace_opened(one) && kept.reach_of(one, &actor, &groups) == Some(Reach::Whole)
        });
        Whole::Where { workspaces, by: actor }
    }
}
