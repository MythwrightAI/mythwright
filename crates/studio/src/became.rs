//! What a change of a record's fields changed each from, and to: carried
//! by the event of the change (`was` and `now` of `record.updated` and
//! `board.item.updated`), and said by the line of the record's history
//! (`kernel::became`), each value in the words the client shows it in.
//!
//! The event carries a field's values only where both are short (a choice,
//! a number, a day, a person, a record it names, a short line of text, a
//! list that comes to little), and only of a field whose value an event may
//! carry at all: never one kept for itself (`quiet`) or one that says what
//! giving it a value takes, as with what an event carries of its fields
//! (`crate::fieldsaid`). Anything else is said only to have changed. The
//! event carries them because the line is written when it is heard, and the
//! record may have changed again by then.

use kernel::became::{self, Change, NOW, Said, WAS, WORDED};
use kernel::{Event, Source};
use serde_json::{Map, Value, json};

use crate::collections::{Collection, Collections, Field, Record};
use crate::identity::Identity;

/// Whether an event may carry what a field holds.
fn may_carry(field: &Field) -> bool {
    !field.quiet && field.takes.is_empty() && field.takes_of.is_empty() && !field.takes_each
}

/// Puts into `said`, the data of an event of a change of `changed` of a
/// record of `collection`, what each of those fields held (`was`) and holds
/// (`holds`), of those short enough to say: nothing where none is.
pub(crate) fn carry(
    collection: &Collection,
    changed: &[String],
    was: &Map<String, Value>,
    holds: &Map<String, Value>,
    said: &mut Value,
) {
    let cells = changed.iter().filter_map(|name| {
        let field = collection.field(name).filter(|field| may_carry(field))?;
        let before = was.get(name).unwrap_or(&Value::Null);
        Some((name.as_str(), field.kind.as_str(), before, holds.get(name).unwrap_or(&Value::Null)))
    });
    if let Some((was, now)) = became::carried(cells) {
        said[WAS] = Value::Object(was);
        said[NOW] = Value::Object(now);
    }
}

/// What a record is called where it is named, as the client calls it: by
/// what the fields its table says it is called by hold, else its title,
/// else the first text it must have, else its id.
fn known_by(collection: &Collection, record: &Record) -> String {
    let text = |name: &str| {
        record
            .data
            .get(name)
            .map(|value| became::word("text", value, None))
            .filter(|words| words != "nothing")
    };
    let mut calling: Vec<&Field> = collection.fields.iter().filter(|field| field.calls.is_some()).collect();
    calling.sort_by_key(|field| field.calls);
    let called: Vec<String> = calling.iter().filter_map(|field| text(&field.name)).collect();
    if !called.is_empty() {
        return called.join(" · ");
    }
    let named = collection
        .field("title")
        .or_else(|| collection.fields.iter().find(|field| field.kind == "text" && field.required));
    named.and_then(|field| text(&field.name)).unwrap_or_else(|| record.id.clone())
}

impl Collections {
    /// What a record of `collection` named by `id` is called in a line of
    /// that collection's history: by its id where it is gone, or is of a
    /// table kept from some who may read this one's history.
    async fn called(&self, collection: &Collection, id: &str) -> String {
        match self.record(id).await {
            Ok((of, record)) if of.reads.is_none() || of.reads == collection.reads => known_by(&of, &record),
            _ => id.to_string(),
        }
    }

    /// One value of `field` in words.
    async fn worded(
        &self,
        collection: &Collection,
        field: &Field,
        value: &Value,
        identity: &Identity,
    ) -> String {
        let unsaid = field.unsaid.first().map(String::as_str);
        match (field.kind.as_str(), value.as_str().filter(|text| !text.is_empty())) {
            ("actor", Some(actor)) => crate::history::who(identity, &Source::actor(actor.to_string())).await,
            ("record" | "records", Some(id)) => self.called(collection, id).await,
            (kind, _) => became::word(kind, value, unsaid),
        }
    }

    /// What a change of `field` from `was` to `now` is in words.
    async fn change_of(
        &self,
        collection: &Collection,
        field: &Field,
        (was, now): (&Value, &Value),
        identity: &Identity,
    ) -> Said {
        if !matches!(field.kind.as_str(), "list" | "records") {
            let was = self.worded(collection, field, was, identity).await;
            let now = self.worded(collection, field, now, identity).await;
            return Said::One { was, now };
        }
        let (added, taken) = became::moved(was, now);
        let each = |items: Vec<Value>| async move {
            let mut words = Vec::new();
            for item in &items {
                words.push(self.worded(collection, field, item, identity).await);
            }
            words
        };
        let items = |value: &Value| value.as_array().cloned().unwrap_or_default();
        Said::List {
            was: each(items(was)).await,
            now: each(items(now)).await,
            added: each(added).await,
            taken: each(taken).await,
            names: field.kind == "records",
        }
    }

    /// What a sentence of the line `event` is of a record of `collection`
    /// may say of the fields it changed, in words (`kernel::became::words`):
    /// each said from and to where the event carries what it was and is,
    /// else only that it changed. Nothing where the event says no field
    /// changed.
    pub(crate) async fn became(
        &self,
        collection: &Collection,
        event: &Event,
        identity: &Identity,
    ) -> Option<Map<String, Value>> {
        let changed = event.data.get("changed")?.as_array()?;
        let carried = |key: &str| event.data.get(key).and_then(Value::as_object);
        let (was, now) = (carried(WAS), carried(NOW));
        let mut changes = Vec::new();
        for name in changed.iter().filter_map(Value::as_str) {
            let field = collection.field(name);
            // Said by the door that changed it, in its own words, where it said
            // them; said as nothing, it is said with another field's change.
            let own = event.data.get(WORDED).and_then(|worded| worded.get(name)).and_then(Value::as_str);
            // A field kept for itself is said only in the words of the door that changed it.
            let quiet = field.is_some_and(|field| field.quiet) && own.is_none();
            if name == "position" || quiet || own == Some("") {
                continue;
            }
            let values = (was.and_then(|was| was.get(name)), now.and_then(|now| now.get(name)));
            let said = match (field, values, own) {
                (_, _, Some(own)) => Said::Own(own.to_string()),
                (Some(field), (Some(was), Some(now)), None) => {
                    self.change_of(collection, field, (was, now), identity).await
                }
                _ => Said::Long,
            };
            changes.push(Change { field: name.to_string(), said });
        }
        (!changes.is_empty()).then(|| became::words(&collection.history, &event.topic, &changes))
    }
}

/// The words the door that changed `field` said its change in, where it
/// said some ([`WORDED`]): a field kept for itself is news only so.
pub(crate) fn said_by_door<'a>(data: &'a Value, field: &str) -> Option<&'a str> {
    data.get(WORDED)?.get(field)?.as_str().filter(|words| !words.is_empty())
}

/// `event` with `words` put among what it says, for its sentence to say.
pub(crate) fn saying(event: &Event, words: Map<String, Value>) -> Event {
    let mut event = event.clone();
    if let Value::Object(data) = &mut event.data {
        for (name, value) in words {
            data.insert(name, value);
        }
    } else {
        event.data = json!(words);
    }
    event
}
