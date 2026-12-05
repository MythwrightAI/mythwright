//! A file of a project read as rows: how its letters are written, what
//! it is (CSV and TSV, JSON, JSON Lines), what parts a line of it and
//! whether its first line names the columns, all guessed; its columns in
//! the order they come, each with what it holds; its rows, each a mapping
//! of the column to what it says; a sample; and its fingerprint, which
//! says whether it is the same file when it is read again to be loaded.
//!
//! Plain functions of a name and bytes, with their cases in the suite
//! (`read.rs`): nothing here reads a disk or a database.

use serde::Serialize;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use typed::guessed::{self, Column};

use crate::csv;

/// The most rows a file connected once may have, and the most bytes.
pub const MOST_ROWS: usize = 50_000;
pub const MOST_BYTES: u64 = 16 * 1024 * 1024;
/// How many rows of a sample an agent is shown, and the most letters of a value in it.
pub const SAMPLE_ROWS: usize = 20;
pub const SAMPLE_LETTERS: usize = 200;

/// A file read.
#[derive(Clone, Debug, Default)]
pub struct Rows {
    pub format: String,
    pub encoding: String,
    /// For CSV: what parts a line.
    pub separator: String,
    /// For CSV: whether the first line names the columns.
    pub header: Option<bool>,
    /// The columns, in the order they first come (a JSON object's names in
    /// the order of their letters: JSON keeps no other).
    pub columns: Vec<String>,
    pub rows: Vec<Map<String, Value>>,
}

/// What reading a file came to, as `source.read` says it.
#[derive(Clone, Debug, Serialize)]
pub struct Said {
    #[serde(flatten)]
    pub read: guessed::Read,
    pub bytes: u64,
    pub fingerprint: String,
    /// The first rows, each value cut short; nothing where only the names are sent.
    pub sample: Vec<Map<String, Value>>,
    pub names_only: bool,
    /// Whether a table keeps the file private: then only its names are sent.
    pub private: bool,
}

/// The fingerprint of a file: the SHA-256 of its bytes, in hex.
pub fn fingerprint(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The text of `bytes` and how its letters were written: UTF-8 (a mark
/// at its start taken off), UTF-16 where it begins with the mark that
/// says so, and where neither, each byte a letter (Latin-1).
pub fn decoded(bytes: &[u8]) -> (String, &'static str) {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return (String::from_utf8_lossy(rest).into_owned(), "utf-8");
    }
    let wide = |rest: &[u8], big: bool| -> String {
        let units = rest
            .as_chunks::<2>()
            .0
            .iter()
            .map(|two| if big { u16::from_be_bytes(*two) } else { u16::from_le_bytes(*two) });
        char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect()
    };
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return (wide(rest, false), "utf-16");
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return (wide(rest, true), "utf-16");
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => (text.to_string(), "utf-8"),
        Err(_) => (bytes.iter().map(|byte| char::from(*byte)).collect(), "latin-1"),
    }
}

/// What a file is, by the end of its name, else by how it begins.
pub fn format_of(path: &str, text: &str) -> Option<&'static str> {
    let ending = path.rsplit_once('.').map(|(_, ending)| ending.to_ascii_lowercase()).unwrap_or_default();
    match ending.as_str() {
        "csv" | "tsv" | "txt" => return Some("csv"),
        "json" => return Some("json"),
        "jsonl" | "ndjson" => return Some("jsonl"),
        _ => {}
    }
    let begins = text.trim_start();
    if begins.starts_with('[') {
        return Some("json");
    }
    if begins.starts_with('{') {
        // One object a line is JSON Lines; one written over several lines is JSON.
        let lines: Vec<&str> =
            begins.lines().map(str::trim).filter(|line| !line.is_empty()).take(3).collect();
        let each = lines.len() > 1 && lines.iter().all(|line| line.starts_with('{') && line.ends_with('}'));
        return Some(if each { "jsonl" } else { "json" });
    }
    (!begins.is_empty()).then_some("csv")
}

/// Reads `bytes`, the file at `path`, as rows; refused in a sentence
/// where it is none of what can be read, holds nothing, or holds more
/// than [`MOST_ROWS`].
pub fn read(path: &str, bytes: &[u8]) -> Result<Rows, String> {
    let rows = read_any(path, bytes)?;
    match (rows.format.is_empty(), rows.rows.is_empty()) {
        (true, _) => Err(format!("`{path}` holds nothing to read")),
        (_, true) => Err(format!("`{path}` has no rows to make a table of")),
        _ => Ok(rows),
    }
}

/// Reads `bytes` as [`read`] does, but a file of no rows, or of nothing at
/// all, is read as none: what a round of a file kept in sync is given,
/// whose guard asks before its rows are all taken away.
pub fn read_any(path: &str, bytes: &[u8]) -> Result<Rows, String> {
    let (text, encoding) = decoded(bytes);
    if text.trim().is_empty() {
        return Ok(Rows { encoding: encoding.to_string(), ..Rows::default() });
    }
    let format = format_of(path, &text).ok_or_else(|| format!("`{path}` holds nothing to read"))?;
    let mut rows = match format {
        "json" => json(path, &text)?,
        "jsonl" => lines(path, &text)?,
        _ => {
            let sep = if path.to_ascii_lowercase().ends_with(".tsv") { '\t' } else { csv::separator(&text) };
            parted(path, &text, sep)?
        }
    };
    rows.format = format.to_string();
    rows.encoding = encoding.to_string();
    Ok(rows)
}

fn too_many(path: &str) -> String {
    format!(
        "`{path}` has more than {MOST_ROWS} rows, and a file connected once has {MOST_ROWS} at most: connect a part \
         of it"
    )
}

/// Whether a first line names columns: every value said, none twice, and
/// none a number or a day, as names are not.
fn names_columns(first: &[String]) -> bool {
    let mut seen: Vec<&str> = Vec::new();
    first.iter().all(|value| {
        let value = value.trim();
        let fresh = !value.is_empty() && !seen.contains(&value);
        seen.push(value);
        fresh && guessed::kind_of(&[value.to_string()]).kind == "text"
    })
}

fn parted(path: &str, text: &str, sep: char) -> Result<Rows, String> {
    let (records, more) =
        csv::records(text, sep, MOST_ROWS + 1).map_err(|why| format!("`{path}` cannot be read: {why}"))?;
    if more || records.len() > MOST_ROWS + 1 {
        return Err(too_many(path));
    }
    let Some(first) = records.first() else { return Err(format!("`{path}` holds nothing to read")) };
    let header = names_columns(first);
    let width = records.iter().map(Vec::len).max().unwrap_or(0);
    let columns: Vec<String> = match header {
        true => first.iter().map(|name| name.trim().to_string()).collect(),
        false => (1..=width).map(|n| format!("column_{n}")).collect(),
    };
    let body = &records[usize::from(header)..];
    if body.len() > MOST_ROWS {
        return Err(too_many(path));
    }
    let rows = body
        .iter()
        .map(|record| {
            columns
                .iter()
                .zip(record)
                .filter(|(_, value)| !value.is_empty())
                .map(|(name, value)| (name.clone(), Value::String(value.clone())))
                .collect()
        })
        .collect();
    let separator = sep.to_string();
    Ok(Rows {
        format: String::new(),
        encoding: String::new(),
        separator,
        header: Some(header),
        columns,
        rows,
    })
}

/// The rows of JSON: a list of objects, or an object one of whose values
/// is such a list (`{ "data": [...] }`).
fn json(path: &str, text: &str) -> Result<Rows, String> {
    let value: Value = serde_json::from_str(text)
        .map_err(|error| format!("`{path}` is no JSON that can be read: {error}"))?;
    let list = match value {
        Value::Array(items) => items,
        Value::Object(cells) => cells
            .into_iter()
            .find_map(|(_, value)| match value {
                Value::Array(items) if items.iter().any(Value::is_object) => Some(items),
                _ => None,
            })
            .ok_or_else(|| format!("`{path}` holds no list of rows: it is read as a list of objects, or an object holding one"))?,
        _ => return Err(format!("`{path}` holds no list of rows: it is read as a list of objects, or an object holding one")),
    };
    objects(path, list.into_iter())
}

/// The rows of JSON Lines: an object a line.
fn lines(path: &str, text: &str) -> Result<Rows, String> {
    let mut items = Vec::new();
    for (at, line) in text.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()) {
        let value: Value = serde_json::from_str(line)
            .map_err(|error| format!("line {} of `{path}` is no JSON that can be read: {error}", at + 1))?;
        items.push(value);
        if items.len() > MOST_ROWS {
            return Err(too_many(path));
        }
    }
    objects(path, items.into_iter())
}

fn objects(path: &str, items: impl Iterator<Item = Value>) -> Result<Rows, String> {
    let mut columns: Vec<String> = Vec::new();
    let mut rows = Vec::new();
    for (at, item) in items.enumerate() {
        let Value::Object(cells) = item else {
            return Err(format!("row {} of `{path}` is no object of named values", at + 1));
        };
        for (name, value) in &cells {
            // An object inside is read a level down, its parts as `name.part`.
            let names: Vec<String> = match value {
                Value::Object(inner) if !inner.is_empty() => {
                    inner.keys().map(|part| format!("{name}.{part}")).collect()
                }
                _ => vec![name.clone()],
            };
            for one in names {
                if !columns.contains(&one) {
                    columns.push(one);
                }
            }
        }
        rows.push(cells);
        if rows.len() > MOST_ROWS {
            return Err(too_many(path));
        }
    }
    Ok(Rows {
        format: String::new(),
        encoding: String::new(),
        separator: String::new(),
        header: None,
        columns,
        rows,
    })
}

/// What `column` says in `row`, `a.b` a level down: nothing where nothing.
pub fn cell<'a>(row: &'a Map<String, Value>, column: &str) -> Option<&'a Value> {
    if let Some(value) = row.get(column) {
        return Some(value);
    }
    let (top, part) = column.split_once('.')?;
    row.get(top)?.get(part)
}

/// A value as a person reads it: words as they are, anything else as JSON.
pub fn words(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// Each column with what it holds and the kind it is guessed to be.
pub fn columns(rows: &Rows) -> Vec<Column> {
    rows.columns
        .iter()
        .map(|name| {
            let values: Vec<String> =
                rows.rows.iter().map(|row| cell(row, name).map(words).unwrap_or_default()).collect();
            let said: Vec<&String> = values.iter().filter(|value| !value.trim().is_empty()).collect();
            let mut distinct: Vec<&str> = said.iter().map(|value| value.as_str()).collect();
            distinct.sort_unstable();
            distinct.dedup();
            Column {
                name: name.clone(),
                filled: said.len(),
                distinct: distinct.len(),
                longest: said.iter().map(|value| value.chars().count()).max().unwrap_or(0),
                guess: guessed::kind_of(&values),
            }
        })
        .collect()
}

/// The first rows, each value cut to [`SAMPLE_LETTERS`] letters.
pub fn sample(rows: &Rows) -> Vec<Map<String, Value>> {
    rows.rows
        .iter()
        .take(SAMPLE_ROWS)
        .map(|row| {
            rows.columns
                .iter()
                .filter_map(|name| {
                    let value = words(cell(row, name)?);
                    let cut: String = value.chars().take(SAMPLE_LETTERS).collect();
                    let cut =
                        if cut.chars().count() < value.chars().count() { format!("{cut}…") } else { cut };
                    Some((name.clone(), Value::String(cut)))
                })
                .collect()
        })
        .collect()
}

/// What reading `bytes`, the file at `path`, says: what it is, its
/// columns, its sample unless only names are sent, its fingerprint.
pub fn said(
    path: &str,
    bytes: &[u8],
    (names_only, empty): (bool, bool),
    private: bool,
) -> Result<Said, String> {
    let rows = if empty { read_any(path, bytes)? } else { read(path, bytes)? };
    let read = guessed::Read {
        path: path.to_string(),
        format: rows.format.clone(),
        encoding: rows.encoding.clone(),
        separator: rows.separator.clone(),
        header: rows.header,
        rows: rows.rows.len(),
        columns: columns(&rows),
    };
    let names_only = names_only || private;
    Ok(Said {
        read,
        bytes: bytes.len() as u64,
        fingerprint: fingerprint(bytes),
        sample: if names_only { Vec::new() } else { sample(&rows) },
        names_only,
        private,
    })
}
