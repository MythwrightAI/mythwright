//! The ledger of architectural decisions is kept whole.
//!
//! `docs/decisions/` holds one file for each decision, `NNNN-name.md`,
//! with the sections its template has, a status of `accepted`,
//! `proposed` or `superseded by` a later entry that exists, and a date.
//! Its README's index lists every entry with that status and date. A
//! decision is reversed by a new entry that the old one links to, never
//! by rewriting or deleting it; what this gate holds is what makes that
//! readable: no entry missing a part, no link to an entry that is not
//! there, no index that says one thing while an entry says another.

use std::collections::BTreeMap;

use crate::gates::{GateResult, Scope};
use crate::repo::Repo;

const LEDGER: &str = "docs/decisions/";
const README: &str = "docs/decisions/README.md";
const TEMPLATE: &str = "docs/decisions/template.md";

/// The sections of an entry, in the order it has them.
const SECTIONS: &[&str] = &[
    "Status",
    "Date",
    "Context",
    "Decision",
    "Reasons",
    "Alternatives considered",
    "Consequences",
    "Where it lives",
];

/// The heading the README's index is under.
const INDEX: &str = "Index";

#[derive(Debug, PartialEq, Eq)]
enum Status {
    Accepted,
    Proposed,
    /// By the entry of this number, linked by this file name.
    Superseded(String, String),
}

impl Status {
    fn said(&self) -> String {
        match self {
            Status::Accepted => "accepted".into(),
            Status::Proposed => "proposed".into(),
            Status::Superseded(number, _) => format!("superseded by {number}"),
        }
    }
}

/// What a status says, read from its line: `accepted`, `proposed`, or
/// `superseded by [NNNN](NNNN-name.md)`.
fn status_of(line: &str) -> Option<Status> {
    let line = line.trim();
    match line {
        "accepted" => return Some(Status::Accepted),
        "proposed" => return Some(Status::Proposed),
        _ => {}
    }
    let link = line.strip_prefix("superseded by ")?.trim();
    let (number, file) = link.strip_prefix('[')?.strip_suffix(')')?.split_once("](")?;
    let fits = number.len() == 4 && number.chars().all(|c| c.is_ascii_digit());
    (fits && entry_number(file) == Some(number)).then(|| Status::Superseded(number.into(), file.into()))
}

/// The number of an entry's file name, if the name is one an entry may have:
/// four digits, a dash, a name of small letters, digits and dashes, `.md`.
fn entry_number(name: &str) -> Option<&str> {
    let stem = name.strip_suffix(".md")?;
    let (number, rest) = stem.split_at_checked(4)?;
    let words = rest.strip_prefix('-')?;
    let fits = number.chars().all(|c| c.is_ascii_digit())
        && !words.is_empty()
        && !words.starts_with('-')
        && !words.ends_with('-')
        && words.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    fits.then_some(number)
}

/// Whether a date is written `YYYY-MM-DD`, with a month and a day there can be.
fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts.as_slice() else { return false };
    let digits = |part: &str, len: usize| part.len() == len && part.chars().all(|c| c.is_ascii_digit());
    digits(year, 4)
        && digits(month, 2)
        && digits(day, 2)
        && (1..=12).contains(&month.parse::<u32>().unwrap_or(0))
        && (1..=31).contains(&day.parse::<u32>().unwrap_or(0))
}

/// The `## ` sections of a text, in order, each with what is under it.
fn sections(text: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            found.push((heading.trim().to_string(), String::new()));
        } else if let Some((_, under)) = found.last_mut() {
            under.push_str(line);
            under.push('\n');
        }
    }
    found
}

/// What is wrong with how a text has its sections: one missing, empty or
/// out of order, said of `file`.
fn sections_held(file: &str, found: &[(String, String)], problems: &mut Vec<String>) {
    let names: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
    for wanted in SECTIONS {
        match found.iter().find(|(name, _)| name == wanted) {
            None => problems.push(format!(
                "{file}: has no `## {wanted}` section; an entry has every section of {TEMPLATE}, in its order"
            )),
            Some((_, under)) if under.trim().is_empty() => {
                problems.push(format!("{file}: its `## {wanted}` section says nothing"))
            }
            Some(_) => {}
        }
    }
    let ordered: Vec<&str> = names.iter().copied().filter(|name| SECTIONS.contains(name)).collect();
    let expected: Vec<&str> = SECTIONS.iter().copied().filter(|name| ordered.contains(name)).collect();
    if ordered != expected {
        problems.push(format!("{file}: its sections are to be in the order {}", SECTIONS.join(", ")));
    }
}

/// The first line of a section that says something.
fn first_line(under: &str) -> &str {
    under.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or_default()
}

/// An entry as its file says it.
struct Entry {
    file: String,
    status: Option<Status>,
    date: Option<String>,
}

/// A row of the index: the file it links, its status and its date, as written.
struct Row {
    line: usize,
    file: String,
    status: String,
    date: String,
}

/// The rows of the README's index: every table row under its heading but
/// the table's own head.
fn rows(readme: &str, problems: &mut Vec<String>) -> Option<Vec<Row>> {
    let mut under = false;
    let mut found = Vec::new();
    let mut seen = false;
    for (index, line) in readme.lines().enumerate() {
        if let Some(heading) = line.strip_prefix("## ") {
            under = heading.trim() == INDEX;
            seen |= under;
            continue;
        }
        let line = line.trim();
        if !under || !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        if cells.first() == Some(&"Number")
            || cells.iter().all(|cell| cell.chars().all(|c| c == '-' || c == ':'))
        {
            continue;
        }
        let [number, _title, status, date] = cells.as_slice() else {
            problems.push(format!(
                "{README}:{}: a row of the index has four cells: number, title, status and date",
                index + 1
            ));
            continue;
        };
        let file = number
            .strip_prefix('[')
            .and_then(|rest| rest.split_once("]("))
            .and_then(|(_, file)| file.strip_suffix(')'))
            .unwrap_or_default();
        if file.is_empty() {
            problems.push(format!(
                "{README}:{}: the index's number links its entry, as `[NNNN](NNNN-name.md)`",
                index + 1
            ));
            continue;
        }
        found.push(Row {
            line: index + 1,
            file: file.into(),
            status: status.to_string(),
            date: date.to_string(),
        });
    }
    if seen {
        Some(found)
    } else {
        problems.push(format!("{README}: has no `## {INDEX}` section, where every entry is listed"));
        None
    }
}

pub fn decisions(repo: &Repo, _: &Scope) -> GateResult {
    let mut problems = Vec::new();
    let Some(readme) = repo.read(README) else {
        return Err(vec![format!(
            "{README} is not there: it says what the ledger is and indexes every decision in it"
        )]);
    };
    match repo.read(TEMPLATE) {
        None => problems.push(format!("{TEMPLATE} is not there: an entry is made by copying it")),
        Some(text) => {
            let found = sections(&text);
            for wanted in SECTIONS {
                if !found.iter().any(|(name, _)| name == wanted) {
                    problems.push(format!(
                        "{TEMPLATE}: has no `## {wanted}` section, which every entry is held to have"
                    ));
                }
            }
        }
    }

    let mut entries: BTreeMap<String, Entry> = BTreeMap::new();
    let mut numbers: BTreeMap<String, String> = BTreeMap::new();
    for file in repo.files() {
        let Some(name) = file.strip_prefix(LEDGER) else { continue };
        if file == README || file == TEMPLATE {
            continue;
        }
        let Some(number) = entry_number(name) else {
            problems.push(format!(
                "{file}: an entry is named NNNN-name.md, its number four digits and its name small letters, \
                 digits and dashes; the ledger holds nothing else but README.md and template.md"
            ));
            continue;
        };
        if let Some(other) = numbers.insert(number.to_string(), name.to_string()) {
            problems.push(format!("{file}: has the number {number}, which {LEDGER}{other} has already"));
        }
        let Some(text) = repo.read(&file) else { continue };
        let found = sections(&text);
        sections_held(&file, &found, &mut problems);
        let said =
            |wanted: &str| found.iter().find(|(name, _)| name == wanted).map(|(_, under)| first_line(under));
        let status = said("Status").filter(|line| !line.is_empty()).and_then(|line| {
            let read = status_of(line);
            if read.is_none() {
                problems.push(format!(
                    "{file}: its status is `{line}`; it is `accepted`, `proposed` or \
                     `superseded by [NNNN](NNNN-name.md)`, linking the entry that replaced it"
                ));
            }
            read
        });
        let date = said("Date").filter(|line| !line.is_empty()).and_then(|line| {
            if is_date(line) {
                Some(line.to_string())
            } else {
                problems.push(format!("{file}: its date is `{line}`; write it YYYY-MM-DD"));
                None
            }
        });
        entries.insert(name.to_string(), Entry { file: file.clone(), status, date });
    }

    // A superseded entry links one that is there, and not itself.
    for (name, entry) in &entries {
        if let Some(Status::Superseded(number, by)) = &entry.status {
            if by == name {
                problems.push(format!("{}: says it is superseded by itself", entry.file));
            } else if !entries.contains_key(by) {
                problems.push(format!(
                    "{}: is superseded by {number}, and {LEDGER}{by} is not there; write the decision that \
                     replaces it as an entry of its own and link that",
                    entry.file
                ));
            }
        }
    }

    // The index lists every entry, as it is, and nothing else.
    if let Some(rows) = rows(&readme, &mut problems) {
        let mut listed: BTreeMap<&str, usize> = BTreeMap::new();
        for row in &rows {
            if let Some(before) = listed.insert(row.file.as_str(), row.line) {
                problems.push(format!(
                    "{README}:{}: lists {} again, which line {before} lists already",
                    row.line, row.file
                ));
            }
            let Some(entry) = entries.get(&row.file) else {
                problems.push(format!(
                    "{README}:{}: lists {}, which is not in {LEDGER}; an entry is never deleted, only superseded",
                    row.line, row.file
                ));
                continue;
            };
            if let Some(status) = &entry.status
                && status_of(&row.status).as_ref() != Some(status)
            {
                problems.push(format!(
                    "{README}:{}: says {} is `{}`, and the entry says it is {}",
                    row.line,
                    row.file,
                    row.status,
                    status.said()
                ));
            }
            if let Some(date) = &entry.date
                && &row.date != date
            {
                problems.push(format!(
                    "{README}:{}: dates {} {}, and the entry says {date}",
                    row.line, row.file, row.date
                ));
            }
        }
        for (name, entry) in &entries {
            if !listed.contains_key(name.as_str()) {
                problems.push(format!(
                    "{}: is not in the index of {README}; add a row with its number, title, status and date",
                    entry.file
                ));
            }
        }
    }

    if problems.is_empty() {
        let superseded =
            entries.values().filter(|e| matches!(e.status, Some(Status::Superseded(..)))).count();
        Ok(format!("{} decisions, {superseded} superseded", entries.len()))
    } else {
        Err(problems)
    }
}
