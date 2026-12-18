//! A contract read from its text: TOML, every part checked as it is read, and what is wrong said a sentence each
//! (`super::read`, `super::read_held`). It came out of `contract.rs` to give the cards that add to `[source]` and
//! `[sync]` room of their own.

use serde_json::Value;

use super::*;

/// Reads a contract and checks every part of it: what is wrong, a
/// sentence each, where anything is.
pub fn read(text: &str) -> Result<Contract, Vec<String>> {
    read_held(text, None)
}

/// Reads a contract whose source is `held` whatever it says of where its
/// rows come from and when (an agent's proposal for a file that was read
/// already: its `[source]` is the file's as read, and `[sync] when` what
/// was asked, once or kept in sync), checking every other part as [`read`] does.
pub fn read_held(text: &str, held: Option<(&Source, &str)>) -> Result<Contract, Vec<String>> {
    let table = text.parse::<toml::Table>().map_err(|error| vec![unread(&error)])?;
    let mut wrong = Vec::new();
    let mut contract = Contract::default();
    for (key, value) in &table {
        match key.as_str() {
            "name" => contract.name = words(value, "name", &mut wrong),
            "fills" => contract.fills = words(value, "fills", &mut wrong),
            "source" if held.is_some() => {}
            "source" => contract.source = source(value, &mut wrong),
            "sync" => contract.sync = sync(value, &mut wrong),
            "fields" => contract.fields = fields(value, &mut wrong),
            "shape" => contract.shape = Some(shape_of(value, &mut wrong)),
            "keep" => contract.keep = Some(keep(value, &mut wrong)),
            "views" => contract.views = super::looked::read(value, &mut wrong),
            "retain" => contract.retain = Some(super::retained::read(value, &mut wrong)),
            other => wrong.push(format!(
                "`{other}` is no part of a contract, which says name, fills, [source], [sync], [[fields]], [shape], \
                 [keep] and [[views]], or name and [retain]"
            )),
        }
    }
    // A retention pipeline names the table it keeps in `[retain]`, and it is the table the contract is of.
    if let Some(retain) = &contract.retain {
        if !contract.fills.is_empty() {
            wrong.push(
                "`fills` is the table a pipeline fills; one that keeps a table to its last days names it in \
                 `[retain] table`: take `fills` out"
                    .into(),
            );
        }
        contract.fills = retain.table.clone();
    }
    if let Some((source, when)) = held {
        contract.source = source.clone();
        contract.sync.when = when.into();
    }
    wrong.extend(check(&contract));
    if wrong.is_empty() { Ok(contract) } else { Err(wrong) }
}

/// What the TOML reader said, in one line.
fn unread(error: &toml::de::Error) -> String {
    let said = error.message().trim_end_matches('.');
    match error.span() {
        Some(span) => format!("it cannot be read as TOML at character {}: {said}", span.start + 1),
        None => format!("it cannot be read as TOML: {said}"),
    }
}

fn words(value: &toml::Value, name: &str, wrong: &mut Vec<String>) -> String {
    match value {
        toml::Value::String(text) => text.trim().to_string(),
        _ => {
            wrong.push(format!("`{name}` is words, written in quotes"));
            String::new()
        }
    }
}

fn table<'a>(value: &'a toml::Value, name: &str, wrong: &mut Vec<String>) -> Option<&'a toml::Table> {
    match value {
        toml::Value::Table(table) => Some(table),
        _ => {
            wrong.push(format!("`{name}` is a table of its own, written `[{name}]` with its parts under it"));
            None
        }
    }
}

fn keep(value: &toml::Value, wrong: &mut Vec<String>) -> Keep {
    let mut keep = Keep { days: 0, trash_days: Keep::usual_trash_days() };
    let mut said_days = false;
    for (key, value) in table(value, "keep", wrong).into_iter().flatten() {
        let days = |name: &str, wrong: &mut Vec<String>| match value {
            toml::Value::Integer(days) => u32::try_from(*days).unwrap_or(u32::MAX),
            _ => {
                wrong.push(format!("`[keep] {name}` is a whole number of days"));
                0
            }
        };
        match key.as_str() {
            "days" => (keep.days, said_days) = (days("days", wrong), true),
            "trash_days" => keep.trash_days = days("trash_days", wrong),
            other => {
                wrong.push(format!("`[keep] {other}` is no part of a keep, which says days and trash_days"))
            }
        }
    }
    if !said_days {
        wrong.push("`[keep]` says `days`: how many days a row not written since is kept".into());
        // Said once: not again as a number out of its range.
        keep.days = 1;
    }
    keep
}

fn source(value: &toml::Value, wrong: &mut Vec<String>) -> Source {
    let mut source = Source::default();
    for (key, value) in table(value, "source", wrong).into_iter().flatten() {
        match key.as_str() {
            "kind" => source.kind = words(value, "[source] kind", wrong),
            "topic" => source.topic = words(value, "[source] topic", wrong),
            "items" => source.items = words(value, "[source] items", wrong),
            "where" => source.r#where = super::picked::read(value, wrong),
            "path" => source.path = words(value, "[source] path", wrong),
            "format" => source.format = words(value, "[source] format", wrong),
            "encoding" => source.encoding = words(value, "[source] encoding", wrong),
            "separator" => source.separator = words(value, "[source] separator", wrong),
            "header" => match value {
                toml::Value::Boolean(flag) => source.header = Some(*flag),
                _ => wrong.push("`[source] header` is true or false".into()),
            },
            other => wrong.push(format!(
                "`[source] {other}` is no part of a source, which says kind, topic, items, where, path, format, \
                 encoding, separator and header"
            )),
        }
    }
    source
}

fn sync(value: &toml::Value, wrong: &mut Vec<String>) -> Sync {
    let mut sync = Sync::default();
    for (key, value) in table(value, "sync", wrong).into_iter().flatten() {
        match key.as_str() {
            "when" => sync.when = words(value, "[sync] when", wrong),
            "key" => sync.key = words(value, "[sync] key", wrong),
            "approve" => sync.approve = words(value, "[sync] approve", wrong),
            "deletes" => sync.deletes = words(value, "[sync] deletes", wrong),
            "history" => match value {
                toml::Value::Boolean(flag) => sync.history = *flag,
                _ => wrong.push("`[sync] history` is true or false".into()),
            },
            "makes" => match value {
                toml::Value::Boolean(flag) => sync.makes = *flag,
                _ => wrong.push("`[sync] makes` is true or false".into()),
            },
            other => wrong.push(format!(
                "`[sync] {other}` is no part of a sync, which says when, key, approve, deletes, history and makes"
            )),
        }
    }
    sync
}

fn fields(value: &toml::Value, wrong: &mut Vec<String>) -> Vec<Filled> {
    let toml::Value::Array(items) = value else {
        wrong.push("`fields` are written each `[[fields]]`, with from, to and kind under it".into());
        return Vec::new();
    };
    let mut fields = Vec::new();
    for (at, item) in items.iter().enumerate() {
        let toml::Value::Table(cells) = item else {
            wrong.push(format!("field {} is written `[[fields]]`, with from, to and kind under it", at + 1));
            continue;
        };
        let mut field = Filled::default();
        for (key, value) in cells {
            let named = format!("field {}'s `{key}`", at + 1);
            match key.as_str() {
                "from" => field.from = words(value, &named, wrong),
                "event" => field.event = words(value, &named, wrong),
                "to" => field.to = words(value, &named, wrong),
                "kind" => field.kind = words(value, &named, wrong),
                "change" => field.change = words(value, &named, wrong),
                "of" => match value {
                    toml::Value::String(one) => field.of = vec![one.trim().to_string()],
                    toml::Value::Array(many) if many.iter().all(toml::Value::is_str) => {
                        field.of = many
                            .iter()
                            .filter_map(toml::Value::as_str)
                            .map(|one| one.trim().to_string())
                            .collect();
                    }
                    _ => wrong.push(format!("{named} is words, or a list of them")),
                },
                "colours" => match value {
                    toml::Value::Table(each) if each.values().all(toml::Value::is_str) => {
                        field.colours = each
                            .iter()
                            .filter_map(|(option, colour)| Some((option.trim().to_string(), colour.as_str()?.trim().to_string())))
                            .collect();
                    }
                    _ => wrong.push(format!("{named} is a colour for each option: `colours = {{ failed = \"red\" }}`")),
                },
                "description" => field.description = words(value, &named, wrong),
                "descriptions" | "labels" => match value {
                    toml::Value::Table(each) if each.values().all(toml::Value::is_str) => {
                        let each = each
                            .iter()
                            .filter_map(|(option, said)| Some((option.trim().to_string(), said.as_str()?.trim().to_string())))
                            .collect();
                        if key == "labels" { field.labels = each } else { field.descriptions = each }
                    }
                    _ => wrong.push(format!("{named} is words for each option: `{key} = {{ c = \"processors 16-23\" }}`")),
                },
                other => wrong.push(format!(
                    "field {}'s `{other}` is no part of a field, which says from (or event), to, kind, of, change, \
                     colours, description, descriptions and labels",
                    at + 1
                )),
            }
        }
        fields.push(field);
    }
    fields
}

fn shape_of(value: &toml::Value, wrong: &mut Vec<String>) -> Shape {
    let mut shape = Shape::default();
    for (key, value) in table(value, "shape", wrong).into_iter().flatten() {
        match key.as_str() {
            "blueprint" => shape.blueprint = words(value, "[shape] blueprint", wrong),
            "with" => match value {
                toml::Value::Table(with) => shape.with = with.iter().map(|(k, v)| (k.clone(), json(v))).collect(),
                _ => wrong.push("`[shape] with` is a table of what the blueprint is handed: `with = { epoch = \"2026-11-22\" }`".into()),
            },
            other => wrong.push(format!("`[shape] {other}` is no part of a shape, which says blueprint and with")),
        }
    }
    shape
}

/// A value of TOML as JSON says it: what a part handed on as it is (`[shape] with`, a view's `chart`) is kept as.
pub(super) fn json(value: &toml::Value) -> Value {
    match value {
        toml::Value::String(text) => Value::String(text.clone()),
        toml::Value::Integer(whole) => Value::from(*whole),
        toml::Value::Float(float) => serde_json::Number::from_f64(*float).map_or(Value::Null, Value::Number),
        toml::Value::Boolean(flag) => Value::Bool(*flag),
        toml::Value::Datetime(at) => Value::String(at.to_string()),
        toml::Value::Array(items) => Value::Array(items.iter().map(json).collect()),
        toml::Value::Table(cells) => Value::Object(cells.iter().map(|(k, v)| (k.clone(), json(v))).collect()),
    }
}
