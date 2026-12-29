//! A project's settings files followed as they change: a file changed by
//! hand or by an agent (an editor's save, a card's work merged) applied
//! as it is heard, with nobody running `settings apply`.
//!
//! The factory cannot tell who changed a file on the disk, so a file heard
//! changed is applied as whoever said the project's files are followed,
//! and with less than they hold: never what lets a program at the device
//! (`shell`), uses or names a secret (`secrets:use`, `environments:secrets`),
//! changes agents (`agents:write`) or manages the factory (`admin`). A row
//! that takes one of those is refused, and is applied
//! by somebody who does with `settings apply`. Whoever turns following on
//! vouches for what lands in the folder within those bounds: anybody whose
//! change is merged there can change how work goes on the board.
//!
//! Only a person turns it on, with their own session (never a key, an agent
//! or a device), and what they hold is asked again at every apply, so a
//! scope taken from them is not used. A heard file that is refused stays
//! as it was written: what is wrong is said once (`settings.refused`), in
//! the journal and in the project's channel.

use kernel::{Error, Principal, PrincipalKind, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::kept::{NAMESPACE, Settings};

/// What a file heard changed is never applied with.
pub const NEVER: &[&str] = &["shell", "secrets:use", "environments:secrets", "admin"];

/// Who follows a project's files, where somebody does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Following {
    /// The account of the person who turned it on.
    pub account: String,
    /// Who they are, as an actor.
    pub by: String,
    pub since: i64,
}

fn key(project: &str) -> String {
    format!("{project}/following")
}

impl Settings {
    /// Who follows `project`'s files, where somebody does.
    pub async fn following(&self, project: &str) -> Result<Option<Following>> {
        let journal = self.studio().collections.journal_of(project);
        let kept = journal.kv_get(NAMESPACE, &key(project)).await?;
        Ok(kept.and_then(|kept| serde_json::from_value(kept).ok()))
    }

    /// Has `project`'s files followed as they change, applied as `by`, or
    /// no longer (`on`): one write, with `settings.followed`.
    pub async fn follow_files(&self, project: &str, on: bool, by: &Principal) -> Result<Option<Following>> {
        by.require("records:write")?;
        by.require("projects:write")?;
        if by.kind != PrincipalKind::User || by.key.is_some() {
            return Err(Error::denied(
                "only a person, signed in as themselves, has a project's settings files followed: what is heard \
                 is applied as them, and a key, an agent or a device is not somebody who vouches for a folder",
            ));
        }
        self.studio().projects.get(project).await?;
        let journal = self.studio().collections.journal_of(project);
        let following =
            on.then(|| Following { account: by.id.clone(), by: by.actor(), since: journal.now_ms() });
        let (key, kept) = (key(project), following.as_ref().map(|following| json!(following)));
        let data = json!({ "project": project, "on": on, "by": by.actor() });
        let source = kernel::Source::actor(by.actor());
        journal
            .write(move |writing| {
                match &kept {
                    Some(kept) => writing.keep(NAMESPACE, &key, kept)?,
                    None => writing.forget(NAMESPACE, &key)?,
                }
                writing.say("settings.followed", source, data)?;
                Ok(())
            })
            .await?;
        Ok(following)
    }

    /// Whom a file of `project` heard changed is applied as: whoever
    /// follows its files, with what they hold now and less than that.
    pub async fn follower(&self, project: &str) -> Option<Principal> {
        let following = self.following(project).await.ok()??;
        let account = self.studio().identity.account(&following.account).await.ok()?;
        let holds = self.studio().identity.principal_of(&account);
        Some(holds.within(&followed_scopes()))
    }
}

/// Every scope a file heard changed may be applied with: each the system
/// checks but those [`NEVER`] names, and each area none of whose scopes
/// it names, since a row that gives an agent an area (`projects`) is
/// written only by whoever holds the area.
pub fn allowed() -> Vec<String> {
    let never =
        |scope: &str| NEVER.iter().any(|never| scope == *never || scope.starts_with(&format!("{never}:")));
    let scopes: Vec<&str> = kernel::principal::SCOPES.iter().map(|(scope, _)| *scope).collect();
    let mut allowed: Vec<String> =
        scopes.iter().filter(|scope| !never(scope)).map(|scope| scope.to_string()).collect();
    for scope in &scopes {
        let area = scope.split(':').next().unwrap_or(scope);
        let whole = !scopes.iter().any(|other| other.split(':').next() == Some(area) && never(other));
        if whole && !allowed.iter().any(|said| said == area) {
            allowed.push(area.to_string());
        }
    }
    allowed
}

/// Nobody vouches for the writer of each save. Templates have a separate
/// approval and use allowed() directly.
pub fn followed_scopes() -> Vec<String> {
    let mut scopes = allowed();
    scopes.retain(|scope| !matches!(scope.as_str(), "agents" | "agents:write"));
    scopes
}
