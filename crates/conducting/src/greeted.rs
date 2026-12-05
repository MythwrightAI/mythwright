//! The factory's conductor's own channel, `#conductor`, and what it says
//! there once ever: the greeting a new factory begins with, or the note a
//! factory from before is given, each with what it offers to begin.
//!
//! The channel is made by the daemon as the owner, as a start takes the
//! conductors up (`take_up`), kept to its members, in the product's
//! workspace, with the factory's conductor brought in by the owner's leave
//! under the turn at changing who is in anything: never by a conductor's
//! decision, since a conductor decides only its own actions. Its id is
//! kept once found, so a channel the owner calls something else is still
//! it.
//!
//! What is said once is marked in the factory's `kv` in the write that
//! says it (`talk::Place::once`): messages and that `kv` are one database,
//! so a start, a settings file changed, or a new version of the conductor
//! says neither again.

use kernel::{Principal, Result};
use serde_json::{Value, json};

use crate::Conducting;
use crate::take_up::KEPT;

/// Where the id of the factory's conductor's channel is kept.
pub const CHANNEL: &str = "channel";
/// What it is called, as a channel kept to its members is: by its title.
pub const TITLE: &str = "conductor";
/// What is said once ever: on a new factory, and on one from before.
pub const GREETING: &str = "greeting";
pub const NOTE: &str = "note";

/// The mark of what is said once, by its key, in [`KEPT`].
pub fn once_key(once: &str) -> String {
    format!("once:{once}")
}

impl Conducting {
    /// The factory's owner, as what may act now; none where it has none.
    pub(crate) async fn owner(&self) -> Result<Option<Principal>> {
        match self.identity.owner().await? {
            Some(actor) => self.identity.holder(&actor).await,
            None => Ok(None),
        }
    }

    /// Makes the factory's conductor's channel, where there is an owner to
    /// make it as, and has the factory's conductor in it: the same done
    /// twice finds what it made. The channel's id; none with no owner.
    pub async fn make_own(&self) -> Result<Option<String>> {
        let Some(owner) = self.owner().await? else { return Ok(None) };
        let kept = self.journal.kv_get(KEPT, CHANNEL).await?.and_then(|id| id.as_str().map(str::to_string));
        let found = match kept {
            Some(id) => self.channels.may_write(&id, &owner).await.ok().map(|_| id),
            None => None,
        };
        let id = match found {
            Some(id) => id,
            None => {
                let asked = talk::door::Asked {
                    name: TITLE,
                    project: None,
                    topic: "Where the factory's conductor speaks: what it offers to begin, and what of the \
                            factory failed.",
                    kept: true,
                    ..talk::door::Asked::default()
                };
                let made = self.channels.asked_in(brand::DISPLAY).ensure_as(asked, &owner).await?;
                self.journal.kv_set(KEPT, CHANNEL, &json!(made.id)).await?;
                made.id
            }
        };
        let reader = self.channels.may_write(&id, &owner).await?;
        let (actor, name) = self.channels.speaking_in(None);
        if !self.channels.get(&reader, &id).await?.members.iter().any(|one| one.actor == actor) {
            self.channels.join(&reader, &id, &actor, &name).await?;
        }
        let _ = self.own.set(id.clone());
        Ok(Some(id))
    }

    /// The message the factory's conductor said once ever with what it
    /// offers: its greeting, or its note; none before either is said.
    pub async fn said_once(&self) -> Result<Option<String>> {
        for said in [GREETING, NOTE] {
            if let Some(id) = self.journal.kv_get(KEPT, &once_key(said)).await? {
                return Ok(id.as_str().map(str::to_string));
            }
        }
        Ok(None)
    }

    /// The factory's conductor's channel, where it has one.
    pub fn own_channel(&self) -> Option<String> {
        self.own.get().cloned()
    }

    /// What the factory's conductor owes saying once ever, read by
    /// `process.owed`: the greeting on a new factory, the note on one from
    /// before, or nothing where either was said, or there is nowhere to
    /// say it.
    pub(crate) async fn greet_owed(&self) -> Result<Value> {
        // Where it says anything at all, a run taken up as the daemon starts reads this once the start has made the
        // channel and read whether the factory was new (card 953); nothing else of what it owes waits for that.
        if self.greeting.get().is_none() {
            return Ok(Value::Null);
        }
        self.taken.cancelled().await;
        if self.own_channel().is_none() {
            return Ok(Value::Null);
        }
        for said in [GREETING, NOTE] {
            if self.journal.kv_get(KEPT, &once_key(said)).await?.is_some() {
                return Ok(Value::Null);
            }
        }
        Ok(match self.born.get().map(String::as_str) {
            Some("new") => json!(GREETING),
            Some(_) => json!(NOTE),
            None => Value::Null,
        })
    }

    /// Says `body` once ever as the factory's conductor in its channel,
    /// with what it offers: `{owner}`, `{product}` and `{projects}` (each
    /// project by name) filled. What was
    /// said, by its message's id: the same message where it was said
    /// already; nothing where there is nowhere to say it.
    pub(crate) async fn say_once(
        &self,
        said_by: &talk::SaidBy,
        once: &str,
        body: &str,
        offers: &Value,
    ) -> Result<Value> {
        let key = once_key(once);
        if let Some(said) = self.journal.kv_get(KEPT, &key).await? {
            return Ok(json!({ "said": said }));
        }
        let Some(channel) = self.own_channel() else { return Ok(json!({ "said": null })) };
        // Called nothing yet, the owner is called nothing here either.
        let owner = self.owner().await?.map(|owner| owner.name).filter(|name| name != kernel::UNNAMED);
        let owner = owner.unwrap_or_else(|| "you".to_string());
        let named: Vec<String> =
            self.projects.list().await?.into_iter().map(|one| format!("`{}`", one.name)).collect();
        let projects = match named.is_empty() {
            true => "none yet".to_string(),
            false => named.join(", "),
        };
        let body = body
            .replace("{owner}", &owner)
            .replace("{product}", brand::DISPLAY)
            .replace("{projects}", &projects);
        let offers = crate::offered::checked(offers)?;
        let own =
            talk::Channels::daemon("the factory's conductor says once what it offers, in its own channel");
        let place = talk::Place {
            said_by: Some(said_by),
            offers: (!offers.as_array().is_some_and(Vec::is_empty)).then_some(&offers),
            once: Some((KEPT, &key)),
            ..talk::Place::default()
        };
        match self.channels.post_speaker(&own, &channel, &body, place).await {
            Ok(said) => Ok(json!({ "said": said.id })),
            // Said between the look and the write: it is what was said.
            Err(refused) if refused.message == talk::said::ONCE => {
                Ok(json!({ "said": self.journal.kv_get(KEPT, &key).await? }))
            }
            Err(refused) => Err(refused),
        }
    }
}
