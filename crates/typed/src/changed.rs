//! What an event of a record's change says of its cells, and what a record
//! is called where it is named: plain values of a table's cells.

use kernel::became::{self, NOW, WAS, WORDED};
use serde_json::{Map, Value};
use windowed::Record;

use crate::{Collection, Field};

/// What each changed cell now says, for the two kinds of cell that say
/// one of a few things: a choice (`chose`) and a flag (`flags`), each by
/// the field's name, and each left out where no such cell changed.
/// Whatever does something for a record having been changed (a
/// feature's plan accepted by its being moved on, somebody told that a
/// document was marked public) goes by these, which are of the change
/// itself: the record as it is when the event is heard may have been
/// changed again, by somebody else, and what that one did would be
/// taken for this one's doing. Both ways a record's change is said ask
/// it: a record changed, and a document's file written through the
/// daemon, which said neither before.
pub fn now_says(collection: &Collection, changed: &[String], holds: &Map<String, Value>, said: &mut Value) {
    for (word, kind) in [("chose", "choice"), ("flags", "flag")] {
        let now: Map<String, Value> = collection
            .fields
            .iter()
            .filter(|field| field.kind == kind && changed.contains(&field.name))
            .map(|field| (field.name.clone(), holds.get(&field.name).cloned().unwrap_or(Value::Null)))
            .collect();
        if !now.is_empty() {
            said[word] = Value::Object(now);
        }
    }
}

/// Whether an event may carry what a field holds.
fn may_carry(field: &Field) -> bool {
    !field.quiet
        && field.takes.is_empty()
        && field.takes_of.is_empty()
        && !field.takes_each
        && field.takes_named.is_none()
}

/// Puts into `said`, the data of an event of a change of `changed` of a
/// record of `collection`, what each of those fields held (`was`) and holds
/// (`holds`), of those short enough to say: nothing where none is.
pub fn carry(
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
    if let Some((mut was, mut now)) = became::carried(cells) {
        // A card of another board is carried as nothing of it: whoever hears this may not read it (card 1119).
        if let Some(pair) =
            crate::depends::pair(&collection.fields).filter(|_| collection.name == crate::BOARD)
        {
            crate::depends::unnamed(&collection.project, &[&pair.by, &pair.blocking], &mut was, &mut now);
        }
        said[WAS] = Value::Object(was);
        said[NOW] = Value::Object(now);
    }
}

/// What a record is called where it is named, as the client calls it: by
/// what the fields its table says it is called by hold, else its title,
/// else the first text it must have, else its id.
pub fn known_by(collection: &Collection, record: &Record) -> String {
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

/// Whether an event says only that something changed which is not news of
/// the record: where it sits among the others, or a field its collection
/// declared `quiet`, which is there to show what an event of its own has
/// already said; but one the door that changed it said in words of its own
/// (`said_by_door`), which is the news.
pub fn not_news(collection: &Collection, data: &Value) -> bool {
    let Some(changed) = data.get("changed").and_then(Value::as_array) else {
        return false;
    };
    !changed.is_empty()
        && changed.iter().all(|name| {
            name.as_str().is_some_and(|name| {
                name == "position"
                    || (collection.field(name).is_some_and(|field| field.quiet)
                        && said_by_door(data, name).is_none())
            })
        })
}

/// The words the door that changed `field` said its change in, where it
/// said some ([`WORDED`]): a field kept for itself is news only so.
pub fn said_by_door<'a>(data: &'a Value, field: &str) -> Option<&'a str> {
    data.get(WORDED)?.get(field)?.as_str().filter(|words| !words.is_empty())
}
