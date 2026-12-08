//! Groups chosen at the door (card 1065): an agent added, or a person
//! invited, put in groups as they come in, so that a newcomer holds what
//! others of the same standing hold without each scope said again.
//!
//! **Who may** is who may put somebody in a group at all
//! (`groups::may_join`): whoever manages the factory, elevated, holding
//! everything the group holds, and never an agent its own place. It is
//! asked of every group named before anything is made, so that a refusal
//! leaves nothing made ([`Identity::may_join_all`]); the door then puts the
//! newcomer in each as any joining does.
//!
//! **An invitation** keeps each group it names with what that group held
//! when it was made, which is what whoever invited was asked to hold. As
//! it is accepted the person is put in each, in the write that makes their
//! account, said as done by whoever invited them ([`came_in`]). A group
//! taken away since, or holding more than it did then, is passed over and
//! said so (`identity.group.passed`): nobody is given by an invitation
//! what its maker was not asked to hold.

use journal::{Writing, optional};
use kernel::principal::covers;
use kernel::{Principal, Result, Source};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::Group;
use crate::given::actor_of;
use crate::identity::Identity;

/// Who an invitation lets in, asked of before they are anybody: a person.
const INVITED: &str = "user:invited";

/// The groups an invitation names, as it keeps them.
#[derive(Default, Serialize, Deserialize)]
struct Kept {
    /// Whoever made the invitation, as an actor.
    by: String,
    groups: Vec<KeptGroup>,
}

#[derive(Serialize, Deserialize)]
struct KeptGroup {
    id: String,
    name: String,
    /// What it held when the invitation was made.
    holds: Vec<String>,
}

impl Identity {
    /// The groups `words` name (by id or name, each once) that `by` may put
    /// `member` in, asked as joining each asks, with nothing changed: the
    /// first that may not be is refused in its own words.
    pub fn may_join_all(&self, words: &[String], member: &str, by: &Principal) -> Result<Vec<Group>> {
        if words.is_empty() {
            return Ok(Vec::new());
        }
        by.require("admin")?;
        let mut found: Vec<Group> = Vec::new();
        for word in words {
            let group = self.group(word)?;
            if found.iter().any(|one| one.id == group.id) {
                continue;
            }
            crate::groups::may_join(&group, member, by)?;
            found.push(group);
        }
        Ok(found)
    }

    /// The same for whoever an invitation lets in, who is nobody yet: asked
    /// as a person.
    pub fn may_invite_into(&self, words: &[String], by: &Principal) -> Result<Vec<Group>> {
        self.may_join_all(words, INVITED, by)
    }

    /// Puts `member` in each of `groups`, as `by`: what the door does once
    /// what it made is there. One it is in already is left as it is.
    pub async fn join_all(&self, groups: &[Group], member: &str, by: &Principal) -> Result<()> {
        for group in groups {
            self.join_group(&group.id, member, by).await?;
        }
        Ok(())
    }
}

/// What an invitation keeps of `groups`, made by `by`: nothing for none.
pub(crate) fn kept(groups: &[Group], by: &Principal) -> Option<String> {
    if groups.is_empty() {
        return None;
    }
    let groups = groups
        .iter()
        .map(|group| KeptGroup { id: group.id.clone(), name: group.name.clone(), holds: group.holds.clone() })
        .collect();
    serde_json::to_string(&Kept { by: actor_of(by), groups }).ok()
}

/// Puts `member`, whose account the invitation `code` just made, in each
/// group it names that is there and holds no more than it did when the
/// invitation was made, in that write; passes over the rest, saying so.
/// The ids of those it was put in, for the memory to follow.
pub(crate) fn came_in(
    writing: &mut Writing<'_>,
    code: &str,
    member: &str,
    now: i64,
) -> rusqlite::Result<Vec<String>> {
    let said: Option<Option<String>> = optional(writing.transaction().query_row(
        "SELECT groups FROM invites WHERE code = ?1",
        [code],
        |row| row.get(0),
    ))?;
    let Some(said) = said.flatten() else { return Ok(Vec::new()) };
    let kept: Kept = serde_json::from_str(&said).unwrap_or_default();
    let by = Source::actor(kept.by);
    let mut joined = Vec::new();
    for group in kept.groups {
        let now_held: Option<(String, String)> = optional(writing.transaction().query_row(
            "SELECT name, holds FROM groups WHERE id = ?1",
            [&group.id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ))?;
        let why = match &now_held {
            None => Some("it was taken away"),
            Some((_, holds)) => {
                let holds: Vec<String> = serde_json::from_str(holds).unwrap_or_default();
                let more = holds.iter().any(|scope| !covers(&group.holds, scope));
                more.then_some("it holds more than when the invitation was made")
            }
        };
        let name = now_held.map_or(group.name, |(name, _)| name);
        if let Some(why) = why {
            let data = json!({ "group": group.id, "name": name, "member": member, "why": why });
            writing.say("identity.group.passed", by.clone(), data)?;
            continue;
        }
        writing.transaction().execute(
            "INSERT OR IGNORE INTO group_members (group_id, actor, added) VALUES (?1, ?2, ?3)",
            params![group.id, member, now],
        )?;
        let data = json!({ "group": group.id, "name": name, "member": member });
        writing.say("identity.group.joined", by.clone(), data)?;
        joined.push(group.id);
    }
    Ok(joined)
}
