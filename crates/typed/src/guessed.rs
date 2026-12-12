//! A file made a table (smart connect): what kind each of its columns
//! is, guessed from its values with no agent ([`kind_of`]); the contract
//! that guess comes to, the floor offered where no agent proposes better
//! ([`floor`], [`kept_in_sync`]); what a contract for a file must be beside
//! what every contract must be ([`file_source`], [`for_file`]); and what one
//! contract changed from another, a sentence each ([`changed`]), so that a
//! person approving an agent's proposal sees what it did to the guess.
//! A file kept in sync whose shape changed is said so ([`crate::reshaped`]).
//!
//! Plain values all of it, with their cases in the studio suite
//! (`connects.rs`), as the contract's are.

use serde::{Deserialize, Serialize};

use crate::contract::{Contract, Filled, Source, Sync};

/// How a file may be written.
pub const FORMATS: [&str; 3] = ["csv", "json", "jsonl"];
/// How its letters may be.
pub const ENCODINGS: [&str; 3] = ["utf-8", "utf-16", "latin-1"];
/// What may part a line of a CSV file: a comma, a semicolon, a tab, a bar.
pub const SEPARATORS: [&str; 4] = [",", ";", "\t", "|"];
/// The most values a column may have for it to be guessed a choice.
pub const MOST_CHOICES: usize = 10;
/// The longest a choice is guessed to be.
const LONGEST_CHOICE: usize = 40;
/// Names a field of a table is not given, being what every row has
/// beside its fields: such a column is written to `file_<name>`.
const ROWS_OWN: [&str; 10] = [
    "id",
    "project",
    "collection",
    "number",
    "position",
    "created",
    "updated",
    "created_by",
    "edited",
    "edited_by",
];

/// What a column was guessed to be: its kind, what a choice may be, and
/// what its values are changed by to be that kind.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Guess {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub of: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub change: String,
}

/// One column of a file, as reading it found it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Column {
    /// As the file names it (its header, a JSON key, `column_3`).
    pub name: String,
    /// How many rows say something in it, and how many different things.
    pub filled: usize,
    pub distinct: usize,
    /// The longest value it holds, in letters.
    pub longest: usize,
    pub guess: Guess,
}

/// What a file is, as it was read: enough for its floor and its checks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Read {
    pub path: String,
    pub format: String,
    pub encoding: String,
    #[serde(default)]
    pub separator: String,
    #[serde(default)]
    pub header: Option<bool>,
    pub rows: usize,
    pub columns: Vec<Column>,
}

impl Read {
    /// The source a contract for this file says, as it was read.
    pub fn source(&self) -> Source {
        Source {
            kind: "file".into(),
            topic: String::new(),
            items: String::new(),
            r#where: Vec::new(),
            path: self.path.clone(),
            format: self.format.clone(),
            encoding: self.encoding.clone(),
            separator: self.separator.clone(),
            header: self.header,
        }
    }
}

fn number(value: &str) -> bool {
    let value = value.trim();
    // A number written with a nought first (a postcode, an account) is
    // words: as a number it would lose the nought.
    let whole = value.trim_start_matches(['-', '+']);
    if whole.len() > 1 && whole.starts_with('0') && !whole.starts_with("0.") {
        return false;
    }
    value.parse::<f64>().is_ok_and(f64::is_finite)
        && !value.eq_ignore_ascii_case("nan")
        && !value.contains("inf")
}

fn flag(value: &str) -> bool {
    matches!(value.trim().to_ascii_lowercase().as_str(), "true" | "false" | "yes" | "no")
}

/// A day written `2026-11-30`.
fn iso_day(value: &str) -> bool {
    crate::fields::is_day(value.trim())
}

/// A day written with its parts apart (`30/11/2026`, `11.30.2026`): the
/// three numbers and what parts them.
fn parted_day(value: &str) -> Option<(u32, u32, char)> {
    let value = value.trim();
    let sep = value.chars().find(|c| !c.is_ascii_digit())?;
    if !['/', '.', '-'].contains(&sep) {
        return None;
    }
    let parts: Vec<&str> = value.split(sep).collect();
    match parts.as_slice() {
        [a, b, year]
            if (1..=2).contains(&a.len())
                && (1..=2).contains(&b.len())
                && year.len() == 4
                && year.chars().all(|c| c.is_ascii_digit()) =>
        {
            let (a, b) = (a.parse::<u32>().ok()?, b.parse::<u32>().ok()?);
            (a >= 1 && b >= 1 && a <= 31 && b <= 31 && (a <= 12 || b <= 12)).then_some((a, b, sep))
        }
        _ => None,
    }
}

/// What kind a column is, from its values in the order they came (each
/// as it is written; nothing for an empty cell): a number, a flag, a day
/// (written another way than year-month-day, with the change that reads
/// it), a choice of a few values said often, or else words.
pub fn kind_of(values: &[String]) -> Guess {
    let said: Vec<&str> = values.iter().map(|value| value.trim()).filter(|value| !value.is_empty()).collect();
    let guess = |kind: &str| Guess { kind: kind.into(), ..Guess::default() };
    if said.is_empty() {
        return guess("text");
    }
    if said.iter().all(|value| number(value)) {
        return guess("number");
    }
    if said.iter().all(|value| flag(value)) {
        return guess("flag");
    }
    if said.iter().all(|value| iso_day(value)) {
        return guess("date");
    }
    let parted: Option<Vec<(u32, u32, char)>> = said.iter().map(|value| parted_day(value)).collect();
    if let Some(days) = parted {
        let sep = days[0].2;
        if days.iter().all(|day| day.2 == sep) {
            // Month first only where a first part is never past twelve and a second one is.
            let month_first = days.iter().all(|day| day.0 <= 12) && days.iter().any(|day| day.1 > 12);
            let (first, second) = if month_first { ("%m", "%d") } else { ("%d", "%m") };
            return Guess {
                kind: "date".into(),
                of: Vec::new(),
                change: format!("date:{first}{sep}{second}{sep}%Y"),
            };
        }
    }
    let mut distinct: Vec<&str> = Vec::new();
    for value in &said {
        if !distinct.contains(value) {
            distinct.push(value);
            if distinct.len() > MOST_CHOICES {
                break;
            }
        }
    }
    let few = distinct.len() <= MOST_CHOICES && distinct.len() >= 2 && said.len() >= 2 * distinct.len() + 2;
    if few && distinct.iter().all(|value| value.chars().count() <= LONGEST_CHOICE) {
        return Guess {
            kind: "choice".into(),
            of: distinct.iter().map(|one| one.to_string()).collect(),
            change: String::new(),
        };
    }
    guess("text")
}

/// The name a column is written to: lowercase letters, digits and `_`, a
/// letter first; not one `taken` already, nor one every row has itself.
pub fn field_name(column: &str, at: usize, taken: &[String]) -> String {
    let mut name = String::new();
    for c in column.trim().chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            name.push(c);
        } else if !name.ends_with('_') {
            name.push('_');
        }
    }
    let mut name = name.trim_matches('_').to_string();
    if name.is_empty() {
        name = format!("column_{}", at + 1);
    } else if name.starts_with(|c: char| c.is_ascii_digit()) {
        name = format!("n_{name}");
    }
    if ROWS_OWN.contains(&name.as_str()) {
        name = format!("file_{name}");
    }
    numbered(&name, taken, "_")
}

/// `name`, or the first of `name<sep>2`, `name<sep>3` … not in `taken`.
fn numbered(name: &str, taken: &[String], sep: &str) -> String {
    let mut n = 1;
    let mut named = name.to_string();
    while taken.contains(&named) {
        n += 1;
        named = format!("{name}{sep}{n}");
    }
    named
}

/// What a file is called without its folders or ending: `customers 2024`.
fn stem(path: &str) -> String {
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    stem.replace(['_', '-'], " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The contract a file read so comes to with no agent: called after the
/// file, filling a table of a name the project has not got (`tables`), a
/// pipeline of a name it has not got (`pipelines`), each column a field
/// of the kind guessed; read once, every row added.
pub fn floor(read: &Read, tables: &[String], pipelines: &[String]) -> Contract {
    let stem = stem(&read.path);
    let mut title: String = stem.chars().take(70).collect();
    if let Some(first) = title.chars().next() {
        title = first.to_uppercase().chain(title.chars().skip(1)).collect();
    }
    if title.is_empty() {
        title = "Connected".into();
    }
    let slug = match kernel::text::slug(&stem) {
        slug if slug.is_empty() => "connected".to_string(),
        slug => slug,
    };
    let mut names: Vec<String> = Vec::new();
    let fields = read
        .columns
        .iter()
        .enumerate()
        .take(crate::contract::MOST_FIELDS)
        .map(|(at, column)| {
            let to = field_name(&column.name, at, &names);
            names.push(to.clone());
            Filled {
                from: column.name.clone(),
                to,
                kind: column.guess.kind.clone(),
                of: column.guess.of.clone(),
                change: column.guess.change.clone(),
                ..Default::default()
            }
        })
        .collect();
    Contract {
        name: numbered(&title, pipelines, " "),
        fills: numbered(&slug, tables, "-"),
        source: read.source(),
        sync: Sync { when: "once".into(), ..Sync::default() },
        fields,
        shape: None,
        keep: None,
        views: Vec::new(),
        retain: None,
    }
}

/// What is wrong with a file's source as a contract says it, beside what
/// every contract is checked for: a sentence each.
pub fn file_source(contract: &Contract) -> Vec<String> {
    let source = &contract.source;
    let mut wrong = Vec::new();
    let path = source.path.trim();
    if path.is_empty() {
        wrong.push("`[source] path` is where the file is, from the top of the project's folder".into());
    } else if path.starts_with('/') || path.split(['/', '\\']).any(|part| part == "..") {
        wrong.push(format!("`[source] path` is `{path}`, which is not a file of the project's folder"));
    }
    if !FORMATS.contains(&source.format.as_str()) {
        wrong.push(format!(
            "`[source] format` is `{}`, which is none of {}",
            source.format,
            FORMATS.join(", ")
        ));
    }
    if !source.encoding.is_empty() && !ENCODINGS.contains(&source.encoding.as_str()) {
        wrong.push(format!(
            "`[source] encoding` is `{}`, which is none of {}",
            source.encoding,
            ENCODINGS.join(", ")
        ));
    }
    if source.format == "csv" && !SEPARATORS.contains(&source.separator.as_str()) {
        wrong.push(format!(
            "`[source] separator` is what parts a line of the file: a comma, a semicolon, a tab or a bar, and \
             it is `{}`",
            source.separator
        ));
    }
    if let Some(field) =
        contract.fields.iter().find(|field| field.kind == "record" || field.kind == "records")
    {
        wrong.push(format!(
            "not yet: the field `{}` names rows of another table, which a file connected once does not do",
            field.to
        ));
    }
    if contract.shape.is_some() {
        wrong.push("not yet: a file connected once is shaped by its fields alone, with no `[shape]`".into());
    }
    wrong
}

/// Why `contract` cannot be what makes a table of the file `read`: its
/// source not the file's as it was read, a column it reads that the file
/// has not got, a table or a pipeline of its name the project has already
/// (`tables`, `pipelines`). A sentence each; nothing where it can.
pub fn for_file(contract: &Contract, read: &Read, tables: &[String], pipelines: &[String]) -> Vec<String> {
    let mut wrong = Vec::new();
    if contract.source != read.source() {
        wrong.push(format!(
            "its `[source]` is the file as it was read, and stays so: kind \"file\", path \"{}\", format \"{}\"",
            read.path, read.format
        ));
    }
    if let Err(why) = crate::when::of_file(&contract.sync.when) {
        wrong.push(why);
    }
    let columns: Vec<&str> = read.columns.iter().map(|column| column.name.as_str()).collect();
    for field in &contract.fields {
        let top = field.from.split('.').next().unwrap_or_default();
        if !columns.contains(&field.from.as_str()) && !columns.contains(&top) {
            wrong.push(format!(
                "the field `{}` is read from `{}`, which is no column of the file",
                field.to, field.from
            ));
        }
    }
    let fills = kernel::text::slug(&contract.fills);
    if tables.contains(&fills) {
        wrong.push(format!(
            "the project has a table called `{fills}` already: fill another (`fills = \"...\"`)"
        ));
    }
    if pipelines.iter().any(|one| one.trim() == contract.name.trim()) {
        wrong.push(format!(
            "the project has a pipeline called `{}` already: call this one something else",
            contract.name
        ));
    }
    wrong
}

/// The contract in an agent's answer: its block of TOML (fenced and
/// marked `toml`, or the first fenced block), or the whole answer where it
/// is nothing else; nothing where it is empty.
pub fn in_answer(reply: &str) -> Option<String> {
    let blocks: Vec<(&str, &str)> = reply
        .split("```")
        .enumerate()
        .filter(|(at, _)| at % 2 == 1)
        .map(|(_, block)| block.split_once('\n').unwrap_or((block, "")))
        .collect();
    let found = blocks
        .iter()
        .find(|(said, _)| said.trim().eq_ignore_ascii_case("toml"))
        .or(blocks.first())
        .map(|(_, body)| body.to_string())
        .unwrap_or_else(|| reply.to_string());
    (!found.trim().is_empty()).then(|| found.trim().to_string() + "\n")
}

/// What `now` changed of `was`, a sentence each, in the order its parts
/// are written: so that whoever approves an agent's contract sees what it
/// did to the guess.
pub fn changed(was: &Contract, now: &Contract) -> Vec<String> {
    let mut said = Vec::new();
    if was.name != now.name {
        said.push(format!("Called it {} (the guess was {}).", now.name, was.name));
    }
    if was.fills != now.fills {
        said.push(format!("Fills a table called `{}` (the guess was `{}`).", now.fills, was.fills));
    }
    if was.sync.key != now.sync.key {
        said.push(match now.sync.key.as_str() {
            "" => "Knows no row by a field.".into(),
            key => format!("Knows a row by `{key}`."),
        });
    }
    for old in &was.fields {
        let new: Vec<&Filled> = now.fields.iter().filter(|field| field.from == old.from).collect();
        let Some(first) = new.first() else {
            said.push(format!("Leaves out the column `{}`.", old.from));
            continue;
        };
        if first.to != old.to {
            said.push(format!("Writes `{}` to `{}` (the guess was `{}`).", old.from, first.to, old.to));
        }
        if first.kind != old.kind || first.of != old.of {
            let what = match (first.kind.as_str(), first.of.is_empty()) {
                ("choice", false) => format!("a choice of {}", first.of.join(", ")),
                (kind, _) => {
                    format!("{} {kind}", if kind.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" })
                }
            };
            said.push(format!("Takes `{}` as {what} (the guess was {}).", old.from, old.kind));
        }
        if first.change != old.change {
            said.push(match first.change.as_str() {
                "" => format!("Changes nothing of `{}` (the guess was {}).", old.from, old.change),
                change => format!("Changes `{}` by `{change}`.", old.from),
            });
        }
        for more in new.iter().skip(1) {
            said.push(format!("Also writes `{}` to `{}`, as {}.", old.from, more.to, more.kind));
        }
    }
    for field in now.fields.iter().filter(|field| !was.fields.iter().any(|old| old.from == field.from)) {
        said.push(format!("Writes `{}` to `{}`, as {}.", field.from, field.to, field.kind));
    }
    said
}
