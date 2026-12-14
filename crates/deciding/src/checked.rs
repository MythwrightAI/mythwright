//! The checks a step of a guided process names (`std/guided-step`, card 1420): each a pure function of what the step
//! left and what its caller hands it, with a sentence for each way it fails, asked as an action that only decides.
//!
//! - `tickets.checked`: a plan's tickets hold together, beyond being read (`kernel::tickets::checked`): no ticket
//!   waits on itself or on one that is not there, none wait on each other in a ring, and what each is part of and
//!   the milestone it is for are known.
//! - `sections.checked`: a document has each of the sections its caller lists, and each says something. The list
//!   is the caller's: nothing here knows what any application's spec is to hold.
//! - `team.checked`: a project's own team (the rows of its `agents` and `stages`) covers its work: every stage's
//!   role has an agent, and somebody reviews.
//!
//! A file being there is `fs.read`'s, as it is; and there is no check of a project's setting up, since what an
//! action may do is held by its blueprint's `does`, `holds` and its scopes.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use runner::Registry;
use serde_json::{Value, json};

use crate::add;

/// A heading of a document, as Markdown writes one: its level and its words.
fn heading(line: &str) -> Option<(usize, String)> {
    let trimmed = line.trim_start();
    let level = trimmed.chars().take_while(|one| *one == '#').count();
    if level == 0 || level > 6 {
        return None;
    }
    let rest = &trimmed[level..];
    if !rest.is_empty() && !rest.starts_with(' ') {
        return None;
    }
    Some((level, rest.trim().trim_end_matches('#').trim().to_string()))
}

/// A section's name as it is compared: small letters, its marks and a colon at its end left off.
fn named(words: &str) -> String {
    let words = words.trim().trim_end_matches(':').trim();
    words.chars().filter(|one| !matches!(one, '*' | '_' | '`')).collect::<String>().to_lowercase()
}

/// Every way `content` misses the sections `required` names: one not there, or there and saying nothing. None
/// where it has every one. A heading in a block of code is no heading.
pub fn sections(content: &str, required: &[String]) -> Vec<String> {
    let mut found: Vec<(usize, String, bool)> = Vec::new();
    let mut fenced = false;
    for line in content.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            if let Some(last) = found.last_mut() {
                last.2 = true;
            }
            continue;
        }
        match (fenced, heading(line)) {
            (false, Some((level, words))) => {
                // A heading under another says something of the one above it.
                for above in found.iter_mut().rev() {
                    if above.0 < level {
                        above.2 = true;
                        break;
                    }
                }
                found.push((level, named(&words), false));
            }
            _ if !line.trim().is_empty() => {
                if let Some(last) = found.last_mut() {
                    last.2 = true;
                }
            }
            _ => {}
        }
    }
    let mut missed = Vec::new();
    for wanted in required.iter().map(|one| one.trim()).filter(|one| !one.is_empty()) {
        match found.iter().find(|(_, name, _)| *name == named(wanted)) {
            None => missed
                .push(format!("it has no section `{wanted}`: add a heading `## {wanted}` and what it says")),
            Some((_, _, false)) => {
                missed.push(format!("its section `{wanted}` says nothing under its heading"))
            }
            Some(_) => {}
        }
    }
    missed
}

/// A row's number, where it says one.
fn number(row: &Value, field: &str) -> Option<i64> {
    match &row[field] {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|n| n as i64)),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

fn text<'a>(row: &'a Value, field: &str) -> &'a str {
    row[field].as_str().map(str::trim).unwrap_or_default()
}

/// Every way a project's team does not cover its work: a stage whose role no agent is of, or nobody who reviews.
/// `agents` and `stages` are their tables' rows as `rows.read` gives them; a row of agents says how many it brings
/// up (`count`, one where it says none) of its `role`.
pub fn team(agents: &[Value], stages: &[Value]) -> Vec<String> {
    let brings = |role: &str| {
        agents
            .iter()
            .any(|row| text(row, "role").eq_ignore_ascii_case(role) && number(row, "count").unwrap_or(1) > 0)
    };
    let mut missed = Vec::new();
    if agents.iter().all(|row| number(row, "count").unwrap_or(1) <= 0) {
        missed.push("it has no agent: add a row to its `agents`, with a role and a count".to_string());
    }
    let mut roles: Vec<&str> = Vec::new();
    for stage in stages {
        let role = text(stage, "role");
        if role.is_empty() || roles.contains(&role) {
            continue;
        }
        roles.push(role);
        if !brings(role) {
            let title = text(stage, "title");
            missed.push(format!(
                "its stage `{title}` is worked by the role `{role}`, and no agent is of it: add a row of that role \
                 to its `agents`, or give one a count"
            ));
        }
    }
    let reviewing: Vec<&str> = stages
        .iter()
        .filter(|stage| text(stage, "does") == "review")
        .map(|stage| text(stage, "role"))
        .collect();
    let reviews = brings("reviewer") || reviewing.iter().any(|role| !role.is_empty() && brings(role));
    if !reviews {
        missed.push(
            "nobody reviews: give a row of the role `reviewer` a count, so that no work is passed by whoever did it"
                .to_string(),
        );
    }
    missed
}

fn words(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        Some(Value::String(one)) => {
            one.split(',').map(|one| one.trim().to_string()).filter(|one| !one.is_empty()).collect()
        }
        _ => Vec::new(),
    }
}

fn rows(value: Option<&Value>) -> Vec<Value> {
    value.and_then(Value::as_array).cloned().unwrap_or_default()
}

/// What a check came to, as each says it: whether it passed, and why not.
fn came(reasons: Vec<String>) -> Value {
    json!({ "passed": reasons.is_empty(), "reasons": reasons })
}

pub(crate) fn register(registry: &mut Registry) {
    add(
        registry,
        ActionSpec::new(
            "tickets.checked",
            "Say whether a plan's tickets hold together: none waits on itself or on one that is not there, none wait \
             on each other in a ring, and what each is part of and its milestone are known.",
        )
        .deciding()
        .arg("content", T::String, "the document whose block of tickets is checked; one with no block lists none")
        .arg("milestones", T::List, "the milestones a ticket may be for, by name; with none, any is")
        .output("passed", "whether they hold together")
        .output("reasons", "every way they do not, each a sentence; none where they do")
        .idempotent(),
        |_, args| async move {
            let content = args.get("content").and_then(Value::as_str).unwrap_or_default();
            let read = kernel::tickets::read(content);
            let reasons = match read.came {
                kernel::tickets::Came::Unread => vec![format!("its tickets could not be read: {}", read.why)],
                _ => kernel::tickets::checked(&read.tickets, &words(args.get("milestones"))),
            };
            Ok(came(reasons))
        },
    );
    add(
        registry,
        ActionSpec::new(
            "sections.checked",
            "Say whether a document has each of the sections its caller lists, and whether each says something.",
        )
        .deciding()
        .required("content", T::String, "the document")
        .required("required", T::List, "the sections it is to have, by their headings' words")
        .output("passed", "whether it has every one, each saying something")
        .output("reasons", "every section missed or empty, each a sentence; none where it passed")
        .idempotent(),
        |_, args| async move {
            let content = args.get("content").and_then(Value::as_str).unwrap_or_default();
            Ok(came(sections(content, &words(args.get("required")))))
        },
    );
    add(
        registry,
        ActionSpec::new(
            "team.checked",
            "Say whether a project's own team covers its work: every stage's role has an agent, and somebody reviews.",
        )
        .deciding()
        .required("agents", T::List, "the rows of the project's `agents`, as `rows.read` gives them")
        .required("columns", T::List, "the rows saying what each column's work is and which role does it (the project's `stages`), as `rows.read` gives them")
        .output("passed", "whether it covers its work")
        .output("reasons", "every way it does not, each a sentence; none where it does")
        .idempotent(),
        |_, args| async move { Ok(came(team(&rows(args.get("agents")), &rows(args.get("columns"))))) },
    );
}
