//! Grants (decision 0029): a person's leave to an agent to post words in one
//! channel, addressed to one member of it, for them, for as long as they say.
//!
//! **A grant** is a row of `grants`, the factory's own and never a
//! project's: who gave it (`giver`, `user:<id>`, with the name they had),
//! to which agent (by its name), in which channel (by its id), addressed
//! to whom (`naming`, the word after the `@`), why, and how it ends: at a
//! time (`until`, none for never), after a number of uses (`uses`), when a
//! card or a record reaches a value (`ends_when`), or withdrawn by its
//! giver or by whoever manages the factory. How it ends is worked out where
//! it is read, and latched once in `ended`, with why: nothing ended is live
//! again. Nothing here caps how long one lasts: its giver says.
//!
//! **A use** is a row of `grant_uses`: one request the message route let
//! through under the grant, counted as it is let through and before the
//! message is written (`begun`, then once `made`, `failed` or `stopped`),
//! or one refused under it, written and not counted (`refused`). A use
//! counted is never given back, since its message may have been made; a
//! daemon that stops with one begun closes it as `stopped` as it starts.
//!
//! **The voucher** ([`Voucher`]) is what the layer that read a request's
//! `x-grant` hands the message route: its own type, put on the request
//! beside who is asking and never on them, so nothing that clones, keeps or
//! serializes a principal can carry it on.
//!
//! **Who hears.** Each change is one write with its event (`grant.given`,
//! `.withdrawn`, `.ended`, `.used`), heard by the giver, the agent and
//! whoever holds `admin` (`kernel::principal::own_by`). Reading a grant is
//! the same three's.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use journal::{Journal, optional};
use kernel::principal::own_by;
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use rusqlite::params;
use serde::Serialize;
use serde_json::{Value, json};

pub(crate) const SCHEMA: &[&str] = &["
    CREATE TABLE grants (
        id TEXT PRIMARY KEY,
        giver TEXT NOT NULL,
        giver_name TEXT NOT NULL,
        agent TEXT NOT NULL,
        channel TEXT NOT NULL,
        channel_name TEXT NOT NULL,
        naming TEXT NOT NULL,
        why TEXT NOT NULL DEFAULT '',
        given INTEGER NOT NULL,
        until INTEGER,
        uses INTEGER,
        used INTEGER NOT NULL DEFAULT 0,
        ends_when TEXT,
        withdrawn INTEGER,
        withdrawn_by TEXT,
        ended INTEGER,
        ended_why TEXT
    );
    CREATE INDEX grants_agent ON grants(agent);
    CREATE INDEX grants_giver ON grants(giver);
    CREATE TABLE grant_uses (
        id TEXT PRIMARY KEY,
        grant_id TEXT NOT NULL,
        at INTEGER NOT NULL,
        status TEXT NOT NULL,
        message TEXT,
        why TEXT
    );
    CREATE INDEX grant_uses_grant ON grant_uses(grant_id, at);
"];

/// The header a request names the grant it is made under in: read by the layer in front of every route alone.
pub const HEADER: &str = "x-grant";
/// How many days a grant lasts where its giver says nothing, unless the
/// factory says otherwise (`grants.usual_days` in the journal's `kv`).
pub const USUAL_DAYS: i64 = 7;
/// Where the factory's own usual length is kept.
pub const USUAL: (&str, &str) = ("grants", "usual_days");
/// What hearing what is said of a grant takes beside being one of its three
/// (its giver, its agent, whoever holds `admin`), which each event takes:
/// nothing, since an agent with no scope at all is still told of its own.
pub const HEARS: &str = behaviour::events::ANYONE;
const DAY_MS: i64 = 24 * 60 * 60 * 1000;
const GRANT: &str = "id, giver, giver_name, agent, channel, channel_name, naming, why, given, until, uses, used, \
                     ends_when, withdrawn, withdrawn_by, ended, ended_why";

/// One grant, as it is kept.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Grant {
    pub id: String,
    /// `user:<id>`: who gave it.
    pub giver: String,
    pub giver_name: String,
    /// The agent it was given to, by its name.
    pub agent: String,
    /// The channel it is for, by its id, and what it was called then.
    pub channel: String,
    pub channel_name: String,
    /// Whom a message under it addresses: the word after the `@`.
    pub naming: String,
    pub why: String,
    pub given: i64,
    /// When it ends by itself; never, where there is none.
    pub until: Option<i64>,
    /// How many uses it holds; any number, where there is none.
    pub uses: Option<i64>,
    /// How many it has had.
    pub used: i64,
    /// A card or a record and a field's value that ends it once reached:
    /// `{ "record", "field", "value" }`.
    pub ends_when: Option<Value>,
    pub withdrawn: Option<i64>,
    pub withdrawn_by: Option<String>,
    pub ended: Option<i64>,
    /// Why it ended: `its date`, `its uses`, `its condition`, `withdrawn`, or what went.
    pub ended_why: Option<String>,
}

impl Grant {
    /// Whether it may still be used: neither withdrawn nor ended.
    pub fn live(&self) -> bool {
        self.withdrawn.is_none() && self.ended.is_none()
    }

    /// Why it ends at `now` by what it says of itself (its date, its uses),
    /// where it is live and does: what is worked out of anything else (its
    /// condition, its giver, its agent, its channel gone) is asked above.
    pub fn due(&self, now: i64) -> Option<&'static str> {
        if !self.live() {
            return None;
        }
        if self.until.is_some_and(|until| now >= until) {
            return Some("its date");
        }
        if self.uses.is_some_and(|uses| self.used >= uses) {
            return Some("its uses");
        }
        None
    }

    /// The agent as an actor.
    pub fn agent_actor(&self) -> String {
        format!("agent:{}", self.agent)
    }

    /// Whether `by` may read it: its giver, its agent, or whoever manages the factory.
    pub fn readable_by(&self, by: &Principal) -> bool {
        let actor = by.actor();
        actor == self.giver || actor == self.agent_actor() || by.can("admin")
    }

    /// What its events take: its giver and its agent, and whoever holds `admin`.
    fn takes(&self) -> String {
        own_by(&[&self.giver, &self.agent_actor()], Some("admin"))
    }

    /// What is said of it in its events.
    fn said(&self) -> Value {
        json!({
            "grant": self.id, "giver": self.giver, "giver_name": self.giver_name, "agent": self.agent,
            "channel": self.channel, "channel_name": self.channel_name, "naming": self.naming,
        })
    }
}

/// One use of a grant, or one refused under it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Use {
    pub id: String,
    pub at: i64,
    /// `begun`, `made`, `failed`, `stopped` (each counted), or `refused` (not).
    pub status: String,
    /// The message it made.
    pub message: Option<String>,
    /// Why it was refused, or failed.
    pub why: Option<String>,
}

/// What a grant is given with: everything but who gives it.
#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub agent: String,
    pub channel: String,
    pub channel_name: String,
    pub naming: String,
    pub why: String,
    /// How long it lasts from when it is given, in milliseconds; for ever, where there is none.
    pub lasts: Option<i64>,
    pub uses: Option<i64>,
    pub ends_when: Option<Value>,
}

/// What the layer that read a request's `x-grant` found, handed to the
/// message route and read nowhere else: the grant, its giver, the channel
/// it is for and whom it addresses. Never part of a principal.
#[derive(Clone, Debug)]
pub struct Voucher {
    pub grant: String,
    /// `user:<id>`.
    pub giver: String,
    pub giver_name: String,
    pub channel: String,
    pub naming: String,
}

impl Voucher {
    pub fn of(grant: &Grant) -> Voucher {
        Voucher {
            grant: grant.id.clone(),
            giver: grant.giver.clone(),
            giver_name: grant.giver_name.clone(),
            channel: grant.channel.clone(),
            naming: grant.naming.clone(),
        }
    }
}

/// The grants of a factory, and the one request at a time each is used by.
#[derive(Clone)]
pub struct Grants {
    journal: Journal,
    busy: Arc<Mutex<HashSet<String>>>,
}

/// One request's hold on a grant: let go of as it is dropped.
pub struct Busy {
    grant: String,
    busy: Arc<Mutex<HashSet<String>>>,
}

impl Drop for Busy {
    fn drop(&mut self) {
        self.busy.lock().expect("grants lock").remove(&self.grant);
    }
}

fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<Grant> {
    let ends_when: Option<String> = row.get(12)?;
    Ok(Grant {
        id: row.get(0)?,
        giver: row.get(1)?,
        giver_name: row.get(2)?,
        agent: row.get(3)?,
        channel: row.get(4)?,
        channel_name: row.get(5)?,
        naming: row.get(6)?,
        why: row.get(7)?,
        given: row.get(8)?,
        until: row.get(9)?,
        uses: row.get(10)?,
        used: row.get(11)?,
        ends_when: ends_when.and_then(|text| serde_json::from_str(&text).ok()),
        withdrawn: row.get(13)?,
        withdrawn_by: row.get(14)?,
        ended: row.get(15)?,
        ended_why: row.get(16)?,
    })
}

fn one(connection: &rusqlite::Connection, id: &str) -> rusqlite::Result<Option<Grant>> {
    optional(connection.query_row(&format!("SELECT {GRANT} FROM grants WHERE id = ?1"), [id], read))
}

fn no_grant(id: &str) -> Error {
    Error::not_found(format!("there is no grant `{id}` of yours: the list of grants says which there are"))
}

/// The refusal of giving a grant as anybody but a person in their own session.
pub fn not_given_by(by: &Principal) -> Option<Error> {
    let why = match (&by.kind, &by.key) {
        (PrincipalKind::User, None) => return None,
        (PrincipalKind::User, Some(_)) => "with a key",
        (PrincipalKind::Agent, _) => "by an agent",
        _ => "by anything but a person",
    };
    Some(Error::denied(format!(
        "a grant is given by a person signed in themselves, never {why}: give it in the client or from your own \
         terminal"
    )))
}

impl Grants {
    pub async fn open(journal: Journal) -> Result<Grants> {
        journal.db().migrate("grants", SCHEMA).await?;
        let grants = Grants { journal, busy: Arc::default() };
        // What a daemon before left begun was counted, and its message may have been made.
        grants.close_left().await?;
        Ok(grants)
    }

    /// How many days a grant lasts where its giver says nothing: the
    /// factory's own, or [`USUAL_DAYS`]. None: it never ends unless said.
    pub async fn usual_days(&self) -> Result<Option<i64>> {
        // Kept as a number of days, nought for never.
        let kept = self.journal.kv_get(USUAL.0, USUAL.1).await?;
        Ok(match kept.and_then(|days| days.as_i64()) {
            Some(0) => None,
            Some(days) => Some(days),
            None => Some(USUAL_DAYS),
        })
    }

    /// Says how many days a grant lasts where its giver says nothing; none, never.
    pub async fn set_usual_days(&self, days: Option<i64>, by: &Principal) -> Result<Option<i64>> {
        by.require("admin")?;
        if days.is_some_and(|days| days < 1) {
            return Err(Error::invalid(
                "a grant's usual length is a number of days, one or more, or none for never",
            ));
        }
        self.journal.kv_set(USUAL.0, USUAL.1, &json!(days.unwrap_or(0))).await?;
        Ok(days)
    }

    /// How long a grant lasts, in milliseconds from when it is given, where
    /// its giver says `days` (none: the usual) or that it never ends
    /// (`forever`, and none is the answer).
    pub async fn lasts(&self, days: Option<i64>, forever: bool) -> Result<Option<i64>> {
        if forever {
            return Ok(None);
        }
        let days = match days {
            Some(days) if days < 1 => {
                return Err(Error::invalid("a grant lasts one day or more, or for ever with `forever`"));
            }
            Some(days) => Some(days),
            None => self.usual_days().await?,
        };
        Ok(days.map(|days| days.saturating_mul(DAY_MS)))
    }

    /// Gives a grant as `by`, who is a person in their own session; what
    /// else it takes (that they may write in the channel, that the agent and
    /// the member are there) is asked above, where those are known.
    pub async fn give(&self, by: &Principal, asked: Asked) -> Result<Grant> {
        if let Some(refused) = not_given_by(by) {
            return Err(refused);
        }
        if asked.uses.is_some_and(|uses| uses < 1) {
            return Err(Error::invalid("a grant holds one use or more, or any number where none is said"));
        }
        let given = self.journal.now_ms();
        let grant = Grant {
            id: self.journal.new_id("grt"),
            giver: by.actor(),
            giver_name: by.name.clone(),
            agent: asked.agent,
            channel: asked.channel,
            channel_name: asked.channel_name,
            naming: asked.naming,
            why: asked.why,
            given,
            until: asked.lasts.map(|lasts| given.saturating_add(lasts)),
            uses: asked.uses,
            used: 0,
            ends_when: asked.ends_when,
            withdrawn: None,
            withdrawn_by: None,
            ended: None,
            ended_why: None,
        };
        let made = grant.clone();
        self.journal
            .write(move |writing| {
                writing.transaction().execute(
                    &format!(
                        "INSERT INTO grants ({GRANT}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 0, ?12, \
                         NULL, NULL, NULL, NULL)"
                    ),
                    params![
                        made.id,
                        made.giver,
                        made.giver_name,
                        made.agent,
                        made.channel,
                        made.channel_name,
                        made.naming,
                        made.why,
                        made.given,
                        made.until,
                        made.uses,
                        made.ends_when.as_ref().map(Value::to_string),
                    ],
                )?;
                let mut data = made.said();
                data["why"] = json!(made.why);
                // Each said only where it is: none is never, any number, no condition.
                for (key, value) in
                    [("until", json!(made.until)), ("uses", json!(made.uses)), ("ends_when", json!(made.ends_when))]
                {
                    if !value.is_null() {
                        data[key] = value;
                    }
                }
                writing.say("grant.given", Source::actor(&made.giver).taking(Some(&made.takes())), data)?;
                Ok(())
            })
            .await?;
        Ok(grant)
    }

    /// A grant by its id, as it is kept, for whoever may read it.
    pub async fn get(&self, id: &str, by: &Principal) -> Result<Grant> {
        let found = self.find(id).await?;
        match found.readable_by(by) {
            true => Ok(found),
            false => Err(no_grant(id)),
        }
    }

    /// A grant by its id, whoever asks: for what reads it on its own behalf.
    pub async fn find(&self, id: &str) -> Result<Grant> {
        let lookup = id.to_string();
        let found = self.journal.db().call(move |connection| one(connection, &lookup)).await?;
        found.ok_or_else(|| no_grant(id))
    }

    /// The grants `by` may read, newest first: those they gave and those
    /// given to them, or every one for whoever manages the factory.
    pub async fn list(&self, by: &Principal) -> Result<Vec<Grant>> {
        let all: Vec<Grant> = self
            .journal
            .db()
            .call(|connection| {
                let mut statement = connection
                    .prepare(&format!("SELECT {GRANT} FROM grants ORDER BY given DESC, id DESC"))?;
                let rows = statement.query_map([], read)?;
                rows.collect()
            })
            .await?;
        Ok(all.into_iter().filter(|grant| grant.readable_by(by)).collect())
    }

    /// Withdraws a grant, as its giver or whoever manages the factory: the
    /// next request under it is refused. One withdrawn or ended already is
    /// as it was.
    pub async fn withdraw(&self, id: &str, by: &Principal) -> Result<Grant> {
        let found = self.get(id, by).await?;
        if found.giver != by.actor() {
            by.require("admin").map_err(|_| {
                Error::denied(format!(
                    "{} may not withdraw this grant: its giver does, or whoever manages the factory",
                    by.name
                ))
            })?;
        }
        if !found.live() {
            return Ok(found);
        }
        let (id, actor, now) = (id.to_string(), by.actor(), self.journal.now_ms());
        let wrote = self.journal.write(move |writing| {
            let changed = writing.transaction().execute(
                "UPDATE grants SET withdrawn = ?2, withdrawn_by = ?3
                 WHERE id = ?1 AND withdrawn IS NULL AND ended IS NULL",
                params![id, now, actor],
            )?;
            let grant = one(writing.transaction(), &id)?.expect("a grant read in this write");
            if changed == 1 {
                let mut data = grant.said();
                data["by"] = json!(actor);
                writing.say("grant.withdrawn", Source::actor(&actor).taking(Some(&grant.takes())), data)?;
            }
            Ok(grant)
        });
        Ok(wrote.await?.0)
    }

    /// Ends a grant for `why`, latched: one ended or withdrawn already is
    /// as it was. Said by the factory, which worked it out.
    pub async fn end(&self, id: &str, why: &str) -> Result<Grant> {
        let id_said = id.to_string();
        let (id, why, now) = (id.to_string(), why.to_string(), self.journal.now_ms());
        let wrote = self.journal.write(move |writing| {
            let changed = writing.transaction().execute(
                "UPDATE grants SET ended = ?2, ended_why = ?3 WHERE id = ?1 AND withdrawn IS NULL AND ended IS NULL",
                params![id, now, why],
            )?;
            let Some(grant) = one(writing.transaction(), &id)? else { return Ok(None) };
            if changed == 1 {
                let mut data = grant.said();
                data["why"] = json!(why);
                writing.say("grant.ended", Source::actor("system").taking(Some(&grant.takes())), data)?;
            }
            Ok(Some(grant))
        });
        let lookup = id_said;
        wrote.await?.0.ok_or_else(|| no_grant(&lookup))
    }

    /// The live grants that end when the card or record `record` reaches a value.
    pub async fn ending_at(&self, record: &str) -> Result<Vec<Grant>> {
        let record = record.to_string();
        self.journal
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare(&format!(
                    "SELECT {GRANT} FROM grants WHERE ended IS NULL AND withdrawn IS NULL AND ends_when IS NOT NULL \
                     AND json_extract(ends_when, '$.record') = ?1"
                ))?;
                let rows = statement.query_map([record], read)?;
                rows.collect()
            })
            .await
    }

    /// Every card or record a live grant ends at once it reaches a value.
    pub async fn ending_at_any(&self) -> Result<Vec<String>> {
        self.journal
            .db()
            .call(|connection| {
                let mut statement = connection.prepare(
                    "SELECT DISTINCT json_extract(ends_when, '$.record') FROM grants \
                     WHERE ended IS NULL AND withdrawn IS NULL AND ends_when IS NOT NULL",
                )?;
                let rows = statement.query_map([], |row| row.get::<_, Option<String>>(0))?;
                rows.filter_map(|row| row.transpose()).collect()
            })
            .await
    }

    /// Holds `grant` for one request, where no other request holds it.
    pub fn hold(&self, grant: &str) -> Option<Busy> {
        let mut busy = self.busy.lock().expect("grants lock");
        busy.insert(grant.to_string()).then(|| Busy { grant: grant.to_string(), busy: self.busy.clone() })
    }

    /// Counts a use of `grant`, before its message is written, in one write
    /// with what is said of it: refused where the grant is no longer live, or
    /// has had its uses. The use's id.
    pub async fn begin_use(&self, grant: &str) -> Result<String> {
        let (grant, id, now) = (grant.to_string(), self.journal.new_id("gru"), self.journal.now_ms());
        let wrote = self.journal.write(move |writing| {
            let Some(found) = one(writing.transaction(), &grant)? else { return Ok(Err(no_grant(&grant))) };
            if !found.live() || found.due(now).is_some() {
                return Ok(Err(Error::denied(format!("the grant `{grant}` has ended, and is used no more"))));
            }
            writing.transaction().execute("UPDATE grants SET used = used + 1 WHERE id = ?1", [&grant])?;
            writing.transaction().execute(
                "INSERT INTO grant_uses (id, grant_id, at, status) VALUES (?1, ?2, ?3, 'begun')",
                params![id, grant, now],
            )?;
            let mut data = found.said();
            data["use"] = json!(id);
            data["used"] = json!(found.used + 1);
            writing.say(
                "grant.used",
                Source::actor(found.agent_actor()).taking(Some(&found.takes())),
                data,
            )?;
            Ok(Ok(id))
        });
        wrote.await?.0
    }

    /// Closes a use counted: `made` with its message, or `failed` with why.
    pub async fn close_use(
        &self,
        id: &str,
        status: &str,
        message: Option<&str>,
        why: Option<&str>,
    ) -> Result<()> {
        let (id, status) = (id.to_string(), status.to_string());
        let (message, why) = (message.map(str::to_string), why.map(str::to_string));
        self.journal
            .db()
            .call(move |connection| {
                connection.execute(
                    "UPDATE grant_uses SET status = ?2, message = ?3, why = ?4 WHERE id = ?1 AND status = 'begun'",
                    params![id, status, message, why],
                )?;
                Ok(())
            })
            .await
    }

    /// Writes down a request refused under `grant`, not counted.
    pub async fn refused(&self, grant: &str, why: &str) -> Result<()> {
        let (grant, why) = (grant.to_string(), why.to_string());
        let (id, now) = (self.journal.new_id("gru"), self.journal.now_ms());
        self.journal
            .db()
            .call(move |connection| {
                connection.execute(
                    "INSERT INTO grant_uses (id, grant_id, at, status, why) VALUES (?1, ?2, ?3, 'refused', ?4)",
                    params![id, grant, now, why],
                )?;
                Ok(())
            })
            .await
    }

    /// The uses of a grant, and those refused under it, newest first.
    pub async fn uses(&self, grant: &str) -> Result<Vec<Use>> {
        let grant = grant.to_string();
        self.journal
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare(
                    "SELECT id, at, status, message, why FROM grant_uses WHERE grant_id = ?1 ORDER BY at DESC, id DESC",
                )?;
                let rows = statement.query_map([grant], |row| {
                    Ok(Use {
                        id: row.get(0)?,
                        at: row.get(1)?,
                        status: row.get(2)?,
                        message: row.get(3)?,
                        why: row.get(4)?,
                    })
                })?;
                rows.collect()
            })
            .await
    }

    /// As the daemon starts: every use a daemon before left begun is
    /// closed as `stopped`, still counted, since its message may have been
    /// made. How many there were.
    pub async fn close_left(&self) -> Result<usize> {
        self.journal
            .db()
            .call(|connection| {
                connection.execute(
                    "UPDATE grant_uses SET status = 'stopped', why = 'the factory stopped' WHERE status = 'begun'",
                    [],
                )
            })
            .await
    }
}
