//! A view's filter: the conditions a row is to meet to be shown, each a
//! column, what it is to be (`is`) and what it is given (`value`), all of
//! them met (Notion's "and"), or joined in groups by "and" or by "or"
//! ([`Clause`], `grouped`).
//!
//! What each kind of column offers, and the days a date may be said by
//! (today, the past week, next week), are one table that the client reads
//! too (`crates/windowed/shipped/filtering.json`), so that changing what is offered is a
//! change of that table and of nothing else. What each condition means is
//! here ([`test`]), and is the client's too (the classic client's `src/filtering.ts`), each
//! held to the same cases (`crates/windowed/tests/cases/filtercases.json`).
//!
//! A condition is worked out for whoever reads, as they read it
//! ([`Reader`]): a day said by a word is the days it comes to in the
//! reader's time zone on the day they read, so a view held to `today`
//! shows today's rows tomorrow too; `me` is the reader. A condition given
//! nothing to go by (no words, no things, no day) holds nothing back, as a
//! filter just added and not yet filled in does not.
//!
//! What a view was held to before a filter could say more (`only`: for
//! each column, the things a row is to hold one of) reads as conditions
//! ([`from_only`]), so a view saved then shows the same rows.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use jiff::civil::{Date, Weekday};
use jiff::tz::TimeZone;
use jiff::{Span, Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub use super::grouped::{Clause, Group};
use super::{Column, said};

/// The table of what is offered, as it ships.
pub const DEFINITION: &str = include_str!("../../shipped/filtering.json");

/// One condition of a view's filter, as a view keeps it: `{ field: due, is:
/// on_or_before, value: today }`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Condition {
    pub field: String,
    pub is: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
}

/// What the table says.
#[derive(Clone, Debug, Deserialize)]
pub struct Definition {
    pub week_starts: String,
    /// The family of conditions each kind of column has.
    pub families: BTreeMap<String, String>,
    pub conditions: BTreeMap<String, Vec<Offered>>,
    pub days: Vec<Days>,
}

/// A condition a family has: what it is called in a view, how a person
/// reads it, what it is given, and whether a new filter is offered it (one
/// that is not is kept where a view from before says it).
#[derive(Clone, Debug, Deserialize)]
pub struct Offered {
    pub is: String,
    pub says: String,
    #[serde(default)]
    pub takes: Option<String>,
    #[serde(default = "offered")]
    pub offered: bool,
}

fn offered() -> bool {
    true
}

/// Days said by a word: from `from` to `to` units after today, both
/// counted; `rolling` counts whole units back from today, today the last.
#[derive(Clone, Debug, Deserialize)]
pub struct Days {
    pub is: String,
    pub says: String,
    pub unit: String,
    pub from: i32,
    pub to: i32,
    #[serde(default)]
    pub rolling: bool,
}

/// The table, read once.
pub static DEFINED: LazyLock<Definition> = LazyLock::new(|| {
    serde_json::from_str(DEFINITION).expect("shipped/filtering.json is the table of what a filter offers")
});

/// The family of conditions a column of `kind` has, where it has one.
pub fn family(kind: &str) -> Option<&'static str> {
    DEFINED.families.get(kind).map(String::as_str)
}

/// The conditions a column of `kind` has, the first what a new filter
/// starts with; none for a kind no view is filtered by.
pub fn conditions(kind: &str) -> &'static [Offered] {
    family(kind).and_then(|family| DEFINED.conditions.get(family)).map_or(&[], Vec::as_slice)
}

/// Whether `condition` of a column of `kind` is worked out at the moment it is read, so that a row leaves or enters
/// what it holds with nothing said of the row: `since` (how far back from now), or a day said by a word (`today`,
/// a week or a month) of a column of days or moments, which moves on as the days do. A live view cannot follow one
/// (card 947, L1). `me` is the reader, who stays who they are for a stream, and is not one.
pub fn moves_with_time(condition: &Condition, kind: &str) -> bool {
    if condition.is == "since" {
        return true;
    }
    let dated = matches!(family(kind), Some("day" | "moment"));
    let worded = condition.value.as_ref().and_then(Value::as_str).map(str::trim);
    dated && worded.is_some_and(|said| DEFINED.days.iter().any(|days| days.is == said))
}

/// Says what is wrong with `condition` of a column of `kind`, as a
/// sentence, where anything is. Nothing given is nothing wrong: it holds
/// nothing back until it is.
pub fn check(condition: &Condition, kind: &str) -> Result<(), String> {
    let field = &condition.field;
    let offered = conditions(kind);
    if offered.is_empty() {
        return Err(format!("`{field}` is a {kind}, which a view is not filtered by"));
    }
    let Some(one) = offered.iter().find(|one| one.is == condition.is) else {
        let words: Vec<&str> = offered.iter().filter(|one| one.offered).map(|one| one.is.as_str()).collect();
        return Err(format!(
            "`{field}` is filtered by `{}`, which a {kind} is not; it is filtered by one of: {}",
            condition.is,
            words.join(", ")
        ));
    };
    let Some(value) = condition.value.as_ref().filter(|value| !value.is_null()) else { return Ok(()) };
    let fits = match one.takes.as_deref() {
        None => true,
        Some("words") => value.is_string(),
        Some("number") => {
            number(value).is_some() || value.as_str().is_some_and(|text| text.trim().is_empty())
        }
        Some("day") => value.as_str().is_some_and(|said| said.is_empty() || span(said, Date::ZERO).is_some()),
        Some("things") => {
            value.is_string() || value.as_array().is_some_and(|all| all.iter().all(Value::is_string))
        }
        Some("reach") => {
            value.as_str().is_some_and(|word| kernel::stamped::reach(&[word.to_string()]).is_some())
        }
        Some("length") => value.as_str().is_some_and(|said| said.trim().is_empty() || length(said).is_some()),
        Some(_) => false,
    };
    if fits {
        return Ok(());
    }
    let wanted = match one.takes.as_deref() {
        Some("number") => "a number".to_string(),
        Some("day") => {
            let words: Vec<&str> = DEFINED.days.iter().map(|days| days.is.as_str()).collect();
            format!("a day written year-month-day, like 2026-12-01, or one of: {}", words.join(", "))
        }
        Some("things") => "a list of what the column holds".to_string(),
        Some("reach") => kernel::stamped::SINCE.iter().map(|(word, _)| *word).collect::<Vec<_>>().join(", "),
        Some("length") => "a length of time, like 2h, 90m or 1d 4h".to_string(),
        _ => "words".to_string(),
    };
    Err(format!("`{field}` {} is given {value}, which is not {wanted}", one.says))
}

/// A value as a number, where it is one or words that are one.
fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

/// A length of time as people write it (`2h`, `1d 4h`, `90m`), in
/// milliseconds: what a length is compared to, as a number of them.
fn length(said: &str) -> Option<f64> {
    kernel::duration::parse(said).ok().map(|ms| ms as f64)
}

/// Things given as a list, or one alone, each trimmed and none empty.
fn things(value: Option<&Value>) -> Vec<String> {
    let all: Vec<&Value> = match value {
        Some(Value::Array(all)) => all.iter().collect(),
        Some(one) => vec![one],
        None => Vec::new(),
    };
    all.into_iter().map(|one| said(Some(one)).trim().to_string()).filter(|one| !one.is_empty()).collect()
}

/// What a view was held to before it could say more, as conditions: each
/// column one of what it names, or for a time every row has, since how far
/// back.
pub fn from_only(
    only: &BTreeMap<String, Vec<String>>,
    kind: impl Fn(&str) -> Option<String>,
) -> Vec<Condition> {
    only.iter()
        .filter(|(_, any)| !any.is_empty())
        .map(|(field, any)| match kind(field).as_deref() {
            Some("time") => Condition {
                field: field.clone(),
                is: "since".into(),
                value: kernel::stamped::SINCE
                    .iter()
                    .rev()
                    .find(|(word, _)| any.iter().any(|one| one == word))
                    .map(|(word, _)| Value::String(word.to_string())),
            },
            _ => Condition {
                field: field.clone(),
                is: "any".into(),
                value: Some(Value::Array(any.iter().cloned().map(Value::String).collect())),
            },
        })
        .collect()
}

/// Whoever reads, as a filter is worked out for them: when, in which time
/// zone, and who (as an actor, for `me`).
#[derive(Clone, Debug)]
pub struct Reader {
    pub now: i64,
    pub zone: TimeZone,
    pub me: String,
}

impl Reader {
    /// Whoever reads at `now` in the zone named (the factory's own where
    /// none is, or one this machine does not know).
    pub fn new(now: i64, zone: Option<&str>, me: &str) -> Reader {
        let named =
            zone.map(str::trim).filter(|zone| !zone.is_empty()).and_then(|zone| TimeZone::get(zone).ok());
        Reader { now, zone: named.unwrap_or_else(TimeZone::system), me: me.to_string() }
    }

    /// The day it is for them.
    pub fn today(&self) -> Date {
        Timestamp::from_millisecond(self.now).map_or(Date::ZERO, |now| now.to_zoned(self.zone.clone()).date())
    }

    /// The moment a day begins for them.
    pub fn begins(&self, day: Date) -> i64 {
        day.to_zoned(self.zone.clone()).map_or(0, |at| at.timestamp().as_millisecond())
    }
}

/// The days a day said by `said` comes to, first and last, on `today`: a
/// day as a date is written, or a word of the table. Nothing for anything
/// else.
pub fn span(said: &str, today: Date) -> Option<(Date, Date)> {
    let said = said.trim();
    if let Ok(day) = said.parse::<Date>()
        && said.len() == 10
    {
        return Some((day, day));
    }
    let days = DEFINED.days.iter().find(|days| days.is == said)?;
    let shift = |by: i32| -> Option<Date> {
        let span = match days.unit.as_str() {
            "day" => Span::new().try_days(by).ok()?,
            "week" => Span::new().try_weeks(by).ok()?,
            _ => Span::new().try_months(by).ok()?,
        };
        today.checked_add(span).ok()
    };
    let (from, to) = (shift(days.from)?, shift(days.to)?);
    if days.rolling {
        return Some((from.tomorrow().ok()?, to));
    }
    Some(match days.unit.as_str() {
        "week" => (week_of(from), week_of(to).checked_add(Span::new().days(6)).ok()?),
        "month" => (from.first_of_month(), to.last_of_month()),
        _ => (from, to),
    })
}

/// The first day of the week `day` is in.
fn week_of(day: Date) -> Date {
    let first = match DEFINED.week_starts.as_str() {
        "sunday" => Weekday::Sunday,
        "saturday" => Weekday::Saturday,
        _ => Weekday::Monday,
    };
    let back = (day.weekday().to_monday_zero_offset() - first.to_monday_zero_offset()).rem_euclid(7);
    day.checked_sub(Span::new().days(back)).unwrap_or(day)
}

/// How a number is compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmp {
    Eq,
    Ne,
    Gt,
    Lt,
    Ge,
    Le,
}

impl Cmp {
    fn of(is: &str) -> Option<Cmp> {
        Some(match is {
            "eq" => Cmp::Eq,
            "ne" => Cmp::Ne,
            "gt" => Cmp::Gt,
            "lt" => Cmp::Lt,
            "ge" => Cmp::Ge,
            "le" => Cmp::Le,
            _ => return None,
        })
    }

    pub fn holds(self, one: f64, two: f64) -> bool {
        match self {
            Cmp::Eq => one == two,
            Cmp::Ne => one != two,
            Cmp::Gt => one > two,
            Cmp::Lt => one < two,
            Cmp::Ge => one >= two,
            Cmp::Le => one <= two,
        }
    }

    pub fn sql(self) -> &'static str {
        match self {
            Cmp::Eq => "=",
            Cmp::Ne => "!=",
            Cmp::Gt => ">",
            Cmp::Lt => "<",
            Cmp::Ge => ">=",
            Cmp::Le => "<=",
        }
    }
}

/// What one column of a row is checked for, worked out for whoever reads.
#[derive(Clone, Debug, PartialEq)]
pub enum Test {
    /// Holds one of `any`, or (`nothing`) holds nothing.
    Any { any: Vec<String>, nothing: bool },
    /// Holds none of these.
    None(Vec<String>),
    /// Holds nothing, or something.
    Empty(bool),
    /// Its words have these in them (folded), or do not.
    Contains(String, bool),
    /// Its words are these (folded, trimmed), or are not.
    Is(String, bool),
    /// A number compared to this one; a row with no number is `≠` alone.
    Number(Cmp, f64),
    /// A day from the first, counted, to before the second, as a date is
    /// written; either side open where it is nothing.
    Days(Option<String>, Option<String>),
    /// A moment from the first to before the second, in milliseconds.
    Moments(Option<i64>, Option<i64>),
    /// A tick ticked, or not.
    Ticked(bool),
}

/// What `condition` of `column` checks, for `reader`; nothing where it
/// holds nothing back (it is given nothing to go by, or is no condition of
/// the column's kind).
pub fn test(column: &Column, condition: &Condition, reader: &Reader) -> Option<Test> {
    let value = condition.value.as_ref().filter(|value| !value.is_null());
    let words =
        || value.map(|value| said(Some(value)).trim().to_ascii_lowercase()).filter(|words| !words.is_empty());
    let mine = |all: Vec<String>| -> Vec<String> {
        all.into_iter().map(|one| if one == kernel::stamped::ME { reader.me.clone() } else { one }).collect()
    };
    let moment = column.stamp && column.kind == "time";
    let days = || -> Option<(Date, Date)> { span(value?.as_str()?, reader.today()) };
    let bounds = |from: Option<Date>, below: Option<Date>| -> Test {
        if moment {
            Test::Moments(from.map(|day| reader.begins(day)), below.map(|day| reader.begins(day)))
        } else {
            Test::Days(from.map(|day| day.to_string()), below.map(|day| day.to_string()))
        }
    };
    let after = |day: Date| day.tomorrow().ok();
    let test = match condition.is.as_str() {
        "any" => Test::Any { any: mine(things(value)), nothing: false },
        "none" => Test::None(mine(things(value))),
        "empty" => Test::Empty(true),
        "filled" => Test::Empty(false),
        "contains" => Test::Contains(words()?, true),
        "lacks" => Test::Contains(words()?, false),
        "is" if family(&column.kind) == Some("words") => Test::Is(words()?, true),
        "is_not" => Test::Is(words()?, false),
        "checked" => Test::Ticked(true),
        "unchecked" => Test::Ticked(false),
        "since" => Test::Moments(Some(reader.now - kernel::stamped::reach(&things(value))?), None),
        "is" => {
            let (first, last) = days()?;
            bounds(Some(first), after(last))
        }
        "before" => bounds(None, Some(days()?.0)),
        "after" => bounds(after(days()?.1), None),
        "on_or_before" => bounds(None, after(days()?.1)),
        "on_or_after" => bounds(Some(days()?.0), None),
        is if family(&column.kind) == Some("length") => Test::Number(Cmp::of(is)?, length(&said(value))?),
        is => Test::Number(Cmp::of(is)?, number(value?)?),
    };
    match &test {
        Test::Any { any, .. } | Test::None(any) if any.is_empty() => None,
        _ => Some(test),
    }
}

/// What a column of a row holding `data` says, as a day: the first ten
/// letters of words written as a date is.
pub fn day_of(value: Option<&Value>) -> Option<&str> {
    let text = value?.as_str()?;
    let day = text.get(..10)?;
    let shaped = day
        .bytes()
        .enumerate()
        .all(|(at, byte)| if at == 4 || at == 7 { byte == b'-' } else { byte.is_ascii_digit() });
    shaped.then_some(day)
}

/// The letters a row's words are trimmed of, by the database as here.
pub const BLANKS: &[char] = &[' ', '\t', '\n', '\r'];

/// Whether `value`, what a row holds in `column`, passes `test`.
pub fn passes(column: &Column, test: &Test, value: Option<&Value>) -> bool {
    let words = || said(value).to_ascii_lowercase();
    match test {
        Test::Any { any, nothing } => {
            let holds = super::holds(column, value);
            (*nothing && holds.is_empty()) || holds.iter().any(|thing| any.contains(thing))
        }
        Test::None(none) => !super::holds(column, value).iter().any(|thing| none.contains(thing)),
        Test::Empty(empty) => super::holds(column, value).is_empty() == *empty,
        Test::Contains(part, yes) => words().contains(part.as_str()) == *yes,
        Test::Is(whole, yes) => (words().trim_matches(BLANKS) == whole) == *yes,
        Test::Number(cmp, than) => match value {
            Some(Value::Number(number)) => number.as_f64().is_some_and(|number| cmp.holds(number, *than)),
            _ => *cmp == Cmp::Ne,
        },
        Test::Days(from, below) => day_of(value).is_some_and(|day| {
            from.as_deref().is_none_or(|from| day >= from) && below.as_deref().is_none_or(|below| day < below)
        }),
        Test::Moments(from, below) => value
            .and_then(Value::as_i64)
            .is_some_and(|at| from.is_none_or(|from| at >= from) && below.is_none_or(|below| at < below)),
        Test::Ticked(yes) => matches!(value, Some(Value::Bool(true))) == *yes,
    }
}

/// The same, as the database says it of each row: true where it passes.
pub fn sql(column: &Column, test: &Test) -> String {
    let cell = column.cell_sql();
    let text = format!("lower(coalesce(CAST({cell} AS TEXT), ''))");
    let literal = |text: &str| super::literal(text);
    let listed = |all: &[String]| all.iter().map(|one| literal(one)).collect::<Vec<_>>().join(", ");
    let at = super::path(&column.name);
    let item = "trim(coalesce(CAST(value AS TEXT), ''))";
    let words = format!("trim(coalesce({cell}, ''))");
    // Whether it holds nothing at all, of one thing or several. A false is
    // nothing, as `said` has it, though the database reads it as 0.
    let empty = if column.several() {
        format!("NOT EXISTS (SELECT 1 FROM json_each(data, {at}) WHERE {item} != '')")
    } else if column.stamp {
        format!("{words} = ''")
    } else {
        format!("json_type(data, {at}) IS 'false' OR {words} = ''")
    };
    let holds_any = |any: &[String]| {
        if column.several() {
            format!("EXISTS (SELECT 1 FROM json_each(data, {at}) WHERE {item} IN ({}))", listed(any))
        } else {
            format!("{words} IN ({})", listed(any))
        }
    };
    match test {
        Test::Any { any, nothing } => {
            let mut ways = Vec::new();
            if !any.is_empty() {
                ways.push(holds_any(any));
            }
            if *nothing {
                ways.push(empty.clone());
            }
            format!("({})", if ways.is_empty() { "0".into() } else { ways.join(" OR ") })
        }
        Test::None(none) => format!("(NOT coalesce({}, 0))", holds_any(none)),
        Test::Empty(true) => format!("(coalesce({empty}, 1))"),
        Test::Empty(false) => format!("(NOT coalesce({empty}, 1))"),
        Test::Contains(part, yes) => {
            format!("(instr({text}, {}) {} 0)", literal(part), if *yes { ">" } else { "=" })
        }
        Test::Is(whole, yes) => {
            format!(
                "(trim({text}, char(32, 9, 10, 13)) {} {})",
                if *yes { "=" } else { "!=" },
                literal(whole)
            )
        }
        Test::Number(cmp, than) => {
            let numbered = format!("typeof({cell}) IN ('integer', 'real')");
            match cmp {
                // A row with no number is not the number, and is shown.
                Cmp::Ne => format!("(NOT coalesce({numbered} AND {cell} = {}, 0))", super::written(*than)),
                cmp => {
                    format!("(coalesce({numbered} AND {cell} {} {}, 0))", cmp.sql(), super::written(*than))
                }
            }
        }
        Test::Days(from, below) => {
            let day = format!(
                "(CASE WHEN typeof({cell}) = 'text' AND substr({cell}, 1, 10) GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]' THEN substr({cell}, 1, 10) END)"
            );
            let mut ways = vec![format!("{day} IS NOT NULL")];
            ways.extend(from.iter().map(|from| format!("{day} >= {}", literal(from))));
            ways.extend(below.iter().map(|below| format!("{day} < {}", literal(below))));
            format!("(coalesce({}, 0))", ways.join(" AND "))
        }
        Test::Moments(from, below) => {
            let mut ways = vec![format!("typeof({cell}) = 'integer'")];
            ways.extend(from.iter().map(|from| format!("{cell} >= {from}")));
            ways.extend(below.iter().map(|below| format!("{cell} < {below}")));
            format!("(coalesce({}, 0))", ways.join(" AND "))
        }
        Test::Ticked(yes) => format!("({}coalesce({cell} = 1, 0))", if *yes { "" } else { "NOT " }),
    }
}

/// Whether a row holding `data` meets each of `tests`, the column each is of.
pub fn meets(tests: &[(Column, Test)], data: &Map<String, Value>) -> bool {
    tests.iter().all(|(column, test)| passes(column, test, data.get(&column.name)))
}
