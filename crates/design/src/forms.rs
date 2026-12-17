//! Forms: a `form` node and its fields (`input`, `select`, `checkbox`),
//! sent by a `submit`. Each field has a `name`, what its value is sent as,
//! and is held to what it says: `required`, an input's `type` (`email`,
//! `number`), `minLength`, `maxLength` and a `pattern`. What is wrong is
//! said in a sentence naming the field by its label ([`validate`]), the
//! same on the published page, in the live preview and in the client
//! (the classic client's `src/designforms.ts`), case for case (`designsitecases.json`).
//!
//! Where a form is sent is the form's: its `url` once the site is
//! published, and its `table` (a new record) while the factory serves it.

use regex_lite::Regex;
use serde_json::{Map, Value};

use crate::tree::Kind;

/// The most choices a select offers, and letters a field is held to.
pub const MOST_OPTIONS: usize = 100;
pub const LONGEST: u64 = 100_000;

/// What is said once a form is sent, where its `sent` says nothing.
pub const SENT: &str = "Thank you: it was sent.";

/// Whether `pattern` is one both a browser and the factory read: it is
/// matched against the whole of a value.
pub fn pattern_of(pattern: &str) -> Option<Regex> {
    Regex::new(&format!("^(?:{pattern})$")).ok()
}

/// Whether a form's prop `key` of `value` is one it may say: `Ok(true)`
/// where it was checked here, `Ok(false)` where it is text to be checked
/// as any node's.
pub(crate) fn prop_checked(id: &str, kind: Kind, key: &str, value: &Value) -> Result<bool, String> {
    match key {
        "required" => match value.is_boolean() {
            true => Ok(true),
            false => Err(format!("`{id}`'s `required` is `true` or `false`.")),
        },
        "minLength" | "maxLength" => match value.as_u64().filter(|n| *n <= LONGEST) {
            Some(_) => Ok(true),
            None => Err(format!("`{id}`'s `{key}` is a whole number from 0 to {LONGEST}.")),
        },
        "options" => {
            let fine = value.as_array().filter(|list| !list.is_empty() && list.len() <= MOST_OPTIONS);
            match fine.is_some_and(|list| list.iter().all(Value::is_string)) {
                true => Ok(true),
                false => {
                    Err(format!("`{id}`'s `options` is a list of one to {MOST_OPTIONS} choices, each text."))
                }
            }
        }
        "pattern" => match value.as_str() {
            Some(pattern) if pattern_of(pattern).is_some() => Ok(true),
            Some(pattern) => Err(format!(
                "`{id}`'s `pattern` is `{pattern}`, which is no pattern: write one a browser reads, like `[A-Z]{{2}}[0-9]+`."
            )),
            None => Err(format!("`{id}`'s `pattern` is text.")),
        },
        "name" => match value.as_str() {
            Some(name) if crate::values::is_name(name) => Ok(true),
            _ => Err(format!(
                "`{id}`'s `name` is `{}`, which is no name: a name is letters, digits, `-` and `_`.",
                crate::values::shown(value)
            )),
        },
        "url" if kind == Kind::Form => match value.as_str() {
            Some(url) if is_address(url) => Ok(true),
            _ => Err(format!(
                "`{id}` is sent to `{}`, which is no address: a form is sent to an `https://` or `http://` address.",
                crate::values::shown(value)
            )),
        },
        "table" if kind == Kind::Form => match value.as_str() {
            Some(table) if crate::component::is_name(table) => Ok(true),
            _ => Err(format!(
                "`{id}` is kept in `{}`, which is no table's name: a table is called by small letters, digits and `-`.",
                crate::values::shown(value)
            )),
        },
        _ => Ok(false),
    }
}

/// Whether `url` is an address a form may be sent to.
pub fn is_address(url: &str) -> bool {
    ["https://", "http://"].iter().any(|start| url.len() > start.len() && url.starts_with(start))
        && !url.chars().any(|c| c.is_whitespace() || c.is_control() || "<>\"\\".contains(c))
}

/// What a form or a field must say beside each prop being right: its name,
/// and lengths that something can be.
pub(crate) fn props_checked(id: &str, kind: Kind, props: &Map<String, Value>) -> Result<(), String> {
    if !props.contains_key("name") {
        return Err(format!(
            "`{id}` is a {} with no `name`: say what it is called when it is sent.",
            kind.word()
        ));
    }
    let length = |key: &str| props.get(key).and_then(Value::as_u64);
    if let (Some(least), Some(most)) = (length("minLength"), length("maxLength"))
        && least > most
    {
        return Err(format!(
            "`{id}` asks for {least} letters at least and {most} at most, which nothing is."
        ));
    }
    Ok(())
}

/// A field of a form, as its node says it.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub kind: Kind,
    pub name: String,
    pub label: String,
    pub props: Map<String, Value>,
}

impl Field {
    /// The field a node is, where it is one.
    pub fn of(node: &Value) -> Option<Field> {
        let kind = Kind::read(node.get("kind")?.as_str()?)?;
        let props = node.get("props")?.as_object()?.clone();
        let name = props.get("name")?.as_str()?.to_string();
        let label = props.get("label").and_then(Value::as_str).filter(|label| !label.trim().is_empty());
        let label = label.map_or_else(|| name.clone(), |label| label.trim().to_string());
        kind.is_field().then_some(Field { kind, name, label, props })
    }

    fn says(&self, key: &str) -> Option<&Value> {
        self.props.get(key)
    }
}

/// The fields of a form, in the order they come in it.
pub fn fields_in(node: &Value, into: &mut Vec<Field>) {
    if let Some(field) = Field::of(node) {
        into.push(field);
    }
    for child in node.get("children").and_then(Value::as_array).into_iter().flatten() {
        fields_in(child, into);
    }
}

/// Whether `text` is an email address: something, `@`, and a name with a dot that is neither end.
pub fn is_email(text: &str) -> bool {
    let Some((who, place)) = text.split_once('@') else { return false };
    !who.is_empty()
        && !place.contains('@')
        && place.contains('.')
        && !place.starts_with('.')
        && !place.ends_with('.')
        && !text.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Whether `text` is a number as it is written: figures, a point, an exponent.
pub fn is_number(text: &str) -> bool {
    Regex::new(r"^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$").is_ok_and(|number| number.is_match(text))
}

/// One letter or many.
fn letters(n: u64) -> String {
    if n == 1 { "1 letter".into() } else { format!("{n} letters") }
}

/// What is wrong with what is sent for `field` (none where it is sent
/// nothing), or none: one sentence naming it by its label.
pub fn wrong(field: &Field, sent: Option<&str>) -> Option<String> {
    let label = &field.label;
    let required = field.says("required") == Some(&Value::Bool(true));
    let value = sent.unwrap_or_default();
    if field.kind == Kind::Checkbox {
        return (required && value.is_empty()).then(|| format!("Tick {label}."));
    }
    if value.trim().is_empty() {
        return required.then(|| format!("Fill in {label}."));
    }
    if field.kind == Kind::Select {
        let options = field.says("options").and_then(Value::as_array);
        let offered = options.is_some_and(|options| options.iter().any(|one| one.as_str() == Some(value)));
        return (!offered).then(|| format!("{label} is one of the choices given."));
    }
    let count = value.chars().count() as u64;
    match field.says("type").and_then(Value::as_str) {
        Some("email") if !is_email(value.trim()) => {
            return Some(format!("{label} is no email address: write it like name@example.com."));
        }
        Some("number") if !is_number(value.trim()) => {
            return Some(format!("{label} is a number."));
        }
        _ => {}
    }
    if let Some(least) = field.says("minLength").and_then(Value::as_u64).filter(|least| count < *least) {
        return Some(format!("{label} is {} at least.", letters(least)));
    }
    if let Some(most) = field.says("maxLength").and_then(Value::as_u64).filter(|most| count > *most) {
        return Some(format!("{label} is {} at most.", letters(most)));
    }
    let pattern = field.says("pattern").and_then(Value::as_str).and_then(pattern_of);
    if pattern.is_some_and(|pattern| !pattern.is_match(value)) {
        return Some(format!("{label} is not written as it is asked for."));
    }
    None
}

/// What is wrong with what is sent for each of `fields`, each its field's
/// name and the sentence, in the order of the fields: none where it may be kept.
pub fn validate(fields: &[Field], sent: &Map<String, Value>) -> Vec<(String, String)> {
    fields
        .iter()
        .filter_map(|field| {
            let value = sent.get(&field.name).and_then(Value::as_str);
            wrong(field, value).map(|why| (field.name.clone(), why))
        })
        .collect()
}

/// What a record is made of what a form sent: each field's value by its
/// name, a ticked box `true` and one not ticked `false`, a number a number.
pub fn record_of(fields: &[Field], sent: &Map<String, Value>) -> Map<String, Value> {
    fields
        .iter()
        .map(|field| {
            let said = sent.get(&field.name).and_then(Value::as_str).unwrap_or_default();
            let value = match (field.kind, field.says("type").and_then(Value::as_str)) {
                (Kind::Checkbox, _) => Value::Bool(!said.is_empty()),
                (_, Some("number")) => is_number(said.trim())
                    .then(|| said.trim().parse::<f64>().ok())
                    .flatten()
                    .and_then(serde_json::Number::from_f64)
                    .map_or(Value::Null, Value::Number),
                _ => Value::String(said.to_string()),
            };
            (field.name.clone(), value)
        })
        .collect()
}
