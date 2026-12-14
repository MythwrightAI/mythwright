//! An automation of a table: when a row of it is added, changed or comes
//! to match, and meets conditions, what is done. A row of its project's
//! `automations`, read through the model `automation`.
//!
//! **When** it acts ([`When`]) is asked of the row as it was and as it is
//! now, both in hand in the write that keeps the row
//! (`studio::automated`): so "comes to match" is what that write did,
//! and nothing is kept of which rows matched. A row there before the
//! automation was made, or while it was off, matched before its next
//! change as after it, and is not acted on until it stops and comes to
//! match anew.
//!
//! **If** is a view's filter, as a view keeps one
//! (`windowed::window::filter`), and is judged by the same code. A
//! condition that can be judged of nothing (its column is gone, or it
//! says nothing to compare with) is met by no row: a filter holds
//! nothing back by one, and an automation that did would act on every row.
//!
//! **Then** is what is done, one after another ([`Step`]), each by the
//! factory's bot and within what whoever wrote the automation may do (the
//! `automations` crate).
//!
//! Plain values all of it, with their cases in the studio suite (`automated.rs`).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use windowed::Record;
use windowed::window::filter::{self, Condition, Reader};

use crate::Collection;
use crate::held::{columns_of, stamped};

/// The model, and the table its rows are kept in.
pub const MODEL: &str = "automation";
pub const TABLE: &str = "automations";
/// The fields, by name.
pub const ON_TABLE: &str = "table";
pub const WHEN: &str = "when";
pub const IF: &str = "if";
pub const THEN: &str = "then";
pub const ON: &str = "on";
pub const LIMIT: &str = "limit";
/// The fields that keep who wrote each of the cells an automation does
/// what it does by, all of whom have to be let do it.
pub const WRITERS: [(&str, &str); 4] =
    [("table_by", ON_TABLE), ("when_by", WHEN), ("if_by", IF), ("then_by", THEN)];

/// What an event of a change made by automations says: each automation
/// whose doing it was, the first first. One never acts on its own change,
/// and a chain of them ends at [`DEEPEST`].
pub const CHAIN: &str = "automated";
/// How many automations may set one another off, one after another.
pub const DEEPEST: usize = 3;
/// How often one acts in an hour where it does not say (`limit`), and the
/// most one may say.
pub const USUAL_LIMIT: i64 = 60;
pub const MOST_LIMIT: i64 = 1000;
/// How many things one does at most, and how long the words of one are.
pub const MOST_STEPS: usize = 10;
const LONGEST: usize = 2000;

/// What sets an automation off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// A row is added.
    Added,
    /// A row is added or changed.
    Changed,
    /// A row comes to match: it did not, or was not there, and now does.
    Matches,
}

/// Each as a row says it.
pub const WHENS: [(&str, When); 3] =
    [("matches", When::Matches), ("added", When::Added), ("changed", When::Changed)];

impl When {
    /// The one a row says; the usual where it says none.
    pub fn read(said: &str) -> Option<When> {
        match said {
            "" => Some(When::Matches),
            said => WHENS.iter().find(|(word, _)| *word == said).map(|(_, when)| *when),
        }
    }
}

/// One thing an automation does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "lowercase", deny_unknown_fields)]
pub enum Step {
    /// Tells somebody, in their inbox.
    Tell { to: Vec<String>, says: String },
    /// Tells somebody in their inbox as a notice, which opens the row (`ring`, the word it is kept by).
    Ring { to: Vec<String>, says: String },
    /// Says something in a channel, as the factory's bot.
    Say { channel: String, says: String },
    /// Sets a field of the row.
    Set { field: String, to: Value },
    /// Asks an agent to do something: a turn of it.
    Ask { agent: String, says: String },
}

impl Step {
    /// The words it says, where it says any.
    pub fn says(&self) -> Option<&str> {
        match self {
            Step::Tell { says, .. }
            | Step::Ring { says, .. }
            | Step::Say { says, .. }
            | Step::Ask { says, .. } => Some(says),
            Step::Set { .. } => None,
        }
    }
}

/// An automation, as its row says it.
#[derive(Clone, Debug, PartialEq)]
pub struct Automation {
    pub id: String,
    pub title: String,
    pub table: String,
    pub when: When,
    pub conditions: Vec<Condition>,
    pub steps: Vec<Step>,
    pub on: bool,
    pub limit: i64,
    /// Everybody who wrote what it goes by, the writer of what it does
    /// first; whoever made it, of one that keeps no writers.
    pub writers: Vec<String>,
}

fn text(data: &Map<String, Value>, name: &str) -> String {
    data.get(name).map(kernel::text::display).unwrap_or_default().trim().to_string()
}

/// The conditions `said` is, written as JSON; none for nothing.
pub fn conditions(said: &str) -> Result<Vec<Condition>, String> {
    match said.trim() {
        "" => Ok(Vec::new()),
        said => serde_json::from_str(said).map_err(|_| {
            "`if` is a list of conditions as a view's filter has them, as JSON: \
             `[{\"field\": \"seconds\", \"is\": \"gt\", \"value\": 1200}]`; empty for every row"
                .to_string()
        }),
    }
}

/// What `said` is to be done, written as JSON.
pub fn steps(said: &str) -> Result<Vec<Step>, String> {
    let shown = "`then` is what is done, a list as JSON, each one of: `{\"do\": \"tell\", \"to\": [\"user:<id>\"], \
                 \"says\": \"…\"}`, the same with `ring`; `{\"do\": \"say\", \"channel\": \"general\", \"says\": \
                 \"…\"}`; `{\"do\": \"set\", \"field\": \"state\", \"to\": \"late\"}`; `{\"do\": \"ask\", \"agent\": \
                 \"<name>\", \"says\": \"…\"}`";
    let steps: Vec<Step> = serde_json::from_str(said).map_err(|_| shown.to_string())?;
    if steps.is_empty() {
        return Err(format!("an automation does something, and this does nothing: {shown}"));
    }
    if steps.len() > MOST_STEPS {
        return Err(format!(
            "an automation does {MOST_STEPS} things at most, and this says {}: make another for the rest",
            steps.len()
        ));
    }
    for step in &steps {
        if step.says().is_some_and(|says| says.trim().is_empty()) {
            return Err("what an automation says or asks needs some words".to_string());
        }
        if step.says().is_some_and(|says| says.len() > LONGEST) {
            return Err(format!(
                "what an automation says is {LONGEST} letters at most: say less, and open the row"
            ));
        }
        match step {
            Step::Tell { to, .. } | Step::Ring { to, .. } if to.is_empty() => {
                return Err("say whom to tell".to_string());
            }
            Step::Say { channel, .. } if channel.trim().is_empty() => {
                return Err("say which channel to say it in".to_string());
            }
            Step::Set { field, .. } if field.trim().is_empty() => {
                return Err("say which field to set".to_string());
            }
            Step::Ask { agent, .. } if agent.trim().is_empty() => {
                return Err("say which agent to ask".to_string());
            }
            _ => {}
        }
    }
    Ok(steps)
}

/// Whether the field `name` of an automation's row, as a change leaves
/// it, says what one may (`models::Fits`).
pub fn fits(data: &Map<String, Value>, name: &str) -> Result<(), String> {
    match name {
        ON_TABLE if text(data, name).is_empty() => {
            Err("`table` is the table whose rows it acts on, by its name".to_string())
        }
        ON_TABLE if text(data, name) == TABLE => {
            Err("an automation acts on the rows of another table, not on automations".to_string())
        }
        IF => conditions(&text(data, name)).map(|_| ()),
        THEN => steps(&text(data, name)).map(|_| ()),
        LIMIT => match data.get(name).filter(|value| !value.is_null()) {
            None => Ok(()),
            Some(limit)
                if limit
                    .as_f64()
                    .is_some_and(|n| n.fract() == 0.0 && (1.0..=MOST_LIMIT as f64).contains(&n)) =>
            {
                Ok(())
            }
            Some(_) => Err(format!(
                "`limit` is how many times it acts in an hour at most: a whole number from 1 to {MOST_LIMIT}, or \
                 nothing for {USUAL_LIMIT}"
            )),
        },
        _ => Ok(()),
    }
}

impl Automation {
    /// The automation the row `id`, made by `made_by`, says; why it is
    /// none, where it says what none may.
    pub fn read(id: &str, data: &Map<String, Value>, made_by: &str) -> Result<Automation, String> {
        let when = text(data, WHEN);
        let mut writers: Vec<String> = Vec::new();
        for (by, _) in WRITERS.iter().rev() {
            let wrote = text(data, by);
            if !wrote.is_empty() && !writers.contains(&wrote) {
                writers.push(wrote);
            }
        }
        if writers.is_empty() {
            writers.push(made_by.to_string());
        }
        for name in [ON_TABLE, LIMIT] {
            fits(data, name)?;
        }
        Ok(Automation {
            id: id.to_string(),
            title: text(data, "title"),
            table: text(data, ON_TABLE),
            when: When::read(&when)
                .ok_or_else(|| format!("`when` is `{when}`, which is not when one acts"))?,
            conditions: conditions(&text(data, IF))?,
            steps: steps(&text(data, THEN))?,
            on: data.get(ON).and_then(Value::as_bool).unwrap_or(false),
            limit: data.get(LIMIT).and_then(Value::as_f64).map_or(USUAL_LIMIT, |limit| limit as i64),
            writers,
        })
    }

    /// What is wrong with its conditions for a table, in a sentence, where
    /// one can be judged of nothing.
    pub fn conditions_wrong(&self, table: &Collection) -> Option<String> {
        let columns = columns_of(table);
        let reader = Reader::new(0, None, "");
        self.conditions.iter().find_map(|condition| {
            let field = &condition.field;
            let Some(column) = columns.iter().find(|column| &column.name == field) else {
                return Some(format!("`{}` has no field called `{field}`: choose another", table.name));
            };
            if let Err(why) = filter::check(condition, &column.kind) {
                return Some(why);
            }
            filter::test(column, condition, &reader).is_none().then(|| {
                format!(
                    "the condition on `{}` says nothing to compare it with: fill it in",
                    heading(table, field)
                )
            })
        })
    }

    /// Whether a row of `table` meets every condition, for `reader`.
    pub fn meets(&self, table: &Collection, row: &Record, reader: &Reader) -> bool {
        if self.conditions.is_empty() {
            return true;
        }
        let columns = columns_of(table);
        let data = stamped(table, row);
        self.conditions.iter().all(|condition| {
            let column = columns.iter().find(|column| column.name == condition.field);
            column.is_some_and(|column| {
                filter::test(column, condition, reader)
                    .is_some_and(|test| filter::passes(column, &test, data.get(&column.name)))
            })
        })
    }

    /// Whether it acts on a row of `table` that was `before` (nothing for
    /// one added) and is `now`, written at `at`. `news` is whether the
    /// write changed something people are told of: one that changes only
    /// what is kept on the row by the program is no change of it.
    pub fn acts(
        &self,
        table: &Collection,
        before: Option<&Record>,
        now: &Record,
        (at, news): (i64, bool),
    ) -> bool {
        let me = self.writers.first().map(String::as_str).unwrap_or_default();
        let reader = Reader::new(at, None, me);
        let met = || self.meets(table, now, &reader);
        match self.when {
            When::Added => before.is_none() && met(),
            When::Changed => (before.is_none() || news) && met(),
            When::Matches => met() && !before.is_some_and(|before| self.meets(table, before, &reader)),
        }
    }
}

/// What the column `name` of `table` is headed.
pub fn heading(table: &Collection, name: &str) -> String {
    match (table.field(name), kernel::stamped::of(name)) {
        (Some(field), _) => crate::chosen::heading(field),
        (None, Some(stamp)) => stamp.heading.to_string(),
        (None, None) => name.to_string(),
    }
}

/// The field of `table` a word between braces names: by its heading or
/// its name, whatever the capitals.
pub fn named(table: &Collection, word: &str) -> Option<String> {
    let word = word.trim();
    columns_of(table)
        .into_iter()
        .map(|column| column.name)
        .find(|name| heading(table, name).eq_ignore_ascii_case(word) || name.eq_ignore_ascii_case(word))
}

/// The words `says` names between braces, each once.
pub fn words(says: &str) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    for part in says.split('{').skip(1) {
        if let Some((word, _)) = part.split_once('}')
            && !found.contains(&word)
        {
            found.push(word);
        }
    }
    found
}

/// `says` with each word between braces as `said` gives it: one it gives
/// nothing for is left as it was written.
pub fn filled(says: &str, said: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = says;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        let Some((word, then)) = after.split_once('}') else {
            out.push('{');
            rest = after;
            break;
        };
        match said(word) {
            Some(words) => out.push_str(&words),
            None => out.push_str(&format!("{{{word}}}")),
        }
        rest = then;
    }
    out.push_str(rest);
    out
}
