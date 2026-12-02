//! What a channel's agents are held to, as settings a person changes
//! while the daemon runs: how many turns the messages of its agents, and
//! apart from them of its bots, may start in an hour before they wait for
//! a person (`turns_an_hour`), and how many of its messages an agent is
//! shown with a new one (`shown`).
//!
//! **Where each is said.** A channel says its own in its row (the
//! columns of the same names); where it says nothing, the factory's usual
//! is what holds, kept in the factory's journal (`kv`, `talk/limits`);
//! where that says nothing either, what ships ([`TURNS_AN_HOUR`],
//! [`SHOWN`]). Each is read as a message is heard, so a change holds from
//! the next message on, for every channel it reaches.
//!
//! **Who changes them.** A channel's, whoever manages it (the channel's
//! details' rule, [`crate::managed::may_manage`]); the factory's usual,
//! whoever manages the factory (`admin`). Each change and what is said of
//! it (`channel.limits`) are one write. A value said as `null` is the
//! usual again; one not said is left as it is.

use journal::optional;
use kernel::{Error, Principal, Result, Source};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::channels::Channels;
use crate::kept::Reader;
use crate::managed::may_manage;

/// Turns a channel's agents may start by their own messages within an
/// hour, and its bots by theirs, each counted apart, where nothing says.
pub const TURNS_AN_HOUR: i64 = 30;

/// Earlier messages of a channel an agent is shown with a new one, where
/// nothing says.
pub const SHOWN: i64 = 12;

/// The least and the most each may be said to be: turns from none, and
/// messages from one, which are read no more than so many at a time.
pub const TURNS_RANGE: (i64, i64) = (0, 10_000);
pub const SHOWN_RANGE: (i64, i64) = (1, 500);

/// Where the factory's usual is kept.
const KEPT: (&str, &str) = ("talk", "limits");

/// What is said of each, where it is said.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turns_an_hour: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<i64>,
}

/// What holds for a channel: its own, the factory's usual, and what
/// comes of the two.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Held {
    pub own: Limits,
    pub usual: Limits,
    pub turns_an_hour: i64,
    pub shown: i64,
}

impl Limits {
    /// `self` changed by what `said` says: each named with a whole number
    /// within its range ([`TURNS_RANGE`], [`SHOWN_RANGE`]) is that, named
    /// with `null` is said no more, and one not named is as it was.
    /// Anything else is refused in a sentence.
    pub fn changed(&self, said: &Value) -> Result<Limits> {
        let Some(said) = said.as_object() else {
            return Err(Error::invalid("say `turns_an_hour`, `shown` or both, each a whole number or null"));
        };
        if let Some(other) = said.keys().find(|key| !["turns_an_hour", "shown"].contains(&key.as_str())) {
            return Err(Error::invalid(format!(
                "a channel's limits are `turns_an_hour` and `shown`, and `{other}` is neither"
            )));
        }
        let mut now = self.clone();
        let each =
            [("turns_an_hour", &mut now.turns_an_hour, TURNS_RANGE), ("shown", &mut now.shown, SHOWN_RANGE)];
        for (name, slot, (least, most)) in each {
            match said.get(name) {
                None => {}
                Some(Value::Null) => *slot = None,
                Some(value) => match value.as_i64().filter(|n| (least..=most).contains(n)) {
                    Some(n) => *slot = Some(n),
                    None => {
                        return Err(Error::invalid(format!(
                            "`{name}` is a whole number from {least} to {most}, or null for the usual, and is {value}"
                        )));
                    }
                },
            }
        }
        Ok(now)
    }

    fn held(own: Limits, usual: Limits) -> Held {
        let turns_an_hour = own.turns_an_hour.or(usual.turns_an_hour).unwrap_or(TURNS_AN_HOUR);
        let shown = own.shown.or(usual.shown).unwrap_or(SHOWN);
        Held { own, usual, turns_an_hour, shown }
    }
}

impl Channels {
    /// The factory's usual, where it says one.
    pub async fn usual_limits(&self) -> Limits {
        let kept = self.journal.kv_get(KEPT.0, KEPT.1).await.ok().flatten();
        kept.and_then(|kept| serde_json::from_value(kept).ok()).unwrap_or_default()
    }

    /// What holds for the channel whose id is `channel`, as its agents are
    /// asked: no reader, since nothing of it is shown to anybody.
    pub async fn limits_of(&self, channel: &str) -> Held {
        let id = channel.to_string();
        let own = self
            .journal
            .db()
            .call(move |connection| {
                optional(connection.query_row(
                    "SELECT turns_an_hour, shown FROM channels WHERE id = ?1",
                    [&id],
                    |row| Ok(Limits { turns_an_hour: row.get(0)?, shown: row.get(1)? }),
                ))
            })
            .await
            .ok()
            .flatten()
            .unwrap_or_default();
        Limits::held(own, self.usual_limits().await)
    }

    /// What holds for the channel `reader` is leave to read.
    pub async fn limits(&self, reader: &Reader, channel: &str) -> Result<Held> {
        let found = self.get(reader, channel).await?;
        Ok(self.limits_of(&found.id).await)
    }

    /// Changes what the channel `reader` is leave to write in says of its
    /// own limits, as `said` says, as `by`, who manages it; what holds then.
    pub async fn limit(&self, reader: &Reader, channel: &str, said: &Value, by: &Principal) -> Result<Held> {
        reader.writing()?;
        let found = self.get(reader, channel).await?;
        may_manage(&found, by)?;
        let now = self.limits_of(&found.id).await.own.changed(said)?;
        let (row, by_now) = (found.clone(), by.clone());
        let kept = now.clone();
        self.journal
            .write(move |writing| {
                writing.transaction().execute(
                    "UPDATE channels SET turns_an_hour = ?2, shown = ?3 WHERE id = ?1",
                    rusqlite::params![row.id, kept.turns_an_hour, kept.shown],
                )?;
                let source = Source::actor(by_now.actor()).taking(row.takes(&[]).as_deref());
                let mut data = said_of(&kept, &by_now);
                data["channel"] = json!(row.id);
                data["name"] = json!(row.name);
                writing.say_here("channel.limits", source, data)?;
                Ok(())
            })
            .await?;
        Ok(self.limits_of(&found.id).await)
    }

    /// Changes the factory's usual, as `said` says, as `by`, who manages
    /// the factory; what it says then.
    pub async fn limit_usual(&self, said: &Value, by: &Principal) -> Result<Limits> {
        by.require(crate::managed::ADMIN)?;
        let now = self.usual_limits().await.changed(said)?;
        let (kept, by_now) = (now.clone(), by.clone());
        self.journal
            .write(move |writing| {
                writing.transaction().execute(
                    "INSERT INTO kv (namespace, key, value) VALUES (?1, ?2, ?3)
                     ON CONFLICT (namespace, key) DO UPDATE SET value = excluded.value",
                    rusqlite::params![KEPT.0, KEPT.1, json!(kept).to_string()],
                )?;
                writing.say_here("channel.limits", Source::actor(by_now.actor()), said_of(&kept, &by_now))?;
                Ok(())
            })
            .await?;
        Ok(now)
    }
}

/// What is said of a change: what is said now, and who said it.
fn said_of(now: &Limits, by: &Principal) -> Value {
    let mut data = json!({ "by": by.actor(), "by_name": by.name });
    if let Some(turns) = now.turns_an_hour {
        data["turns_an_hour"] = json!(turns);
    }
    if let Some(shown) = now.shown {
        data["shown"] = json!(shown);
    }
    data
}
