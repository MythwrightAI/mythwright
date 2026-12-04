//! What a conductor's message offers to begin, and taking it.
//!
//! Only a conductor's message carries offers: `conductor.say` takes them,
//! from its settings (`settings/std/conductor.toml`), and `channel.post`
//! does not. Each is a button that applies a blueprint as whoever presses
//! it, through the same door as `mw apply` (a person's own apply, never a
//! process's), and what it begins is said before it is. Pressed again by
//! the same person, it finds what the first press began by its key, and
//! begins nothing more; one that failed or was stopped is begun anew.

use conductor::{Engine, InstanceFilter, InstanceInfo, InstanceStatus};
use kernel::{Error, Principal, Result, Source};
use serde_json::{Map, Value, json};

use crate::Conducting;
use crate::answer::named;

/// What an offer's `with` may say for whoever takes it, the channel it
/// was offered in, and the message, each filled as it is taken.
pub const TAKER: &str = "{taker}";
pub const CHANNEL: &str = "{channel}";
pub const MESSAGE: &str = "{message}";

/// One offer of a message, as whoever asks may take it.
#[derive(Clone, Debug)]
pub struct Offer {
    pub message: String,
    pub channel: String,
    pub key: String,
    pub title: String,
    pub says: String,
    pub blueprint: String,
    pub with: Map<String, Value>,
    /// What of `with` a person is told it begins with: what is not filled
    /// in for them (where it was offered, and who they are).
    pub said: Map<String, Value>,
    /// What the process it begins for whoever asks is applied under, and
    /// found by when they press again.
    pub process: String,
}

/// What `offers` says, held to what an offer is: each a table with a
/// `key`, a `title` and the `blueprint` it begins, and what it `says` and
/// is applied `with`, keys apart. Nothing is an empty list.
pub fn checked(offers: &Value) -> Result<Value> {
    let all = match offers {
        Value::Null => return Ok(json!([])),
        Value::Array(all) => all,
        _ => return Err(Error::invalid("`offers` is a list, each `{ key, title, says, blueprint, with }`")),
    };
    let mut keys: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for one in all {
        let text = |name: &str| one.get(name).and_then(Value::as_str).unwrap_or_default().trim().to_string();
        let (key, title, blueprint) = (text("key"), text("title"), text("blueprint"));
        if key.is_empty() || title.is_empty() || blueprint.is_empty() {
            return Err(Error::invalid(format!(
                "each offer has a `key`, a `title` and the `blueprint` it begins: {one}"
            )));
        }
        let with = match one.get("with") {
            None | Some(Value::Null) => json!({}),
            Some(Value::Object(with)) => Value::Object(with.clone()),
            Some(_) => return Err(Error::invalid(format!("an offer's `with` is a table: {one}"))),
        };
        if keys.contains(&one["key"].as_str().unwrap_or_default().trim()) {
            return Err(Error::invalid(format!("two offers are called `{key}`; each has a key of its own")));
        }
        keys.push(one["key"].as_str().unwrap_or_default().trim());
        out.push(
            json!({ "key": key, "title": title, "says": text("says"), "blueprint": blueprint, "with": with }),
        );
    }
    Ok(Value::Array(out))
}

impl Offer {
    /// What it begins, in a sentence, as the button and `mw offer show`
    /// say it before it is taken.
    pub fn begins(&self) -> String {
        let with: Vec<String> = self
            .said
            .iter()
            .map(|(name, value)| match value {
                Value::Array(items) => {
                    let items: Vec<String> = items
                        .iter()
                        .map(|item| item.as_str().map_or(item.to_string(), str::to_string))
                        .collect();
                    format!("{name}: {}", items.join(", "))
                }
                Value::String(text) => format!("{name}: {text}"),
                other => format!("{name}: {other}"),
            })
            .collect();
        match with.is_empty() {
            true => format!("Starts {} as you.", self.blueprint),
            false => format!("Starts {} as you, with {}.", self.blueprint, with.join("; ")),
        }
    }

    /// What is said of it: its words, what it begins, and what it began
    /// already for whoever asks, where it did.
    pub fn shown(&self, begun: Option<&InstanceInfo>) -> Value {
        json!({
            "message": self.message, "key": self.key, "title": self.title, "says": self.says,
            "blueprint": self.blueprint, "with": self.with, "begins": self.begins(),
            "process": begun.map(|one| json!({ "id": one.id, "status": one.status, "key": one.key })),
        })
    }

    /// What it began already for whoever asks, by its key: live, or over
    /// and done. One that failed or was stopped is no reason not to begin
    /// it again.
    pub async fn begun(&self, engine: &Engine) -> Result<Option<InstanceInfo>> {
        let filter = InstanceFilter {
            roots_only: true,
            behaviour: Some(named(&self.blueprint).to_string()),
            limit: 100_000,
            ..InstanceFilter::default()
        };
        let mine = engine.instances(filter).await?.into_iter().filter(|one| one.key == self.process);
        let newest = mine.max_by_key(|one| one.created);
        Ok(newest.filter(|one| one.status.is_live() || one.status == InstanceStatus::Done))
    }
}

impl Conducting {
    /// The offer `key` of the message `id`, as `who` may take it: refused
    /// where they may not read the channel it was said in, where it is no
    /// conductor's, or it offers no such thing.
    pub async fn offer(&self, engine: &Engine, id: &str, key: &str, who: &Principal) -> Result<Offer> {
        let offers = self.offers(engine, id, who).await?;
        let keys: Vec<String> = offers.iter().map(|one| one.key.clone()).collect();
        offers.into_iter().find(|one| one.key == key).ok_or_else(|| {
            Error::not_found(match keys.is_empty() {
                true => format!("`{id}` offers nothing"),
                false => format!("`{id}` offers no `{key}`; it offers {}", keys.join(", ")),
            })
        })
    }

    /// Every offer of the message `id` (`@`: what the factory's conductor
    /// said once ever, its greeting or its note), as `who` may take it:
    /// refused where they may not read the channel it was said in, or it is
    /// no conductor's.
    pub async fn offers(&self, engine: &Engine, id: &str, who: &Principal) -> Result<Vec<Offer>> {
        let id = match kernel::place::is_factory(id) {
            true => self.said_once().await?.ok_or_else(|| {
                Error::not_found(
                    "the factory's conductor has offered nothing yet: it does as it first speaks in its own channel",
                )
            })?,
            false => id.to_string(),
        };
        let id = id.as_str();
        let reader = self.channels.may_read_message(id, who).await?;
        let message = self.channels.message(&reader, id).await?;
        let theirs = match &message.said_by {
            Some(said) if named(&said.behaviour) == behaviours::conducts::NAME => {
                engine.instance(&said.instance).await.is_ok_and(|one| one.key == behaviours::conducts::KEY)
            }
            _ => false,
        };
        if !theirs {
            return Err(Error::invalid(format!(
                "`{id}` is not a conductor's message, and only a conductor's offers anything"
            )));
        }
        let all = message.offers.as_ref().and_then(Value::as_array).cloned().unwrap_or_default();
        Ok(all.iter().map(|one| Self::offered(&message, one, who)).collect())
    }

    /// One offer of `message`, as `who` takes it: what it is applied with
    /// may name where it was offered and who takes it.
    fn offered(message: &talk::Message, one: &Value, who: &Principal) -> Offer {
        let text = |name: &str| one[name].as_str().unwrap_or_default().to_string();
        let filled = |value: &Value| match value.as_str() {
            Some(TAKER) => json!(who.actor()),
            Some(CHANNEL) => json!(message.channel),
            Some(MESSAGE) => json!(message.id),
            _ => value.clone(),
        };
        let asked = one["with"].as_object().cloned().unwrap_or_default();
        let with = asked.iter().map(|(name, value)| (name.clone(), filled(value))).collect();
        let placed = |value: &Value| [TAKER, CHANNEL, MESSAGE].contains(&value.as_str().unwrap_or_default());
        let said = asked.into_iter().filter(|(_, value)| !placed(value)).collect();
        let key = text("key");
        Offer {
            message: message.id.clone(),
            channel: message.channel.clone(),
            process: format!("offered-{key}-{}", kernel::text::slug(&who.actor())),
            key,
            title: text("title"),
            says: text("says"),
            blueprint: text("blueprint"),
            with,
            said,
        }
    }

    /// Says that `who` took `offer`, which began `process` or found it begun
    /// (`found`): to whoever may read the channel it was offered in.
    pub async fn taken(&self, offer: &Offer, who: &Principal, process: &str, found: bool) -> Result<()> {
        let data = json!({
            "message": offer.message, "channel": offer.channel, "key": offer.key, "blueprint": offer.blueprint,
            "process": process, "found": found, "by": who.actor(),
        });
        let kept = self.channels.is_kept(&offer.channel);
        let takes = kept.then(|| talk::Channels::kept_takes(&offer.channel));
        let source = Source::actor(who.actor()).taking(takes.as_deref());
        self.journal.emit(crate::events::OFFER_TAKEN, source, data).await?;
        Ok(())
    }
}
