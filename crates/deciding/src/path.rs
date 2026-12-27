//! A card's path across its board: where it has been, where it is, and
//! where it is expected to go.
//!
//! Where it has been is read from its history ([`been`]): each column it
//! came to, how it came there and how it left, who held it there and for
//! how long, and the round of its cost each stay was part of. Where it is
//! expected to go is [`ahead`]: from the column it is in now, what the
//! board's rules (the rows of the project's `stages`) and the card's own
//! settings (its review policy and where what its worker asks goes) say
//! comes next, a step at a time, with each branch's condition: on pass,
//! on fail, while it waits on an answer, and where no rule moves a card on,
//! that it waits for a person. Both are functions of plain values, each
//! with a table of cases; what they are handed is read by whoever asks
//! (`agents::path`), and nothing is kept for either.
//!
//! A review that left the card for a person is over for this stay.
//! Beyond that, what is expected is what the rules say now, never a guess
//! from what happened before: a card is shown going where a rule would
//! send it, and a column no rule moves cards out of is said to wait for a
//! person, who is expected to move it on to the board's next column. A
//! loop (sent back to be worked again) is a step of its own that is not
//! followed further, so what is expected is a tree of steps from where the
//! card is.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_json::{Map, Value};

use crate::rules::{Driver, Ruled, Takes, Taking, an_agent, called, takes};

mod been;

pub use been::{Visit, answered, been};

/// The column where cards are in hand while they are worked.
const DOING: &str = "doing";

/// How many times a card may be sent back from a stage before it is left
/// for a person, where its row says nothing: as the stage counts it.
const ROUNDS: i64 = 2;
/// The same, of a stage that plans.
const PLAN_ROUNDS: i64 = 8;

/// The most steps that are said ahead: a board is a few columns, and a
/// longer walk is one that went round.
const MOST: usize = 32;

kernel::came! {
    /// What a step ahead is.
    pub enum Kind {
        /// It waits in a column for a rule to take it.
        Wait => "wait",
        /// It is worked.
        Work => "work",
        /// It is looked over.
        Review => "review",
        /// It is planned.
        Plan => "plan",
        /// A blueprint the row names is started for it.
        Stage => "stage",
        /// It waits for a person: no rule moves it on from there.
        Person => "person",
        /// What its worker asks waits on an answer.
        Asks => "asks",
        /// It is left for a person: sent back as often as it may be.
        Left => "left",
        /// It is in the board's last column: finished.
        End => "end",
        /// It passes through a column whose stage is not for it (card 1145).
        Through => "through",
    }
}

kernel::came! {
    /// What a step ahead follows from: the edge that leads to it.
    pub enum On {
        /// What happens next where it is.
        Next => "next",
        /// It passed, was planned or was worked.
        Pass => "pass",
        /// It was sent back.
        Fail => "fail",
        /// Its worker asked something.
        Asks => "asks",
        /// A person moved it on.
        Person => "person",
    }
}

/// A step it is expected to take.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Step {
    /// What it is called among the steps (`e1`, `e2`, …), and the step it
    /// follows: `now`, where the card is, or another step's.
    pub id: String,
    pub after: String,
    /// What leads to it, and in words, as its edge says it.
    pub on: &'static str,
    pub when: String,
    /// The column it is in.
    pub column: String,
    pub kind: &'static str,
    /// What happens to it there, in a few words, and more where there is.
    pub says: String,
    pub also: Vec<String>,
    /// Who does it: an agent by its name, or a role.
    pub who: String,
    /// The row of `stages` that says it, where one does.
    pub rule: String,
    /// It is in the column the card is in now: what is to happen there.
    pub here: bool,
    /// It goes back where the card has been, and is not followed further.
    pub again: bool,
    /// It is on the line the card is expected to take, not a branch of it.
    pub main: bool,
}

/// What [`ahead`] is asked: the board, its rules and who is in each role,
/// and the card as it is (or as it would be, with what is tried over it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ahead {
    /// The factory's bot, as it is called.
    pub bot: String,
    /// The board's columns, left to right.
    pub columns: Vec<String>,
    /// The rows of the project's `stages`, each its id and its cells.
    pub rows: Vec<(String, Map<String, Value>)>,
    /// How many agents each role has.
    pub roles: BTreeMap<String, i64>,
    /// The card's fields: its own review policy and where what its worker
    /// asks goes are read from them.
    pub card: Map<String, Value>,
    /// The column it is in, the column a stage took it from to be worked,
    /// and whom it is given to.
    pub status: String,
    /// The current stay has already ended in a decision to wait for a person.
    pub left: bool,
    pub taken: String,
    pub assignee: String,
    /// A person stopped this agent, which still has the card.
    pub stopped: bool,
    /// How many times it was sent back, and how many more rounds than its
    /// stage allows it was given.
    pub sent: i64,
    pub given: i64,
    /// The words its kind is known by (the word it ships as, what the board
    /// calls it, its row's id), for the stages that say which cards they
    /// are for (`only`, `skip`).
    pub kinds: Vec<String>,
}

/// A rule, as it is read, with the cells of its row.
struct Rule<'a> {
    ruled: Ruled,
    cells: &'a Map<String, Value>,
}

/// Where the walk is: a column, and, in hand, the rule it was taken from.
#[derive(Clone)]
struct At {
    column: String,
    taken: String,
}

struct Walk<'a> {
    asked: &'a Ahead,
    rules: Vec<Rule<'a>>,
    steps: Vec<Step>,
    seen: BTreeSet<String>,
}

/// A role as one of it is named: `a worker`, `an architect`.
fn one(role: &str) -> String {
    let an = role.chars().next().is_some_and(|first| "aeiouAEIOU".contains(first));
    format!("{} {role}", if an { "an" } else { "a" })
}

/// So many of a role: `1 reviewer`, `3 reviewers`.
fn many(count: i64, role: &str) -> String {
    match count {
        1 => format!("1 {role}"),
        count => format!("{count} {role}s"),
    }
}

fn number(cells: &Map<String, Value>, name: &str) -> Option<i64> {
    cells.get(name).and_then(|value| value.as_i64().or_else(|| value.as_str()?.trim().parse().ok()))
}

/// The steps a card is expected to take from where it is, in the order
/// they are walked: what is to happen where it is now first, then the
/// line it is expected to take, each step with its branches beside it.
/// Nothing for a card in the board's last column.
pub fn ahead(asked: &Ahead) -> Vec<Step> {
    let rules = asked.rows.iter().map(|(id, cells)| Rule { ruled: Ruled::of(id, cells), cells }).collect();
    let mut walk = Walk { asked, rules, steps: Vec::new(), seen: BTreeSet::new() };
    let taken = if asked.status == DOING { asked.taken.clone() } else { String::new() };
    walk.from(At { column: asked.status.clone(), taken }, "now", On::Next, String::new(), true);
    walk.steps
}

impl<'a> Walk<'a> {
    fn last(&self) -> Option<&str> {
        self.asked.columns.last().map(String::as_str)
    }

    /// The column after `column` in the board's order, where a person who
    /// moves a card on is expected to put it.
    fn after(&self, column: &str) -> Option<String> {
        let at = self.asked.columns.iter().position(|one| one == column)?;
        self.asked.columns.get(at + 1).cloned()
    }

    /// The rule whose cards are a column's: one that works cards takes
    /// them from its column, and has them in hand where they are worked.
    fn rule_of(&self, at: &At) -> Option<&Rule<'a>> {
        if at.column == DOING && !at.taken.is_empty() {
            return self.rules.iter().find(|rule| rule.ruled.column == at.taken && rule.ruled.does == "work");
        }
        self.rules.iter().find(|rule| rule.ruled.column == at.column)
    }

    fn role_count(&self, role: &str) -> i64 {
        self.asked.roles.get(role).copied().unwrap_or(0)
    }

    fn push(&mut self, after: &str, on: On, when: String, at: &At, kind: Kind, says: String) -> String {
        let id = format!("e{}", self.steps.len() + 1);
        let here = after == "now" && on == On::Next;
        self.steps.push(Step {
            id: id.clone(),
            after: after.to_string(),
            on: on.word(),
            when,
            column: at.column.clone(),
            kind: kind.word(),
            says,
            also: Vec::new(),
            who: String::new(),
            rule: String::new(),
            here,
            again: false,
            main: false,
        });
        id
    }

    fn step(&mut self, id: &str) -> &mut Step {
        self.steps.iter_mut().find(|step| step.id == id).expect("a step just pushed")
    }

    /// A step back where the card has been: sent back, it is worked again.
    fn again(&mut self, after: &str, when: String, column: &str, says: String, rule: &str) {
        let at = At { column: column.to_string(), taken: String::new() };
        let id = self.push(after, On::Fail, when, &at, Kind::Work, says);
        let step = self.step(&id);
        step.again = true;
        step.rule = rule.to_string();
    }

    /// The steps from `at`, come to by `on` from `after`: what happens to
    /// the card there, then where it goes from there. `first` is the column
    /// the card is in now, whose step says what is to happen where it is.
    fn from(&mut self, at: At, after: &str, on: On, when: String, first: bool) {
        if self.steps.len() >= MOST {
            return;
        }
        let key = format!("{}|{}", at.column, at.taken);
        if !first && self.seen.contains(&key) {
            let id = self.push(after, on, when, &at, Kind::Wait, "where it has been already".into());
            self.step(&id).again = true;
            return;
        }
        self.seen.insert(key);
        if self.last() == Some(at.column.as_str()) {
            if !first {
                let id = self.push(after, on, when, &at, Kind::End, "finished".into());
                self.step(&id).main = true;
            }
            return;
        }
        let rule = self.rule_of(&at).map(|rule| (rule.ruled.clone(), rule.cells));
        if first
            && self.asked.left
            && let Some((ruled, _)) = &rule
            && ruled.does == "review"
        {
            let id = self.push(after, on, when, &at, Kind::Person, "left for a person to move on".into());
            self.review_by_hand(&id, ruled);
            return;
        }
        if let Some((ruled, _)) = &rule
            && at.column != DOING
            && self.through(&at, after, on, &when, ruled)
        {
            return;
        }
        match rule {
            None => self.unruled(at, after, on, when),
            Some((ruled, cells)) => match ruled.does.as_str() {
                "work" if at.column == DOING => self.worked(at, after, on, when, &ruled, cells),
                "work" => self.waits(at, after, on, when, &ruled),
                "review" => self.reviewed(at, after, on, when, &ruled, cells),
                "plan" => self.planned(at, after, on, when, &ruled, cells),
                _ => self.started(at, after, on, when, &ruled),
            },
        }
    }

    /// A column whose stage is not for the card, as its row or the card
    /// says (`deciding::passing`): it passes through, on to where the stage
    /// hands it. Whether it did.
    fn through(&mut self, at: &At, after: &str, on: On, when: &str, ruled: &Ruled) -> bool {
        let words = |name: &str| -> Vec<String> {
            let cell = self.asked.card.get(name);
            match cell {
                Some(Value::Array(all)) => all.iter().map(kernel::text::display).collect(),
                Some(Value::String(one)) if !one.trim().is_empty() => vec![one.clone()],
                _ => Vec::new(),
            }
        };
        let asked = crate::passing::Passing {
            title: ruled.title.clone(),
            column: ruled.column.clone(),
            only: ruled.only.clone(),
            skip: ruled.skip.clone(),
            labels: words("labels"),
            kinds: self.asked.kinds.clone(),
            skips: words("skips"),
            through: words("through"),
            pass: ruled.pass.clone(),
            columns: self.asked.columns.clone(),
            came: String::new(),
        };
        let Ok(came) = crate::passing::passes(&asked) else { return false };
        if !came.passes {
            return false;
        }
        let id = self.push(
            after,
            on,
            when.to_string(),
            at,
            Kind::Through,
            format!("passes through: {}", came.why),
        );
        let step = self.step(&id);
        step.main = true;
        step.rule = ruled.id.clone();
        let next = At { column: came.to.clone(), taken: String::new() };
        self.from(next, &id, On::Pass, "untouched".into(), false);
        true
    }

    /// A column no rule moves cards out of: it waits there for a person,
    /// who is expected to move it on to the board's next column.
    fn unruled(&mut self, at: At, after: &str, on: On, when: String) {
        let says = match at.column == DOING {
            true => "in hand, worked by whoever has it".to_string(),
            false => "waits for a person to move it on".to_string(),
        };
        let id = self.push(after, on, when, &at, Kind::Person, says);
        self.step(&id).main = true;
        if let Some(next) = self.after(&at.column) {
            let when = format!("a person moves it to {}", called(&next));
            self.from(At { column: next, taken: String::new() }, &id, On::Person, when, false);
        }
    }

    /// A column a rule takes cards from to be worked: it waits there for
    /// the rule to take it, as the rule and the card say.
    fn waits(&mut self, at: At, after: &str, on: On, when: String, ruled: &Ruled) {
        let taking = Taking {
            driven: ruled.driven.clone(),
            paused: ruled.paused,
            gives: ruled.gives.clone(),
            assignee: self.asked.assignee.clone(),
        };
        let staffed = self.role_count(&ruled.role) > 0 || an_agent(&self.asked.assignee).is_some();
        let (says, then) = match takes(&taking) {
            Err(why) => (format!("waits: {why}"), "once its rule is put right".to_string()),
            Ok(Takes::Paused) => ("waits: its rule is paused".into(), "once the rule is resumed".into()),
            Ok(Takes::ByHand(Driver::Agent(name))) => {
                (format!("waits for {name} to move it on"), format!("{name} moves it to {}", called(DOING)))
            }
            Ok(Takes::ByHand(_)) => {
                ("waits for a person to move it on".into(), format!("a person moves it to {}", called(DOING)))
            }
            Ok(Takes::Held(_)) => ("waits: it is given to a person".into(), "once they move it on".into()),
            Ok(Takes::Unpicked) => {
                ("waits to be given to an agent".into(), "once a person gives it to an agent".into())
            }
            Ok(Takes::Take) if !staffed => (
                format!("waits: nobody is in the {} role", ruled.role),
                format!("once somebody is in the {} role", ruled.role),
            ),
            Ok(Takes::Take) => ("waits its turn".into(), format!("when {} is free", one(&ruled.role))),
        };
        let id = self.push(after, on, when, &at, Kind::Wait, says);
        let step = self.step(&id);
        step.main = true;
        step.rule = ruled.id.clone();
        let next = At { column: DOING.into(), taken: ruled.column.clone() };
        self.from(next, &id, On::Next, then, false);
    }

    /// Who works a card a rule took: the agent it is given to, else one of
    /// the rule's role.
    fn worker(&self, ruled: &Ruled) -> String {
        match an_agent(&self.asked.assignee) {
            Some(agent) => agent.to_string(),
            None => one(&ruled.role),
        }
    }

    /// Where cards are worked: worked by its agent, asking where it has to,
    /// and on to the rule's `pass`.
    fn worked(
        &mut self,
        at: At,
        after: &str,
        on: On,
        when: String,
        ruled: &Ruled,
        cells: &Map<String, Value>,
    ) {
        let here = after == "now" && on == On::Next;
        let (who, says) = if here && self.asked.stopped {
            let name = self.worker(ruled);
            let says = format!("waits: {name} is stopped");
            (name, says)
        } else if here && self.asked.assignee.is_empty() {
            let says = if self.role_count(&ruled.role) == 0 {
                format!("waits: nobody is in the {} role", ruled.role)
            } else {
                format!("waits for {}", one(&ruled.role))
            };
            (String::new(), says)
        } else {
            let who = self.worker(ruled);
            let says = format!("worked by {who}");
            (who, says)
        };
        let id = self.push(after, on, when, &at, Kind::Work, says);
        let step = self.step(&id);
        step.main = true;
        step.who = who;
        step.rule = ruled.id.clone();
        self.asks(&id, &at, cells);
        self.onward(&id, ruled, "once it is worked".into());
    }

    /// What its worker asks for a person: where it is said, and how long it
    /// waits there, as the card and the row say it.
    fn asks(&mut self, after: &str, at: &At, cells: &Map<String, Value>) {
        let said = crate::asks::read(&crate::asks::effective(cells, &self.asked.card));
        let mut says = match (said.first.as_str(), &said.wait, said.then.as_str()) {
            ("channel", _, _) => "asks in the channel at once".to_string(),
            (_, None, _) => "asks on the card, and waits there for an answer".to_string(),
            (_, Some(_), "nowhere") => "asks on the card, and nowhere else".to_string(),
            (_, Some(wait), _) => format!("asks on the card; in the channel after {wait}"),
        };
        if said.lead {
            says.push_str(", naming its lead");
        }
        let id = self.push(after, On::Asks, "while it waits on an answer".into(), at, Kind::Asks, says);
        self.step(&id).also.push("goes on with the answer".into());
    }

    /// On to where the rule says a card goes once done here: its `pass`,
    /// or, where it says none, left here for a person to move on.
    fn onward(&mut self, after: &str, ruled: &Ruled, when: String) {
        match ruled.pass.is_empty() {
            false => {
                let next = At { column: ruled.pass.clone(), taken: String::new() };
                self.from(next, after, On::Pass, when, false);
            }
            true => {
                let at = At { column: ruled.column.clone(), taken: String::new() };
                let id = self.push(
                    after,
                    On::Pass,
                    when,
                    &at,
                    Kind::Person,
                    "left here for a person to move on".into(),
                );
                self.step(&id).main = true;
                if let Some(next) = self.after(&ruled.column) {
                    let when = format!("a person moves it to {}", called(&next));
                    self.from(At { column: next, taken: String::new() }, &id, On::Person, when, false);
                }
            }
        }
    }

    /// How many more times a card may be sent back from a rule before it is
    /// left for a person.
    fn rounds_left(&self, cells: &Map<String, Value>, usual: i64) -> i64 {
        let rounds = number(cells, "rounds").filter(|rounds| *rounds > 0).unwrap_or(usual);
        rounds + self.asked.given - self.asked.sent
    }

    /// The same way on whether nobody could review the card or the review
    /// finished and left it here.
    fn review_by_hand(&mut self, id: &str, ruled: &Ruled) {
        let step = self.step(id);
        step.main = true;
        step.rule = ruled.id.clone();
        let to = if ruled.pass.is_empty() { self.after(&ruled.column) } else { Some(ruled.pass.clone()) };
        if let Some(next) = to {
            let when = format!("a person moves it to {}", called(&next));
            self.from(At { column: next, taken: String::new() }, id, On::Person, when, false);
        }
    }

    /// Where cards are looked over: by a council of the role, as the card's
    /// own policy over the row's says; on pass on to the row's `pass`, on
    /// fail back to its `fail`, or left for a person once it has been sent
    /// back as often as it may be. A role with too few to seat it reviews
    /// nothing, and the card waits for a person.
    fn reviewed(
        &mut self,
        at: At,
        after: &str,
        on: On,
        when: String,
        ruled: &Ruled,
        cells: &Map<String, Value>,
    ) {
        let count = self.role_count(&ruled.role);
        let policy = crate::policy::effective(cells, &self.asked.card, count);
        let value = |name: &str| policy.iter().find(|cell| cell.name == name).map(|cell| cell.value.clone());
        let seats = value("seats").and_then(|seats| seats.as_i64()).unwrap_or(count);
        let needed = value("needed").and_then(|needed| needed.as_i64()).unwrap_or(0);
        let text = |name: &str| value(name).map(|said| kernel::text::display(&said)).unwrap_or_default();
        let short = match (count, seats, needed) {
            (0, _, _) => Some(format!("waits for a person: nobody is in the {} role", ruled.role)),
            (_, seats, _) if seats > count => Some(format!(
                "waits for a person: {} seats, and the role has {}",
                seats,
                many(count, &ruled.role)
            )),
            (_, seats, needed) if needed > seats => {
                Some(format!("waits for a person: {needed} to pass, of {}", many(seats, "seat")))
            }
            _ => None,
        };
        if let Some(says) = short {
            let id = self.push(after, on, when, &at, Kind::Person, says);
            self.step(&id).who = ruled.role.clone();
            self.review_by_hand(&id, ruled);
            return;
        }
        let who = match seats {
            1 => format!("1 {}", ruled.role),
            seats => many(seats, &ruled.role),
        };
        let looks = if seats == 1 { "looks" } else { "look" };
        let id =
            self.push(after, on, when, &at, Kind::Review, format!("{who} {looks} it over, {needed} to pass"));
        {
            let seating = match text("seating").as_str() {
                "each" => "each seat when its agent is ready",
                _ => "seated together",
            };
            let decides = match text("decides").as_str() {
                "all" => "decided once every seat has marked it",
                _ => "decided as soon as enough have",
            };
            let step = self.step(&id);
            step.main = true;
            step.who = ruled.role.clone();
            step.rule = ruled.id.clone();
            step.also =
                vec![seating.to_string(), decides.to_string(), format!("who sits: {}", text("picks"))];
        }
        let left = self.rounds_left(cells, ROUNDS);
        let fail = called(&ruled.fail);
        match left {
            left if left > 0 => {
                let rounds =
                    if left == 1 { "1 round left".to_string() } else { format!("{left} rounds left") };
                let says = format!("sent back to {fail}, worked again");
                self.again(&id, format!("on fail · {rounds}"), &ruled.fail, says, &ruled.id);
            }
            _ => {
                let says = "left for a person: sent back as often as it may be".to_string();
                let at = At { column: ruled.fail.clone(), taken: String::new() };
                self.push(&id, On::Fail, "on fail · no rounds left".into(), &at, Kind::Left, says);
            }
        }
        let merged = if ruled.merge { ", merged" } else { "" };
        let of = if seats == 1 { "approves".to_string() } else { format!("of {seats} approve") };
        let when = match seats {
            1 => format!("on pass · it {of}{merged}"),
            _ => format!("on pass · {needed} {of}{merged}"),
        };
        self.onward(&id, ruled, when);
    }

    /// Where cards are planned: by an agent of the role, who may ask, then
    /// on to the row's `pass`, or left for a person to accept.
    fn planned(
        &mut self,
        at: At,
        after: &str,
        on: On,
        when: String,
        ruled: &Ruled,
        cells: &Map<String, Value>,
    ) {
        let who = one(&ruled.role);
        let id = self.push(after, on, when, &at, Kind::Plan, format!("planned by {who}"));
        let rounds = self.rounds_left(cells, PLAN_ROUNDS);
        let step = self.step(&id);
        step.main = true;
        step.who = ruled.role.clone();
        step.rule = ruled.id.clone();
        step.also.push(format!("{} more times it may be sent back to be planned", rounds.max(0)));
        self.asks(&id, &at, cells);
        self.onward(&id, ruled, "once it is planned".into());
    }

    /// Where a row names a blueprint of its own: it is started for the card,
    /// and the card goes on to the row's `pass` once it is done.
    fn started(&mut self, at: At, after: &str, on: On, when: String, ruled: &Ruled) {
        let id = self.push(after, on, when, &at, Kind::Stage, format!("{} is started for it", ruled.does));
        let step = self.step(&id);
        step.main = true;
        step.rule = ruled.id.clone();
        self.onward(&id, ruled, format!("once {} is done with it", ruled.does));
    }
}

/// The names of the card's fields that [`ahead`] reads of how it is
/// worked, and that may be tried over it to see where it would go: its
/// own review policy, where what its worker asks goes, and the stages it
/// says it skips and goes through.
pub const TRIED: [&str; 11] = [
    "seats",
    "needed",
    "picks",
    "seating",
    "decides",
    "asks_first",
    "asks_wait",
    "asks_then",
    "asks_lead",
    "skips",
    "through",
];

/// The card's fields with what is tried over them: each of [`TRIED`] that
/// is given, a value that says nothing taking the card's own away so that
/// its column's is read. Anything else is refused with a sentence that
/// says what may be tried.
pub fn tried(card: &Map<String, Value>, over: &Map<String, Value>) -> Result<Map<String, Value>, String> {
    let mut fields = card.clone();
    for (name, value) in over {
        if !TRIED.contains(&name.as_str()) {
            return Err(format!(
                "`{name}` is not tried over a card's path: what is tried is {}",
                TRIED.iter().map(|one| format!("`{one}`")).collect::<Vec<_>>().join(", ")
            ));
        }
        // A count is read as a count, written as words or a number.
        let value = match value {
            Value::String(words) if matches!(name.as_str(), "seats" | "needed") => match words.trim() {
                "" => Value::Null,
                count => count
                    .parse::<i64>()
                    .map(Value::from)
                    .map_err(|_| format!("`{name}` is a count, as `3`; it says `{count}`"))?,
            },
            // The stages it skips or goes through: a list as JSON writes it, or words between commas.
            Value::String(words) if matches!(name.as_str(), "skips" | "through") => {
                match serde_json::from_str::<Value>(words.trim()) {
                    Ok(Value::Array(all)) => Value::Array(all),
                    _ => Value::Array(
                        words
                            .split(',')
                            .map(str::trim)
                            .filter(|one| !one.is_empty())
                            .map(Value::from)
                            .collect(),
                    ),
                }
            }
            other => other.clone(),
        };
        fields.insert(name.clone(), value);
    }
    Ok(fields)
}
