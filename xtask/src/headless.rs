//! The `headless` gate: what the client does, the command line does by a named command.
//!
//! Every route the web client calls (read from `ui/src` by `sent`) is held to be sent by a command of the
//! command line (read from `crates/cli` and `crates/commanded` the same way), or to be listed in [`FILE`] under
//! the heading that says why not: the client's own plumbing, served to a browser only, reached another way by
//! a command it names, or still to close. What is still to close only shrinks: its rows are held to a room
//! that is lowered as each is closed, so a new route the client calls is given its command, or listed for a
//! reason that is no gap. A row of a route a command now sends, or the client no longer calls, is taken out.
//!
//! What the client keeps in the browser alone (`localStorage`, `sessionStorage`) is no route, and no command
//! can read it: each file of the client that keeps something there is listed too, with what it keeps and why
//! it is kept there.

use std::collections::{BTreeMap, BTreeSet};

use crate::lexed::{Language, lexed};
use crate::sent::{Bindings, METHODS, Routes, Side, imports, sent};

/// The list of what the client reaches that no command sends.
pub const FILE: &str = "docs/api/headless.md";

/// Why a route the client calls is sent by no command.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Why {
    /// The client's own working: typing, presence, live editing, batched reads, a first run's defaults.
    Plumbing,
    /// Served to a browser only: a picture, a page in a frame, a stream a command cannot follow.
    Browser,
    /// A named command reaches the same end by another route or on this machine; the row names it.
    Elsewhere,
    /// Still to close: something a person does on purpose, with no command yet.
    Gap,
}

/// The headings of [`FILE`], each with what it lists.
pub const HEADINGS: &[(&str, Option<Why>)] = &[
    ("The client's own plumbing", Some(Why::Plumbing)),
    ("Served to a browser only", Some(Why::Browser)),
    ("Reached another way", Some(Why::Elsewhere)),
    ("Still to close", Some(Why::Gap)),
    ("Kept in the browser alone", None),
];

/// What a file of the client keeps in the browser alone is, as a row of [`FILE`] says.
pub const KEPT: &[&str] = &["layout", "copy", "page", "gap"];

/// A route listed, by its line.
#[derive(Debug, Clone)]
pub struct Listed {
    pub line: usize,
    pub method: String,
    pub route: String,
    pub why: Why,
    /// The rest of the row: the command, for one reached another way.
    pub said: String,
}

/// A file of the client listed as keeping something in the browser alone.
#[derive(Debug, Clone)]
pub struct Stored {
    pub line: usize,
    pub file: String,
    pub kind: String,
}

/// What [`FILE`] lists, with what cannot be read of it.
pub fn listed(text: &str) -> (Vec<Listed>, Vec<Stored>, Vec<String>) {
    let mut routes = Vec::new();
    let mut stored = Vec::new();
    let mut problems = Vec::new();
    let mut under: Option<Option<Why>> = None;
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if let Some(heading) = line.strip_prefix("## ") {
            under = HEADINGS.iter().find(|(said, _)| *said == heading.trim()).map(|(_, why)| *why);
            if under.is_none() {
                problems.push(format!(
                    "{FILE}:{number}: `## {heading}` is no heading of the list; its headings are {}",
                    HEADINGS.iter().map(|(said, _)| format!("`{said}`")).collect::<Vec<_>>().join(", ")
                ));
            }
            continue;
        }
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = trimmed.trim_matches('|').split('|').map(str::trim).collect();
        let first = cells.first().copied().unwrap_or("");
        if !first.starts_with('`') {
            continue;
        }
        let first = first.trim_matches('`');
        match under {
            Some(Some(why)) => {
                let Some((method, route)) =
                    first.split_once(' ').filter(|(method, _)| METHODS.contains(method))
                else {
                    problems.push(format!(
                        "{FILE}:{number}: a row begins with its route in backticks, as `GET /api/me`: `{first}` is none"
                    ));
                    continue;
                };
                let said = cells[1..].join(" | ");
                routes.push(Listed { line: number, method: method.into(), route: route.into(), why, said });
            }
            Some(None) => {
                let kind = cells.get(1).copied().unwrap_or("").trim_matches('`').to_string();
                if !KEPT.contains(&kind.as_str()) {
                    problems.push(format!(
                        "{FILE}:{number}: what `{first}` keeps is one of {}: `{kind}` is none",
                        KEPT.join(", ")
                    ));
                }
                stored.push(Stored { line: number, file: first.to_string(), kind });
            }
            None => problems.push(format!("{FILE}:{number}: a row under no heading of the list")),
        }
    }
    (routes, stored, problems)
}

/// Where the client calls a route, and how many places do.
#[derive(Debug, Clone)]
pub struct Called {
    pub at: String,
    pub places: usize,
}

/// What the sources say: every route the client calls, every one a command sends, and what could not be read.
#[derive(Debug, Default)]
pub struct Reached {
    pub client: BTreeMap<(String, String), Called>,
    pub commanded: BTreeSet<(String, String)>,
    pub unread: Vec<String>,
}

/// Read from the guides that write the routes down, the client's files and the command line's.
pub fn reached(guides: &[&str], client: &[(String, String)], commands: &[(String, String)]) -> Reached {
    let routes = Routes::read(guides);
    let mut reached = Reached::default();
    // What each of the client's files binds to a name, for the files that import it.
    let none = Bindings::new();
    let bound: BTreeMap<String, Bindings> = client
        .iter()
        .map(|(path, text)| (unextended(path).to_string(), sent(text, Side::Client, &routes, &none).bound))
        .collect();
    for (path, text) in client {
        let mut imported = Bindings::new();
        for (local, exported, from) in imports(text) {
            let Some(file) = resolved(path, &from) else { continue };
            if let Some(bounds) = bound.get(&file).and_then(|names| names.get(&exported)) {
                imported.insert(local, bounds.clone());
            }
        }
        let read = sent(text, Side::Client, &routes, &imported);
        for sending in read.sent {
            let called = reached
                .client
                .entry((sending.method, sending.route))
                .or_insert(Called { at: format!("{path}:{}", sending.line), places: 0 });
            called.places += 1;
        }
        for (line, fitting) in read.unread {
            reached.unread.push(format!(
                "{path}:{line}: sends {} and the method it is sent with cannot be read: write it in the call, \
                 as `call('GET', …)`, or in what the name there is bound to",
                fitting.join(" or ")
            ));
        }
    }
    for (_, text) in commands {
        for sending in sent(text, Side::Command, &routes, &none).sent {
            reached.commanded.insert((sending.method, sending.route));
        }
    }
    reached
}

/// A file's path with no ending: what an `import` names it by.
fn unextended(path: &str) -> &str {
    [".tsx", ".ts", ".js", ".mjs"].iter().find_map(|ending| path.strip_suffix(ending)).unwrap_or(path)
}

/// The file an `import` in `importer` names by `from`, with no ending; none where it is a package's.
fn resolved(importer: &str, from: &str) -> Option<String> {
    if !from.starts_with('.') {
        return None;
    }
    let mut parts: Vec<&str> = importer.split('/').collect();
    parts.pop();
    for part in from.split('/') {
        match part {
            "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    Some(unextended(&parts.join("/")).to_string())
}

/// Whether a client's file keeps something in the browser alone, in its code (not a comment).
pub fn keeps_in_the_browser(text: &str) -> bool {
    let code = String::from_utf8_lossy(&lexed(text, Language::TypeScript).code).to_string();
    code.contains("localStorage") || code.contains("sessionStorage")
}

/// What the gate is given.
pub struct Judged<'a> {
    pub reached: &'a Reached,
    pub list: &'a str,
    /// The client's files that keep something in the browser alone.
    pub keeping: &'a BTreeSet<String>,
    /// The words the command line answers to (`help`, `board`, …), and what it is called.
    pub commands: &'a BTreeSet<String>,
    pub cli: &'a str,
    /// How many routes may be listed as still to close.
    pub room: usize,
}

pub fn judged(given: &Judged) -> Result<String, Vec<String>> {
    let reached = given.reached;
    let (listed, stored, mut problems) = listed(given.list);
    problems.extend(reached.unread.iter().cloned());
    let mut seen = BTreeMap::new();
    for row in &listed {
        let key = (row.method.clone(), row.route.clone());
        if let Some(before) = seen.insert(key.clone(), row.line) {
            problems.push(format!(
                "{FILE}:{}: `{} {}` is listed on line {before} already",
                row.line, key.0, key.1
            ));
            continue;
        }
        if !reached.client.contains_key(&key) {
            problems.push(format!(
                "{FILE}:{}: the client no longer calls `{} {}`: take its row out",
                row.line, key.0, key.1
            ));
        } else if reached.commanded.contains(&key) {
            problems.push(format!(
                "{FILE}:{}: a command sends `{} {}` now: take its row out{}",
                row.line,
                key.0,
                key.1,
                if row.why == Why::Gap { ", and lower the room for what is still to close" } else { "" }
            ));
        }
        if row.why == Why::Elsewhere {
            let named = row
                .said
                .split('`')
                .skip(1)
                .step_by(2)
                .filter_map(|code| code.strip_prefix(&format!("{} ", given.cli)))
                .filter_map(|rest| rest.split_whitespace().next())
                .find(|word| given.commands.contains(*word));
            if named.is_none() {
                problems.push(format!(
                    "{FILE}:{}: a route reached another way names the command that reaches it, as `{} board …`",
                    row.line, given.cli
                ));
            }
        }
    }
    for ((method, route), called) in &reached.client {
        let key = (method.clone(), route.clone());
        if reached.commanded.contains(&key) || seen.contains_key(&key) {
            continue;
        }
        problems.push(format!(
            "{}: the client calls `{method} {route}` and no command sends it: give it a named command (a door to \
             the route that adds no rule of its own), or list it in {FILE} under the heading that says why no \
             command is wanted (the client's own plumbing, served to a browser only, or reached another way)",
            called.at
        ));
    }
    let gaps = listed.iter().filter(|row| row.why == Why::Gap).count();
    if gaps > given.room {
        problems.push(format!(
            "{FILE}: {gaps} routes are listed as still to close, and the room for them is {}: the list only \
             shrinks, so a route the client calls is given its command, never listed as a gap",
            given.room
        ));
    } else if gaps < given.room {
        problems.push(format!(
            "{FILE}: {gaps} routes are listed as still to close: lower the room for them from {} to {gaps}, so \
             that the list cannot grow back",
            given.room
        ));
    }
    let mut listed_files = BTreeSet::new();
    for row in &stored {
        if !listed_files.insert(row.file.clone()) {
            problems.push(format!("{FILE}:{}: `{}` is listed already", row.line, row.file));
        } else if !given.keeping.contains(&row.file) {
            problems.push(format!(
                "{FILE}:{}: `{}` keeps nothing in the browser now: take its row out",
                row.line, row.file
            ));
        }
    }
    for file in given.keeping.difference(&listed_files) {
        problems.push(format!(
            "{file}: keeps something in the browser alone, where no command can read or set it: keep it with the \
             account through a route, or list the file in {FILE} under `Kept in the browser alone` with what it \
             keeps and why ({})",
            KEPT.join(", ")
        ));
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let count = |why: Why| listed.iter().filter(|row| row.why == why).count();
    Ok(format!(
        "{} routes the client calls: {} by a named command, {} the client's own plumbing, {} served to a browser \
         only, {} reached another way, {gaps} still to close; {} files keep something in the browser alone",
        reached.client.len(),
        reached.client.keys().filter(|key| reached.commanded.contains(*key)).count(),
        count(Why::Plumbing),
        count(Why::Browser),
        count(Why::Elsewhere),
        stored.len(),
    ))
}
