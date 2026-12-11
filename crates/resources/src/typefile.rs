//! A type as a file of the application project, `types/<name>.toml` (design §7, *Where a type is kept*): written
//! from the kept type in one order, so that the same type is always the same bytes, and read back strictly, as a
//! settings file is (`settings::file`): what is wrong is said with the line it is on. The kept type is the truth; a
//! file written by hand or by an agent is taken where it reads, and refused by its line where it does not.

use serde_json::{Map, Value};
use settings::file::{key, line_at, written};

use crate::types::Type;

/// The folder of the application project the types are in.
pub const FOLDER: &str = "types";

/// The file of the type `name`, from the top of the application project.
pub fn path_of(name: &str) -> String {
    format!("{FOLDER}/{name}.toml")
}

/// The type a file is of, by its path from the top of the application project, where it is one.
pub fn name_of(path: &str) -> Option<&str> {
    let name = path.strip_prefix(FOLDER)?.strip_prefix('/')?.strip_suffix(".toml")?;
    (!name.is_empty() && !name.contains('/')).then_some(name)
}

/// The type as its file says it.
pub fn render(one: &Type) -> String {
    let mut text = format!(
        "# A resource type: a table with a shape, used in a project with `{} type use`. The factory keeps\n\
         # it, and this file says it: a change here is taken where it reads, and a change of meaning is a new version.\n\
         name = {}\nversion = {}\n",
        brand::CLI,
        written(&Value::String(one.name.clone())),
        one.version
    );
    if !one.says.is_empty() {
        text.push_str(&format!("says = {}\n", written(&Value::String(one.says.clone()))));
    }
    if let Some(icon) = &one.icon {
        text.push_str(&format!("icon = {}\n", written(&Value::String(icon.clone()))));
    }
    // Each said where it is something, in this one order, so that a type without them is the bytes it was.
    for (said, value) in
        [("blueprint", &one.blueprint), ("takes", &one.takes), ("reads", &one.reads), ("steers", &one.steers)]
    {
        if let Some(value) = value.as_ref().filter(|value| !value.is_empty()) {
            text.push_str(&format!("{said} = {}\n", written(&Value::String(value.clone()))));
        }
    }
    if !one.order.is_empty() {
        let names: Vec<Value> = one.order.iter().cloned().map(Value::String).collect();
        text.push_str(&format!("order = {}\n", written(&Value::Array(names))));
    }
    // Fields and buttons in the order they stand in, so that the file reads as the table does.
    let place = |name: &String| one.order.iter().position(|named| named == name).unwrap_or(one.order.len());
    for (table, each) in [("fields", &one.fields), ("views", &one.views), ("actions", &one.actions)] {
        let mut each: Vec<(&String, &Value)> = each.iter().collect();
        if table != "views" {
            each.sort_by_key(|(name, _)| place(name));
        }
        for (name, about) in each {
            text.push_str(&format!("\n[{table}.{}]\n", key(name)));
            for (cell, value) in about.as_object().into_iter().flatten() {
                text.push_str(&format!("{} = {}\n", key(cell), written(value)));
            }
        }
    }
    text
}

/// The type a file says, or what is wrong with it, beginning with the line it is on.
pub fn read(text: &str) -> Result<Type, String> {
    let table: toml::Table = text.parse().map_err(|err: toml::de::Error| {
        let line = err.span().map_or(1, |span| line_at(text, span.start));
        format!("line {line}: {}", err.message())
    })?;
    let value = kept(toml::Value::Table(table));
    let one = serde_json::from_value::<Type>(value).map_err(|err| {
        let said = err.to_string();
        // Serde names a key it does not know, or one missing, in backquotes.
        let named = said.split('`').nth(1).unwrap_or_default();
        format!("line {}: {}", line_of_key(text, named), said)
    })?;
    one.checked().map_err(|err| {
        let named = err.message.split('`').nth(1).unwrap_or_default();
        format!("line {}: {}", line_of_key(text, named), err.message)
    })?;
    Ok(one)
}

/// The line a key or a field is said on, where it can be found: the first that says `named =`, or a table's heading
/// ending in it; else the first line.
fn line_of_key(text: &str, named: &str) -> usize {
    if named.is_empty() {
        return 1;
    }
    let quoted = key(named);
    text.lines()
        .position(|line| {
            let line = line.trim();
            line.starts_with(&format!("{quoted} ="))
                || (line.starts_with('[') && line.trim_end_matches(']').ends_with(&format!(".{quoted}")))
        })
        .map_or(1, |at| at + 1)
}

/// A value of a file as the kept type holds it.
fn kept(value: toml::Value) -> Value {
    match value {
        toml::Value::String(text) => Value::String(text),
        toml::Value::Integer(whole) => Value::from(whole),
        toml::Value::Float(float) => serde_json::Number::from_f64(float).map_or(Value::Null, Value::Number),
        toml::Value::Boolean(flag) => Value::Bool(flag),
        toml::Value::Datetime(when) => Value::String(when.to_string()),
        toml::Value::Array(items) => Value::Array(items.into_iter().map(kept).collect()),
        toml::Value::Table(cells) => {
            Value::Object(cells.into_iter().map(|(name, value)| (name, kept(value))).collect::<Map<_, _>>())
        }
    }
}
