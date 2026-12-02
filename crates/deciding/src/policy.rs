//! How a card's review goes: its policy, a field at a time.
//!
//! A column's stage row says how every card there is reviewed (`seats`,
//! `needed`, `picks`, `seating`, `decides`), and a card may say any of
//! them for itself: what it says is taken over the row, field by field,
//! and the rest is the row's, or what the program takes where neither
//! says. Either may be changed at any time, and is taken from then.
//!
//! - `seating`: `together`, the seats are asked as one, under one review
//!   (`std/review`, `agent.task` with `seats`); `each`, each seat is asked
//!   by itself, in the queue of the agent who takes it, when that agent is
//!   ready, and marks the card as it is done.
//! - `decides`: `enough`, the verdict is given as soon as enough have
//!   approved, or enough can no longer; `all`, once every seat has
//!   marked. Unsaid, it is `all` where seats are taken each and `enough`
//!   where they are taken together, as they always were.
//!
//! What a council taken `each` is to do when its policy changes between
//! marks ([`retaken`]), and what its marks come to ([`weigh`]), are
//! functions here with tables of cases, as is what is shown of where
//! each field came from ([`effective`]).

use serde_json::{Map, Value, json};

use crate::tally::{Counted, NO, Vote, YES, tally};

/// The fields of a review policy, as a card and a stage row name them.
pub const CELLS: [&str; 5] = ["seats", "needed", "picks", "seating", "decides"];

/// The agents a card names to sit in its review, by name, as its policy
/// says them: its members whose role there is a reviewer
/// (`kernel::members::reviewers`). Named, they are seated rather than
/// whoever its stage would pick, and there are at least as many seats.
pub const REVIEWERS: &str = "reviewers";

/// What of a card its policy is read from: its cells, and who is on it.
pub const FIELDS: [&str; 6] = ["seats", "needed", "picks", "seating", "decides", "members"];

/// The ways seats are taken, the first the usual.
pub const SEATINGS: [&str; 2] = ["together", "each"];

/// The ways a verdict is decided.
pub const DECIDES: [&str; 2] = ["enough", "all"];

/// Whether a cell says something: words, or a count of one or more.
pub fn said(value: Option<&Value>) -> bool {
    match value {
        Some(Value::String(text)) => !text.trim().is_empty(),
        Some(Value::Number(number)) => number.as_f64().is_some_and(|number| number >= 1.0),
        _ => false,
    }
}

/// The cells of a card's own policy that it says, and the reviewers it
/// names where it names any ([`REVIEWERS`]).
pub fn own(card: &Map<String, Value>) -> Map<String, Value> {
    let mut own: Map<String, Value> = CELLS
        .iter()
        .filter(|cell| said(card.get(**cell)))
        .map(|cell| (cell.to_string(), card[*cell].clone()))
        .collect();
    // Read from its members, or said already of what was read from them.
    let named = match card.get(REVIEWERS) {
        Some(said @ Value::Array(names)) if !names.is_empty() => said.clone(),
        _ => json!(named(card)),
    };
    if named.as_array().is_some_and(|names| !names.is_empty()) {
        own.insert(REVIEWERS.into(), named);
    }
    own
}

/// The agents a card names to sit in its review, of its members, in order.
pub fn named(card: &Map<String, Value>) -> Vec<String> {
    let lines: Vec<String> = card
        .get("members")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    kernel::members::reviewers(&kernel::members::read(&lines))
}

/// A stage row with what a card says of its own policy taken over it.
pub fn layered(row: &Map<String, Value>, card: &Map<String, Value>) -> Map<String, Value> {
    let mut row = row.clone();
    row.extend(own(card));
    row
}

/// How the seats are taken, as a (layered) row says.
pub fn seating(row: &Map<String, Value>) -> &'static str {
    match row.get("seating").and_then(Value::as_str).map(str::trim) {
        Some("each") => "each",
        _ => "together",
    }
}

/// How the verdict is decided, as a (layered) row says, and unsaid as its
/// seating has it.
pub fn decides(row: &Map<String, Value>) -> &'static str {
    match row.get("decides").and_then(Value::as_str).map(str::trim) {
        Some("all") => "all",
        Some("enough") => "enough",
        _ if seating(row) == "each" => "all",
        _ => "enough",
    }
}

/// A whole count a cell says, or none.
fn count(value: Option<&Value>) -> i64 {
    value.and_then(Value::as_f64).filter(|count| *count >= 1.0).map_or(0, |count| count as i64)
}

/// More than half of `seats`.
pub fn more_than_half(seats: i64) -> i64 {
    seats / 2 + 1
}

/// One field of the policy a card's review is under: what it is, where it
/// came from (`card`, `column`, or `default`), and in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub name: &'static str,
    pub value: Value,
    pub from: &'static str,
}

/// The policy a card is reviewed under, each field with where it came
/// from: the card's own (`card`), the stage row of its column as it is
/// written (`column`), or what neither says (`default`): every agent of
/// the role (`agents`), more than half of the seats, the first of those
/// free, together, and enough where together and all where each.
pub fn effective(column: &Map<String, Value>, card: &Map<String, Value>, agents: i64) -> Vec<Cell> {
    let from = |cell: &str| {
        if said(card.get(cell)) {
            Some(("card", card[cell].clone()))
        } else if said(column.get(cell)) {
            Some(("column", column[cell].clone()))
        } else {
            None
        }
    };
    let layered = layered(column, card);
    let named = named(card);
    let seats =
        from("seats").map_or(("default", json!(agents)), |(from, value)| (from, json!(count(Some(&value)))));
    // As many seats at least as the card names reviewers.
    let seats = match seats.1.as_i64() {
        Some(count) if (named.len() as i64) > count => ("card", json!(named.len())),
        _ => seats,
    };
    let needed = from("needed")
        .map_or(("default", json!(more_than_half(seats.1.as_i64().unwrap_or(0)))), |(from, value)| {
            (from, json!(count(Some(&value))))
        });
    let picks = from("picks").unwrap_or(("default", json!("first")));
    let seated =
        from("seating").map_or(("default", json!("together")), |(from, _)| (from, json!(seating(&layered))));
    let decided = from("decides")
        .map_or(("default", json!(decides(&layered))), |(from, _)| (from, json!(decides(&layered))));
    let mut cells: Vec<Cell> =
        [("seats", seats), ("needed", needed), ("picks", picks), ("seating", seated), ("decides", decided)]
            .into_iter()
            .map(|(name, (from, value))| Cell { name, value, from })
            .collect();
    if !named.is_empty() {
        cells.push(Cell { name: REVIEWERS, value: json!(named), from: "card" });
    }
    cells
}

/// The policy in one sentence, saying where each field came from that is
/// not the default: what a card's history says as a change is taken in.
pub fn says(cells: &[Cell]) -> String {
    let get = |name: &str| cells.iter().find(|cell| cell.name == name);
    let of = |name: &str| match get(name).map(|cell| cell.from) {
        Some("card") => " (this card's)",
        Some("column") => " (its column's)",
        _ => "",
    };
    let value = |name: &str| get(name).map(|cell| kernel::text::display(&cell.value)).unwrap_or_default();
    let (seating, decides) = (value("seating"), value("decides"));
    let taken = if seating == "each" { "each taken when its agent is ready" } else { "taken together" };
    let decided = if decides == "all" { "once every seat has marked it" } else { "as soon as enough have" };
    // The reviewers it names sit first, and any seat over is picked.
    let named: Vec<String> = get(REVIEWERS)
        .and_then(|cell| cell.value.as_array())
        .into_iter()
        .flatten()
        .map(kernel::text::display)
        .collect();
    let sits = match named.is_empty() {
        true => format!("{}{}", value("picks"), of("picks")),
        false => format!(
            "{} (this card's), then {}{}",
            kernel::became::joined(&named),
            value("picks"),
            of("picks")
        ),
    };
    format!(
        "it is reviewed by {} {}{}, {} of them to approve{}, {taken}{}; decided {decided}{}; who sits: {sits}",
        value("seats"),
        if value("seats") == "1" { "seat" } else { "seats" },
        of("seats"),
        value("needed"),
        of("needed"),
        of("seating"),
        of("decides"),
    )
}

/// What a review shipped under a row is told it was begun under, as one
/// word: the row's (`review/seats/needed`, as it always was) where the card
/// says nothing of its own and the row nothing of how seats are taken or
/// the verdict decided; else that, then `|`, then those that are said.
pub fn word(row_word: &str, row: &Map<String, Value>, card: &Map<String, Value>) -> String {
    let mut more = own(card);
    for cell in ["seating", "decides"] {
        if !more.contains_key(cell) && said(row.get(cell)) {
            more.insert(cell.into(), row[cell].clone());
        }
    }
    match more.is_empty() {
        true => row_word.to_string(),
        false => format!("{row_word}|{}", Value::Object(more)),
    }
}

/// What a word of [`word`] comes to, with what `mine` says beside its row
/// where `word` says only a row's: how many look and need to approve, by
/// what review, how they are seated and how it is decided.
pub fn arrangement(word: &str, mine: &str) -> Map<String, Value> {
    let (row, more) = word.split_once('|').unwrap_or((word, ""));
    let more = match more.is_empty() {
        true => mine.split_once('|').map(|(_, more)| more).unwrap_or(""),
        false => more,
    };
    let mut parts = row.rsplitn(3, '/');
    let (needed, seats, review) = (parts.next(), parts.next(), parts.next());
    let mut said = Map::new();
    said.insert("review".into(), json!(review.unwrap_or_default()));
    said.insert("seats".into(), json!(seats.and_then(|seats| seats.parse::<i64>().ok()).unwrap_or(0)));
    said.insert("needed".into(), json!(needed.and_then(|needed| needed.parse::<i64>().ok()).unwrap_or(0)));
    if let Ok(Value::Object(more)) = serde_json::from_str::<Value>(more) {
        for cell in ["seats", "needed"] {
            if let Some(count) = more.get(cell).filter(|value| self::said(Some(value))) {
                said.insert(cell.into(), json!(self::count(Some(count))));
            }
        }
        for cell in ["seating", "decides", REVIEWERS] {
            if let Some(value) = more.get(cell) {
                said.insert(cell.into(), value.clone());
            }
        }
    }
    let (seated, decided) = (seating(&said), decides(&said));
    said.insert("seating".into(), json!(seated));
    said.insert("decides".into(), json!(decided));
    said
}

/// Whether a review begun under `mine` is reviewing the way `now` says.
pub fn same(mine: &str, now: &str) -> bool {
    arrangement(mine, mine) == arrangement(now, mine)
}

/// One seat's mark on a card: which seat, who, what they chose and said.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    pub seat: i64,
    pub vote: Vote,
}

impl Mark {
    pub fn read(kept: &Value) -> Mark {
        let text = |key: &str| kept.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        Mark {
            seat: kept.get("seat").and_then(Value::as_i64).unwrap_or(0),
            vote: Vote { by: text("by"), decision: text("decision"), words: text("words") },
        }
    }

    pub fn kept(&self) -> Value {
        json!({ "seat": self.seat, "by": self.vote.by, "decision": self.vote.decision, "words": self.vote.words })
    }
}

/// What the marks so far come to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Weighed {
    /// `passed`, `failed`, `undecided`, or empty while it waits.
    pub came: &'static str,
    pub by: String,
    pub words: String,
    pub approved: i64,
    pub against: i64,
    /// How many marks are counted: those of seats the policy still has.
    pub counted: i64,
}

/// What the marks of a council whose seats are taken each come to, under
/// the policy as it is now: only the marks of the seats it still has are
/// counted (a seat taken away keeps its mark, which is no longer counted),
/// and with `all` nothing is decided until each of them has marked.
pub fn weigh(marks: &[Mark], seats: i64, needed: i64, decides: &str) -> Result<Weighed, String> {
    if !DECIDES.contains(&decides) {
        return Err(format!("`decides` is `enough` or `all`; it is `{decides}`"));
    }
    let mut counted: Vec<&Mark> = marks.iter().filter(|mark| mark.seat >= 1 && mark.seat <= seats).collect();
    counted.sort_by_key(|mark| mark.seat);
    counted.dedup_by_key(|mark| mark.seat);
    // Said by who marked, whichever seat each was given: which agent took
    // which seat is whoever was free first, and is no part of the verdict.
    counted.sort_by(|one, other| (&one.vote.by, one.seat).cmp(&(&other.vote.by, other.seat)));
    let votes: Vec<Vote> = counted.iter().map(|mark| mark.vote.clone()).collect();
    let tallied = tally(&Counted { votes: &votes, seats, needed, yes: YES, no: NO })?;
    let all_in = votes.len() as i64 >= seats;
    let came = if decides == "all" && !all_in { "" } else { tallied.came };
    Ok(Weighed {
        came,
        by: tallied.by,
        words: tallied.words,
        approved: tallied.approved,
        against: tallied.against,
        counted: votes.len() as i64,
    })
}

/// What changes for a council taken each, as its policy changes between
/// marks: the seats to be asked now, those to be called off, and those
/// whose mark is no longer counted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Retaken {
    pub ask: Vec<i64>,
    pub off: Vec<i64>,
    pub uncounted: Vec<i64>,
}

/// From the seats asked and not called off (`live`), those that have
/// marked, and how many seats there are to be now: a seat there is to be
/// that is neither asked nor marked is asked; a seat taken away that has
/// not marked is called off, and one that has keeps its mark, no longer
/// counted. A seat given again that had marked is counted again, and is
/// not asked a second time.
pub fn retaken(live: &[i64], marked: &[i64], seats: i64) -> Retaken {
    let mut now = Retaken::default();
    for seat in 1..=seats {
        if !live.contains(&seat) && !marked.contains(&seat) {
            now.ask.push(seat);
        }
    }
    let mut gone: Vec<i64> = live.iter().chain(marked).copied().filter(|seat| *seat > seats).collect();
    gone.sort_unstable();
    gone.dedup();
    for seat in gone {
        match marked.contains(&seat) {
            true => now.uncounted.push(seat),
            false => now.off.push(seat),
        }
    }
    now
}
