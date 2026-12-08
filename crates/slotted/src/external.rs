//! An agent this factory does not start, as plain values: what one holds unless said (`usual`), why nothing is given
//! to one (`not_given`), who to bring in and the invitation made (`Invite`, `Invitation`), what joining answers
//! (`Joined`), how one stands (`Standing`), and whether whoever asks may give what it is to hold (`may_give`).

use std::time::Duration;

use kernel::{Error, Principal, Result};
use serde::Serialize;

use crate::Slot;

/// What a new external agent holds unless whoever invites it says, or
/// starts it from a template: its own inbox alone, which is where what
/// names it waits for it, since nothing is started to tell it. Like any
/// agent added by hand, it holds nothing else until it is given it.
pub fn usual() -> Vec<String> {
    vec!["inbox".to_string()]
}

/// Why nothing is given to the external agent `name`, and what to do.
pub fn not_given(name: &str) -> String {
    format!(
        "`{name}` is an external agent: this factory starts no program for it and gives it no work. It takes \
         work up itself, with its own credential: give it a card (`{cli} board give <card> {name}`), or ask \
         an agent this factory starts",
        cli = brand::CLI
    )
}

/// Who to bring in from outside, and what it is to hold.
#[derive(Clone, Debug, Default)]
pub struct Invite {
    pub name: String,
    /// The project it is listed with; unsaid, as it was, and none for a new one.
    pub project: Option<String>,
    /// What it may ask of the factory; unsaid, as it was, and what an
    /// agent usually holds for a new one.
    pub scopes: Option<Vec<String>>,
    /// How long the invitation works; unsaid, a day.
    pub lasts: Option<Duration>,
}

/// An invitation made: shown once, and kept nowhere here.
#[derive(Clone, Debug, Serialize)]
pub struct Invitation {
    pub agent: Slot,
    pub invitation: String,
    /// When it stops working, in milliseconds since 1970.
    pub expires: i64,
}

/// What an invitation handed over is answered: the credential, once.
#[derive(Clone, Debug, Serialize)]
pub struct Joined {
    pub agent: String,
    pub token: String,
    pub scopes: Vec<String>,
    pub project: Option<String>,
}

/// How an external agent stands with the factory.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Standing {
    /// Whether it has a credential that is in use.
    pub joined: bool,
    /// When the invitation that waits for it stops working, where one waits.
    pub invited_until: Option<i64>,
}

/// Why an agent this factory starts is not invited from outside.
pub fn started(slot: &Slot) -> String {
    format!(
        "`{name}` is an agent this factory starts (on `{adapter}`), and an agent is started here or external \
         from when it is made. Invite the one from outside under another name, or take `{name}` away first \
         (`{cli} agent remove {name}`)",
        name = slot.name,
        adapter = slot.adapter,
        cli = brand::CLI
    )
}

/// Whether `by` holds everything an agent is to hold: nobody gives what
/// they do not.
pub fn may_give(scopes: &[String], by: &Principal) -> Result<()> {
    match scopes.iter().find(|scope| !by.can(scope)) {
        Some(beyond) => {
            Err(Error::denied(format!("{} cannot give an agent `{beyond}`, not holding it", by.name)))
        }
        None => Ok(()),
    }
}
