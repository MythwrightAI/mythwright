//! A document as the file it is: a Markdown file, with what is kept of
//! it beyond its heading and its body in a block of settings at its head,
//! or beside it in the factory's own data where its library says so
//! (`studio::documents`, which makes a record of one, offers what is here
//! under the names it had), and any HTML comments it begins with, such as
//! the mark that says it is public ([`MARK`]). Functions of a file's text
//! and of the folder it is in, and nothing of the table it is a record of.

use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use kernel::{Error, Result};
use projects::{MAX_FILE_BYTES, resolve, walk};
use serde_json::{Map, Value, json};

/// What a document's file ends in.
pub const ENDING: &str = ".md";

/// Whether a path within a library is a document's: a Markdown file whose
/// name can be written in an id.
pub fn is_document(path: &str) -> bool {
    path.ends_with(ENDING) && path.len() > ENDING.len() && !path.contains(':')
}

/// A file's name without its ending: what a document with no heading is called.
pub fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.strip_suffix(ENDING).unwrap_or(name)
}

/// How a document says it is public on its first line, where a guide of
/// a repository says so: a comment, which a repository's page of the file
/// does not show, where a block of settings is shown as a table above the
/// text. It is the block's `public: true` for whatever reads the document
/// (`manual::guides::MARK` is the same, for the guides built in).
pub const MARK: &str = "<!-- public -->";

/// The name of the field the mark says something of.
pub const MARKED: &str = "public";

/// A document's text as its parts: the HTML comments it begins with
/// (`lead`, a line each as written, the mark among them where it has it),
/// the lines of the block of settings at its head, the comments between
/// that and its heading, the heading it begins with, and the rest. A
/// comment before the heading is no part of what the document says, so
/// the heading after it is still its title. The rest (`body`) is as
/// written but for the blank lines before and after it: a space at the end
/// of its last line is kept, so that what a page saves as it is typed (a
/// word and the space after it) is what is read back (card 847).
pub struct Parts {
    pub lead: Vec<String>,
    pub head: Vec<String>,
    pub between: Vec<String>,
    pub heading: Option<String>,
    pub body: String,
}

impl Parts {
    /// Whether it has [`MARK`] among the comments it begins with.
    pub fn marked(&self) -> bool {
        self.lead.iter().any(|line| line.trim() == MARK)
    }

    /// What its block of settings says of `name`, as it is written.
    pub fn said(&self, name: &str) -> Option<&str> {
        let line = self.head.iter().find(|line| named(line) == Some(name))?;
        line.split_once(':').map(|(_, said)| said.trim())
    }
}

/// The HTML comments `text` begins with, each a run of whole lines (blank
/// lines before each are passed over), and what is after them. A comment
/// that something else follows on the line it ends on is no comment of
/// its own, and is where the text begins.
fn comments(text: &str) -> (Vec<String>, &str) {
    let mut found = Vec::new();
    let mut rest = text;
    loop {
        let from = rest.trim_start_matches('\n');
        if !from.starts_with("<!--") {
            break;
        }
        let Some(end) = from.find("-->").map(|at| at + 3) else { break };
        let (tail, next) = from[end..].split_once('\n').unwrap_or((&from[end..], ""));
        if !tail.trim().is_empty() {
            break;
        }
        found.extend(from[..end].lines().map(str::to_string));
        rest = next;
    }
    match found.is_empty() {
        true => (found, text),
        false => (found, rest),
    }
}

pub fn parts(text: &str) -> Parts {
    let text = text.replace("\r\n", "\n");
    let (lead, rest) = comments(&text);
    // The block is at the very head, or after the comments a file begins with.
    let from = if lead.is_empty() { rest } else { rest.trim_start_matches('\n') };
    let (head, rest) = match from.strip_prefix("---\n").and_then(|after| after.split_once("\n---")) {
        // The closing line is three dashes and nothing else.
        Some((head, rest)) if rest.is_empty() || rest.starts_with('\n') => {
            (head.lines().map(str::to_string).collect(), rest)
        }
        _ => (Vec::new(), from),
    };
    let (between, rest) = match head.is_empty() {
        true => (Vec::new(), rest),
        false => comments(rest),
    };
    let rest = rest.trim_start_matches('\n');
    let (heading, body) = match rest.strip_prefix("# ") {
        Some(after) => match after.split_once('\n') {
            Some((heading, body)) => (Some(heading.trim().to_string()), body),
            None => (Some(after.trim().to_string()), ""),
        },
        None => (None, rest),
    };
    Parts { lead, head, between, heading, body: body_of(body).to_string() }
}

/// A document's words without the blank lines before and after them: the spaces of its first and last lines are
/// its own. Nothing but blanks is nothing.
pub fn body_of(text: &str) -> &str {
    let mut lines = text.split_inclusive('\n').scan(0, |at, line| {
        let from = *at;
        *at += line.len();
        Some((from, line))
    });
    let said: Vec<(usize, &str)> = lines.by_ref().filter(|(_, line)| !line.trim().is_empty()).collect();
    match (said.first(), said.last()) {
        (Some((start, _)), Some((last, line))) => {
            &text[*start..last + line.trim_end_matches(['\n', '\r']).len()]
        }
        _ => "",
    }
}

/// `text` with [`MARK`] on its first line, or without it: what is
/// changed of a file to say it is public, or no longer, and nothing else
/// of it. Saying what it says already is the text as it is.
pub fn marking(text: &str, on: bool) -> String {
    let first = text.split_once('\n').map_or(text, |(first, _)| first);
    let marked = first.trim_end_matches('\r').trim() == MARK;
    match (on, marked) {
        (true, true) | (false, false) => text.to_string(),
        (true, false) if text.is_empty() => format!("{MARK}\n"),
        (true, false) => {
            let gap = if text.starts_with('\n') || text.starts_with("\r\n") { "" } else { "\n" };
            format!("{MARK}\n{gap}{text}")
        }
        // The mark goes with the blank line it was set apart by.
        (false, true) => {
            let rest = text.split_once('\n').map_or("", |(_, rest)| rest);
            rest.strip_prefix("\r\n").or_else(|| rest.strip_prefix('\n')).unwrap_or(rest).to_string()
        }
    }
}

/// What a document's own block of settings says of `name`, whether or not
/// its library keeps a field called that: `true` for `public: true`, and
/// for [`MARK`] on its first line where its block says nothing of it.
pub fn setting(text: &str, name: &str) -> Option<String> {
    let parts = parts(text);
    if let Some(said) = parts.said(name) {
        return Some(said.trim_matches(['"', '\'']).to_string());
    }
    (name == MARKED && parts.marked()).then(|| "true".to_string())
}

/// The lines of a document's own block of settings, as they are written.
pub fn head(text: &str) -> Vec<String> {
    parts(text).head
}

/// The name a line of the block of settings is about.
pub fn named(line: &str) -> Option<&str> {
    line.split_once(':').map(|(name, _)| name.trim())
}

/// What a line of the block says, as a field of the `kind` it is about
/// keeps it. It is read forgivingly: a person wrote it, and `tags: [a, b]` is a list.
pub fn held(kind: &str, written: &str) -> Value {
    let written = written.trim();
    let read: Option<Value> = serde_json::from_str(written).ok();
    let bare = |word: &str| word.trim().trim_matches(['"', '\'']).to_string();
    match (kind, read) {
        ("list" | "records", Some(Value::Array(items))) => Value::Array(items),
        ("list" | "records", _) => {
            let inside = written.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')).unwrap_or(written);
            json!(inside.split(',').map(bare).filter(|word| !word.is_empty()).collect::<Vec<_>>())
        }
        ("number", Some(Value::Number(number))) => Value::Number(number),
        ("flag", Some(Value::Bool(flag))) => Value::Bool(flag),
        ("number" | "flag", _) => Value::Null,
        (_, Some(Value::String(text))) => Value::String(text),
        _ if written.is_empty() => Value::Null,
        _ => Value::String(written.to_string()),
    }
}

/// A value as a line of the block of settings says it.
pub fn line_of(name: &str, value: &Value) -> String {
    let plain = |text: &str| {
        !text.is_empty()
            && text.trim() == text
            && !text.contains(['\n', '"', '#', ':'])
            && serde_json::from_str::<Value>(text).is_err()
    };
    match value {
        Value::String(text) if plain(text) => format!("{name}: {text}"),
        other => format!("{name}: {other}"),
    }
}

pub fn nothing(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.trim().is_empty(),
        Value::Array(items) => items.is_empty(),
        _ => false,
    }
}

/// When a file was made and last written, in milliseconds.
pub fn stamps(meta: &std::fs::Metadata) -> (i64, i64) {
    let millis = |at: std::io::Result<std::time::SystemTime>| {
        at.ok().and_then(|at| at.duration_since(UNIX_EPOCH).ok()).map(|since| since.as_millis() as i64)
    };
    let updated = millis(meta.modified()).unwrap_or(0);
    (millis(meta.created()).unwrap_or(updated), updated)
}

/// Where a new document is to be, from what was said of it: the `path`
/// given, else its title as a file's name.
pub fn path_for(data: &Map<String, Value>) -> Result<String> {
    let said = |name: &str| data.get(name).and_then(Value::as_str).unwrap_or_default().trim();
    let wanted = match said("path") {
        "" => kernel::text::slug(said("title")),
        path => path.trim_end_matches('/').to_string(),
    };
    if wanted.is_empty() {
        return Err(Error::invalid("a document needs a title, or a `path`, for its file to be named by"));
    }
    let wanted = if wanted.ends_with(ENDING) { wanted } else { format!("{wanted}{ENDING}") };
    let sound = Path::new(&wanted).components().all(|part| matches!(part, Component::Normal(_)));
    if !sound || !is_document(&wanted) || wanted.contains('\\') {
        return Err(Error::invalid(format!(
            "`{wanted}` is not where a document can be: say a file's name, with the folders it is in before it and `/` between them, such as `guides/install`, and no `:` in it"
        )));
    }
    Ok(wanted)
}

/// The folder a library is the documents of, and every folder under it
/// that is listed: what is followed to be told that a document changed.
pub fn folders(root: &Path) -> Vec<PathBuf> {
    let mut found = vec![root.to_path_buf()];
    found.extend(walk(root).into_iter().filter(|entry| entry.dir).map(|entry| root.join(entry.path)));
    found
}

/// Every document under `root` as its file is now: where it is in the
/// library, and its text. One too large to be a document has no text.
pub fn texts(root: &Path) -> Vec<(String, String, std::fs::Metadata)> {
    let mut found = Vec::new();
    for entry in walk(root).into_iter().filter(|entry| !entry.dir && is_document(&entry.path)) {
        // Through `resolve`, so that a link in the folder that leads out
        // of it is not read as a document of it.
        let Ok(file) = resolve(root, &entry.path) else { continue };
        let Ok(meta) = std::fs::metadata(&file) else { continue };
        let text = match meta.len() <= MAX_FILE_BYTES {
            true => std::fs::read_to_string(&file).unwrap_or_default(),
            false => String::new(),
        };
        found.push((entry.path, text, meta));
    }
    found
}
