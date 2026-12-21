//! The `headless` gate: what the API serves, the command line does by a named command.
//!
//! The product ships no client: the command line is its door, and every route the API serves (as
//! `docs/api/routes.md` writes them down, which a test of the API's holds to the router) is held to be sent by a
//! command of the command line (read from `crates/cli`, `crates/commanded` and the requests of `crates/catalogue` by
//! `sent`), or to be listed in
//! [`FILE`] under the heading that says why not: a client's own plumbing, served to a browser only, reached another
//! way by a command it names, or still to close. What is still to close only shrinks: its rows are held to a room
//! that is lowered as each is closed, so a new route is given its command, or listed for a reason that is no gap.
//! A row of a route a command now sends, or the API no longer serves, is taken out.

use std::collections::{BTreeMap, BTreeSet};

use crate::sent::{Bindings, METHODS, Routes, Side, sent};

/// The list of what the API serves that no command sends.
pub const FILE: &str = "docs/api/headless.md";

/// Why a route the API serves is sent by no command.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Why {
    /// A client's own working: typing, presence, live editing, batched reads, a first run's defaults.
    Plumbing,
    /// Served to a browser only: a picture, a page in a frame, a stream a command cannot follow.
    Browser,
    /// Sent by another program, never by a person: a device or a hub, a sender of telemetry, a caller of the factory.
    Program,
    /// A named command reaches the same end by another route or on this machine; the row names it.
    Elsewhere,
    /// Still to close: something a person does on purpose, with no command yet.
    Gap,
}

/// The headings of [`FILE`], each with what it lists.
pub const HEADINGS: &[(&str, Why)] = &[
    ("A client's own plumbing", Why::Plumbing),
    ("Served to a browser only", Why::Browser),
    ("Sent by other programs", Why::Program),
    ("Reached another way", Why::Elsewhere),
    ("Still to close", Why::Gap),
];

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

/// What [`FILE`] lists, with what cannot be read of it.
pub fn listed(text: &str) -> (Vec<Listed>, Vec<String>) {
    let mut routes = Vec::new();
    let mut problems = Vec::new();
    let mut under: Option<Why> = None;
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
            Some(why) => {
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
            None => problems.push(format!("{FILE}:{number}: a row under no heading of the list")),
        }
    }
    (routes, problems)
}

/// Where a route is written down as served.
#[derive(Debug, Clone)]
pub struct Called {
    pub at: String,
}

/// What the sources say: every route the API serves, every one a command sends, and what could not be read.
#[derive(Debug, Default)]
pub struct Reached {
    pub served: BTreeMap<(String, String), Called>,
    pub commanded: BTreeSet<(String, String)>,
    pub unread: Vec<String>,
}

/// Read from the list of every route the API serves (`docs/api/routes.md`, as `served` is its text), the guides
/// that write routes down beside it (which a command's path is matched against), and the command line's files.
pub fn reached(served: &str, guides: &[&str], commands: &[(String, String)]) -> Reached {
    let routes = Routes::read(guides);
    let mut reached = Reached::default();
    for (route, methods) in Routes::read(&[served]).methods {
        for method in methods {
            reached.served.insert((method, route.clone()), Called { at: ROUTES.to_string() });
        }
    }
    let none = Bindings::new();
    for (path, text) in commands {
        let read = sent(text, Side::Command, &routes, &none);
        for sending in read.sent {
            reached.commanded.insert((sending.method, sending.route));
        }
        for (line, fitting) in read.unread {
            reached.unread.push(format!(
                "{path}:{line}: sends {} and the method it is sent with cannot be read: write it in the call",
                fitting.join(" or ")
            ));
        }
    }
    reached
}

/// Where every route the API serves is written down.
pub const ROUTES: &str = "docs/api/routes.md";

/// What the gate is given.
pub struct Judged<'a> {
    pub reached: &'a Reached,
    pub list: &'a str,
    /// The words the command line answers to (`help`, `board`, …), and what it is called.
    pub commands: &'a BTreeSet<String>,
    pub cli: &'a str,
    /// How many routes may be listed as still to close.
    pub room: usize,
}

pub fn judged(given: &Judged) -> Result<String, Vec<String>> {
    let reached = given.reached;
    let (listed, mut problems) = listed(given.list);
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
        if !reached.served.contains_key(&key) {
            problems.push(format!(
                "{FILE}:{}: the API no longer serves `{} {}`: take its row out",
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
    for ((method, route), called) in &reached.served {
        let key = (method.clone(), route.clone());
        if reached.commanded.contains(&key) || seen.contains_key(&key) {
            continue;
        }
        problems.push(format!(
            "{}: the API serves `{method} {route}` and no command sends it: give it a named command (a door to the \
             route that adds no rule of its own), or list it in {FILE} under the heading that says why no command is \
             wanted (a client's own plumbing, served to a browser only, sent by other programs, or reached another way)",
            called.at
        ));
    }
    let gaps = listed.iter().filter(|row| row.why == Why::Gap).count();
    if gaps > given.room {
        problems.push(format!(
            "{FILE}: {gaps} routes are listed as still to close, and the room for them is {}: the list only \
             shrinks, so a route the API serves is given its command, never listed as a gap",
            given.room
        ));
    } else if gaps < given.room {
        problems.push(format!(
            "{FILE}: {gaps} routes are listed as still to close: lower the room for them from {} to {gaps}, so \
             that the list cannot grow back",
            given.room
        ));
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let count = |why: Why| listed.iter().filter(|row| row.why == why).count();
    Ok(format!(
        "{} routes the API serves: {} by a named command, {} a client's own plumbing, {} served to a browser only, \
         {} sent by other programs, {} reached another way, {gaps} still to close",
        reached.served.len(),
        reached.served.keys().filter(|key| reached.commanded.contains(*key)).count(),
        count(Why::Plumbing),
        count(Why::Browser),
        count(Why::Program),
        count(Why::Elsewhere),
    ))
}
