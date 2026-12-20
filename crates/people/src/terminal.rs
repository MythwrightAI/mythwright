//! A terminal borrows its opening session's lifetime, never its elevation.
//! Only the digest of either credential lives in the registry. A restart
//! therefore ends all terminals without a sweep of the session table.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use kernel::{Error, Principal, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::identity::digest;
use crate::{Came, Identity};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Proof {
    #[default]
    Each,
    Session,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub proof: Proof,
    pub idle_minutes: u32,
    pub grace_seconds: u32,
    pub most: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { proof: Proof::Each, idle_minutes: 30, grace_seconds: 30, most: 8 }
    }
}

#[derive(Default)]
struct Held {
    parents: HashMap<String, String>,
    proved: HashMap<String, i64>,
}

#[derive(Clone, Default)]
pub(crate) struct Sessions(Arc<Mutex<Held>>);

impl Sessions {
    pub(crate) fn parent(&self, hash: &str) -> Option<String> {
        self.0.lock().expect("terminals").parents.get(hash).cloned()
    }
}

pub struct Session {
    identity: Identity,
    hash: String,
    pub by: Principal,
    pub opener: String,
    pub id: String,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.identity.terminals.0.lock().expect("terminals").parents.remove(&self.hash);
        self.identity.say_withdrawn();
    }
}

impl Identity {
    /// Deadline for a live connection that cannot wait for another request.
    pub async fn session_expires(&self, cookie: &str) -> Result<i64> {
        let hash = digest(cookie);
        self.journal
            .db()
            .call(move |db| {
                journal::optional(db.query_row(
                    "SELECT expires FROM sessions WHERE token = ?1",
                    [hash],
                    |r| r.get(0),
                ))
            })
            .await?
            .ok_or_else(|| Error::unauthenticated("Sign in again."))
    }
    pub async fn terminal_settings(&self) -> Result<Settings> {
        let mut settings = Settings::default();
        for (key, value) in self.journal.kv_list("terminal").await? {
            match key.as_str() {
                "proof" => settings.proof = serde_json::from_value(value)?,
                "idle_minutes" => settings.idle_minutes = serde_json::from_value(value)?,
                "grace_seconds" => settings.grace_seconds = serde_json::from_value(value)?,
                "most" => settings.most = serde_json::from_value(value)?,
                _ => (),
            }
        }
        Ok(settings)
    }

    pub async fn set_terminal_settings(&self, settings: Settings, by: &Principal) -> Result<()> {
        by.require("elevated:grant")?;
        if settings.most == 0 || settings.idle_minutes == 0 {
            return Err(Error::invalid("Choose at least one terminal and one minute before idle close."));
        }
        for (key, value) in [
            ("idle_minutes", json!(settings.idle_minutes)),
            ("grace_seconds", json!(settings.grace_seconds)),
            ("most", json!(settings.most)),
            ("proof", json!(settings.proof)),
        ] {
            self.journal.kv_set("terminal", key, &value).await?;
        }
        if settings.proof == Proof::Each {
            self.terminals.0.lock().expect("terminals").proved.clear();
        }
        Ok(())
    }

    /// Reserve a place before starting the shell. Dropping the reservation
    /// on any failure immediately invalidates the token.
    pub async fn terminal_session(&self, cookie: &str, page: &str) -> Result<(Session, String)> {
        let by = self.authenticate_as(cookie, Came::Cookie { page: Some(page), shown: None }).await?;
        by.require("shell")?;
        let settings = self.terminal_settings().await?;
        let parent = digest(cookie);
        let now = self.journal.now_ms();
        let mut held = self.terminals.0.lock().expect("terminals");
        held.proved.retain(|_, until| *until > now);
        if settings.proof == Proof::Each || !held.proved.contains_key(&parent) {
            by.require("elevated:terminal")?;
        }
        if held.parents.values().filter(|p| **p == parent).count() >= settings.most as usize {
            return Err(Error::conflict("Close a terminal before opening another in this session."));
        }
        if settings.proof == Proof::Session {
            held.proved.insert(parent.clone(), now + crate::identity::SESSION_MS);
        }
        let token = format!("term_{}", kernel::id::secret());
        let hash = digest(&token);
        let opener = crate::elevated::said_session(&parent);
        held.parents.insert(hash.clone(), parent);
        let id = kernel::id::new("terminal", now);
        Ok((Session { identity: self.clone(), hash, by, opener, id }, token))
    }
}
