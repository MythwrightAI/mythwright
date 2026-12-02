//! Where what a fleet's worker asks or reports for a person about a card
//! goes: its question, what its round leaves for a person, and what it
//! says of the work it did.
//!
//! A column's stage row says it for every card there, and a card may say
//! any of it for itself, a field at a time, as a card's own review policy
//! is taken over its column's (`crate::policy`): what the card says is
//! taken, the rest is the row's, and what neither says is the default.
//!
//! - `asks_first`: `card` (the default), said on the card as the worker's
//!   comment; `channel`, said where the fleet reports.
//! - `asks_wait`: how long it waits on the card for anybody but the worker
//!   to say something there before it goes where `asks_then` says, as a
//!   time (`1h`, the default; `45m`, `2h30m`); `never`, it waits for good.
//! - `asks_then`: `channel` (the default), said where the fleet reports,
//!   with a link to the card; `nowhere`, nothing more.
//! - `asks_lead`: `on` (the default), the card's lead is named where it is
//!   said (the agent that follows the card's comments, else an agent it is
//!   given to); `off`, nobody is named.
//!
//! A cell that says something none of these is, is read as unsaid, and
//! said to be wrong where what applies to a card is shown.

use serde_json::{Map, Value};

/// The fields, as a card and a stage row name them.
pub const CELLS: [&str; 4] = ["asks_first", "asks_wait", "asks_then", "asks_lead"];

/// Where it is said first, the first the usual.
pub const FIRSTS: [&str; 2] = ["card", "channel"];

/// Where it goes once nobody has answered on the card, the first the usual.
pub const THENS: [&str; 2] = ["channel", "nowhere"];

/// Whether the card's lead is named, the first the usual.
pub const LEADS: [&str; 2] = ["on", "off"];

/// How long it waits on the card where nothing says.
pub const WAIT: &str = "1h";

/// The word for waiting on the card for good.
pub const NEVER: &str = "never";

/// One field of what applies to a card: what it is, where it came from
/// (`card`, `column`, or `default`), and why what was said there was not
/// taken, where it was not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub name: &'static str,
    pub value: String,
    pub from: &'static str,
    pub wrong: Option<String>,
}

/// What applies to a card, read whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asks {
    /// `card` or `channel`.
    pub first: String,
    /// How long it waits on the card, as said (`1h`); nothing for never.
    pub wait: Option<String>,
    /// `channel` or `nowhere`.
    pub then: String,
    /// Whether the card's lead is named.
    pub lead: bool,
}

/// Words a cell says, trimmed; nothing for an empty or absent one.
fn said(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::String(text)) if !text.trim().is_empty() => Some(text.trim().to_lowercase()),
        Some(Value::Bool(on)) => Some(if *on { "on" } else { "off" }.to_string()),
        _ => None,
    }
}

/// Why `value` is no value of the field `name`, where it is not one.
pub fn wrong(name: &str, value: &str) -> Option<String> {
    let one_of = |words: &[&str]| {
        (!words.contains(&value)).then(|| format!("`{name}` is {}; it says `{value}`", listed(words)))
    };
    match name {
        "asks_first" => one_of(&FIRSTS),
        "asks_then" => one_of(&THENS),
        "asks_lead" => one_of(&LEADS),
        "asks_wait" if value == NEVER => None,
        "asks_wait" => kernel::duration::parse(value)
            .err()
            .map(|_| format!("`asks_wait` is a time, as `1h` or `45m`, or `never`; it says `{value}`")),
        _ => Some(format!("`{name}` is not one of {}", listed(&CELLS))),
    }
}

fn listed(words: &[&str]) -> String {
    let words: Vec<String> = words.iter().map(|word| format!("`{word}`")).collect();
    match words.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} or {last}", rest.join(", ")),
        None => String::new(),
    }
}

/// What applies to a card, each field with where it came from: the card's
/// own (`card`), its column's stage row (`column`), or what neither says
/// (`default`). A value that is none of what the field may be is passed
/// over, and the next one down is taken, saying why.
pub fn effective(column: &Map<String, Value>, card: &Map<String, Value>) -> Vec<Cell> {
    let usual = |name: &str| match name {
        "asks_first" => FIRSTS[0],
        "asks_wait" => WAIT,
        "asks_then" => THENS[0],
        _ => LEADS[0],
    };
    CELLS
        .iter()
        .map(|name| {
            let mut wrong_said = None;
            for (from, row) in [("card", card), ("column", column)] {
                if let Some(value) = said(row.get(*name)) {
                    match wrong(name, &value) {
                        None => return Cell { name, value, from, wrong: wrong_said },
                        Some(why) => wrong_said = wrong_said.or(Some(why)),
                    }
                }
            }
            Cell { name, value: usual(name).to_string(), from: "default", wrong: wrong_said }
        })
        .collect()
}

/// What the cells come to.
pub fn read(cells: &[Cell]) -> Asks {
    let value = |name: &str| cells.iter().find(|cell| cell.name == name).map(|cell| cell.value.clone());
    let wait = value("asks_wait").unwrap_or_else(|| WAIT.to_string());
    Asks {
        first: value("asks_first").unwrap_or_else(|| FIRSTS[0].to_string()),
        wait: (wait != NEVER).then_some(wait),
        then: value("asks_then").unwrap_or_else(|| THENS[0].to_string()),
        lead: value("asks_lead").as_deref() != Some("off"),
    }
}

/// What applies to a card, from its column's row and its own fields.
pub fn of(column: &Map<String, Value>, card: &Map<String, Value>) -> Asks {
    read(&effective(column, card))
}

/// What applies, in one sentence that says where each field came from
/// that is not the default.
pub fn says(cells: &[Cell]) -> String {
    let of = |name: &str| match cells.iter().find(|cell| cell.name == name).map(|cell| cell.from) {
        Some("card") => " (this card's)",
        Some("column") => " (its column's)",
        _ => "",
    };
    let asks = read(cells);
    let first = match asks.first.as_str() {
        "channel" => "said where the fleet reports",
        _ => "said on the card",
    };
    let then = match (asks.first.as_str(), &asks.wait, asks.then.as_str()) {
        ("channel", ..) => String::new(),
        (_, None, _) => format!(", and waits there for an answer for good{}", of("asks_wait")),
        (_, Some(_), "nowhere") => format!(", and goes nowhere more{}", of("asks_then")),
        (_, Some(wait), _) => format!(
            ", and where nobody answers there within {wait}{} where the fleet reports{}",
            of("asks_wait"),
            of("asks_then")
        ),
    };
    let lead = match asks.lead {
        true => "naming the card's lead",
        false => "naming nobody",
    };
    format!(
        "what its worker asks or reports for a person is {first}{}{then}, {lead}{}",
        of("asks_first"),
        of("asks_lead")
    )
}
