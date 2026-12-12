//! What a board's rules are said as, column by column: each rule a column
//! has, in a sentence with the bot's name; what a rule that moves cards
//! into a column says there; and the one plain sentence a column's head
//! says of them, only where it tells something.
//!
//! A rule is read from its row of `stages` as the fleet fills it in
//! (`std/arrangement`): what is done is a review where nothing says, the
//! role is what the row is called written as a name is, its column is the
//! one its title names, a worked card goes on to review, one sent back
//! goes to doing. What the figures are (how many cards are at work, how
//! many of a role are free) is handed in; nothing here reads anything.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Map, Value};

use super::{Driver, GivesTo, Whom, a_person, gives_to, gives_word};

/// The column where cards are in hand while they are worked.
const DOING: &str = "doing";

/// A column as a sentence names it: as the board calls it, its first
/// letter made a capital (`Ready`).
pub fn called(column: &str) -> String {
    let mut letters = column.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// A word with its article: `a worker`, `an architect`.
fn one(word: &str) -> String {
    let an = word.chars().next().is_some_and(|first| "aeiouAEIOU".contains(first));
    format!("{} {word}", if an { "an" } else { "a" })
}

/// So many of a word, `1 worker`, `2 workers`.
fn many(count: i64, word: &str) -> String {
    match count {
        1 => format!("1 {word}"),
        count => format!("{count} {word}s"),
    }
}

/// A rule, as its row says it with what it leaves unsaid filled in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ruled {
    /// The row's id and what it is called.
    pub id: String,
    pub title: String,
    pub column: String,
    pub does: String,
    pub role: String,
    pub pass: String,
    pub fail: String,
    pub seats: i64,
    pub needed: i64,
    pub at_once: i64,
    pub next_after: String,
    pub merge: bool,
    pub driven: String,
    pub paused: bool,
    pub gives: String,
    pub gives_to: Vec<String>,
    /// Which cards it is for: the lines of its `only` and `skip`
    /// ([`crate::passing`]).
    pub only: Vec<String>,
    pub skip: Vec<String>,
}

impl Ruled {
    /// A rule from its row's id and cells, as a record keeps them.
    pub fn of(id: &str, cells: &Map<String, Value>) -> Ruled {
        let text = |name: &str| match cells.get(name) {
            Some(Value::String(said)) => said.trim().to_string(),
            Some(Value::Null) | None => String::new(),
            Some(other) => other.to_string(),
        };
        let number = |name: &str| {
            cells.get(name).and_then(|value| value.as_i64().or_else(|| value.as_str()?.trim().parse().ok()))
        };
        let flag = |name: &str| match cells.get(name) {
            Some(Value::Bool(on)) => *on,
            Some(Value::String(said)) => matches!(said.trim(), "true" | "on" | "yes"),
            _ => false,
        };
        let lines = |name: &str| -> Vec<String> {
            let cell = cells.get(name).and_then(Value::as_array);
            cell.map(|lines| lines.iter().map(kernel::text::display).collect()).unwrap_or_default()
        };
        let title = text("title");
        let or = |said: String, usual: String| if said.is_empty() { usual } else { said };
        let does = or(text("does"), "review".into());
        let pass = or(text("pass"), if does == "work" { "review".into() } else { String::new() });
        Ruled {
            id: id.to_string(),
            column: or(text("column"), title.clone()),
            role: or(text("role"), kernel::rows::slug(&title)),
            fail: or(text("fail"), DOING.into()),
            pass,
            does,
            seats: number("seats").unwrap_or(0),
            needed: number("needed").unwrap_or(0),
            at_once: number("at_once").unwrap_or(0),
            next_after: text("next_after"),
            merge: flag("merge"),
            driven: text("driven"),
            paused: flag("paused"),
            gives: text("gives"),
            gives_to: lines("gives_to"),
            only: lines("only"),
            skip: lines("skip"),
            title,
        }
    }

    fn driver(&self) -> Driver {
        Driver::of(&self.driven)
    }
}

/// How many agents a role has, and how many of them have nothing in hand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoleHas {
    pub count: i64,
    pub free: i64,
}

/// A card, as much as the figures go by.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardAt {
    pub status: String,
    /// The column a stage took it from to be worked, where one did.
    pub taken: String,
    pub assignee: String,
}

/// A board, as its rules are said of: the bot's name, the columns, the
/// rows of `stages`, each role's agents and the cards.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoardRules {
    pub bot: String,
    pub columns: Vec<String>,
    pub rules: Vec<Ruled>,
    pub roles: BTreeMap<String, RoleHas>,
    pub cards: Vec<CardAt>,
}

/// One rule of a column, as it is said.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct RuleSaid {
    /// The row it is, and what the row is called.
    pub row: String,
    pub title: String,
    /// The rule in a sentence.
    pub says: String,
    /// How it stands, where something holds it up: paused, or nobody to
    /// do it.
    pub state: Option<String>,
    /// What waits in the column because of how the rule goes: cards held
    /// for people, cards waiting to be moved by hand.
    pub waits: Vec<String>,
    /// Who moves its cards on (`bot`, `person`, `agent:<name>`), whether
    /// it is paused, and who a card it takes is given to.
    pub driven: String,
    pub paused: bool,
    pub gives: String,
    /// Whether it takes cards from its column, and so may be paused,
    /// moved on by hand and give its cards: where cards are worked. A
    /// rule that reviews, plans or begins something for each card that
    /// comes reads none of the three.
    pub takes: bool,
    /// What is wrong with how it says who gets a card, where something is.
    pub wrong: Option<String>,
}

/// What is said of one column.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ColumnSaid {
    pub column: String,
    /// The rules whose cards are this column's.
    pub rules: Vec<RuleSaid>,
    /// What each rule that moves cards into this column says of it here.
    pub brings: Vec<String>,
    /// The one plain sentence its head says, where it tells something.
    pub head: Option<String>,
    /// Something here wants looking at: a rule of it is paused.
    pub marked: bool,
}

/// What the board's rules are said as, a column at a time, in the order
/// of its columns, and every column, with a rule or not; then any column
/// a rule names that the board has not got.
pub fn said(board: &BoardRules) -> Vec<ColumnSaid> {
    let bot = if board.bot.is_empty() { "the factory's bot" } else { board.bot.as_str() };
    let mut columns: Vec<String> = board.columns.clone();
    for rule in &board.rules {
        if !columns.contains(&rule.column) {
            columns.push(rule.column.clone());
        }
    }
    columns
        .iter()
        .map(|column| {
            let mine: Vec<&Ruled> = board.rules.iter().filter(|rule| rule.column == *column).collect();
            let rules: Vec<RuleSaid> = mine.iter().map(|rule| rule_said(board, rule, bot)).collect();
            let brings: Vec<String> =
                board.rules.iter().flat_map(|rule| brings(board, rule, column, bot)).collect();
            let mut head: Vec<String> = rules.iter().flat_map(|rule| rule.waits.clone()).collect();
            head.extend(board.rules.iter().filter_map(|rule| brought_head(board, rule, column)));
            ColumnSaid {
                column: column.clone(),
                marked: rules.iter().any(|rule| rule.paused),
                rules,
                brings,
                head: (!head.is_empty()).then(|| head.join(" · ")),
            }
        })
        .collect()
}

/// Whom a rule gives a card it takes to, as the end of a sentence says it.
fn giving(rule: &Ruled, lines: &[GivesTo]) -> String {
    let role = one(&rule.role);
    match gives_word(&rule.gives).unwrap_or("role") {
        "least" => format!("the {} given least so far", rule.role),
        "members" => format!("one of its members, else to {role}"),
        "labels" | "role" if !lines.is_empty() => {
            let each: Vec<String> = lines
                .iter()
                .map(|line| {
                    let fits = match &line.fits {
                        super::Fits::Label(label) => label.clone(),
                        super::Fits::Kind(kind) => format!("a {kind}"),
                    };
                    let to = match &line.to {
                        Whom::Agent(name) => name.clone(),
                        Whom::Role(role) => one(role),
                    };
                    format!("{fits} to {to}")
                })
                .collect();
            let kinds = lines.iter().any(|line| matches!(line.fits, super::Fits::Kind(_)));
            let by = if kinds { "its labels and kind" } else { "its labels" };
            format!("whom {by} say ({}), else to {role}", each.join(", "))
        }
        _ => role,
    }
}

/// When a rule where cards are worked takes the next: as a sentence begins.
fn when(rule: &Ruled, has: RoleHas) -> String {
    let free = format!("{} is free", one(&rule.role));
    if rule.next_after == "merged" {
        return format!("When the last card worked from here is merged and {free}");
    }
    match rule.at_once {
        1 if has.count > 1 => return format!("When {free} and no card is at work"),
        at_once if at_once > 1 && at_once < has.count => {
            return format!("When {free} and fewer than {at_once} cards are at work");
        }
        _ => {}
    }
    format!("When {free}")
}

fn rule_said(board: &BoardRules, rule: &Ruled, bot: &str) -> RuleSaid {
    let has = board.roles.get(&rule.role).copied().unwrap_or_default();
    let (lines, wrong) = match (gives_word(&rule.gives), gives_to(&rule.gives_to)) {
        (Err(why), _) | (_, Err(why)) => (Vec::new(), Some(why)),
        (Ok(_), Ok(lines)) => (lines, None),
    };
    let here = called(&rule.column);
    let on_pass = |what: &str| match rule.pass.is_empty() {
        true => format!("; on pass, {what} leaves it here"),
        false if rule.merge => format!("; on pass, {what} merges it and moves it to {}", called(&rule.pass)),
        false => format!("; on pass, to {}", called(&rule.pass)),
    };
    let driver = rule.driver();
    let says = match rule.does.as_str() {
        "work" => {
            let giving = giving(rule, &lines);
            let to = called(DOING);
            match &driver {
                Driver::Bot if gives_word(&rule.gives) == Ok("person") => format!(
                    "{}, {bot} moves the next card a person has given to an agent to {to}{}.",
                    when(rule, has),
                    on_pass("it")
                ),
                Driver::Bot => format!(
                    "{}, {bot} moves the next card to {to} and gives it to {giving}{}.",
                    when(rule, has),
                    on_pass("it")
                ),
                Driver::Person => format!(
                    "A person moves cards from {here} to {to}; {bot} then gives each to {giving}{}.",
                    on_pass("it")
                ),
                Driver::Agent(name) => format!(
                    "{name} moves cards from {here} to {to}; {bot} then gives each to {giving}{}.",
                    on_pass("it")
                ),
            }
        }
        "review" => {
            let who = match (rule.seats, has.count) {
                (0, 1) => format!("the {}", rule.role),
                (0, _) => format!("every {}", rule.role),
                (seats, _) => many(seats, &rule.role),
            };
            let needed = match rule.needed {
                needed if needed > 0 && rule.seats != 1 => format!(" ({needed} to pass)"),
                _ => String::new(),
            };
            format!(
                "When a card comes to {here}, {bot} asks {who} to look it over{needed}{}; on fail, back to {}.",
                on_pass("it"),
                called(&rule.fail)
            )
        }
        "plan" => format!("When a card comes to {here}, {bot} gives it to {} to plan{}.", one(&rule.role), {
            match rule.pass.is_empty() {
                true => "; a person moves it on once it is planned".to_string(),
                false => format!("; once planned, to {}", called(&rule.pass)),
            }
        }),
        other => format!("When a card comes to {here}, {bot} starts {other} for it{}.", on_pass("it")),
    };
    // What it does of a card it is not for, where its row says which it is for.
    let to = match rule.pass.is_empty() {
        true => {
            board.columns.iter().skip_while(|one| **one != rule.column).nth(1).cloned().unwrap_or_default()
        }
        false => rule.pass.clone(),
    };
    let says = match crate::passing::sentence(&rule.only, &rule.skip, &to) {
        Some(more) => format!("{says} {more}"),
        None => says,
    };
    let takes = rule.does == "work";
    let mut state = None;
    if rule.paused && takes {
        state = Some(format!("Paused: {bot} takes no card from {here} until the rule is resumed."));
    } else if has.count == 0 && driver == Driver::Bot {
        state = Some(format!("Nobody is in the {} role, so cards wait here for a person.", rule.role));
    }
    RuleSaid {
        row: rule.id.clone(),
        title: rule.title.clone(),
        says,
        state,
        waits: waits(board, rule),
        driven: driver.word(),
        paused: rule.paused && takes,
        takes,
        gives: gives_word(&rule.gives).unwrap_or("role").to_string(),
        wrong,
    }
}

/// What waits in a rule's column because of how the rule goes, each as
/// a few words: only where cards are worked, which is where a rule takes
/// cards from a column.
fn waits(board: &BoardRules, rule: &Ruled) -> Vec<String> {
    if rule.does != "work" {
        return Vec::new();
    }
    let here: Vec<&CardAt> = board.cards.iter().filter(|card| card.status == rule.column).collect();
    let mut said = Vec::new();
    let held = here.iter().filter(|card| a_person(&card.assignee)).count();
    let driver = rule.driver();
    if rule.paused && !here.is_empty() {
        said.push(format!("{} wait while it is paused", here.len()));
    } else if driver != Driver::Bot && !here.is_empty() {
        let by = match &driver {
            Driver::Agent(name) => format!("for {name} to move them"),
            _ => "to be moved by hand".to_string(),
        };
        said.push(format!(
            "{} {by}",
            match here.len() {
                1 => "1 waits".to_string(),
                count => format!("{count} wait"),
            }
        ));
    } else {
        if held > 0 {
            said.push(format!("{held} held for people"));
        }
        let unpicked = here.iter().filter(|card| card.assignee.is_empty()).count();
        if gives_word(&rule.gives) == Ok("person") && unpicked > 0 {
            said.push(format!("{unpicked} to be given to an agent"));
        }
    }
    said
}

/// How many cards a rule where cards are worked has in hand, and how many
/// of its role are free, as a column it moves cards into says it.
fn at_work(board: &BoardRules, rule: &Ruled) -> (usize, RoleHas) {
    let working = board.cards.iter().filter(|card| card.status == DOING && card.taken == rule.column).count();
    (working, board.roles.get(&rule.role).copied().unwrap_or_default())
}

/// What a rule says in `column` where it moves cards into it.
fn brings(board: &BoardRules, rule: &Ruled, column: &str, bot: &str) -> Vec<String> {
    let from = called(&rule.column);
    let mut said = Vec::new();
    match rule.does.as_str() {
        "work" => {
            if column == DOING {
                let (working, has) = at_work(board, rule);
                let figures = format!("{working} at work, {} free", many(has.free, &rule.role));
                said.push(match rule.driver() {
                    Driver::Bot if rule.paused => {
                        format!("{bot} brings cards here from {from}, and is paused ({figures})")
                    }
                    Driver::Bot => format!("{bot} brings cards here from {from} ({figures})"),
                    Driver::Person => format!(
                        "A person brings cards here from {from}; {bot} gives each to an agent ({figures})"
                    ),
                    Driver::Agent(name) => {
                        format!(
                            "{name} brings cards here from {from}; {bot} gives each to an agent ({figures})"
                        )
                    }
                });
            }
            if rule.pass == column {
                said.push(format!("{bot} brings cards here from {} once they are worked", called(DOING)));
            }
        }
        "review" => {
            if rule.pass == column {
                said.push(format!("{bot} brings cards here from {from} once they pass"));
            }
            if rule.fail == column {
                said.push(format!("{bot} sends cards back here from {from} when they fail"));
            }
        }
        "plan" => {
            if rule.pass == column {
                said.push(format!("{bot} brings cards here from {from} once they are planned"));
            }
        }
        other => {
            if rule.pass == column {
                said.push(format!("{bot} brings cards here from {from} once {other} is done with them"));
            }
        }
    }
    said
}

/// What a column cards are worked in says in its head of the rule that
/// brings them, in a few words, and only where it tells something:
/// whether one of its role is free or all are busy, or it is paused, or
/// nobody is in the role. How many cards wait in the column it takes from
/// is not said: that column says it (the owner found it told little).
/// With nothing at work and nothing waiting there is nothing to say, and
/// it says nothing.
fn brought_head(board: &BoardRules, rule: &Ruled, column: &str) -> Option<String> {
    if rule.does != "work" || column != DOING {
        return None;
    }
    let (working, has) = at_work(board, rule);
    let waiting =
        board.cards.iter().filter(|card| card.status == rule.column && !a_person(&card.assignee)).count();
    if working == 0 && waiting == 0 {
        return None;
    }
    let who = match (rule.paused, has.count, has.free) {
        (true, _, _) => "Paused".to_string(),
        (_, 0, _) => format!("No {}", rule.role),
        (_, 1, 0) => format!("The {} is busy", rule.role),
        (_, count, 0) => format!("All {} busy", many(count, &rule.role)),
        (_, _, free) => format!("{} free", many(free, &rule.role)),
    };
    Some(who)
}
