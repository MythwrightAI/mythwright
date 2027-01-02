//! An agent this factory does not start, as plain values: what one holds unless said (`usual`), why nothing is given
//! to one (`not_given`), who to bring in and the invitation made (`Invite`, `Invitation`), what joining answers
//! (`Joined`), how one stands (`Standing`), for how long a request under its credential says it is at work
//! (`ACTIVE_FOR`, `active_for_said`), what is said to whoever names one while it is away (`away_note`), and whether
//! whoever asks may give what it is to hold (`may_give`).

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
    /// The role it sits in, as a seat of a review or a council of that role may be given it (card 1336); unsaid, as
    /// it was, and none for a new one.
    pub role: Option<String>,
    /// The program it works with, a word the person gives: a package's name or any other (card 1346); unsaid, as it
    /// was, and what the agent says as it joins for a new one.
    pub program: Option<String>,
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
    pub model: Option<String>,
    pub agent: String,
    pub token: String,
    pub scopes: Vec<String>,
    pub project: Option<String>,
    /// The program its slot says it works with, as the invitation gave it or it said as it joined; none where
    /// neither did (card 1346).
    pub program: Option<String>,
}

/// Where the factory keeps, for each external agent by its name, when it last connected and when it left: a name in
/// its small durable state (`kv`), which a copy forgets and removing the agent takes away with its slot.
pub const CONNECTED: &str = "agent.connected";

/// Where the factory keeps, for each external agent by its name, when it last began working with no stream open and
/// when it stopped: a name in its small durable state (`kv`), which a copy forgets and removing the agent takes away
/// with its slot (card 1490).
pub const WORKED: &str = "agent.worked";

/// Where the factory keeps its own settings of external agents: a name in `kv` that a copy keeps.
pub const SETTINGS: &str = "agent.settings";

/// The setting, in [`SETTINGS`], of how long a request under an external agent's credential says it is at work.
pub const ACTIVE_FOR_KEY: &str = "active_for";

/// How long after its last request an external agent with no stream open reads as working, unless the factory says
/// another (`agent.active_for`, card 1490): long enough for an agent thinking between two commands to read as at
/// work throughout, short enough that one that has gone reads away within the quarter hour.
pub const ACTIVE_FOR: Duration = Duration::from_secs(15 * 60);

/// The longest `agent.active_for` the factory may say: an agent that has gone reads as working for as long as it lasts.
pub const ACTIVE_FOR_MOST: Duration = Duration::from_secs(24 * 3_600);

/// What `said` comes to as `agent.active_for`, in milliseconds: a duration as people write it (`15m`, `1h`; `0s` for
/// presence by a stream alone), at most [`ACTIVE_FOR_MOST`]; `usual` (or nothing) for [`ACTIVE_FOR`].
pub fn active_for_said(said: &str) -> Result<u64> {
    let said = said.trim();
    if said.is_empty() || said.eq_ignore_ascii_case("usual") {
        return Ok(ACTIVE_FOR.as_millis() as u64);
    }
    let ms = kernel::duration::parse(said).map_err(|why| {
        Error::invalid(format!(
            "{why}. How long an external agent reads as working after its last request is a duration, as `15m` or \
             `1h` (`0s` for working never, connected only by a stream), or `usual` for {}",
            kernel::duration::format(ACTIVE_FOR.as_millis() as u64)
        ))
    })?;
    if ms > ACTIVE_FOR_MOST.as_millis() as u64 {
        return Err(Error::invalid(format!(
            "{} is longer than the {} an external agent may read as working after its last request: one that has \
             gone would read as working for as long as it lasts",
            kernel::duration::format(ms),
            kernel::duration::format(ACTIVE_FOR_MOST.as_millis() as u64)
        )));
    }
    Ok(ms)
}

/// How long an external agent stays connected after its last event stream closes, unless its slot says another
/// (`Slot::grace`, card 1373): long enough for a program that waits a while, thinks, and waits again
/// (`agent connect --wait`) to read as connected throughout, short enough that one that has gone reads away soon.
pub const GRACE: Duration = Duration::from_secs(10);

/// The longest grace a slot may say: an agent that has gone reads as connected for as long as it lasts.
pub const GRACE_MOST: Duration = Duration::from_secs(3_600);

/// How long `slot` stays connected after its last stream closes, in milliseconds: what its slot says, else the usual.
pub fn grace_of(slot: &Slot) -> u64 {
    slot.grace.unwrap_or(GRACE.as_millis() as u64)
}

/// What `said` comes to as a slot's grace, in milliseconds: a duration as people write it (`30s`, `2m`, `0s` for away
/// at once), at most [`GRACE_MOST`]; `usual` (or nothing) for the usual, which is none kept.
pub fn grace_said(said: &str) -> Result<Option<u64>> {
    let said = said.trim();
    if said.is_empty() || said.eq_ignore_ascii_case("usual") {
        return Ok(None);
    }
    let ms = kernel::duration::parse(said).map_err(|why| {
        Error::invalid(format!(
            "{why}. A grace is how long an external agent stays connected after its last stream closes, as `30s` or \
             `2m` (`0s` for away at once), or `usual` for {}",
            kernel::duration::format(GRACE.as_millis() as u64)
        ))
    })?;
    if ms > GRACE_MOST.as_millis() as u64 {
        return Err(Error::invalid(format!(
            "a grace of {} is longer than the {} a slot may say: an agent that has gone reads as connected for as \
             long as it lasts",
            kernel::duration::format(ms),
            kernel::duration::format(GRACE_MOST.as_millis() as u64)
        )));
    }
    Ok(Some(ms))
}

/// How an external agent stands with the factory.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Standing {
    /// Whether it has a credential that is in use.
    pub joined: bool,
    /// When the invitation that waits for it stops working, where one waits.
    pub invited_until: Option<i64>,
    /// Since when it is connected, where it is now: an event stream is open under its own credential. A machine that
    /// went silent without closing it reads as connected until the system gives the connection up.
    pub connected: Option<i64>,
    /// When it was last connected, where it is away and ever was: when its last stream closed, or, where the factory
    /// stopped without a word while it was connected, when it connected (`until_stopped`).
    pub last_connected: Option<i64>,
    /// Whether it was connected until the factory stopped without a word, which is all that is known of when it left.
    pub until_stopped: bool,
    /// When it last asked anything under its own credential, where it is working now: no stream is open, and it asked
    /// within the factory's `agent.active_for` (card 1490).
    pub working: Option<i64>,
    /// When it last asked anything while it was working, where it is not working now and ever was.
    pub last_worked: Option<i64>,
}

impl Standing {
    /// When it was last there, where it is away: connected, or working, whichever was later.
    pub fn last_there(&self) -> Option<i64> {
        self.last_connected.max(self.last_worked)
    }
}

/// How long ago `then` was, from `now`, in a few words.
pub fn ago(then: i64, now: i64) -> String {
    match (now - then).max(0) / 60_000 {
        0 => "just now".to_string(),
        1 => "a minute ago".to_string(),
        minutes if minutes < 90 => format!("{minutes} minutes ago"),
        minutes if minutes < 36 * 60 => format!("{} hours ago", (minutes as f64 / 60.0).round()),
        minutes => format!("{} days ago", (minutes as f64 / 1440.0).round()),
    }
}

/// What the channel's speaker says, once a thread for each time it is away, to whoever names the external agent
/// `name` while nothing is connected under its credential and it is not working (decision 0023 and 0045;
/// `docs/design/external-agents.md`, §1.6): the words, and what tells one time away from another, which the note is
/// said once a thread by (`away:<name>:` and when it was last there, connected or working, or when it connected
/// where the factory stopped without a word, or `never`). It names the agent without an `@`, so it tells nobody and
/// asks nobody anything.
pub fn away_note(name: &str, standing: &Standing, active: bool, now: i64) -> (String, String) {
    let last = standing.last_there();
    let when = last.map_or_else(|| "never".to_string(), |at| at.to_string());
    let worked_last = standing.last_worked.is_some_and(|worked| Some(worked) == last);
    let stands = match last {
        _ if !active => "is stopped".to_string(),
        Some(at) if worked_last => format!("is away (last working {})", ago(at, now)),
        Some(at) if standing.until_stopped => {
            format!("is away (last connected {}, until the factory stopped)", ago(at, now))
        }
        Some(at) => format!("is away (last connected {})", ago(at, now)),
        None => "has not connected yet".to_string(),
    };
    let until = match (active, last) {
        (false, _) => "until it is let in again",
        (true, Some(_)) => "until it connects again",
        (true, None) => "until it connects",
    };
    let said = format!(
        "{name} is an external agent and {stands}: nothing answers for it {until}, and it sees this then"
    );
    (said, format!("away:{name}:{when}"))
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
