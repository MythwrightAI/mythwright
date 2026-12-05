//! Who an event's actor is now, with what they hold now (`Identity::holder`), and what an agent holds by its groups.
//! It came out of `identity` when that file reached its ceiling.

use journal::optional;
use kernel::{Principal, PrincipalKind, Result};
use rusqlite::params;

use crate::identity::{CredentialKind, Identity};

impl Identity {
    /// Who an event's actor is now, with what they hold now: an account
    /// (`user:<id>`), a key somebody made (`key:<id>`, which holds what it
    /// was given and nothing of its maker's besides) or an agent
    /// (`agent:<slot>`). Nobody, for one that is gone or withdrawn, and for
    /// anything else an actor can be: what a caller or the factory itself
    /// did was done by nobody who holds anything.
    pub async fn holder(&self, actor: &str) -> Result<Option<Principal>> {
        let (kind, id) = actor.split_once(':').unwrap_or((actor, ""));
        let wanted = match kind {
            "user" => {
                return Ok(self
                    .account(id)
                    .await
                    .ok()
                    .map(|account| self.principal_of(&account).for_later()));
            }
            "key" => ("id", CredentialKind::Key),
            "agent" => ("subject", CredentialKind::Agent),
            _ => return Ok(None),
        };
        let (by, id) = (wanted.0, id.to_string());
        // A key says which key it is; an agent is its slot and no key.
        let key = (wanted.1 == CredentialKind::Key).then(|| id.clone());
        let found: Option<(String, String, String)> = self
            .journal
            .db()
            .call(move |connection| {
                optional(connection.query_row(
                    &format!(
                        "SELECT subject, name, scopes FROM credentials WHERE {by} = ?1 AND kind = ?2 AND revoked IS NULL"
                    ),
                    params![id, wanted.1.as_str()],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                ))
            })
            .await?;
        let Some((subject, name, scopes)) = found else { return Ok(None) };
        let scopes: Vec<String> = serde_json::from_str(&scopes).unwrap_or_default();
        let agent = wanted.1 == CredentialKind::Agent;
        // An agent opens what its rows say; a key, what its maker opens now.
        let opens = match agent {
            true => self.opens_of(&format!("agent:{subject}"), false),
            false => self.opens_of_maker(&subject).await,
        };
        Ok(Some(
            Principal {
                kind: if agent { PrincipalKind::Agent } else { PrincipalKind::User },
                scopes: if agent { self.grouped_agent(&subject, scopes) } else { scopes },
                id: subject,
                name,
                key,
                held_back: Vec::new(),
                opens,
            }
            // What a blueprint asks of an actor is never what is held
            // only while elevated: that is a person's, done directly.
            .at_rest(),
        ))
    }

    /// What the agent `name` holds by its credential, `scopes`, and by the
    /// groups it is in.
    pub(crate) fn grouped_agent(&self, name: &str, mut scopes: Vec<String>) -> Vec<String> {
        for scope in self.groups.held_by(&format!("agent:{name}")) {
            if !kernel::principal::covers(&scopes, &scope) {
                scopes.push(scope);
            }
        }
        scopes
    }
}
