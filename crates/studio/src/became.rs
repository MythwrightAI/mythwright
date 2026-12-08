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
use typed::changed::known_by;

use crate::collections::{Collection, Collections, Field};
use crate::identity::Identity;

impl Collections {
    /// What a record of `collection` named by `id` is called in a line of
    /// that collection's history: by its id where it is gone, or is of a
    /// table kept from some who may read this one's history; a card of
    /// another project's board, which some who read this one may not read,
    /// only as that, not even by its id, which names its project (cards
    /// 1079, 1119).
    async fn called(&self, collection: &Collection, field: &Field, id: &str) -> String {
        let board = collection.name == crate::board::BOARD && field.points_at() == Some(crate::board::BOARD);
        if board && (typed::depends::carried_elsewhere(id) || !typed::depends::ours(&collection.project, id))
        {
            return typed::depends::ELSEWHERE.to_string();
        }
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
            ("record" | "records", Some(id)) => self.called(collection, field, id).await,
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
