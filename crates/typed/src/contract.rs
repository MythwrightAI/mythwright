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

mod changing;
pub mod looked;
pub mod picked;
mod reading;
pub mod retained;

pub use changing::{Change, shape, shape_keyed, shape_recorded, took, waited};
pub use looked::Looked;
pub use picked::{Condition, MOST_CONDITIONS, Picked, picks};
pub use reading::{read, read_held};
pub use retained::Retain;

/// The model, and the table its rows are kept in.
pub const MODEL: &str = "fill";
pub const TABLE: &str = "fills";
/// The fields of a row of it, by name.
pub const CONTRACT: &str = "contract";
pub const ON: &str = "on";
/// What the `record.updated` of the write that turns a pipeline on says it was told, where what was said while it
/// was paused may not all be filled (card 1637): said with the switch, in its one write, or not at all.
pub const INCOMPLETE: &str = "incomplete";

/// What a source may be, in the order they come.
pub const SOURCES: [&str; 5] = ["event", "file", "url", "sqlite", "package"];
/// What a field may be.
pub const KINDS: [&str; 8] = ["text", "number", "flag", "date", "list", "choice", "record", "records"];
/// What a field's value may be changed by, a word or a word and what it
/// takes after a colon.
pub const CHANGES: [&str; 12] = [
    "trim",
    "duration",
    "waited",
    "hours",
    "seconds-from-ms",
    "moment-from-ms",
    "first:<n>",
    "lines",
    "split:<sep>",
    "date:<format>",
    "mask",
    "hash",
];
/// What a column kept masked holds in place of what came (card 1206, T6).
pub const MASKED: &str = "‹masked›";
/// The most fields a contract says.
pub const MOST_FIELDS: usize = 200;
/// The most items one event of a list of items carries, as the OpenTelemetry routes split a request (card 951): one
/// window of a write, so that a pipeline writes such an event as one.
pub const MOST_ITEMS: usize = 1_000;

/// What a field may read of an event as the daemon recorded it (`event = "actor"`), beside what it carries: who said
/// it, as the event's source says (a person as `user:<id>`, an agent, a key's device), which nothing that says it can set.
pub const EVENT_PARTS: [&str; 1] = ["actor"];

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
    /// How long its rows are kept (`[keep]`, card 951 O4): none where they are kept for ever.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep: Option<Keep>,
    /// The views its table is declared with (`[[views]]`): `all` alone where it says none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub views: Vec<Looked>,
    /// Where it keeps a table to the rows of its last days in place of filling one (`[retain]`, card 887): its
    /// `fills` is then the table it keeps, and it says no source, sync or field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retain: Option<Retain>,
}

impl Contract {
    /// What keeps its table to its last days, where it is a retention pipeline's.
    pub fn retains(&self) -> Option<&Retain> {
        self.retain.as_ref()
    }
}

/// How long the rows a pipeline fills are kept: a row not written for `days` goes to the Trash on its project's
/// night, a window at a time (`fill.expire`), and from there for good after `trash_days`, or the factory's own keep
/// where that is shorter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keep {
    pub days: u32,
    #[serde(default = "Keep::usual_trash_days")]
    pub trash_days: u32,
}

impl Keep {
    /// The most days a row may be kept: ten years.
    pub const MOST_DAYS: u32 = 3_650;
    /// The most days rows past their keep stay in the Trash.
    pub const MOST_TRASH_DAYS: u32 = 30;

    pub fn usual_trash_days() -> u32 {
        1
    }

    /// Before when a row was last written for it to be past its keep at `now`, in ms.
    pub fn cut(&self, now: i64) -> i64 {
        now - i64::from(self.days) * kernel::trash::DAY_MS
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub kind: String,
    /// For an event: its topic.
    #[serde(default)]
    pub topic: String,
    /// For an event that carries a list of items (what the OpenTelemetry routes say, card 951): the name of that
    /// list in its data. Each item is then a row, shaped by the fields as an event's data is, and the round writes
    /// them together (`fill.items`, `std/fill` 4). Empty where the event's data is the one row.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub items: String,
    /// For an event of items: which of them are rows (`[source] where`, card 1206), every part to hold, each a
    /// condition or a group of them joined by "and" or by "or" (card 1227); all of them where it says none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub r#where: Vec<Picked>,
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
    #[serde(default)]
    pub from: String,
    /// What it is read from in place of `from`, of the event as the daemon recorded it, never of what it carries:
    /// one of [`EVENT_PARTS`] (`actor`, who said it). Only of a pipeline that fills from an event (card 1637).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub event: String,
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
    /// What the field is for (`description = "..."`), and of a choice what
    /// each option means and a longer name of it (`descriptions = { c =
    /// "processors 16–23" }`, `labels`), as its table is declared where the
    /// pipeline declares it ([`crate::described`]).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub descriptions: std::collections::BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub labels: std::collections::BTreeMap<String, String>,
}

impl Filled {
    /// What its table's field is declared to say of itself beside its kind
    /// and what it offers: a choice's colours, what it is for, and what each
    /// of its options means and is called at length. Nothing it does not say.
    pub fn said(&self) -> serde_json::Map<String, Value> {
        let mut said = serde_json::Map::new();
        let choice = self.kind == "choice";
        if choice && !self.colours.is_empty() {
            said.insert("colours".into(), serde_json::json!(self.colours));
        }
        if !self.description.is_empty() {
            said.insert("description".into(), Value::from(self.description.clone()));
        }
        if !self.descriptions.is_empty() {
            said.insert("descriptions".into(), serde_json::json!(self.descriptions));
        }
        if !self.labels.is_empty() {
            said.insert("labels".into(), serde_json::json!(self.labels));
        }
        said
    }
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

/// What is wrong with a contract as read: a sentence each.
pub fn check(contract: &Contract) -> Vec<String> {
    if let Some(retain) = &contract.retain {
        return retained::check(contract, retain);
    }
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
    if !source.items.is_empty() {
        if source.kind != "event" {
            wrong.push(
                "`[source] items` is for an event that carries a list of rows: say it of `kind = \"event\"`"
                    .into(),
            );
        } else if !named_well(&source.items) {
            wrong.push(format!(
                "`[source] items` is `{}`, which is no name of what an event carries: lowercase letters, digits and \
                 `_`, a letter first, as `items`",
                source.items
            ));
        }
        if contract.shape.is_some() {
            wrong.push(
                "a contract whose event carries `items` is shaped by its fields alone: take `[shape]` out"
                    .into(),
            );
        }
    }
    let sync = &contract.sync;
    let when = sync.when.split_whitespace().next().unwrap_or_default();
    let file = source.kind == "file";
    match when {
        _ if file => {
            if let Err(why) = crate::when::of_file(&sync.when) {
                wrong.push(why);
            }
        }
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
    if file && when != "once" && crate::when::of_file(&sync.when).is_ok() && sync.key.is_empty() {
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
    wrong.extend(picked::check(contract));
    wrong.extend(looked::check(contract));
    if let Some(keep) = &contract.keep {
        if !(1..=Keep::MOST_DAYS).contains(&keep.days) {
            wrong.push(format!(
                "`[keep] days` is how many days a row not written since is kept, from 1 to {}: `days = 7`",
                Keep::MOST_DAYS
            ));
        }
        if keep.trash_days > Keep::MOST_TRASH_DAYS {
            wrong.push(format!(
                "`[keep] trash_days` is how many days rows past their keep stay in the Trash, from 0 to {}",
                Keep::MOST_TRASH_DAYS
            ));
        }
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
        match (field.from.is_empty(), field.event.as_str()) {
            (true, "") => wrong.push(format!("{named} says no `from`: what it is read from")),
            (false, "") => {}
            (false, _) => wrong.push(format!(
                "{named} says `from` and `event`: it is read from what came, or from the event as it was recorded"
            )),
            (true, part) if !EVENT_PARTS.contains(&part) => wrong.push(format!(
                "{named} reads `{part}` of the event, which is none of what the daemon records of one: {}",
                EVENT_PARTS.join(", ")
            )),
            (true, _) if contract.source.kind != "event" || !contract.source.items.is_empty() => {
                wrong.push(format!(
                    "{named} reads the event as it was recorded, which only a pipeline that fills a row from each \
                     event has (`[source] kind = \"event\"`, with no `items`)"
                ))
            }
            (true, _) => {}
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
        match Change::read(&field.change) {
            _ if field.change.is_empty() => {}
            Err(why) => wrong.push(format!("{named}: {why}")),
            Ok(Change::Mask | Change::Hash) if field.kind != "text" => wrong.push(format!(
                "{named} is kept masked or hashed, so it is a text: `kind = \"text\"`"
            )),
            Ok(Change::Hash) if contract.source.items.is_empty() => wrong.push(format!(
                "{named} is kept hashed with the project's key, which a pipeline of an event's items has (`[source] \
                 items`): mask it here (`change = \"mask\"`)"
            )),
            Ok(_) => {}
        }
        if field.kind == "choice" {
            wrong.extend(unkept(&named, &field.of));
        }
        if !field.colours.is_empty()
            && let Err(why) = crate::hues::declared(
                &field.to,
                &field.kind,
                &field.of.iter().map(|one| kernel::text::slug(one)).collect::<Vec<_>>(),
                Some(&serde_json::json!(field.colours)),
            )
        {
            wrong.push(why.message);
        }
        let of: Vec<String> = field.of.iter().map(|one| kernel::text::slug(one)).collect();
        if let Err(why) = crate::described::declared(&field.to, &field.kind, &of, &field.said()) {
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

pub(crate) fn named_well(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// A contract written as one text, in one order.
pub fn render(contract: &Contract) -> String {
    let mut out = String::new();
    let quoted = |text: &str| Value::String(text.to_string()).to_string();
    if let Some(retain) = &contract.retain {
        out.push_str(&format!("name = {}\n", quoted(&contract.name)));
        retained::render(retain, &mut out);
        return out;
    }
    out.push_str(&format!("name = {}\nfills = {}\n", quoted(&contract.name), quoted(&contract.fills)));
    out.push_str(&format!("\n[source]\nkind = {}\n", quoted(&contract.source.kind)));
    if !contract.source.topic.is_empty() {
        out.push_str(&format!("topic = {}\n", quoted(&contract.source.topic)));
    }
    if !contract.source.items.is_empty() {
        out.push_str(&format!("items = {}\n", quoted(&contract.source.items)));
    }
    picked::render(&contract.source, &mut out);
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
    if let Some(keep) = &contract.keep {
        out.push_str(&format!("\n[keep]\ndays = {}\ntrash_days = {}\n", keep.days, keep.trash_days));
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
            "\n[[fields]]\n{}\nto = {}\nkind = {}\n",
            match field.event.as_str() {
                "" => format!("from = {}", quoted(&field.from)),
                part => format!("event = {}", quoted(part)),
            },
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
        if !field.description.is_empty() {
            out.push_str(&format!("description = {}\n", quoted(&field.description)));
        }
        for (key, each) in [("descriptions", &field.descriptions), ("labels", &field.labels)] {
            if !each.is_empty() {
                let each: Vec<String> = each
                    .iter()
                    .map(|(option, words)| format!("{} = {}", quoted(option), quoted(words)))
                    .collect();
                out.push_str(&format!("{key} = {{ {} }}\n", each.join(", ")));
            }
        }
    }
    looked::render(contract, &mut out);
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

/// Why the options of a choice cannot each be kept as a table keeps one,
/// as lowercase words joined by dashes (`fields::read`; `daemon with a page`
/// is kept as `daemon-with-a-page`, card 996): one with no letter or digit,
/// which comes to nothing, and two that come to the same.
fn unkept(named: &str, of: &[String]) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut kept: Vec<(String, &str)> = Vec::new();
    for option in of {
        let word = kernel::text::slug(option);
        if word.is_empty() {
            wrong.push(format!(
                "{named} offers `{option}`, which has no letter or digit, and a table keeps a choice by its \
                 letters and digits: write it in some"
            ));
        } else if let Some((_, first)) = kept.iter().find(|(one, _)| *one == word) {
            wrong.push(format!(
                "{named} offers `{first}` and `{option}`, which a table keeps as one, `{word}`: offer one of them"
            ));
        } else {
            kept.push((word, option));
        }
    }
    wrong
}

/// Why `contract` does not fit the table it fills as that table is (its
/// fields, each a name and a kind), a sentence each; nothing where it does.
/// Words take what names a record and a date, written as words: a table
/// kept before its contract said a date (card 1093) is filled with dates
/// as words until its column is made a date (`studio::grown`).
pub fn fits_table(contract: &Contract, fields: &[crate::Field]) -> Vec<String> {
    contract
        .fields
        .iter()
        .filter_map(|field| match fields.iter().find(|one| one.name == field.to) {
            None => Some(format!(
                "`{}` has no field `{}`: add it to the table, or write to another",
                contract.fills, field.to
            )),
            Some(one)
                if one.kind != field.kind
                    && !(one.kind == "text" && ["record", "date"].contains(&field.kind.as_str())) =>
            {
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
        // Each kept as the table keeps a choice (card 996).
        let lacking: Vec<String> = field
            .of
            .iter()
            .filter(|word| !one.of.contains(&kernel::text::slug(word)))
            .map(|word| format!("`{word}`"))
            .collect();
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
    if !contract.sync.makes || contract.retain.is_some() {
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
