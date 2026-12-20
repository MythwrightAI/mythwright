//! Elevated access: what a person holds only for a few minutes after
//! they confirm again who they are.
//!
//! The factory's owner holds every scope, and whoever can read the data
//! folder signs in as them: on a program run on somebody's own machine,
//! whoever holds the machine holds the data. What is dangerous in that is
//! holding it all the time, so the dangerous part of it (the `elevated`
//! area, `kernel::principal::ELEVATED`) is held by a session only once it
//! is elevated, and only for the factory's minutes ([`Identity::minutes`]).
//! Every credential is turned into who it speaks for where the rest of
//! that is (`Identity::known`), at rest unless its session is elevated now.
//!
//! A session is elevated by proving again: the account's password, or,
//! for the owner, the data folder's secret (which the API checks, since
//! only it knows the folder, and then says so here), or a code a page
//! shows that a terminal on this machine answers with that proof. One
//! request may be elevated by itself, for a terminal, with no session
//! left elevated after it ([`Identity::elevate_once`]).
//!
//! Which sessions are elevated, and until when, is kept in this process's
//! memory alone, as links are: a daemon that stops forgets them. What is
//! kept, in two tables written only here, is the record: each elevation
//! (who, how it was proved, why, from when until when and how it ended)
//! and what was done while it lasted (`elevated_did`, written by the API's
//! layer around every route). Nothing changes a row of either but filling
//! in once how an elevation ended, and nothing removes one.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use kernel::principal::{ELEVATED, own};
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use rusqlite::params;
use serde::Serialize;
use serde_json::{Value, json};

use crate::identity::{Account, Identity, digest};

/// How long an elevation lasts where the factory says nothing.
pub const MINUTES: u32 = 10;
/// The fewest and the most minutes it may be said to last.
pub const FEWEST: u32 = 1;
pub const MOST: u32 = 60;
/// How long a code a page shows may be answered from a terminal.
pub const CODE_MS: i64 = 2 * 60 * 1000;
/// Where how long it lasts is kept, of the factory's small durable state.
const KV: (&str, &str) = ("identity", "elevation.minutes");
/// The most codes held at once: past it the oldest goes.
const CODES: usize = 64;

/// How an elevation was proved, as it is kept.
pub const BY_PASSWORD: &str = "password";
pub const BY_FOLDER: &str = "data folder";
pub const BY_CODE: &str = "data folder, for a page";

/// The sessions elevated now, by the digest of their token, and the codes
/// pages wait on; in memory alone.
#[derive(Clone, Default)]
pub struct Elevations(Arc<Mutex<Held>>, Arc<tokio::sync::Notify>);

#[derive(Default)]
struct Held {
    /// A session's digest: the elevation's id and until when.
    sessions: HashMap<String, (String, i64)>,
    /// A code shown on a page: the session's digest, whose it is, why, and
    /// until when it may be answered.
    codes: HashMap<String, Waiting>,
}

#[derive(Clone)]
struct Waiting {
    session: String,
    account: String,
    why: Option<String>,
    until: i64,
}

/// An elevation as it is answered: its id, until when, and how it was proved.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Elevation {
    pub id: String,
    pub until: i64,
    pub proved: String,
}

/// An elevation as it is kept, with what was done in it.
#[derive(Clone, Debug, Serialize)]
pub struct Kept {
    pub id: String,
    pub account: String,
    pub name: String,
    pub session: String,
    pub proved: String,
    pub why: Option<String>,
    pub began: i64,
    pub until: i64,
    pub ended: Option<i64>,
    pub how: Option<String>,
    pub did: Vec<Value>,
}

/// The tables of the record, as a step of `identity`'s own.
pub(crate) const STEP: &str = "
    -- Elevated access (`crate::elevated`): each time a person confirmed
    -- again who they are, and how it ended; filled in once, never removed.
    CREATE TABLE elevations (
        id TEXT PRIMARY KEY,
        account TEXT NOT NULL,
        session TEXT NOT NULL,
        proved TEXT NOT NULL,
        why TEXT,
        began INTEGER NOT NULL,
        until INTEGER NOT NULL,
        ended INTEGER,
        how TEXT
    );
    CREATE INDEX elevations_when ON elevations (began);
    -- What was done while one lasted: every change, and the first read of
    -- each address. Written by the API's layer; never changed or removed.
    CREATE TABLE elevated_did (
        elevation TEXT NOT NULL,
        at INTEGER NOT NULL,
        method TEXT NOT NULL,
        path TEXT NOT NULL,
        status INTEGER NOT NULL
    );
    CREATE INDEX elevated_did_of ON elevated_did (elevation, at);
    CREATE UNIQUE INDEX elevated_read ON elevated_did (elevation, path) WHERE method = 'GET';
";

/// What a session is said by in the record: enough to tell two apart, and
/// nothing that is any part of its token.
pub(crate) fn said_session(hash: &str) -> String {
    digest(hash).chars().take(12).collect()
}

/// A code a page shows: short enough to type, from letters nobody mistakes.
fn new_code() -> String {
    const LETTERS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let secret = kernel::id::secret();
    let letters: String =
        secret.bytes().take(8).map(|byte| LETTERS[byte as usize % LETTERS.len()] as char).collect();
    format!("{}-{}", &letters[..4], &letters[4..])
}

impl Identity {
    /// How many minutes an elevation lasts here.
    pub async fn minutes(&self) -> u32 {
        let kept = self.journal.kv_get(KV.0, KV.1).await.ok().flatten();
        kept.and_then(|kept| kept.as_u64()).map_or(MINUTES, |minutes| minutes as u32).clamp(FEWEST, MOST)
    }

    /// Says how many minutes an elevation lasts from the next one on, as
    /// `by`, who must be elevated with `elevated:grant`: a longer one is
    /// less of a guard.
    pub async fn say_minutes(&self, minutes: u32, by: &Principal) -> Result<u32> {
        by.require("elevated:grant")?;
        if !(FEWEST..=MOST).contains(&minutes) {
            return Err(Error::invalid(format!(
                "elevated access lasts from {FEWEST} to {MOST} minutes; {minutes} is neither"
            )));
        }
        self.journal.kv_set(KV.0, KV.1, &json!(minutes)).await?;
        let said = json!({ "minutes": minutes });
        let _ = self.journal.emit("identity.elevation.minutes", Source::actor(by.actor()), said).await;
        Ok(minutes)
    }

    /// The elevation of the session whose token's digest is `hash`, where
    /// it is elevated now.
    pub(crate) fn elevated_now(&self, hash: &str) -> Option<String> {
        let now = self.journal.now_ms();
        let held = self.elevations.0.lock().expect("elevations lock");
        held.sessions.get(hash).filter(|(_, until)| *until > now).map(|(id, _)| id.clone())
    }

    /// The elevation of the session `token` is, where it is elevated now:
    /// what the API's layer writes what was done under.
    pub fn elevation_of(&self, token: &str) -> Option<String> {
        self.elevated_now(&digest(token))
    }

    /// The account of a person's session, where `token` is one now.
    async fn session_account(&self, token: &str) -> Result<(String, Account)> {
        let refused =
            || Error::unauthenticated("elevated access is a person's, asked with their session: sign in");
        if !token.starts_with("ses_") {
            return Err(Error::denied(
                "a key or an agent's credential is never elevated: what elevated access allows is done by a \
                 person, signed in, in the client or from a terminal on this machine",
            ));
        }
        let (hash, now) = (digest(token), self.journal.now_ms());
        let lookup = hash.clone();
        let account: Option<String> = self
            .journal
            .db()
            .call(move |c| {
                journal::optional(c.query_row(
                    "SELECT account FROM sessions WHERE token = ?1 AND expires > ?2",
                    params![lookup, now],
                    |row| row.get(0),
                ))
            })
            .await?;
        let account = self.account(&account.ok_or_else(refused)?).await.map_err(|_| refused())?;
        Ok((hash, account))
    }

    /// Elevates the session `token` with the account's password.
    pub async fn elevate_with_password(
        &self,
        token: &str,
        password: &str,
        why: Option<&str>,
    ) -> Result<Elevation> {
        let (hash, account) = self.session_account(token).await?;
        let now = self.journal.now_ms();
        // Counted as signing in is, apart from it: guessing here does not
        // keep anybody from signing in.
        let counted = format!("elevate {}", account.id);
        self.tried(&counted, now)?;
        let id = account.id.clone();
        let kept: Option<Option<String>> = self
            .journal
            .db()
            .call(move |c| {
                journal::optional(
                    c.query_row("SELECT password FROM accounts WHERE id = ?1", [&id], |row| row.get(0)),
                )
            })
            .await?;
        let Some(Some(hash_of)) = kept else {
            return Err(Error::invalid(format!(
                "{} has no password to confirm with: confirm from a terminal on this machine (the command line's \
                 `elevate`), or set a password on your Profile",
                account.name
            )));
        };
        if !crate::hashing::verify_password(password.to_string(), hash_of).await {
            return Err(Error::invalid("that is not your password"));
        }
        self.forget_tries(&counted);
        self.begin(&hash, &account, BY_PASSWORD, why).await
    }

    /// Elevates the session `token`, which must be the owner's, for whoever
    /// proved they can read the data folder: the API checks the proof.
    pub async fn elevate_owner(&self, token: &str, why: Option<&str>) -> Result<Elevation> {
        let (hash, account) = self.session_account(token).await?;
        owner_only(&account)?;
        self.begin(&hash, &account, BY_FOLDER, why).await
    }

    /// A code for the page whose session is `token` to show, which a
    /// terminal on this machine answers (`elevate_code`).
    pub async fn ask_code(&self, token: &str, why: Option<&str>) -> Result<(String, i64)> {
        let (hash, account) = self.session_account(token).await?;
        owner_only(&account)?;
        let (code, now) = (new_code(), self.journal.now_ms());
        let until = now + CODE_MS;
        let waiting = Waiting { session: hash, account: account.id, why: why.map(str::to_string), until };
        let mut held = self.elevations.0.lock().expect("elevations lock");
        held.codes.retain(|_, waiting| waiting.until > now);
        while held.codes.len() >= CODES {
            let oldest =
                held.codes.iter().min_by_key(|(_, waiting)| waiting.until).map(|(code, _)| code.clone());
            match oldest {
                Some(oldest) => held.codes.remove(&oldest),
                None => break,
            };
        }
        held.codes.insert(code.clone(), waiting);
        Ok((code, until))
    }

    /// Elevates the session waiting on `code`, for whoever proved they can
    /// read the data folder: the API checks the proof. Once, and within
    /// its minutes.
    pub async fn elevate_code(&self, code: &str) -> Result<Elevation> {
        let now = self.journal.now_ms();
        let code = code.trim().to_uppercase();
        let found = self.elevations.0.lock().expect("elevations lock").codes.remove(&code);
        let refused = || {
            Error::not_found(
                "no page is waiting on that code, or it is more than two minutes old: ask again on the page",
            )
        };
        let waiting = found.filter(|waiting| waiting.until > now).ok_or_else(refused)?;
        let account = self.account(&waiting.account).await.map_err(|_| refused())?;
        self.begin(&waiting.session, &account, BY_CODE, waiting.why.as_deref()).await
    }

    /// One request elevated by itself, for the owner's session `token`,
    /// for whoever proved they can read the data folder: what it holds,
    /// and the elevation it is written down under. No session is left
    /// elevated by it.
    pub async fn elevate_once(&self, token: &str, why: &str) -> Result<(Principal, String)> {
        let (hash, account) = self.session_account(token).await?;
        owner_only(&account)?;
        let now = self.journal.now_ms();
        let id = self.journal.new_id("elev");
        let row = (id.clone(), account.id.clone(), said_session(&hash), why.to_string(), now);
        let actor = format!("user:{}", account.id);
        let wrote = self.journal.write(move |writing| {
            writing.transaction().execute(
                "INSERT INTO elevations (id, account, session, proved, why, began, until, ended, how)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6, ?6, 'one request')",
                params![row.0, row.1, row.2, BY_FOLDER, row.3, row.4],
            )?;
            let said = json!({ "elevation": row.0, "account": row.1, "proved": BY_FOLDER, "until": row.4, "once": true });
            writing.say("identity.elevation.began", Source::actor(actor.clone()).taking(Some(&own(&actor))), said)?;
            Ok(())
        });
        wrote.await?;
        Ok((self.principal_of(&account), id))
    }

    /// Begins an elevation of the session `hash` of `account`, written
    /// down and said, and ended by itself when its minutes are up.
    async fn begin(
        &self,
        hash: &str,
        account: &Account,
        proved: &str,
        why: Option<&str>,
    ) -> Result<Elevation> {
        let minutes = self.minutes().await;
        let now = self.journal.now_ms();
        let until = now + i64::from(minutes) * 60 * 1000;
        // One that is running is ended first, and said so: two at once
        // would each be the record of the other's minutes.
        self.end_session(hash, "elevated again").await?;
        let id = self.journal.new_id("elev");
        let why = why.map(|why| why.chars().take(200).collect::<String>());
        let row =
            (id.clone(), account.id.clone(), said_session(hash), proved.to_string(), why.clone(), now, until);
        let actor = format!("user:{}", account.id);
        let wrote = self.journal.write(move |writing| {
            writing.transaction().execute(
                "INSERT INTO elevations (id, account, session, proved, why, began, until) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![row.0, row.1, row.2, row.3, row.4, row.5, row.6],
            )?;
            let said = json!({ "elevation": row.0, "account": row.1, "proved": row.3, "until": row.6 });
            writing.say("identity.elevation.began", Source::actor(actor.clone()).taking(Some(&own(&actor))), said)?;
            Ok(())
        });
        wrote.await?;
        self.elevations
            .0
            .lock()
            .expect("elevations lock")
            .sessions
            .insert(hash.to_string(), (id.clone(), until));
        // What ends them by the clock is told there is another to end.
        self.elevations.1.notify_one();
        Ok(Elevation { id, until, proved: proved.to_string() })
    }

    /// Ends each elevation as its minutes run out, on the journal's clock,
    /// for as long as the daemon runs: the one timer of elevated access
    /// (`docs/architecture.md`, *Being told, not looking*), a task the node
    /// keeps and ends as it stops. It sleeps until the first to end, or
    /// until another begins.
    pub async fn expire_elevations(self) {
        loop {
            let first = {
                let held = self.elevations.0.lock().expect("elevations lock");
                held.sessions.values().map(|(_, until)| *until).min()
            };
            match first {
                None => self.elevations.1.notified().await,
                Some(until) => {
                    tokio::select! {
                        _ = self.journal.clock().sleep_until(until) => {}
                        _ = self.elevations.1.notified() => {}
                    }
                }
            }
            let now = self.journal.now_ms();
            let due: Vec<String> = {
                let held = self.elevations.0.lock().expect("elevations lock");
                held.sessions
                    .iter()
                    .filter(|(_, (_, until))| *until <= now)
                    .map(|(hash, _)| hash.clone())
                    .collect()
            };
            for hash in due {
                let _ = self.end_session(&hash, "expired").await;
            }
        }
    }

    /// Ends the elevation of the session `token`, where it has one.
    pub async fn end_elevation(&self, token: &str) -> Result<bool> {
        self.end_session(&digest(token), "ended").await
    }

    /// Ends the elevation of every session of `account`: signed out everywhere.
    pub(crate) async fn end_account(&self, account: &str) -> Result<()> {
        let hashes: Vec<String> = {
            let held = self.elevations.0.lock().expect("elevations lock");
            held.sessions.keys().cloned().collect()
        };
        for hash in hashes {
            let whose: Option<String> = {
                let lookup = hash.clone();
                self.journal
                    .db()
                    .call(move |c| {
                        journal::optional(c.query_row(
                            "SELECT account FROM elevations WHERE session = ?1 AND ended IS NULL",
                            [said_session(&lookup)],
                            |row| row.get(0),
                        ))
                    })
                    .await?
            };
            if whose.as_deref() == Some(account) {
                self.end_session(&hash, "signed out").await?;
            }
        }
        Ok(())
    }

    /// Ends the elevation of the session `hash`, saying how; whether it had one.
    pub(crate) async fn end_session(&self, hash: &str, how: &str) -> Result<bool> {
        let Some((id, _)) = self.elevations.0.lock().expect("elevations lock").sessions.remove(hash) else {
            return Ok(false);
        };
        let (now, how) = (self.journal.now_ms(), how.to_string());
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let account: Option<String> = journal::optional(transaction.query_row(
                "SELECT account FROM elevations WHERE id = ?1",
                [&id],
                |row| row.get(0),
            ))?;
            transaction.execute(
                "UPDATE elevations SET ended = ?2, how = ?3 WHERE id = ?1 AND ended IS NULL",
                params![id, now, how],
            )?;
            if let Some(account) = account {
                let actor = format!("user:{account}");
                let said = json!({ "elevation": id, "account": account, "how": how });
                writing.say(
                    "identity.elevation.ended",
                    Source::actor(actor.clone()).taking(Some(&own(&actor))),
                    said,
                )?;
            }
            Ok(())
        });
        wrote.await?;
        // What goes on answering the session asks again what it may hear.
        self.say_withdrawn();
        Ok(true)
    }

    /// Closes, as a daemon starts, every elevation the one before left
    /// running: none is elevated after a start.
    pub(crate) async fn close_left(&self) -> Result<()> {
        let now = self.journal.now_ms();
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let left: Vec<(String, String)> = {
                let mut statement =
                    transaction.prepare("SELECT id, account FROM elevations WHERE ended IS NULL")?;
                let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
                rows.collect::<rusqlite::Result<_>>()?
            };
            for (id, account) in left {
                transaction.execute(
                    "UPDATE elevations SET ended = ?2, how = 'stopped' WHERE id = ?1 AND ended IS NULL",
                    params![id, now],
                )?;
                let actor = format!("user:{account}");
                let said = json!({ "elevation": id, "account": account, "how": "stopped" });
                writing.say(
                    "identity.elevation.ended",
                    Source::actor(actor.clone()).taking(Some(&own(&actor))),
                    said,
                )?;
            }
            Ok(())
        });
        wrote.await?;
        Ok(())
    }

    /// Writes down what was done under the elevation `id`: a change each
    /// time, a read the first time its address is read; with the project
    /// its path named, where it named one, which the record is listed by.
    pub async fn did(
        &self,
        id: &str,
        (method, path, route): (&str, &str, &str),
        project: Option<&str>,
        status: u16,
    ) -> Result<()> {
        let (id, method, path, route, now) =
            (id.to_string(), method.to_string(), path.to_string(), route.to_string(), self.journal.now_ms());
        let project = project.map(str::to_string);
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let kept = transaction.execute(
                "INSERT OR IGNORE INTO elevated_did (elevation, at, method, path, status, project) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id, now, method, path, status, project],
            )?;
            // A change made elevated is said, with who made it, in the
            // write that keeps it: every dangerous act is one.
            let account: Option<String> = journal::optional(transaction.query_row(
                "SELECT account FROM elevations WHERE id = ?1",
                [&id],
                |row| row.get(0),
            ))?;
            if let Some(account) = account.filter(|_| kept > 0 && method != "GET") {
                // The route as it is written, and not the address: what is said is
                // heard by whoever manages the factory, and an address names
                // things (a kept channel) they may not read.
                let said = json!({ "elevation": id, "account": account, "method": method, "route": route, "status": status });
                writing.say("identity.elevation.did", Source::actor(format!("user:{account}")), said)?;
            }
            Ok(())
        });
        wrote.await?;
        Ok(())
    }

    /// The record, newest first: everybody's for whoever manages the
    /// factory, else one's own; each with what was done in it.
    pub async fn record(&self, by: &Principal, everybody: bool, limit: usize) -> Result<Vec<Kept>> {
        if by.kind != PrincipalKind::User || by.key.is_some() {
            return Err(Error::denied(
                "the record of elevated access is read by a person, signed in, and never with a key",
            ));
        }
        if everybody {
            by.require("admin")?;
        }
        let whose = (!everybody).then(|| by.id.clone());
        let limit = limit.clamp(1, 500) as i64;
        let kept = self
            .journal
            .db()
            .call(move |c| {
                let mut statement = c.prepare(
                    "SELECT e.id, e.account, coalesce(a.name, ''), e.session, e.proved, e.why, e.began, e.until, e.ended, e.how
                     FROM elevations e LEFT JOIN accounts a ON a.id = e.account
                     WHERE ?1 IS NULL OR e.account = ?1 ORDER BY e.began DESC LIMIT ?2",
                )?;
                let rows = statement.query_map(params![whose, limit], |row| {
                    Ok(Kept {
                        id: row.get(0)?,
                        account: row.get(1)?,
                        name: row.get(2)?,
                        session: row.get(3)?,
                        proved: row.get(4)?,
                        why: row.get(5)?,
                        began: row.get(6)?,
                        until: row.get(7)?,
                        ended: row.get(8)?,
                        how: row.get(9)?,
                        did: Vec::new(),
                    })
                })?;
                let mut kept: Vec<Kept> = rows.collect::<rusqlite::Result<_>>()?;
                let mut did = c.prepare(
                    "SELECT at, method, path, status, project FROM elevated_did WHERE elevation = ?1 ORDER BY at, rowid",
                )?;
                for one in &mut kept {
                    let rows = did.query_map([&one.id], |row| {
                        Ok(json!({
                            "at": row.get::<_, i64>(0)?, "method": row.get::<_, String>(1)?,
                            "path": row.get::<_, String>(2)?, "status": row.get::<_, i64>(3)?,
                            "project": row.get::<_, Option<String>>(4)?,
                        }))
                    })?;
                    one.did = rows.collect::<rusqlite::Result<_>>()?;
                }
                Ok(kept)
            })
            .await?;
        Ok(kept)
    }

    /// The session `token`'s elevation now, as it is answered: nothing
    /// where it is not elevated.
    pub async fn elevation(&self, token: &str) -> Result<Option<Elevation>> {
        let hash = digest(token);
        let Some((id, until)) =
            self.elevations.0.lock().expect("elevations lock").sessions.get(&hash).cloned()
        else {
            return Ok(None);
        };
        if until <= self.journal.now_ms() {
            return Ok(None);
        }
        let lookup = id.clone();
        let proved: Option<String> = self
            .journal
            .db()
            .call(move |c| {
                journal::optional(c.query_row(
                    "SELECT proved FROM elevations WHERE id = ?1",
                    [&lookup],
                    |row| row.get(0),
                ))
            })
            .await?;
        Ok(Some(Elevation { id, until, proved: proved.unwrap_or_default() }))
    }
}

/// Refuses an account that is not the owner's: the data folder proves the
/// owner, and nobody else.
fn owner_only(account: &Account) -> Result<()> {
    match account.role == "owner" {
        true => Ok(()),
        false => Err(Error::denied(format!(
            "proving the data folder confirms the factory's owner, and {} is not: confirm with your password",
            account.name
        ))),
    }
}

/// What the owner's role holds only while elevated: the whole area.
pub(crate) fn owners() -> String {
    ELEVATED.to_string()
}
