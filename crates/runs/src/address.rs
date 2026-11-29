//! Who an event is for.
//!
//! A handler says what is addressed to it (a behaviour's `Hears.where`):
//! fields of an event's data, and the value each must have. What that buys
//! is that the conductor, not the handler, decides who an event is
//! for: it keeps the handlers that are waiting by what they wait for, and an
//! event wakes only those it is for, however many others wait on its topic.
//!
//! That is only possible if the values are known before any event arrives,
//! so they are worked out once, when the handler starts to listen, and may
//! read only what cannot change while it lives.

use serde_json::{Map, Value};

use crate::holes;

/// What `data` holds at `field`: a field of it, or a field inside one by
/// its path (`fields.sprint`). Nothing where any part of the way is not
/// there.
pub fn at<'a>(data: &'a Value, field: &str) -> Option<&'a Value> {
    match data.get(field) {
        Some(found) => Some(found),
        None => field.split('.').try_fold(data, |inside, part| inside.get(part)),
    }
}

/// A handler's `where` with its values worked out: what an event's data must
/// carry for the event to be the handler's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Address {
    /// Each field, with the [`key`] of the value it must have.
    wanted: Vec<(String, String)>,
}

impl Address {
    /// Works out the values of `address`, a handler's `where`, in `scope`.
    pub fn of(address: &Map<String, Value>, scope: &Map<String, Value>) -> Result<Address, String> {
        let mut wanted = Vec::with_capacity(address.len());
        for (field, value) in address {
            wanted.push((field.clone(), key(&holes::render(value, scope)?)));
        }
        Ok(Address { wanted })
    }

    /// One field and the key of its value, for whoever keeps handlers by
    /// what they wait for: every entry must hold, so any one of them finds
    /// the handler. `None` when everything on the topic is the handler's.
    pub fn first(&self) -> Option<(&str, &str)> {
        self.wanted.first().map(|(field, value)| (field.as_str(), value.as_str()))
    }

    /// Whether an event with this data is for the handler. A field the
    /// event does not have matches nothing, not even `null`.
    pub fn carried_by(&self, data: &Value) -> bool {
        self.wanted.iter().all(|(field, value)| at(data, field).is_some_and(|found| key(found) == *value))
    }
}

/// A text two values share exactly when `==` holds between them in an
/// expression, so that being addressed means what the same test with `==`
/// would. `==` takes `1` and `1.0` for one number, and only where the two
/// sides are numbers themselves, not inside a list or a mapping.
pub fn key(value: &Value) -> String {
    match value.as_f64() {
        // Zero has two signs that are equal to each other.
        Some(number) => format!("{:?}", if number == 0.0 { 0.0 } else { number }),
        None => {
            let mut text = String::new();
            write_key(value, &mut text);
            text
        }
    }
}

/// JSON with the names of a mapping in one order, whatever order they were
/// given in: two mappings are equal whichever way round they were written.
fn write_key(value: &Value, text: &mut String) {
    match value {
        Value::Array(items) => {
            text.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    text.push(',');
                }
                write_key(item, text);
            }
            text.push(']');
        }
        Value::Object(map) => {
            let mut names: Vec<&String> = map.keys().collect();
            names.sort_unstable();
            text.push('{');
            for (index, name) in names.into_iter().enumerate() {
                if index > 0 {
                    text.push(',');
                }
                text.push_str(&Value::String(name.clone()).to_string());
                text.push(':');
                write_key(&map[name], text);
            }
            text.push('}');
        }
        other => text.push_str(&other.to_string()),
    }
}
