//! What a change of a record's fields changed each from, and to: as the
//! event of the change carries it (`was` and `now`, of the fields short
//! enough to say), and as a line of the record's history says it:
//! `changed its priority from low to high`, `added the label ui`, `changed
//! its body`.
//!
//! Plain values. What keeps the lines (`studio::history`) puts each value
//! into the words the client shows it in (a person or an agent by name, a
//! record by what it is called, a day as `30 Nov 2026`) and hands them here;
//! a table's history may say a field's change in words of its own
//! (`<topic>.<field>`, and of a list `<topic>.<field>.added` and
//! `<topic>.<field>.taken`), and a sentence of its own may say `{changes}`,
//! `{was}` and `{now}`, and `{was.<field>}` and `{now.<field>}`. A door
//! that knows what a field means may say its change in words of its own (a
//! card's members, `kernel::members::said`), carried by the event as
//! `worded.<field>` ([`WORDED`]) and said in place of any other.

use serde_json::{Map, Value, json};

use crate::worded::{Rule, sentence_of};

/// What an event says each changed field held before, of those it carries.
pub const WAS: &str = "was";

/// What an event says each changed field holds now, of those it carries.
pub const NOW: &str = "now";

/// What an event carries of the words a door said a field's change in,
/// by the field's name: said in place of any other.
pub const WORDED: &str = "worded";

/// What a line's sentence says a change as, beside what its event says:
/// every field's, one after another (`{changes}`).
pub const CHANGES: &str = "changes";

/// The longest text said from and to, in characters: anything longer, or
/// of more than one line, is said only to have changed.
pub const SHORT: usize = 80;

/// The most a list carried may come to, written out: one longer is said
/// only to have changed.
pub const LIST: usize = 512;

/// The sentence the tables that ship said a change of a record in before
/// a change said what each field was and came to, and that many still say,
/// as declared then or since. Wherever an event says which fields it
/// changed, it is said as [`NOW_SAID`] is: the words were the factory's,
/// and say nothing else of it.
pub const BEFORE: &str = "{actor} changed its {changed}";

/// What a change of a record is said in where nothing else is declared.
pub const NOW_SAID: &str = "{actor} {changes}";

/// What a record's text is called, which every table keeps the name of
/// for itself (`crate::added::RESERVED`): a card's body, a document's.
pub const TEXT: &str = "body";

/// Whether a value of the field `name` of `kind` is short enough to be
/// said from and to: a choice, a number, a day, a flag, a person, a record
/// it names, a text of one short line, and a list that comes to little. A
/// document is never, and neither is a record's text ([`TEXT`]), however
/// little of it there is: it is read where it is, and a line is no copy.
pub fn short(name: &str, kind: &str, value: &Value) -> bool {
    match value {
        _ if kind == "document" || name == TEXT => false,
        Value::Null | Value::Bool(_) | Value::Number(_) => true,
        Value::String(text) => text.chars().count() <= SHORT && !text.contains('\n'),
        Value::Array(items) => {
            value.to_string().len() <= LIST
                && items
                    .iter()
                    .all(|one| one.is_number() || one.as_str().is_some_and(|text| !text.contains('\n')))
        }
        Value::Object(_) => false,
    }
}

/// What the event of a change carries of what its fields were and are
/// now (`was`, `now`): each of `cells` (a field's name, its kind, what it
/// held and what it holds) whose values both are [`short`]. Nothing where
/// none is.
pub fn carried<'a>(
    cells: impl IntoIterator<Item = (&'a str, &'a str, &'a Value, &'a Value)>,
) -> Option<(Map<String, Value>, Map<String, Value>)> {
    let (mut was, mut now) = (Map::new(), Map::new());
    for (name, kind, before, after) in cells {
        if short(name, kind, before) && short(name, kind, after) {
            was.insert(name.to_string(), before.clone());
            now.insert(name.to_string(), after.clone());
        }
    }
    (!was.is_empty()).then_some((was, now))
}

/// The items of a list one holds and the other does not: what `now` has
/// that `was` had not, and what `was` had that `now` has not, each in its
/// order.
pub fn moved(was: &Value, now: &Value) -> (Vec<Value>, Vec<Value>) {
    let items = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let (was, now) = (items(was), items(now));
    let added = now.iter().filter(|one| !was.contains(one)).cloned().collect();
    let taken = was.iter().filter(|one| !now.contains(one)).cloned().collect();
    (added, taken)
}

/// A field's change, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The field, by its name.
    pub field: String,
    pub said: Said,
}

/// What a field's change comes to in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// Too long to say, or not carried: only that it changed.
    Long,
    /// In the words the door that changed it said it in ([`WORDED`]).
    Own(String),
    /// One value, from what to what.
    One { was: String, now: String },
    /// A list: all it held and holds, and what came into it and went;
    /// `names`, of records it names, each by what it is called.
    List { was: Vec<String>, now: Vec<String>, added: Vec<String>, taken: Vec<String>, names: bool },
}

/// The words of a value of a field of `kind` where nothing needs looking up
/// (a person and a record are put into words by whoever keeps the lines):
/// nothing as `nothing`, and as `nobody` for a person, and for a choice
/// whose nothing stands for one of its words, that too (`nothing
/// (normal)`); a day as the client writes one; a flag as yes or no.
pub fn word(kind: &str, value: &Value, unsaid: Option<&str>) -> String {
    match value {
        Value::Null => nothing(kind, unsaid),
        Value::String(text) if text.is_empty() => nothing(kind, unsaid),
        Value::String(text) if kind == "date" => day(text),
        Value::String(text) => text.clone(),
        Value::Bool(true) => "yes".into(),
        Value::Bool(false) => "no".into(),
        other => other.to_string(),
    }
}

/// What nothing is said as, in a field of `kind`.
pub fn nothing(kind: &str, unsaid: Option<&str>) -> String {
    match (kind, unsaid) {
        ("actor", _) => "nobody".into(),
        ("choice", Some(usual)) => format!("nothing ({usual})"),
        _ => "nothing".into(),
    }
}

const MONTHS: [&str; 12] =
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// A day written `2026-11-30` as the client writes it, `30 Nov 2026`; a
/// time after it is left out, and anything else is as it was written.
pub fn day(written: &str) -> String {
    let date = written.get(..10).unwrap_or(written);
    let parts: Vec<&str> = date.split('-').collect();
    let number = |part: &str| part.parse::<u32>().ok();
    match parts.as_slice() {
        [year, month, at] if year.len() == 4 => match (number(year), number(month), number(at)) {
            (Some(year), Some(month @ 1..=12), Some(at @ 1..=31)) => {
                format!("{at} {} {year}", MONTHS[month as usize - 1])
            }
            _ => written.to_string(),
        },
        _ => written.to_string(),
    }
}

/// Words one after another: `a`, `a and b`, `a, b and c`.
pub fn joined(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// A field's name as a sentence says it: `part_of` as `part of`.
pub fn called(field: &str) -> String {
    field.replace('_', " ")
}

/// One of what a list holds, as a sentence calls it: `labels` as `label`,
/// `fixes` as `fix`.
pub fn singular(field: &str) -> String {
    let field = called(field);
    for ending in ["xes", "ses", "shes", "ches"] {
        if let Some(stem) = field.strip_suffix(ending) {
            return format!("{stem}{}", &ending[..ending.len() - 2]);
        }
    }
    match field.strip_suffix('s') {
        Some(stem) if !stem.is_empty() && !stem.ends_with('s') && !stem.ends_with('u') => stem.to_string(),
        _ => field,
    }
}

/// The words a table's history declares for `topic` exactly, if it does.
fn declared<'a>(rules: &'a [Rule], topic: &str) -> Option<&'a str> {
    rules.iter().find(|rule| rule.topic == topic).and_then(|rule| rule.says.as_deref())
}

/// What one change is said as, in `rules`' words for a field of the event
/// `topic` where they have them, else the usual ones.
pub fn clause(rules: &[Rule], topic: &str, change: &Change) -> String {
    let field = called(&change.field);
    let own = |suffix: &str| declared(rules, &format!("{topic}.{}{suffix}", change.field));
    match &change.said {
        Said::Long => format!("changed its {field}"),
        Said::Own(words) => words.clone(),
        Said::One { was, now } => match own("") {
            Some(sentence) => sentence_of(sentence, &json!({ "field": field, "was": was, "now": now }), ""),
            None => format!("changed its {field} from {was} to {now}"),
        },
        Said::List { added, taken, .. } if added.is_empty() && taken.is_empty() => {
            format!("changed the order of its {field}")
        }
        Said::List { added, taken, names, .. } => {
            let mut parts = Vec::new();
            let naming = |items: &[String]| match items.len() {
                1 => singular(&change.field),
                _ => field.clone(),
            };
            // A record named is called by what it is called, which is no
            // word of the list's: it is said to come into the list, and go.
            let usual = |items: &[String], added: bool| match (names, added) {
                (true, true) => format!("added {} to its {field}", joined(items)),
                (true, false) => format!("took {} out of its {field}", joined(items)),
                (false, true) => format!("added the {} {}", naming(items), joined(items)),
                (false, false) => format!("took away the {} {}", naming(items), joined(items)),
            };
            for (items, suffix) in [(added, ".added"), (taken, ".taken")] {
                if items.is_empty() {
                    continue;
                }
                let words = joined(items);
                parts.push(match own(suffix) {
                    Some(sentence) => {
                        let mut data = Map::new();
                        data.insert("field".into(), json!(field));
                        data.insert(suffix[1..].to_string(), json!(words));
                        sentence_of(sentence, &Value::Object(data), "")
                    }
                    None => usual(items, suffix == ".added"),
                });
            }
            joined(&parts)
        }
    }
}

/// Every change of an event `topic`, said one after another.
pub fn said(rules: &[Rule], topic: &str, changes: &[Change]) -> String {
    joined(&changes.iter().map(|change| clause(rules, topic, change)).collect::<Vec<_>>())
}

/// What a sentence of a line of `topic` may say of `changes`, beside what
/// its event says: `changes`, every change said; `was` and `now`, what
/// each field that is said from and to held and holds, one after another;
/// and `was.<field>` and `now.<field>` of each.
pub fn words(rules: &[Rule], topic: &str, changes: &[Change]) -> Map<String, Value> {
    let mut words = Map::new();
    words.insert(CHANGES.into(), json!(said(rules, topic, changes)));
    let (mut was, mut now) = (Vec::new(), Vec::new());
    for change in changes {
        let (before, after) = match &change.said {
            Said::Long | Said::Own(_) => continue,
            Said::One { was, now } => (was.clone(), now.clone()),
            Said::List { was, now, .. } => (listed(was), listed(now)),
        };
        words.insert(format!("{WAS}.{}", change.field), json!(before));
        words.insert(format!("{NOW}.{}", change.field), json!(after));
        was.push(before);
        now.push(after);
    }
    if !was.is_empty() {
        words.insert(WAS.into(), json!(was.join(", ")));
        words.insert(NOW.into(), json!(now.join(", ")));
    }
    words
}

/// A list's items as one text, `nothing` where it has none.
fn listed(items: &[String]) -> String {
    match items {
        [] => "nothing".into(),
        items => items.join(", "),
    }
}
