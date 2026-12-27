//! A settings file as text, and as the rows it says.
//!
//! A file is of one kind ([`KINDS`]: the team, the board, the pipelines,
//! the pages, the commands, the hosting), a table of rows for each table
//! of the project it mirrors, each row written `[[agents]]` with a cell to a line. A row is
//! known by its title (its `name` where its table has no title), so a
//! file names no record's number and carries from one project to
//! another; a cell naming rows of its own table (a kind's `parents`) names
//! them by their titles too. A cell that says nothing is left out, and so is what the
//! factory keeps on a row for itself (a cell that is `quiet`, `hidden`,
//! or records who wrote another).
//!
//! It is written in one order (tables as the kind lists them, rows as
//! the table orders them, its title first and then its cells as the
//! table lists them), so the same
//! rows are always the same bytes and a change is a line of a diff. It
//! is read strictly, every value checked as a write would check it, and
//! what is wrong is said a sentence a line. Nothing in it is worked out:
//! every value is what it is.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};
use toml::Spanned;
use typed::{Collection, Field};

/// A kind of settings file: what it is called, and the tables of a
/// project whose rows it says, in the order it says them.
#[derive(Debug)]
pub struct Kind {
    pub name: &'static str,
    /// The folder its files are in, under the product's: one file a
    /// definition, called after it (`teams/shop.toml`).
    pub folder: &'static str,
    pub tables: &'static [&'static str],
    /// What it is, as its first line says.
    pub about: &'static str,
    /// Whether it says the board's columns too (`columns = [...]`).
    pub columns: bool,
    /// Whether it says where the project's fleet reports too
    /// (`channel = "..."`; [`crate::reports`]).
    pub channel: bool,
}

/// Every kind of settings file, each a file of a project's.
pub const KINDS: &[Kind] = &[
    Kind {
        name: "keep-moving",
        folder: "keep-moving",
        tables: &["reminders"],
        about: "When the factory asks an agent again, who it asks and who hears if nothing moves.",
        columns: false,
        channel: false,
    },
    Kind {
        name: "team",
        folder: "teams",
        tables: &["agents"],
        about: "Who works the project's board, and where its fleet reports: a row is so many agents of one role.",
        columns: false,
        channel: true,
    },
    Kind {
        name: "board",
        folder: "boards",
        tables: &["kinds", "stages", "segments", "actions", "tells", "chain"],
        about: "How work goes on the project's board: its columns, the kinds its cards may be, what is done \
                with a card in each column, what more is done with it, what is pressed on it, and who is told.",
        columns: true,
        channel: false,
    },
    Kind {
        name: "pipelines",
        folder: "pipelines",
        tables: &["triggers", "fills"],
        about: "What runs the project's pipelines, and when; and the pipelines that fill its tables, each with its \
                contract (`mw help pipeline`).",
        columns: false,
        channel: false,
    },
    Kind {
        name: "pages",
        folder: "pages",
        tables: &[kernel::topics::visual::TABLE],
        about: "How the project's pages are written: whether a page's writer picks the passages a moving picture \
                would help most as it writes or revises the page, each made a visual, and how many at most a page. \
                Asking for a visual at will is never limited.",
        columns: false,
        channel: false,
    },
    Kind {
        name: "commands",
        folder: "commands",
        tables: &[kernel::fenced::TABLE],
        about: "What the commands the project's steps run are shown behind their wall: the toolchains found as the \
                factory started (`toolchains`), folders to read (`reads`) and to change (`changes`) besides, each \
                written from the top or from `~`, and whether its owner's own run with no wall (`wall = \"off\"`, \
                which counts only where the owner said it).",
        columns: false,
        channel: false,
    },
    Kind {
        name: "automations",
        folder: "automations",
        tables: &["automations"],
        about: "What is done by itself when a row of one of the project's tables is added, changed or comes to match: \
                `if` and `then` as JSON, as `mw help automations` says.",
        columns: false,
        channel: false,
    },
    Kind {
        name: "runs",
        folder: "runs",
        tables: &[typed::runs_kept::TABLE],
        about: "How long the project's runs are kept whole before they are packed into its archive, and when each \
                night they are packed: `whole_days` (or `always = true`), `at` with its zone, `within` in minutes. \
                What it does not say is the factory's (`mw help logs`).",
        columns: false,
        channel: false,
    },
    Kind {
        name: "process",
        folder: "process",
        tables: &[typed::run_mode::TABLE],
        about: "How the project's work is run: `mode` is `guided` (a person approves each gate of a guided process), \
                `autopilot` (the default: a gate passes as its checks pass), `agent` (its agent decides) or `direct` \
                (you direct it). The record is kept in every mode.",
        columns: false,
        channel: false,
    },
    Kind {
        name: "hosting",
        folder: "hosting",
        tables: &["flags"],
        about: "The project's feature flags: what each is. What one says in an environment is kept there.",
        columns: false,
        channel: false,
    },
];

/// What a team file's `channel` is, said where it is not that.
pub const CHANNEL_IS: &str = "`channel` is the channel the project's fleet reports in, by its name, as `channel = \"general\"`; \
                              left out, it reports in the project's own";

/// The most sentences a refusal says; the rest are counted.
const MOST_SAID: usize = 20;

/// What a table is called in a file, where that is not its own name: the
/// board's `steps` are today's `segments`.
const SAID_AS: &[(&str, &str)] = &[("segments", "steps")];

/// What `table` is called in a file.
pub fn said_as(table: &str) -> &str {
    SAID_AS.iter().find(|(own, _)| *own == table).map_or(table, |(_, said)| said)
}

/// The table a file calls `said`.
pub fn table_called(said: &str) -> &str {
    SAID_AS.iter().find(|(_, called)| *called == said).map_or(said, |(own, _)| own)
}

/// The kind of file of this name, as `team`, `teams` or `team.toml`.
pub fn kind(name: &str) -> Option<&'static Kind> {
    let name = name.strip_suffix(".toml").unwrap_or(name);
    KINDS.iter().find(|kind| kind.name == name || kind.folder == name)
}

/// The folder of a project's settings files, from the top of its folder.
pub fn folder() -> &'static str {
    brand::ID
}

/// Where `project`'s file of a kind is, from the top of its folder: its
/// definition is called after the project.
pub fn path_of(kind: &Kind, project: &str) -> String {
    format!("{}/{}/{project}.toml", folder(), kind.folder)
}

/// The kind of file at `path` of a project, and the definition it is
/// called after, where it is one.
pub fn at(path: &str) -> Option<(&'static Kind, &str)> {
    let rest = path.strip_prefix(folder())?.strip_prefix('/')?;
    let (folder, name) = rest.split_once('/')?;
    let name = name.strip_suffix(".toml").filter(|name| !name.contains('/'))?;
    KINDS.iter().find(|kind| kind.folder == folder).map(|kind| (kind, name))
}

/// Which kind of file says the rows of `table`.
pub fn of_table(table: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|kind| kind.tables.contains(&table))
}

/// The cell a row of `collection` is known by: its title, or its name.
pub fn key_of(collection: &Collection) -> Option<&'static str> {
    ["title", "name"].into_iter().find(|name| collection.field(name).is_some())
}

/// Whether `field` names rows of its own table (`record`, `records`), which
/// a file says by their titles, as it knows each row (a kind's `parents`).
fn named_here(collection: &Collection, field: &Field) -> bool {
    field.points_at() == Some(collection.name.as_str())
}

/// A value naming rows, each said as `to` says it; one it does not know
/// as it was.
fn renamed(value: &Value, to: impl Fn(&str) -> Option<String>) -> Value {
    let one = |said: &str| Value::String(to(said.trim()).unwrap_or_else(|| said.to_string()));
    match value {
        Value::String(said) => one(said),
        Value::Array(all) => Value::Array(
            all.iter().map(|item| item.as_str().map(one).unwrap_or_else(|| item.clone())).collect(),
        ),
        other => other.clone(),
    }
}

/// Whether a file says this field of a row: not what the factory keeps
/// on a row for itself.
pub fn said_here(field: &Field) -> bool {
    !field.quiet && !field.hidden && field.writer_of.is_none()
}

/// A value as a file says it, or nothing where it says nothing: empty
/// text, an empty list and nothing at all are the same, and a number
/// that is whole is written whole.
pub fn plain(value: &Value) -> Option<Value> {
    match value {
        Value::Null => None,
        Value::String(text) if text.trim().is_empty() => None,
        Value::Array(items) if items.is_empty() => None,
        Value::Number(number) => match number.as_f64() {
            Some(float) if float.fract() == 0.0 && float.abs() < 9.0e15 && !number.is_i64() => {
                Some(Value::from(float as i64))
            }
            _ => Some(value.clone()),
        },
        Value::Array(items) => {
            Some(Value::Array(items.iter().map(|item| plain(item).unwrap_or(Value::Null)).collect()))
        }
        other => Some(other.clone()),
    }
}

/// One row as a file says it: the cells it says, the line it begins at,
/// and each cell's line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub line: usize,
    pub cells: Map<String, Value>,
    pub lines: BTreeMap<String, usize>,
}

/// A table as a file says it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    pub name: String,
    /// The cells a row says, in the order they are written in: what it
    /// is known by, then the rest as the table lists them.
    pub order: Vec<String>,
    pub rows: Vec<Row>,
    /// Rows of the table that are not said, since nothing names them
    /// one way: with no title, or a title another row has too.
    pub unnamed: usize,
}

/// What a file says of the rows: the board's columns, where it says
/// them, the channel the fleet reports in, where it is not the
/// project's own, and its tables.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows {
    pub columns: Option<Vec<String>>,
    /// The colour each of the board's columns is drawn in, of those drawn
    /// in one (`typed::hues::of_columns`), where the file says its columns.
    pub colours: Option<Vec<(String, String)>>,
    /// By its name; nothing for the project's own.
    pub channel: Option<String>,
    /// What moving a card that waits on cards not done to where cards are
    /// begun does (`blocked_start`, `typed::depends::Start`), where the
    /// board has dependencies: the board's file says it.
    pub blocked_start: Option<String>,
    /// What becomes of a card in Backlog once the last card it waits on is
    /// done (`freed`, `typed::depends::Freed`): `ready` where the board moves
    /// it there, as whoever applies the file may; nothing for the usual.
    pub freed: Option<String>,
    pub tables: Vec<Table>,
}

/// What `colours` is, said where it is something else.
const COLOURS_ARE: &str = "`colours` is the colour each of the board's columns is drawn in, as \
     `colours = { backlog = \"grey\", done = \"green\" }`";

/// What a file says: the version it was written from, and the rows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    pub version: Option<i64>,
    pub rows: Rows,
}

/// The rows of `collection` as a file says them, in the table's order.
pub fn table_of(collection: &Collection, records: &[studio::Record]) -> Table {
    let mut records: Vec<&studio::Record> = records.iter().collect();
    records.sort_by(|a, b| a.position.total_cmp(&b.position).then(a.number.cmp(&b.number)));
    let key = key_of(collection);
    let named = |record: &studio::Record| -> Option<String> {
        let said = plain(record.data.get(key?)?)?;
        Some(said.as_str()?.trim().to_string())
    };
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for record in &records {
        if let Some(name) = named(record) {
            *seen.entry(name).or_default() += 1;
        }
    }
    // A row another of the table names is said by its title too, where only it is called so.
    let titles: BTreeMap<String, String> = records
        .iter()
        .filter_map(|record| {
            named(record).filter(|name| seen[name] == 1).map(|name| (record.id.clone(), name))
        })
        .collect();
    let mut table = Table { name: collection.name.clone(), order: order_of(collection), ..Table::default() };
    for record in records {
        match named(record) {
            Some(name) if seen[&name] == 1 => {}
            _ => {
                table.unnamed += 1;
                continue;
            }
        }
        let mut cells = Map::new();
        for field in collection.fields.iter().filter(|field| said_here(field)) {
            if let Some(value) = record.data.get(&field.name).and_then(plain) {
                let value = match named_here(collection, field) {
                    true => renamed(&value, |id| titles.get(id).cloned()),
                    false => value,
                };
                cells.insert(field.name.clone(), value);
            }
        }
        table.rows.push(Row { cells, ..Row::default() });
    }
    table
}

/// The cells a row of `collection` is written with, in order: what it
/// is known by first, then the rest as its table lists them.
fn order_of(collection: &Collection) -> Vec<String> {
    let key = key_of(collection);
    let rest = collection.fields.iter().filter(|field| said_here(field) && Some(field.name.as_str()) != key);
    key.map(str::to_string).into_iter().chain(rest.map(|field| field.name.clone())).collect()
}

/// The file of `kind` written from `version`, saying `rows`.
pub fn render(kind: &Kind, name: &str, version: i64, rows: &Rows) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# {}", kind.about);
    let _ = writeln!(
        out,
        "# It says the project's rows, and the rows say it: changed here and applied (`{cli} settings apply`), \
         or changed anywhere else, each is written to the other. A row is known by its title.",
        cli = brand::CLI
    );
    let _ = writeln!(out, "kind = \"{}\"", kind.name);
    let _ = writeln!(out, "name = {}", quoted(name));
    let _ = writeln!(out, "version = {version}");
    out.push_str(&body(rows));
    out
}

/// What a file says beyond its kind and version: what two files are
/// compared by.
pub fn body(rows: &Rows) -> String {
    let mut out = String::new();
    if let Some(columns) = &rows.columns {
        let _ = writeln!(out, "columns = {}", written(&Value::from(columns.clone())));
    }
    if let Some(colours) = rows.colours.as_ref().filter(|colours| !colours.is_empty()) {
        let each: Vec<String> =
            colours.iter().map(|(column, hue)| format!("{} = {}", key(column), quoted(hue))).collect();
        let _ = writeln!(out, "colours = {{ {} }}", each.join(", "));
    }
    if let Some(channel) = &rows.channel {
        let _ = writeln!(out, "channel = {}", quoted(channel));
    }
    if let Some(start) = &rows.blocked_start {
        let _ = writeln!(out, "blocked_start = {}", quoted(start));
    }
    if let Some(freed) = &rows.freed {
        let _ = writeln!(out, "freed = {}", quoted(freed));
    }
    for table in &rows.tables {
        if table.unnamed > 0 {
            let _ = write!(
                out,
                "\n# `{}` has {} row(s) that are not said here: with no title, or one another row has too. \
                 Give each a title of its own to have it here.\n",
                said_as(&table.name),
                table.unnamed
            );
        }
        for row in &table.rows {
            let _ = write!(out, "\n[[{}]]\n", key(said_as(&table.name)));
            let ordered = table.order.iter().filter_map(|name| Some((name, row.cells.get(name)?)));
            let rest = row.cells.iter().filter(|(name, _)| !table.order.contains(name));
            for (name, value) in ordered.chain(rest) {
                let _ = writeln!(out, "{} = {}", key(name), written(value));
            }
        }
    }
    out
}

/// A key as TOML writes it: bare where it can be.
pub fn key(name: &str) -> String {
    let bare = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if bare { name.to_string() } else { quoted(name) }
}

/// A value as TOML writes it.
pub fn written(value: &Value) -> String {
    match value {
        Value::String(text) if text.contains('\n') => lines(text),
        Value::String(text) => quoted(text),
        Value::Number(number) => match (number.as_i64(), number.as_f64()) {
            (Some(whole), _) => whole.to_string(),
            (None, Some(float)) if float.is_finite() => {
                let said = float.to_string();
                if said.contains(['.', 'e', 'E']) { said } else { format!("{said}.0") }
            }
            _ => number.to_string(),
        },
        Value::Bool(flag) => flag.to_string(),
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(written).collect();
            format!("[{}]", items.join(", "))
        }
        Value::Object(cells) => {
            let cells: Vec<String> =
                cells.iter().map(|(name, value)| format!("{} = {}", key(name), written(value))).collect();
            format!("{{ {} }}", cells.join(", "))
        }
        Value::Null => "\"\"".to_string(),
    }
}

/// Text as a basic string of one line.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Text of several lines as a basic string of several, which is read
/// back as exactly that text: the line break after the opening quotes
/// is not part of it, and a quote beside another, or last, is escaped.
fn lines(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::from("\"\"\"\n");
    for (at, c) in chars.iter().enumerate() {
        match c {
            '"' if chars.get(at + 1) == Some(&'"')
                || at + 1 == chars.len()
                || (at > 0 && chars[at - 1] == '"') =>
            {
                out.push_str("\\\"")
            }
            '\\' => out.push_str("\\\\"),
            '\r' => out.push_str("\\r"),
            '\n' | '\t' => out.push(*c),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04X}", *c as u32);
            }
            c => out.push(*c),
        }
    }
    out.push_str("\"\"\"");
    out
}

/// What is at the top of a file: a list of rows, or one value.
enum Top {
    Rows(Vec<Spanned<Element>>),
    Value(toml::Value),
}

/// One thing of a list: a row, or a value.
enum Element {
    Row(BTreeMap<Spanned<String>, Spanned<toml::Value>>),
    Value(toml::Value),
}

struct TopVisitor;
struct ElementVisitor;

macro_rules! scalars {
    ($out:expr) => {
        fn visit_bool<E: de::Error>(self, value: bool) -> Result<Self::Value, E> {
            Ok($out(toml::Value::Boolean(value)))
        }
        fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
            Ok($out(toml::Value::Integer(value)))
        }
        fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
            Ok($out(toml::Value::Integer(value as i64)))
        }
        fn visit_f64<E: de::Error>(self, value: f64) -> Result<Self::Value, E> {
            Ok($out(toml::Value::Float(value)))
        }
        fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
            Ok($out(toml::Value::String(value.to_string())))
        }
        fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
            Ok($out(toml::Value::String(value)))
        }
    };
}

impl<'de> Visitor<'de> for ElementVisitor {
    type Value = Element;
    fn expecting(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result {
        out.write_str("a row or a value")
    }
    scalars!(Element::Value);
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Element, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element::<toml::Value>()? {
            items.push(item);
        }
        Ok(Element::Value(toml::Value::Array(items)))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Element, A::Error> {
        let mut row = BTreeMap::new();
        while let Some(name) = map.next_key::<Spanned<String>>()? {
            row.insert(name, map.next_value::<Spanned<toml::Value>>()?);
        }
        Ok(Element::Row(row))
    }
}

impl<'de> de::Deserialize<'de> for Element {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Element, D::Error> {
        deserializer.deserialize_any(ElementVisitor)
    }
}

impl<'de> Visitor<'de> for TopVisitor {
    type Value = Top;
    fn expecting(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result {
        out.write_str("a list of rows or a value")
    }
    scalars!(Top::Value);
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Top, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element::<Spanned<Element>>()? {
            items.push(item);
        }
        Ok(Top::Rows(items))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Top, A::Error> {
        let mut table = toml::Table::new();
        while let Some(name) = map.next_key::<String>()? {
            table.insert(name, map.next_value::<toml::Value>()?);
        }
        Ok(Top::Value(toml::Value::Table(table)))
    }
}

impl<'de> de::Deserialize<'de> for Top {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Top, D::Error> {
        deserializer.deserialize_any(TopVisitor)
    }
}

/// The line `offset` of `text` is on, from 1.
pub fn line_at(text: &str, offset: usize) -> usize {
    text.get(..offset.min(text.len())).unwrap_or(text).matches('\n').count() + 1
}

/// A value of a file as the rows keep it.
fn kept(value: toml::Value) -> Value {
    match value {
        toml::Value::String(text) => Value::String(text),
        toml::Value::Integer(whole) => Value::from(whole),
        toml::Value::Float(float) => serde_json::Number::from_f64(float).map_or(Value::Null, Value::Number),
        toml::Value::Boolean(flag) => Value::Bool(flag),
        toml::Value::Datetime(when) => Value::String(when.to_string()),
        toml::Value::Array(items) => Value::Array(items.into_iter().map(kept).collect()),
        toml::Value::Table(cells) => {
            Value::Object(cells.into_iter().map(|(name, value)| (name, kept(value))).collect())
        }
    }
}

/// The word nearest `wrong` of `known`, where one is near enough to have
/// been meant.
pub fn nearest<'a>(wrong: &str, known: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let apart = |a: &str, b: &str| {
        let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
        let mut last: Vec<usize> = (0..=b.len()).collect();
        for (i, ca) in a.iter().enumerate() {
            let mut now = vec![i + 1];
            for (j, cb) in b.iter().enumerate() {
                let swapped = last[j] + usize::from(ca != cb);
                now.push(swapped.min(last[j + 1] + 1).min(now[j] + 1));
            }
            last = now;
        }
        last[b.len()]
    };
    known
        .into_iter()
        .map(|word| (apart(wrong, word), word))
        .filter(|(apart, word)| *apart <= 2.max(word.len() / 4))
        .min()
        .map(|(_, word)| word)
}

/// Reads a file of `kind` strictly, against the tables `collections` the
/// project has: what it says, or every sentence of what is wrong with
/// it, each naming its line.
pub fn read(kind: &Kind, text: &str, collections: &[Collection]) -> Result<Said, Vec<String>> {
    let top: BTreeMap<Spanned<String>, Spanned<Top>> = match toml::from_str(text) {
        Ok(top) => top,
        Err(wrong) => {
            let line = wrong.span().map_or(1, |span| line_at(text, span.start));
            return Err(vec![format!("line {line}: this is not TOML as it is written: {}", wrong.message())]);
        }
    };
    let mut wrong = Vec::new();
    let mut said = Said::default();
    let mut tables: BTreeMap<usize, Table> = BTreeMap::new();
    for (name, value) in top {
        let line = line_at(text, name.span().start);
        let (name, value) = (name.into_inner(), value.into_inner());
        match (name.as_str(), value) {
            ("kind", Top::Value(toml::Value::String(said))) if said == kind.name => {}
            ("kind", Top::Value(other)) => wrong.push(format!(
                "line {line}: this is a {kind} file, under `{folder}/{kinds}/`, and it says it is of {other}: say \
                 `kind = \"{kind}\"`, or put it where a file of that kind goes",
                kind = kind.name,
                folder = folder(),
                kinds = kind.folder,
                other = written(&kept(other)),
            )),
            ("name", Top::Value(toml::Value::String(named))) => match collections.first() {
                Some(collection) if collection.project != named => wrong.push(format!(
                    "line {line}: this file says it is `{named}`'s, and it is `{project}`'s: say `name = \"{project}\"`",
                    project = collection.project
                )),
                _ => {}
            },
            ("name", _) => wrong.push(format!("line {line}: `name` is whose the file is, a project's name, as text")),
            ("version", Top::Value(toml::Value::Integer(version))) if version >= 0 => said.version = Some(version),
            ("version", _) => wrong.push(format!(
                "line {line}: `version` is the whole number of the rows this file was written from, as `version = 3`"
            )),
            ("columns", Top::Rows(columns)) if kind.columns => {
                let named: Vec<String> = columns
                    .iter()
                    .filter_map(|column| match column.get_ref() {
                        Element::Value(toml::Value::String(word)) if !word.trim().is_empty() => Some(word.trim().to_string()),
                        _ => None,
                    })
                    .collect();
                if named.len() != columns.len() || named.is_empty() {
                    wrong.push(format!(
                        "line {line}: `columns` is the board's columns, left to right, each a word, as `columns = [\"ready\", \"done\"]`"
                    ));
                } else {
                    said.rows.columns = Some(named);
                }
            }
            ("columns", _) if kind.columns => wrong.push(format!(
                "line {line}: `columns` is the board's columns, left to right, each a word, as `columns = [\"ready\", \"done\"]`"
            )),
            // Each column's colour, checked as it is read; the columns it names, as it is applied.
            ("colours", Top::Value(toml::Value::Table(each))) if kind.columns => {
                let mut colours = Vec::new();
                for (column, hue) in each {
                    match hue {
                        toml::Value::String(word) => match typed::hues::column_hue(&column, &word) {
                            Ok(hue) => colours.push((column, hue)),
                            Err(why) => wrong.push(format!("line {line}: {}", why.message)),
                        },
                        _ => wrong.push(format!("line {line}: {COLOURS_ARE}")),
                    }
                }
                said.rows.colours = Some(colours);
            }
            ("colours", _) if kind.columns => wrong.push(format!("line {line}: {COLOURS_ARE}")),
            ("channel", Top::Value(toml::Value::String(named))) if kind.channel => {
                let named = named.trim().trim_start_matches('#').trim();
                said.rows.channel = (!named.is_empty()).then(|| named.to_string());
            }
            ("channel", _) if kind.channel => wrong.push(format!("line {line}: {CHANNEL_IS}")),
            // The board's file, which says its columns, says this of it too.
            ("blocked_start", Top::Value(toml::Value::String(word))) if kind.columns => {
                match typed::depends::Start::read(&word) {
                    // The usual is what saying nothing says, and is written so.
                    Ok(start) => {
                        said.rows.blocked_start =
                            (start != typed::depends::Start::Allow).then(|| start.word().to_string());
                    }
                    Err(_) => wrong.push(format!("line {line}: {}", typed::depends::Start::wrong(&word))),
                }
            }
            ("freed", Top::Value(toml::Value::String(word))) if kind.columns => {
                match typed::depends::Freed::read(&word) {
                    Ok(freed) => said.rows.freed = (freed != typed::depends::Freed::WORDS[0]).then(|| freed.into()),
                    Err(wrong_word) => wrong.push(format!("line {line}: {}", wrong_word.message)),
                }
            }
            ("freed", _) if kind.columns => {
                wrong.push(format!("line {line}: {}", typed::depends::Freed::wrong("a list")))
            }
            ("blocked_start", other) if kind.columns => {
                let other = match other {
                    Top::Value(value) => written(&kept(value)),
                    Top::Rows(_) => "a list".into(),
                };
                wrong.push(format!("line {line}: {}", typed::depends::Start::wrong(&other)));
            }
            (name, value) => match kind.tables.iter().position(|table| *table == table_called(name)) {
                None => {
                    let said = kind.tables.iter().map(|table| said_as(table));
                    let tops = ["kind", "name", "version", "columns", "colours", "channel", "blocked_start", "freed"];
                    let near = nearest(name, said.clone().chain(tops.into_iter().filter(|top| match *top {
                        "columns" | "colours" | "blocked_start" | "freed" => kind.columns,
                        "channel" => kind.channel,
                        _ => true,
                    })));
                    wrong.push(format!(
                        "line {line}: a {} file has no `{name}`{}; it says {}",
                        kind.name,
                        near.map(|near| format!(" (did you mean `{near}`?)")).unwrap_or_default(),
                        said.map(|table| format!("`{table}`")).collect::<Vec<_>>().join(", ")
                    ));
                }
                Some(order) => match (collections.iter().find(|collection| collection.name == table_called(name)), value) {
                    (None, _) => wrong.push(format!(
                        "line {line}: the project has no table `{name}`, so no row of one can be said here: \
                         what makes it has not been applied to this project"
                    )),
                    (Some(collection), Top::Rows(rows)) => {
                        let table = rows_of(collection, rows, text, &mut wrong);
                        tables.insert(order, table);
                    }
                    (Some(_), Top::Value(_)) => wrong.push(format!(
                        "line {line}: `{name}` is a list of rows, each begun with a line `[[{name}]]` and a cell to a line after it"
                    )),
                },
            },
        }
    }
    if !wrong.is_empty() {
        if wrong.len() > MOST_SAID {
            let more = wrong.len() - MOST_SAID;
            wrong.truncate(MOST_SAID);
            wrong.push(format!("and {more} more"));
        }
        return Err(wrong);
    }
    said.rows.tables = tables.into_values().collect();
    Ok(said)
}

/// The rows a file says of `collection`, each cell checked as a write
/// would check it; what is wrong is put in `wrong`.
fn rows_of(
    collection: &Collection,
    rows: Vec<Spanned<Element>>,
    text: &str,
    wrong: &mut Vec<String>,
) -> Table {
    let table = said_as(&collection.name);
    let key = key_of(collection);
    let mut table_said =
        Table { name: collection.name.clone(), order: order_of(collection), ..Table::default() };
    let mut named: BTreeMap<String, usize> = BTreeMap::new();
    for element in rows {
        let line = line_at(text, element.span().start);
        let cells = match element.into_inner() {
            Element::Row(cells) => cells,
            Element::Value(value) => {
                let value = written(&kept(value));
                wrong.push(format!("line {line}: `{table}` is a list of rows, and this is a value, {value}"));
                continue;
            }
        };
        let mut row = Row { line, ..Row::default() };
        for (name, value) in cells {
            let line = line_at(text, name.span().start);
            let name = name.into_inner();
            let Some(field) = collection.field(&name) else {
                let near = nearest(
                    &name,
                    collection
                        .fields
                        .iter()
                        .filter(|field| said_here(field))
                        .map(|field| field.name.as_str()),
                );
                wrong.push(format!(
                    "line {line}: `{table}` has no column `{name}`{}",
                    near.map(|near| format!("; did you mean `{near}`?")).unwrap_or_default()
                ));
                continue;
            };
            if !said_here(field) {
                wrong.push(format!(
                    "line {line}: `{name}` of `{table}` is what the factory keeps of a row for itself, and is not said here"
                ));
                continue;
            }
            match typed::fields::fits(collection, field, kept(value.into_inner())) {
                Ok(value) => {
                    if let Some(value) = plain(&value) {
                        row.cells.insert(name.clone(), value);
                    }
                    row.lines.insert(name, line);
                }
                Err(refused) => wrong.push(format!("line {line}, in `{table}`: {}", refused.message)),
            }
        }
        let title = key.and_then(|key| row.cells.get(key)).and_then(Value::as_str).map(str::trim);
        match (key, title) {
            (Some(key), None) => wrong.push(format!(
                "line {line}: a row of `{table}` with no `{key}`: each row is known here by its {key}, so give it one"
            )),
            (None, _) => wrong.push(format!(
                "line {line}: a row of `{table}` is known by its title or its name, and `{table}` has neither"
            )),
            (Some(key), Some(title)) => {
                if let Some(first) = named.insert(title.to_string(), line) {
                    wrong.push(format!(
                        "line {line}: a second row of `{table}` whose {key} is `{title}` (the first is at line {first}): \
                         a row is known by its {key}, so each says one of its own"
                    ));
                }
            }
        }
        for field in collection.fields.iter().filter(|field| field.required && said_here(field)) {
            if !row.cells.contains_key(&field.name) && Some(field.name.as_str()) != key {
                wrong.push(format!("line {line}: a row of `{table}` needs `{}`", field.name));
            }
        }
        table_said.rows.push(row);
    }
    table_said
}

/// What a row of the file comes to against the rows of its table.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// A row the table has not got, with the cells it says.
    Add { table: String, line: usize, cells: Map<String, Value> },
    /// A row it has, with each cell that is to be other than it is (one
    /// the file leaves out is emptied).
    Change { table: String, line: usize, id: String, cells: Map<String, Value> },
    /// A row it has that the file does not say.
    Remove { table: String, id: String, called: String },
}

/// What the file's `said` of `collection` changes of its `records`: rows
/// it names that differ, rows it names that are not there, and rows that
/// are there that it does not name. A row nothing names one way (with no
/// title, or one another row has too) is left as it is.
pub fn changes(said: &Table, collection: &Collection, records: &[studio::Record]) -> Vec<Change> {
    let key = key_of(collection).unwrap_or("title");
    let title = |record: &studio::Record| {
        record
            .data
            .get(key)
            .and_then(plain)
            .and_then(|title| title.as_str().map(|title| title.trim().to_string()))
    };
    let mut by_title: BTreeMap<String, Vec<&studio::Record>> = BTreeMap::new();
    let mut ordered: Vec<&studio::Record> = records.iter().collect();
    ordered.sort_by(|a, b| a.position.total_cmp(&b.position).then(a.number.cmp(&b.number)));
    for record in &ordered {
        if let Some(title) = title(record) {
            by_title.entry(title).or_default().push(record);
        }
    }
    // A row the file names in a cell of another, by its title, is named by its id; one called so by
    // no row of the table, or by several, is left as it was said, and the write says it names nothing.
    let ids = |title: &str| match by_title.get(title).map(Vec::as_slice) {
        Some([record]) => Some(record.id.clone()),
        _ => None,
    };
    let mut changes = Vec::new();
    let mut named = std::collections::BTreeSet::new();
    for row in &said.rows {
        let Some(name) = row.cells.get(key).and_then(Value::as_str).map(str::trim) else { continue };
        named.insert(name.to_string());
        match by_title.get(name).map(Vec::as_slice) {
            Some([record]) => {
                let mut cells = Map::new();
                for field in collection.fields.iter().filter(|field| said_here(field)) {
                    let now = record.data.get(&field.name).and_then(plain);
                    let wanted =
                        row.cells.get(&field.name).map(|value| match named_here(collection, field) {
                            true => renamed(value, ids),
                            false => value.clone(),
                        });
                    if now != wanted {
                        cells.insert(field.name.clone(), wanted.unwrap_or(Value::Null));
                    }
                }
                // Applying a team also confirms the writer of unchanged rows.
                if !cells.is_empty()
                    || (collection.name == "agents" && collection.takes.as_deref() == Some("agents:write"))
                {
                    let (table, line, id) = (collection.name.clone(), row.line, record.id.clone());
                    changes.push(Change::Change { table, line, id, cells });
                }
            }
            // Several rows of the table are called so: none of them is
            // this one more than the others, and none is changed.
            Some(_) => {}
            None => {
                let mut cells = row.cells.clone();
                for field in collection.fields.iter().filter(|field| named_here(collection, field)) {
                    if let Some(value) = cells.get_mut(&field.name) {
                        *value = renamed(value, ids);
                    }
                }
                changes.push(Change::Add { table: collection.name.clone(), line: row.line, cells });
            }
        }
    }
    for (name, records) in &by_title {
        if let [record] = records.as_slice()
            && !named.contains(name)
        {
            changes.push(Change::Remove {
                table: collection.name.clone(),
                id: record.id.clone(),
                called: name.clone(),
            });
        }
    }
    changes
}
