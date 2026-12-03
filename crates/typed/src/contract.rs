//! A pipeline that fills a table, as its contract says it: where its rows
//! come from (`[source]`), when and how they are kept (`[sync]`), what
//! each field of a row is made of (`[[fields]]`, each change one of a
//! closed list), and a project's own blueprint for what that list cannot
//! say (`[shape]`).
//!
//! A contract is one readable text, TOML, kept in a row of its project's
//! `fills` (the model `fill`: its name, the text, whether it is on). It is
//! read strictly here ([`read`]), every part checked, and refused in
//! sentences, one for each thing wrong, so the same text is refused the
//! same way at every door. What is read is written back in one order
//! ([`render`]), so a contract the factory writes is the same bytes for
//! the same parts. An event is made into a row's fields by [`shape`].
//!
//! The format is fixed now for what comes later: a source of another kind
//! than an event, and a sync at another time than as each comes, are
//! read and refused as not yet done.
//!
//! Plain values all of it, with their cases in the studio suite
//! (`contracts.rs`).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The model, and the table its rows are kept in.
pub const MODEL: &str = "fill";
pub const TABLE: &str = "fills";
/// The fields of a row of it, by name.
pub const CONTRACT: &str = "contract";
pub const ON: &str = "on";

/// What a source may be, in the order they come.
pub const SOURCES: [&str; 5] = ["event", "file", "url", "sqlite", "package"];
/// What a field may be.
pub const KINDS: [&str; 8] = ["text", "number", "flag", "date", "list", "choice", "record", "records"];
/// What a field's value may be changed by, a word or a word and what it
/// takes after a colon.
pub const CHANGES: [&str; 9] = [
    "trim",
    "duration",
    "waited",
    "hours",
    "seconds-from-ms",
    "first:<n>",
    "lines",
    "split:<sep>",
    "date:<format>",
];
/// The most fields a contract says.
pub const MOST_FIELDS: usize = 200;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Contract {
    pub name: String,
    /// The table it fills, by its name.
    pub fills: String,
    pub source: Source,
    pub sync: Sync,
    pub fields: Vec<Filled>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<Shape>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub kind: String,
    /// For an event: its topic.
    #[serde(default)]
    pub topic: String,
    /// For a file: where it is, in the project's folder.
    #[serde(default)]
    pub path: String,
    /// For a file: how it is written (`csv`, `json`, `jsonl`), how its
    /// letters are (`utf-8`, `utf-16`, `latin-1`), what parts a line
    /// (`,`, `;`, a tab, `|`) and whether its first line names the
    /// columns: guessed as it is read, then written here.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub format: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub encoding: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub separator: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sync {
    pub when: String,
    /// The field a row is known by (a field's `to`); nothing where rows
    /// are only added.
    #[serde(default)]
    pub key: String,
    pub approve: String,
    pub deletes: String,
    pub history: bool,
    /// Whether an event whose row is not kept adds one; false for a
    /// pipeline that only changes rows another one makes, found by its key.
    #[serde(default = "yes")]
    pub makes: bool,
}

fn yes() -> bool {
    true
}

impl Default for Sync {
    fn default() -> Sync {
        Sync {
            when: "each".into(),
            key: String::new(),
            approve: "shape".into(),
            deletes: "trash".into(),
            history: true,
            makes: true,
        }
    }
}

/// One field of a row, and where it comes from.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Filled {
    /// What it is read from: a name of what came, `a.b` for one inside another.
    pub from: String,
    /// The table's field it is written to.
    pub to: String,
    pub kind: String,
    /// For a choice, what it may be; for a record or records, the table named.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub of: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub change: String,
    /// For a choice, the colour each option is drawn in, by the option
    /// (`colours = { failed = "red" }`, [`crate::hues`]), as its table
    /// is declared where the pipeline declares it.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub colours: std::collections::BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Shape {
    pub blueprint: String,
    /// What it is handed beside what came, as its settings.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub with: Map<String, Value>,
}

/// What one thing that came was made into.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Shaped {
    /// The row's fields that say something, each by the table's name for it.
    pub fields: Map<String, Value>,
    /// The value the row is known by, where the contract has a key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<Value>,
    /// Each value left out, with why.
    pub refused: Vec<Refused>,
    /// Why nothing is written of it, where nothing is.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub none: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Refused {
    pub field: String,
    pub why: String,
}

impl Shaped {
    /// Leaves `field` out, said as refused with why, as a value the
    /// contract does not take is: the rest of the row is written. Where it
    /// is what the row is known by, nothing is written of it.
    pub fn refuse(&mut self, contract: &Contract, field: &str, why: String) {
        self.fields.remove(field);
        if field == contract.sync.key && self.none.is_empty() {
            self.key = None;
            self.none = format!("its `{field}`, which is what a row is known by, is refused: {why}");
        }
        self.refused.push(Refused { field: field.to_string(), why });
    }
}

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
            other => wrong.push(format!(
                "`{other}` is no part of a contract, which says name, fills, [source], [sync], [[fields]] and [shape]"
            )),
        }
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

fn source(value: &toml::Value, wrong: &mut Vec<String>) -> Source {
    let mut source = Source::default();
    for (key, value) in table(value, "source", wrong).into_iter().flatten() {
        match key.as_str() {
            "kind" => source.kind = words(value, "[source] kind", wrong),
            "topic" => source.topic = words(value, "[source] topic", wrong),
            "path" => source.path = words(value, "[source] path", wrong),
            "format" => source.format = words(value, "[source] format", wrong),
            "encoding" => source.encoding = words(value, "[source] encoding", wrong),
            "separator" => source.separator = words(value, "[source] separator", wrong),
            "header" => match value {
                toml::Value::Boolean(flag) => source.header = Some(*flag),
                _ => wrong.push("`[source] header` is true or false".into()),
            },
            other => wrong.push(format!(
                "`[source] {other}` is no part of a source, which says kind, topic, path, format, encoding, \
                 separator and header"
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
                other => wrong.push(format!(
                    "field {}'s `{other}` is no part of a field, which says from, to, kind, of, change and colours",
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

fn json(value: &toml::Value) -> Value {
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

/// What is wrong with a contract as read: a sentence each.
pub fn check(contract: &Contract) -> Vec<String> {
    let mut wrong = Vec::new();
    if contract.name.is_empty() {
        wrong.push("`name` is what the pipeline is called: `name = \"Build times\"`".into());
    } else if contract.name.chars().count() > 80 {
        wrong.push("`name` is 80 characters at most".into());
    }
    if kernel::text::slug(&contract.fills).is_empty() {
        wrong.push("`fills` is the table it fills, by its name: `fills = \"build-times\"`".into());
    }
    let source = &contract.source;
    match source.kind.as_str() {
        "event" if source.topic.is_empty() => wrong.push(
            "`[source] topic` is the topic of the event that brings a row: `topic = \"build.ran\"`".into(),
        ),
        "event" if !topical(&source.topic) => wrong.push(format!(
            "`[source] topic` is `{}`, which is no topic: lowercase words joined by dots, as `build.ran`",
            source.topic
        )),
        "event" => {}
        "file" => wrong.extend(crate::guessed::file_source(contract)),
        "" => wrong.push(format!("`[source] kind` is where its rows come from: {}", SOURCES.join(", "))),
        kind if SOURCES.contains(&kind) => wrong.push(format!(
            "not yet: a pipeline fills a table from an event (`kind = \"event\"`); one from a {kind} comes later"
        )),
        kind => wrong.push(format!("`[source] kind` is `{kind}`, which is none of {}", SOURCES.join(", "))),
    }
    let sync = &contract.sync;
    let when = sync.when.split_whitespace().next().unwrap_or_default();
    let file = source.kind == "file";
    match when {
        "once" | "asked" if file => {}
        "each" | "every" | "at" | "watch" | "called" if file => wrong.push(format!(
            "not yet: a file is read once (`when = \"once\"`) or again each time somebody asks (`when = \"asked\"`, \
             Sync now); `{}` comes later",
            sync.when
        )),
        "each" => {}
        "once" | "asked" | "every" | "at" | "watch" | "called" => wrong.push(format!(
            "not yet: a pipeline is filled as each event comes (`when = \"each\"`); `{}` comes later",
            sync.when
        )),
        _ => wrong.push(format!(
            "`[sync] when` is `{}`, which is none of each, once, asked, every 1h, at 02:00, watch and called",
            sync.when
        )),
    }
    // Synced again, a row of the file is found among the table's by its key; with none, a row is only ever added.
    if file && when == "asked" && sync.key.is_empty() {
        wrong.push(
            "a file kept in sync knows each row by a key, and this contract says none: say `[sync] key` (a field no \
             two rows share), or read the file once (`when = \"once\"`), which only adds rows"
                .into(),
        );
    }
    if !["shape", "every"].contains(&sync.approve.as_str()) {
        wrong.push(format!("`[sync] approve` is `shape` or `every`, and it is `{}`", sync.approve));
    }
    if !["trash", "keep"].contains(&sync.deletes.as_str()) {
        wrong.push(format!("`[sync] deletes` is `trash` or `keep`, and it is `{}`", sync.deletes));
    }
    if contract.fields.is_empty() {
        wrong.push("a contract says at least one field, each `[[fields]]` with from, to and kind".into());
    }
    if contract.fields.len() > MOST_FIELDS {
        wrong.push(format!("a contract says {MOST_FIELDS} fields at most"));
    }
    let mut seen: Vec<&str> = Vec::new();
    for (at, field) in contract.fields.iter().enumerate() {
        let named = if field.to.is_empty() {
            format!("field {}", at + 1)
        } else {
            format!("the field `{}`", field.to)
        };
        if field.from.is_empty() {
            wrong.push(format!("{named} says no `from`: what it is read from"));
        }
        if field.to.is_empty() {
            wrong.push(format!("{named} says no `to`: the table's field it is written to"));
        } else if !named_well(&field.to) {
            wrong.push(format!(
                "{named} is no name of a field: lowercase letters, digits and `_`, a letter first"
            ));
        } else if seen.contains(&field.to.as_str()) {
            wrong.push(format!("{named} is written to twice"));
        }
        seen.push(&field.to);
        match field.kind.as_str() {
            "choice" if field.of.is_empty() => {
                wrong.push(format!("{named} is a choice, and says no `of`: what it may be"))
            }
            "record" | "records" if field.of.len() != 1 => {
                wrong.push(format!("{named} is a {}, and says the one table it names in `of`", field.kind))
            }
            kind if KINDS.contains(&kind) => {}
            "" => wrong.push(format!("{named} says no `kind`: one of {}", KINDS.join(", "))),
            kind => wrong.push(format!("{named} is a `{kind}`, which is none of {}", KINDS.join(", "))),
        }
        if !field.change.is_empty()
            && let Err(why) = Change::read(&field.change)
        {
            wrong.push(format!("{named}: {why}"));
        }
        if !field.colours.is_empty()
            && let Err(why) = crate::hues::declared(
                &field.to,
                &field.kind,
                &field.of,
                Some(&serde_json::json!(field.colours)),
            )
        {
            wrong.push(why.message);
        }
    }
    if !sync.key.is_empty() && !contract.fields.iter().any(|field| field.to == sync.key) {
        wrong.push(format!("`[sync] key` is `{}`, and no field is written to it", sync.key));
    }
    if !sync.makes && sync.key.is_empty() {
        wrong.push("`[sync] makes` is false, so its rows are found by a key: say `[sync] key`".into());
    }
    if let Some(shape) = &contract.shape
        && shape.blueprint.is_empty()
    {
        wrong.push("`[shape] blueprint` is the blueprint, by its name, that shapes what came".into());
    }
    wrong
}

fn topical(topic: &str) -> bool {
    !topic.is_empty()
        && topic.split('.').all(|part| {
            !part.is_empty()
                && part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        })
}

fn named_well(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// What a value is changed by.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Trim,
    Duration,
    Waited,
    Hours,
    SecondsFromMs,
    First(usize),
    Lines,
    Split(String),
    Date(String),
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
            ("lines", None) => Change::Lines,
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

    /// The value changed, or why it cannot be.
    fn apply(&self, value: Value) -> Result<Value, String> {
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
/// it; one that does not fit left out, with why.
pub fn shape(contract: &Contract, data: &Map<String, Value>) -> Shaped {
    let mut shaped = Shaped::default();
    for field in &contract.fields {
        let Some(value) = at(data, &field.from).filter(|value| said(value)) else { continue };
        let changed = match Change::read(&field.change) {
            _ if field.change.is_empty() => Ok(value.clone()),
            Ok(change) => change.apply(value.clone()),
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

/// What `from` names in `data`: a name, or `a.b` for one inside another.
fn at<'a>(data: &'a Map<String, Value>, from: &str) -> Option<&'a Value> {
    if let Some(value) = data.get(from) {
        return Some(value);
    }
    let mut parts = from.split('.');
    let mut value = data.get(parts.next()?)?;
    for part in parts {
        value = value.get(part)?;
    }
    Some(value)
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
        "date" => match crate::fields::is_day(plain(&value).trim()) {
            true => Some(Value::String(plain(&value).trim().to_string())),
            false => return Err(format!("`{}` is no day written year-month-day, as 2026-11-30", shown())),
        },
        "choice" => match field.of.iter().find(|one| **one == plain(&value).trim()) {
            Some(one) => Some(Value::String(one.clone())),
            None => return Err(format!("`{}` is none of {}", shown(), field.of.join(", "))),
        },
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

/// A contract written as one text, in one order.
pub fn render(contract: &Contract) -> String {
    let mut out = String::new();
    let quoted = |text: &str| Value::String(text.to_string()).to_string();
    out.push_str(&format!("name = {}\nfills = {}\n", quoted(&contract.name), quoted(&contract.fills)));
    out.push_str(&format!("\n[source]\nkind = {}\n", quoted(&contract.source.kind)));
    if !contract.source.topic.is_empty() {
        out.push_str(&format!("topic = {}\n", quoted(&contract.source.topic)));
    }
    if !contract.source.path.is_empty() {
        out.push_str(&format!("path = {}\n", quoted(&contract.source.path)));
    }
    for (name, said) in [
        ("format", &contract.source.format),
        ("encoding", &contract.source.encoding),
        ("separator", &contract.source.separator),
    ] {
        if !said.is_empty() {
            out.push_str(&format!("{name} = {}\n", quoted(said)));
        }
    }
    if let Some(header) = contract.source.header {
        out.push_str(&format!("header = {header}\n"));
    }
    let sync = &contract.sync;
    out.push_str(&format!("\n[sync]\nwhen = {}\n", quoted(&sync.when)));
    if !sync.key.is_empty() {
        out.push_str(&format!("key = {}\n", quoted(&sync.key)));
    }
    out.push_str(&format!(
        "approve = {}\ndeletes = {}\nhistory = {}\n",
        quoted(&sync.approve),
        quoted(&sync.deletes),
        sync.history
    ));
    if !sync.makes {
        out.push_str("makes = false\n");
    }
    if let Some(shape) = &contract.shape {
        out.push_str(&format!("\n[shape]\nblueprint = {}\n", quoted(&shape.blueprint)));
        if !shape.with.is_empty() {
            let cells: Vec<String> = shape.with.iter().map(|(k, v)| format!("{k} = {}", inline(v))).collect();
            out.push_str(&format!("with = {{ {} }}\n", cells.join(", ")));
        }
    }
    for field in &contract.fields {
        out.push_str(&format!(
            "\n[[fields]]\nfrom = {}\nto = {}\nkind = {}\n",
            quoted(&field.from),
            quoted(&field.to),
            quoted(&field.kind)
        ));
        match field.of.as_slice() {
            [] => {}
            [one] if field.kind != "choice" => out.push_str(&format!("of = {}\n", quoted(one))),
            many => out.push_str(&format!(
                "of = [{}]\n",
                many.iter().map(|one| quoted(one)).collect::<Vec<_>>().join(", ")
            )),
        }
        if !field.change.is_empty() {
            out.push_str(&format!("change = {}\n", quoted(&field.change)));
        }
        if !field.colours.is_empty() {
            let each: Vec<String> = field
                .colours
                .iter()
                .map(|(option, colour)| format!("{option} = {}", quoted(colour)))
                .collect();
            out.push_str(&format!("colours = {{ {} }}\n", each.join(", ")));
        }
    }
    out
}

fn inline(value: &Value) -> String {
    match value {
        Value::Array(items) => format!("[{}]", items.iter().map(inline).collect::<Vec<_>>().join(", ")),
        Value::Object(cells) => {
            format!(
                "{{ {} }}",
                cells.iter().map(|(k, v)| format!("{k} = {}", inline(v))).collect::<Vec<_>>().join(", ")
            )
        }
        Value::Null => "\"\"".into(),
        other => other.to_string(),
    }
}

/// Says whether the cell `name` of a row of `fills` is what it may be.
pub fn fits(data: &Map<String, Value>, name: &str) -> Result<(), String> {
    let title = data.get("title").and_then(Value::as_str).unwrap_or_default().trim();
    match name {
        CONTRACT | "title" => {
            let text = data.get(CONTRACT).and_then(Value::as_str).unwrap_or_default();
            if text.trim().is_empty() {
                return Err("`contract` is the pipeline's contract, as TOML (`mw help pipeline`)".into());
            }
            let contract =
                read(text).map_err(|wrong| format!("its contract is refused: {}", wrong.join("; ")))?;
            match contract.name == title || title.is_empty() {
                true => Ok(()),
                false => Err(format!(
                    "its contract says `name = \"{}\"` and its row is called `{title}`: say the same in both",
                    contract.name
                )),
            }
        }
        _ => Ok(()),
    }
}

/// Why `contract` does not fit the table it fills as that table is (its
/// fields, each a name and a kind), a sentence each; nothing where it does.
pub fn fits_table(contract: &Contract, fields: &[crate::Field]) -> Vec<String> {
    contract
        .fields
        .iter()
        .filter_map(|field| match fields.iter().find(|one| one.name == field.to) {
            None => Some(format!(
                "`{}` has no field `{}`: add it to the table, or write to another",
                contract.fills, field.to
            )),
            Some(one) if one.kind != field.kind && !(one.kind == "text" && field.kind == "record") => {
                Some(format!(
                    "`{}` of `{}` is a {}, and the contract says {}",
                    field.to, contract.fills, one.kind, field.kind
                ))
            }
            Some(_) => None,
        })
        .collect()
}

/// Why each choice of `contract` may be what the table it fills does not
/// offer (its fields as they are now), a sentence each; nothing where
/// every one is offered. Asked as a contract is set: as a round runs,
/// a value the table refuses is left out of its row and said.
pub fn unoffered(contract: &Contract, fields: &[crate::Field]) -> Vec<String> {
    let mut wrong = Vec::new();
    for field in contract.fields.iter().filter(|field| field.kind == "choice") {
        let Some(one) = fields.iter().find(|one| one.name == field.to && one.kind == "choice") else {
            continue;
        };
        let lacking: Vec<String> =
            field.of.iter().filter(|word| !one.of.contains(word)).map(|word| format!("`{word}`")).collect();
        let them = match lacking.len() {
            0 => continue,
            1 => "it",
            _ => "them",
        };
        wrong.push(format!(
            "the contract's `{}` may be {}, which `{}` of `{}` does not offer (it offers {}): take {them} out of \
             the contract, or add {them} to the table's column first",
            field.to,
            lacking.join(", "),
            field.to,
            contract.fills,
            one.of.join(", ")
        ));
    }
    wrong
}

/// Why `contract` can write no row of the table it fills (its fields as
/// they are now): a column the table needs that no field of it writes, a
/// sentence naming each; nothing where it writes them all. A shape
/// blueprint is not asked: what it gives back is read only through the
/// contract's fields, so it writes no column they do not name. A contract
/// that makes no rows (`makes = false`) only changes those another makes,
/// so it is never the one a column waits on.
pub fn unwritten(contract: &Contract, fields: &[crate::Field]) -> Option<String> {
    if !contract.sync.makes {
        return None;
    }
    let needed: Vec<String> = fields
        .iter()
        .filter(|one| one.required && !contract.fields.iter().any(|field| field.to == one.name))
        .map(|one| format!("`{}`", one.name))
        .collect();
    let (them, each) = match needed.len() {
        0 => return None,
        1 => ("it", "for it"),
        _ => ("them", "for each"),
    };
    Some(format!(
        "`{}` needs {}, and the contract writes nothing to {them}, so no row of it could be written: add a field \
         to the contract {each} (its `to` the column's name), or make {them} not required in the table",
        contract.fills,
        needed.join(", ")
    ))
}
