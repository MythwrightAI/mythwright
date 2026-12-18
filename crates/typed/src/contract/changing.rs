//! What a contract's fields change a value by (`Change`), and an event made into a row's fields by them
//! (`super::shape`). It came out of `contract.rs` beside `reading`.

use serde_json::{Map, Value};

use super::*;

/// What a value is changed by.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Trim,
    Duration,
    Waited,
    Hours,
    SecondsFromMs,
    /// Milliseconds since 1970 as the time a date field keeps, in UTC (card 1183).
    MomentFromMs,
    First(usize),
    Lines,
    Split(String),
    Date(String),
    /// Kept as [`MASKED`] in this table, whatever came (card 1206, T6).
    Mask,
    /// Kept as the keyed hash of what came, with the project's key (card 1206, T6): the same value the same hash.
    Hash,
}

impl Change {
    pub fn read(said: &str) -> Result<Change, String> {
        let (word, rest) = said.split_once(':').map_or((said, None), |(word, rest)| (word, Some(rest)));
        Ok(match (word.trim(), rest) {
            ("trim", None) => Change::Trim,
            ("duration", None) => Change::Duration,
            ("waited", None) => Change::Waited,
            ("hours", None) => Change::Hours,
            ("seconds-from-ms", None) => Change::SecondsFromMs,
            ("moment-from-ms", None) => Change::MomentFromMs,
            ("lines", None) => Change::Lines,
            ("mask", None) => Change::Mask,
            ("hash", None) => Change::Hash,
            ("first", Some(n)) => match n.trim().parse::<usize>() {
                Ok(n) if n > 0 => Change::First(n),
                _ => {
                    return Err(format!(
                        "`first:` takes how many characters are kept, as `first:8`; it is `{said}`"
                    ));
                }
            },
            ("split", Some(sep)) if !sep.is_empty() => Change::Split(sep.to_string()),
            ("date", Some(format))
                if format.contains("%d") && format.contains("%m") && format.contains('%') =>
            {
                Change::Date(format.to_string())
            }
            ("date", Some(_)) => {
                return Err(format!(
                    "`date:` takes how a day is written, with %d, %m and %Y or %y, as `date:%d/%m/%Y`; it is `{said}`"
                ));
            }
            _ => return Err(format!("`change` is `{said}`, which is none of {}", CHANGES.join(", "))),
        })
    }

    /// The value changed, or why it cannot be; a hash with `key`, the project's, where there is one.
    fn apply(&self, value: Value, key: Option<&[u8]>) -> Result<Value, String> {
        let seconds = |value: &Value| {
            number(value).ok_or_else(|| format!("`{}` is no number of seconds", plain(value)))
        };
        Ok(match self {
            Change::Trim => Value::String(plain(&value).trim().to_string()),
            Change::Duration => Value::String(took(seconds(&value)?)),
            Change::Waited => Value::String(waited(seconds(&value)?)),
            Change::Hours => hours(seconds(&value)?),
            Change::SecondsFromMs => {
                let ms = number(&value)
                    .ok_or_else(|| format!("`{}` is no number of milliseconds", plain(&value)))?;
                serde_json::Number::from_f64(ms / 1000.0).map_or(Value::Null, Value::Number)
            }
            Change::MomentFromMs => {
                let ms = number(&value)
                    .filter(|ms| ms.abs() < 1.0e15)
                    .ok_or_else(|| format!("`{}` is no time in milliseconds since 1970", plain(&value)))?;
                Value::String(kernel::clock::rfc3339(ms.round() as i64))
            }
            Change::First(n) => Value::String(plain(&value).chars().take(*n).collect()),
            Change::Lines => match value {
                Value::Array(items) => Value::String(items.iter().map(plain).collect::<Vec<_>>().join("\n")),
                other => Value::String(plain(&other)),
            },
            Change::Split(sep) => match value {
                Value::Array(items) => Value::Array(items),
                other => Value::Array(
                    plain(&other)
                        .split(sep.as_str())
                        .map(str::trim)
                        .filter(|one| !one.is_empty())
                        .map(|one| Value::String(one.into()))
                        .collect(),
                ),
            },
            Change::Date(format) => Value::String(day(&plain(&value), format)?),
            Change::Mask => Value::String(MASKED.into()),
            Change::Hash => match key {
                Some(key) => Value::String(received::redact::hashed(key, &plain(&value))),
                None => {
                    return Err("it is kept hashed with the project's key, and there is none here to hash it with, so                                 it is left out"
                        .into());
                }
            },
        })
    }
}

/// A value as words: a list's items with a space between.
fn plain(value: &Value) -> String {
    match value {
        Value::Array(items) => items.iter().map(plain).collect::<Vec<_>>().join(" "),
        other => kernel::text::display(other),
    }
}

fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.trim().parse::<f64>().ok().filter(|n| n.is_finite()),
        _ => None,
    }
}

/// How long something took, as a person says it: 45 s, 3 min 21 s, 1 h 4 min.
pub fn took(seconds: f64) -> String {
    let whole = seconds.floor() as i64;
    match whole {
        ..60 => format!("{whole} s"),
        60..3600 => match whole % 60 {
            0 => format!("{} min", whole / 60),
            rest => format!("{} min {rest} s", whole / 60),
        },
        _ => format!("{} h {} min", whole / 3600, (whole % 3600) / 60),
    }
}

/// How long something waited, as a person says it: 42 min, 3 h 5 min, 2 d 4 h.
pub fn waited(seconds: f64) -> String {
    let whole = seconds.floor() as i64;
    match whole {
        ..3600 => format!("{} min", whole / 60),
        3600..86_400 => format!("{} h {} min", whole / 3600, (whole % 3600) / 60),
        _ => format!("{} d {} h", whole / 86_400, (whole % 86_400) / 3600),
    }
}

/// Seconds as hours, to two places.
fn hours(seconds: f64) -> Value {
    let hours = (seconds / 3600.0 * 100.0).round() / 100.0;
    serde_json::Number::from_f64(hours).map_or(Value::Null, Value::Number)
}

/// A day written as `format` says, as a date field keeps it: `2026-11-30`.
fn day(text: &str, format: &str) -> Result<String, String> {
    let wrong = || format!("`{text}` is no day written `{format}`");
    let (mut year, mut month, mut day) = (None, None, None);
    let mut rest = text.trim();
    let mut parts = format.split('%');
    let lead = parts.next().unwrap_or_default();
    rest = rest.strip_prefix(lead).ok_or_else(wrong)?;
    for part in parts {
        let mut chars = part.chars();
        let what = chars.next().ok_or_else(wrong)?;
        let after: String = chars.collect();
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if digits.is_empty() {
            return Err(wrong());
        }
        let value: u32 = digits.parse().map_err(|_| wrong())?;
        match what {
            'd' => day = Some(value),
            'm' => month = Some(value),
            'Y' => year = Some(value),
            'y' => year = Some(2000 + value),
            _ => return Err(wrong()),
        }
        rest = rest[digits.len()..].strip_prefix(after.as_str()).ok_or_else(wrong)?;
    }
    match (year, month, day) {
        (Some(year), Some(month), Some(day)) if (1..=12).contains(&month) && (1..=31).contains(&day) => {
            Ok(format!("{year:04}-{month:02}-{day:02}"))
        }
        _ => Err(wrong()),
    }
}

/// What `data` (what came, or what the shape blueprint made of it) is made
/// into by `contract`: each field that says something, as its kind takes
/// it; one that does not fit left out, with why. A field kept hashed is left
/// out, said so: [`shape_keyed`] hashes it.
pub fn shape(contract: &Contract, data: &Map<String, Value>) -> Shaped {
    shape_keyed(contract, data, None)
}

/// The same, a field kept hashed hashed with `key`, the project's (card 1206, T6).
pub fn shape_keyed(contract: &Contract, data: &Map<String, Value>, key: Option<&[u8]>) -> Shaped {
    shaped(contract, data, &Map::new(), key)
}

/// [`shape`], with what the daemon recorded of the event (`recorded`, by the parts of
/// [`super::EVENT_PARTS`]) for each field that reads the event (`event = "actor"`) in place of what came: so who said
/// it is what was recorded, whatever what it carries says (card 1637). A field that reads a part not recorded is left
/// out, as one that reads nothing of what came is.
pub fn shape_recorded(
    contract: &Contract,
    data: &Map<String, Value>,
    recorded: &Map<String, Value>,
) -> Shaped {
    shaped(contract, data, recorded, None)
}

fn shaped(
    contract: &Contract,
    data: &Map<String, Value>,
    recorded: &Map<String, Value>,
    key: Option<&[u8]>,
) -> Shaped {
    let mut shaped = Shaped::default();
    for field in &contract.fields {
        let found = match field.event.as_str() {
            "" => at(data, &field.from),
            part => recorded.get(part),
        };
        let Some(value) = found.filter(|value| said(value)) else { continue };
        let changed = match Change::read(&field.change) {
            _ if field.change.is_empty() => Ok(value.clone()),
            Ok(change) => change.apply(value.clone(), key),
            Err(why) => Err(why),
        };
        match changed.and_then(|value| fitted(field, value)) {
            Ok(Some(value)) => {
                shaped.fields.insert(field.to.clone(), value);
            }
            Ok(None) => {}
            Err(why) => shaped.refused.push(Refused { field: field.to.clone(), why }),
        }
    }
    if !contract.sync.key.is_empty() {
        match shaped.fields.get(&contract.sync.key) {
            Some(key) => shaped.key = Some(key.clone()),
            None => {
                shaped.none = format!("it says no `{}`, which is what a row is known by", contract.sync.key);
            }
        }
    }
    shaped
}

/// What `from` names in `data`: a name, or `a.b` for one inside another. A name inside an object may have dots of its
/// own, as an attribute's key has (`attributes.http.method`, card 1206): at each dot from the left, what is before it is
/// stepped into and what is after it tried whole first, so `attributes` then `http.method` is found before `attributes`
/// then `http` then `method`.
pub(super) fn at<'a>(data: &'a Map<String, Value>, from: &str) -> Option<&'a Value> {
    if let Some(value) = data.get(from) {
        return Some(value);
    }
    from.match_indices('.').find_map(|(dot, _)| match data.get(&from[..dot]) {
        Some(Value::Object(inside)) => at(inside, &from[dot + 1..]),
        _ => None,
    })
}

fn said(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => !text.trim().is_empty(),
        Value::Array(items) => !items.is_empty(),
        _ => true,
    }
}

/// A value as `field`'s kind takes it; nothing where nothing is left.
fn fitted(field: &Filled, value: Value) -> Result<Option<Value>, String> {
    let shown = || plain(&value);
    let fitted = match field.kind.as_str() {
        "number" => match number(&value) {
            Some(n) => serde_json::Number::from_f64(n).map(|n| {
                // Whole as whole, as it was said.
                n.as_f64()
                    .filter(|f| f.fract() == 0.0 && f.abs() < 9.0e15)
                    .map_or(Value::Number(n), |f| Value::from(f as i64))
            }),
            None => return Err(format!("`{}` is no number", shown())),
        },
        "flag" => match &value {
            Value::Bool(flag) => Some(Value::Bool(*flag)),
            Value::String(text) => match text.trim().to_lowercase().as_str() {
                "true" | "yes" | "1" => Some(Value::Bool(true)),
                "false" | "no" | "0" => Some(Value::Bool(false)),
                _ => return Err(format!("`{}` is neither true nor false", shown())),
            },
            Value::Number(n) => Some(Value::Bool(n.as_f64() != Some(0.0))),
            _ => return Err(format!("`{}` is neither true nor false", shown())),
        },
        "date" => match crate::dated::is_date(plain(&value).trim()) {
            true => Some(Value::String(plain(&value).trim().to_string())),
            false => {
                return Err(format!(
                    "`{}` is no day written year-month-day, as 2026-11-30, nor one with its time, as \
                     2026-11-30T18:17+01:00",
                    shown()
                ));
            }
        },
        // A table keeps each choice as lowercase words joined by dashes (`fields::read`): what came is
        // the option it says however it is written, kept as the table keeps it (card 996).
        "choice" => {
            let said = kernel::text::slug(&plain(&value));
            match field
                .of
                .iter()
                .map(|one| kernel::text::slug(one))
                .find(|one| !said.is_empty() && *one == said)
            {
                Some(one) => Some(Value::String(one)),
                None => return Err(format!("`{}` is none of {}", shown(), field.of.join(", "))),
            }
        }
        "list" | "records" => {
            let items: Vec<Value> = match value {
                Value::Array(items) => {
                    items.iter().map(plain).filter(|one| !one.trim().is_empty()).map(Value::String).collect()
                }
                other => plain(&other)
                    .split([',', ' '])
                    .filter(|one| !one.is_empty())
                    .map(|one| Value::String(one.into()))
                    .collect(),
            };
            (!items.is_empty()).then_some(Value::Array(items))
        }
        // Text, and a record by its id.
        _ => Some(Value::String(plain(&value)))
            .filter(|text| text.as_str().is_some_and(|text| !text.trim().is_empty())),
    };
    Ok(fitted)
}
