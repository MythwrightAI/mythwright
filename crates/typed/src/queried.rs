//! A view's filter written as a line, in the syntax people know from issue trackers' search (card 36):
//! `is:open label:bug assignee:@me kind:bug no:assignee -label:ops due:<2026-12-31 cart`. Each qualifier is read
//! into a condition of the view's filter as it keeps them (`windowed::window::filter::Condition`), so that the
//! line is a way of writing the chips and nothing else: a view filtered so holds the same rows whatever wrote it.
//! What is no qualifier is words to search for. What cannot be read (a field the table does not have, an option a
//! choice does not offer, a card or kind of that name that is not there) is said back, and filters nothing.
//!
//! Nothing here reads a table's rows: what a word names (a kind by its title, a person by their handle) is asked of
//! whoever reads the line (`Table::named`).

use serde_json::{Value, json};
use windowed::window::filter::Condition;

use crate::fields::Field;

/// What a line was read as.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    /// The conditions it says, each held at once with the view's own.
    pub filter: Vec<Condition>,
    /// Its words that are no qualifier, to search for.
    pub find: String,
    /// What of it could not be read, each as it was written, with why.
    pub unread: Vec<(String, String)>,
}

/// What a line is read against: the table's fields, the column a board's cards are done in, and what a word names of
/// a field that names rows or people. `@me` is whoever reads the view (`kernel::stamped::ME`), as a view's filter
/// keeps it, so that a view saved so is each reader's own.
pub struct Table<'a> {
    pub fields: &'a [Field],
    /// The last column of the board's `status`, where the table is a board: what `is:open` and `is:closed` go by.
    pub done: Option<&'a str>,
    /// The row or actor a word names in a field (a kind by its title, a release by its name, a person by their handle).
    pub named: &'a dyn Fn(&Field, &str) -> Option<String>,
}

/// What the familiar qualifiers are of a board's fields, where the table has them.
const CALLED: [(&str, &str); 9] = [
    ("label", "labels"),
    ("type", "kind"),
    ("milestone", "release"),
    ("column", "status"),
    ("reason", "closed_as"),
    ("parent", "part_of"),
    ("blocked-by", "after"),
    ("duplicate-of", "duplicate_of"),
    ("body", "body"),
];

/// A line read against `table`.
pub fn read(line: &str, table: &Table<'_>) -> Read {
    let mut read = Read::default();
    let mut words = Vec::new();
    for token in tokens(line) {
        let (negated, bare) = match token.strip_prefix('-') {
            Some(rest) if rest.contains(':') => (true, rest),
            _ => (false, token.as_str()),
        };
        let Some((key, value)) = bare
            .find(':')
            .map(|at| (&bare[..at], &bare[at + 1..]))
            .filter(|(key, _)| !key.is_empty() && !key.contains('"'))
        else {
            words.push(unquoted(&token));
            continue;
        };
        let value = unquoted(value);
        match condition(&key.to_lowercase(), &value, negated, table) {
            Ok(condition) => read.filter.push(condition),
            Err(why) => read.unread.push((token.clone(), why)),
        }
    }
    read.find = words.into_iter().filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ");
    read
}

/// The condition one qualifier says.
fn condition(key: &str, value: &str, negated: bool, table: &Table<'_>) -> Result<Condition, String> {
    let said = |field: &str, is: &str, value: Option<Value>| {
        Ok(Condition { field: field.into(), is: is.into(), value })
    };
    match key {
        "is" if matches!(value, "open" | "closed") => {
            let done = table.done.ok_or("only a board's cards are open or closed")?;
            let closed = (value == "closed") != negated;
            return said("status", if closed { "any" } else { "none" }, Some(json!([done])));
        }
        "is" => return Err("`is:` says `open` or `closed`".to_string()),
        "no" | "has" => {
            let field = field(value, table).ok_or_else(|| format!("this table has no column `{value}`"))?;
            let empty = (key == "no") != negated;
            return said(&field.name, if empty { "empty" } else { "filled" }, None);
        }
        _ => {}
    }
    let field = field(key, table).ok_or_else(|| format!("this table has no column `{key}`"))?;
    let values: Vec<&str> = value.split(',').map(str::trim).filter(|one| !one.is_empty()).collect();
    if values.is_empty() {
        return Err(format!("`{key}:` is given nothing to hold its rows to"));
    }
    match family(&field.kind) {
        "things" => {
            let mut held = Vec::new();
            for one in &values {
                held.push(thing(field, one, table)?);
            }
            said(&field.name, if negated { "none" } else { "any" }, Some(json!(held)))
        }
        "words" => said(&field.name, if negated { "lacks" } else { "contains" }, Some(json!(value))),
        "number" if !negated => {
            let (is, rest) = compared(value, ["ge", "le", "gt", "lt", "eq"]);
            let number = rest.parse::<f64>().map_err(|_| format!("`{rest}` is no number"))?;
            said(&field.name, is, Some(json!(number)))
        }
        "day" if !negated => {
            let (is, rest) = compared(value, ["on_or_after", "on_or_before", "after", "before", "is"]);
            said(&field.name, is, Some(json!(rest)))
        }
        "tick" => {
            let ticked = matches!(value, "true" | "yes" | "on" | "checked") != negated;
            said(&field.name, if ticked { "checked" } else { "unchecked" }, None)
        }
        _ => Err(format!("`{key}` is not held to a word with `-`; use the filter's own conditions")),
    }
}

/// What one word of a column that holds things holds: an option of a choice, a person, a row by its id or name, or
/// a word of a list as written.
fn thing(field: &Field, one: &str, table: &Table<'_>) -> Result<String, String> {
    match field.kind.as_str() {
        "choice" => {
            let word = one.to_lowercase().replace([' ', '_'], "-");
            field.of.iter().find(|option| option.to_lowercase() == word).cloned().ok_or_else(|| {
                format!("`{}` offers {}, and `{one}` is none of them", field.name, field.of.join(", "))
            })
        }
        "actor" if one == "@me" => Ok(kernel::stamped::ME.to_string()),
        "actor" if one.contains(':') => Ok(one.to_string()),
        "list" => Ok(one.to_string()),
        _ => (table.named)(field, one).ok_or_else(|| format!("`{one}` names nothing of `{}`", field.name)),
    }
}

/// The comparison a number or a day is written with, of those its family calls `>=`, `<=`, `>`, `<` and none, and
/// what is left: `>3`, `<=2026-12-31`, `today`.
fn compared<'a>(value: &'a str, called: [&'static str; 5]) -> (&'static str, &'a str) {
    for (said, is) in [">=", "<=", ">", "<"].into_iter().zip(called) {
        if let Some(rest) = value.strip_prefix(said) {
            return (is, rest.trim());
        }
    }
    (called[4], value)
}

/// The column a qualifier names: by its name, by the familiar word for it, or by its label, in any case.
fn field<'a>(key: &str, table: &Table<'a>) -> Option<&'a Field> {
    let key = key.to_lowercase().replace([' ', '-'], "_");
    let called = CALLED.iter().find(|(word, _)| word.replace('-', "_") == key).map(|(_, name)| *name);
    let by = |name: &str| table.fields.iter().find(|field| field.name.eq_ignore_ascii_case(name));
    called.and_then(by).or_else(|| by(&key)).or_else(|| {
        table.fields.iter().find(|field| {
            field
                .label_chosen
                .as_deref()
                .is_some_and(|label| label.to_lowercase().replace([' ', '-'], "_") == key)
        })
    })
}

/// The family of conditions a kind of column has, as `crates/windowed/shipped/filtering.json` says; days and moments alike.
fn family(kind: &str) -> &'static str {
    match kind {
        "choice" | "list" | "record" | "records" | "actor" => "things",
        "number" => "number",
        "date" | "time" => "day",
        "flag" => "tick",
        _ => "words",
    }
}

/// The line cut at its spaces, but within double quotes.
fn tokens(line: &str) -> Vec<String> {
    let (mut all, mut one, mut quoted) = (Vec::new(), String::new(), false);
    for letter in line.chars() {
        match letter {
            '"' => {
                quoted = !quoted;
                one.push(letter);
            }
            letter if letter.is_whitespace() && !quoted => {
                all.extend((!one.is_empty()).then(|| std::mem::take(&mut one)))
            }
            letter => one.push(letter),
        }
    }
    all.extend((!one.is_empty()).then_some(one));
    all
}

/// A word without the quotes it was written in.
fn unquoted(word: &str) -> String {
    word.replace('"', "")
}

/// What was read held at once with the view `asked` is of, as the reader's own unsaved change to it is: the view (or,
/// asked of none, every row) with the conditions after its own, and the words searched for beside its own.
pub fn held_with(table: &crate::Collection, was: &Read, asked: &mut windowed::Asked, me: &str) {
    if !was.find.is_empty() {
        asked.find = Some(match asked.find.take().filter(|find| !find.trim().is_empty()) {
            Some(find) => format!("{find} {}", was.find),
            None => was.find.clone(),
        });
    }
    if was.filter.is_empty() {
        return;
    }
    let drafted: Option<crate::views::View> =
        asked.drafted.clone().and_then(|draft| serde_json::from_value(draft).ok());
    let named = asked.view.as_deref();
    let mut view = drafted
        .filter(|view| Some(view.name.as_str()) == named)
        .or_else(|| {
            table.views.iter().find(|view| Some(view.name.as_str()) == named && view.seen_by(me)).cloned()
        })
        .unwrap_or_else(|| crate::views::View {
            name: QUERIED.to_string(),
            kind: "table".to_string(),
            ..Default::default()
        });
    let read = was.filter.iter().cloned().map(crate::views::Clause::from);
    view.filter = Some(view.filter.take().unwrap_or_default().into_iter().chain(read).collect());
    asked.view = Some(view.name.clone());
    asked.drafted = serde_json::to_value(&view).ok();
}

/// What a window asked of no view is read as, where a line holds it to something.
const QUERIED: &str = "queried";

/// What was read, as it is answered.
pub fn said(was: &Read) -> Value {
    json!({
        "filter": was.filter,
        "find": was.find,
        "unread": was.unread.iter().map(|(said, why)| json!({ "said": said, "why": why })).collect::<Vec<_>>(),
    })
}

/// A window of a board's rows read with a line (`GET …/rows?q=`) as the terminal says it (`board <project> --query`):
/// a card a line, its id, column and title, then each part of the line that could not be read. It came out of `cli`
/// at its ceiling.
pub fn listed(found: &Value) -> String {
    let text = |value: &Value, name: &str| value[name].as_str().unwrap_or_default().to_string();
    let rows = found["rows"].as_array().into_iter().flatten().map(|row| {
        format!("{}  {}  {}", text(row, "id"), text(&row["data"], "status"), text(&row["data"], "title"))
    });
    let unread = found["query"]["unread"].as_array().into_iter().flatten();
    let unread = unread.map(|one| format!("not read: {}: {}", text(one, "said"), text(one, "why")));
    rows.chain(unread).collect::<Vec<_>>().join("\n")
}
