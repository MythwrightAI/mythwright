//! How often a card may be worked again by an agent's own move: what the
//! board keeps on the card of its being put back ([`PutBack`]), written with
//! each move by the board alone, and whether an agent may have it worked or
//! looked at once more ([`PutBack::asked`]).
//!
//! A loop between two agents always has a number in it, and it is the one
//! the project has: how often the stage that looks a card over sends it
//! back (its `rounds`), with what a person gave that card. Two counts are
//! held to it:
//!
//! - **How often it was taken back from where it is looked over.** One that
//!   comes there with none left is asked of nobody, and waits for a person.
//!   An agent may pass it on, close it or put it aside, and may not have it
//!   worked or looked at again, by whatever way round.
//! - **How often an agent had it worked again before it came there**: a card
//!   whose worker was blocked, or failed, put back each time. This is a count
//!   of its own, since whoever asks for a review reads the other one. It
//!   begins anew once a person moves the card, and once it comes to be looked
//!   over.
//!
//! What a person or a stage does is never refused, and asks for no row: only
//! an agent's own move is handed what the stages say.
//!
//! What is kept is a list of words, a line each, in the order things came
//! to be: the last line is where the card came last. A line of a column says
//! how often the card was taken back from it, and whether it was an agent
//! that did so last with nobody else having a say since (`2 agent review`,
//! `2 other review`). One line says how often an agent had it worked again,
//! and stands where that was last counted, or where a person last moved the
//! card (`1 again`). Nothing here names a column: each is handed in.
//!
//! A card that cannot be moved yet, as it rides a train whose gates run, is
//! sent back by an agent as it is routed ([`PutBack::routed`]): it is asked and
//! counted then, and its line says so (`2 routed review`) until the card is
//! moved. The move that takes it back is the one counted already, and any
//! other takes back what was counted for it.

use std::cmp::Ordering;

/// How often a card may be sent back where no row says it.
pub const USUAL: u64 = 2;

/// What a stage does with the cards of its column, as far as this asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// It gives them to agents to be worked, each taken to the column cards
    /// are in while they are in hand.
    Works,
    /// It has them looked over.
    Looks,
    /// Anything else, done with a card where it is.
    Other,
}

/// A stage as its row says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage {
    /// What people call it.
    pub title: String,
    pub column: String,
    pub does: Does,
    /// How often at most a card is sent back from it.
    pub rounds: u64,
}

/// A move, as this reads it.
#[derive(Clone, Copy, Debug)]
pub struct Move<'a> {
    pub card: &'a str,
    /// The board's columns, in order.
    pub columns: &'a [String],
    pub from: &'a str,
    pub to: &'a str,
}

impl Move<'_> {
    fn at(&self, column: &str) -> Option<usize> {
        self.columns.iter().position(|one| one == column)
    }

    /// Where it goes from and to, in the order of the columns; nothing for a
    /// column the board has not got, or for a move that goes nowhere.
    fn ends(&self) -> Option<(usize, usize)> {
        self.at(self.from).zip(self.at(self.to)).filter(|(from, to)| from != to)
    }
}

/// What the project's rows say, and what the card's row does beside what is
/// kept here.
#[derive(Clone, Copy, Debug)]
pub struct Rules<'a> {
    pub stages: &'a [Stage],
    /// The column cards are in while they are in hand.
    pub hand: &'a str,
    /// How often the card's row says it was sent back.
    pub rounds: u64,
    /// How many more times a person gave it.
    pub given: u64,
}

/// What an agent's own move that is let by comes to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Allowed {
    /// It has the card worked again: how often an agent now has.
    pub again: Option<u64>,
    /// It is no sending back from where cards are looked over, which
    /// whatever counts those leaves out.
    pub uncounted: bool,
    /// The columns cards are looked over in, and how often the card was
    /// sent back by its row where that is read for one of them.
    looks: Vec<(String, u64)>,
}

/// Who moves a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mover<'a> {
    Person,
    /// A stage, or anything else that is neither a person nor an agent's own
    /// decision.
    Stage,
    /// An agent itself, let by with this.
    Agent(&'a Allowed),
}

/// Whose word took a card back from a column last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// An agent's own, with nobody else having a say since.
    Agent,
    /// An agent's route of it, counted, and the card not moved yet.
    Routed,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Line {
    Column { name: String, back: u64, by: By },
    Again(u64),
}

/// What a card's row keeps of its being put back, as the top of this file
/// says it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PutBack(Vec<Line>);

impl PutBack {
    /// What a card's row keeps; a line that is none of these says nothing.
    pub fn read(kept: &[String]) -> PutBack {
        let line = |line: &String| {
            let mut words = line.splitn(3, ' ');
            let count = words.next()?.parse().ok()?;
            match (words.next()?, words.next()) {
                ("again", None) => Some(Line::Again(count)),
                (by, Some(name)) => {
                    let by = match by {
                        "agent" => By::Agent,
                        "routed" => By::Routed,
                        "other" => By::Other,
                        _ => return None,
                    };
                    Some(Line::Column { name: name.to_string(), back: count, by })
                }
                _ => None,
            }
        };
        PutBack(kept.iter().filter_map(line).collect())
    }

    /// As a card's row keeps it.
    pub fn kept(&self) -> Vec<String> {
        let line = |line: &Line| match line {
            Line::Column { name, back, by } => {
                let by = match by {
                    By::Agent => "agent",
                    By::Routed => "routed",
                    By::Other => "other",
                };
                format!("{back} {by} {name}")
            }
            Line::Again(count) => format!("{count} again"),
        };
        self.0.iter().map(line).collect()
    }

    /// Whether the card was never moved since this is kept.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn place(&self, column: &str) -> Option<usize> {
        self.0.iter().position(|line| matches!(line, Line::Column { name, .. } if name == column))
    }

    /// How often it was taken back from `column`, and by whose word last.
    fn back(&self, column: &str) -> (u64, By) {
        match self.place(column).map(|at| &self.0[at]) {
            Some(Line::Column { back, by, .. }) => (*back, *by),
            _ => (0, By::Other),
        }
    }

    /// The line of `column`, made before every other where there is none: it
    /// is not known to have come there.
    fn line(&mut self, column: &str) -> (&mut u64, &mut By) {
        let at = self.place(column).unwrap_or_else(|| {
            self.0.insert(0, Line::Column { name: column.to_string(), back: 0, by: By::Other });
            0
        });
        match &mut self.0[at] {
            Line::Column { back, by, .. } => (back, by),
            Line::Again(_) => unreachable!("a column's place is a column's line"),
        }
    }

    /// Takes back what an agent's route of the card counted, but for the columns the card is now `taken` back from: it
    /// was counted for those.
    fn settle(&mut self, taken: impl Fn(&str) -> bool) {
        for line in &mut self.0 {
            if let Line::Column { name, back, by } = line
                && *by == By::Routed
            {
                match taken(name) {
                    true => *by = By::Agent,
                    false => (*back, *by) = (back.saturating_sub(1), By::Other),
                }
            }
        }
    }

    /// Counts the card as taken back by an agent, from everywhere it is looked over that it goes back past, or back
    /// into: a way round by a later column is one too.
    fn take(&mut self, moving: &Move<'_>, allowed: &Allowed, word: By) {
        let Some((from, to)) = moving.ends() else { return };
        for (column, rounds) in &allowed.looks {
            let past = moving.at(column).is_some_and(|at| to <= at && at <= from);
            if past && to < from {
                let (back, by) = self.line(column);
                *back = (*back).max(*rounds) + 1;
                *by = word;
            }
        }
        if let Some(count) = allowed.again {
            self.0.retain(|line| !matches!(line, Line::Again(_)));
            self.0.push(Line::Again(count));
        }
    }

    /// Where the count of its being worked again stands, and what it says.
    fn again(&self) -> Option<(usize, u64)> {
        self.0.iter().enumerate().find_map(|(at, line)| match line {
            Line::Again(count) => Some((at, *count)),
            Line::Column { .. } => None,
        })
    }

    /// Whether an agent may make the move itself, and what it comes to; or
    /// why not, in words for the agent. `cli` is the command a person has.
    ///
    /// Where the project has no stage nothing is refused, and nothing is
    /// where a card only goes on, or to a column no stage has.
    pub fn asked(&self, moving: &Move<'_>, rules: &Rules<'_>, cli: &str) -> Result<Allowed, String> {
        // What an agent asks for now is in place of where one routed it before.
        let mut kept = self.clone();
        kept.settle(|_| false);
        kept.allows(moving, rules, cli)
    }

    fn allows(&self, moving: &Move<'_>, rules: &Rules<'_>, cli: &str) -> Result<Allowed, String> {
        let Rules { stages, hand, rounds, given } = *rules;
        let Some((from, to)) = moving.ends().filter(|_| !stages.is_empty()) else {
            return Ok(Allowed::default());
        };
        let working = stages.iter().any(|stage| stage.does == Does::Works);
        let gives = (working && moving.to == hand)
            || stages.iter().any(|stage| stage.does != Does::Looks && stage.column == moving.to);
        let looking: Vec<(usize, &Stage)> = stages
            .iter()
            .filter(|stage| stage.does == Does::Looks)
            .filter_map(|stage| Some((moving.at(&stage.column)?, stage)))
            .collect();
        // How often the row says it was sent back, for a card from before anything was kept here: read where the card is
        // looked over, and past there as long as nothing is kept of that column. Before it, the last round a card may
        // have says as many as the number, and nothing is wrong.
        let row = |at: usize, stage: &Stage| match at.cmp(&from) {
            Ordering::Equal => rounds,
            Ordering::Less if self.place(&stage.column).is_none() => rounds,
            _ => 0,
        };
        for (at, stage) in &looking {
            if !(gives && to < *at || to == *at) {
                continue;
            }
            let most = stage.rounds + given;
            let (back, by) = self.back(&stage.column);
            let back = back.max(row(*at, stage));
            // There, or past there, this is the sending back that is asked for. Taken back already, that was counted as
            // it was done, and only where an agent did it last: a person's or a stage's word is a round it may have.
            let sent = match from >= *at {
                true if back >= most => back,
                false if by == By::Agent && back > most => back - 1,
                _ => continue,
            };
            let goes = match gives {
                true => moving.to,
                false => stages.iter().find(|one| one.does == Does::Works).map_or(hand, |one| &one.column),
            };
            let more = match given {
                0 => String::new(),
                given => format!(" with the {given} more it was given"),
            };
            return Err(format!(
                "{card} was sent back {}, which is as often as {} allows{more}: it waits for a person. Say on the \
                 card what you would have done. A person has it worked again with `{cli} board move {card} {goes} \
                 --give {}`.",
                times(sent),
                called(&stage.title),
                back + 1 - most,
                card = moving.card,
            ));
        }
        // Nothing past where cards are in hand has one worked again: that is a way on.
        let puts = gives && moving.at(hand).is_none_or(|hand| to <= hand);
        // Given to be worked, it is taken up where cards are in hand; anything else is done with it where it is.
        let works = |stage: &Stage| stage.does == Does::Works && stage.column == moving.to;
        let up = if moving.to == hand || stages.iter().any(works) { hand } else { moving.to };
        let looked = looking.iter().filter_map(|(_, stage)| self.place(&stage.column)).max();
        let counted = self.again().filter(|(at, _)| looked.is_none_or(|looked| looked < *at));
        let since = looked.max(self.again().map(|(at, _)| at));
        let taken = self.place(up);
        let again = (puts && taken.is_some_and(|taken| since.is_none_or(|since| taken > since)))
            .then(|| counted.map_or(0, |(_, count)| count));
        if let Some(count) = again {
            let next = looking.iter().filter(|(at, _)| *at > to).min_by_key(|(at, _)| *at).or(looking.last());
            let most = next.map_or(USUAL, |(_, stage)| stage.rounds) + given;
            if count >= most {
                let allows = match next {
                    Some((_, stage)) => format!("{} allows", called(&stage.title)),
                    None => "a card may be".to_string(),
                };
                return Err(format!(
                    "{card} was put back to be worked {} since a person last moved it or its work was last handed \
                     on, which is as often as {allows}: it waits for a person. Say on the card what you would have \
                     done. A person has it worked again with `{cli} board move {card} {}`.",
                    times(count),
                    moving.to,
                    card = moving.card,
                ));
            }
        }
        let sends = looking.iter().any(|(at, _)| to < *at && *at <= from);
        Ok(Allowed {
            again: again.map(|count| count + 1),
            uncounted: puts && !sends && !looking.is_empty() && self.place(hand).is_some(),
            looks: looking.iter().map(|(at, stage)| (stage.column.clone(), row(*at, stage))).collect(),
        })
    }

    /// What is kept once the card is routed while it cannot be moved: where an
    /// agent sends it back with `allowed`, that is counted, once however often
    /// it is routed before it is moved. Anybody else's word, or a way on, is
    /// in place of what an agent asked for before, and `allowed` is none.
    pub fn routed(mut self, moving: &Move<'_>, allowed: Option<&Allowed>) -> PutBack {
        self.settle(|_| false);
        if let Some(allowed) = allowed {
            self.take(moving, allowed, By::Routed);
        }
        self
    }

    /// What is kept once the card is moved by `mover`. `counts` is whether a
    /// sending back is counted: not one that only brings it up to date, nor
    /// one that gives it more rounds.
    pub fn moved(mut self, moving: &Move<'_>, mover: Mover<'_>, counts: bool) -> PutBack {
        let Some((from, to)) = moving.ends() else { return self };
        match mover {
            Mover::Agent(allowed) => {
                self.settle(|_| false);
                self.take(moving, allowed, By::Agent);
            }
            Mover::Person | Mover::Stage => {
                // Taken back by a stage where an agent routed it, it goes by the agent's word, which is counted.
                let routed: Vec<String> = match mover == Mover::Stage && counts && to < from {
                    true => self.0.iter().filter_map(Line::routed).map(str::to_string).collect(),
                    false => Vec::new(),
                };
                let taken = |name: &str| {
                    let past = moving.at(name).is_some_and(|at| to <= at && at <= from);
                    past && routed.iter().any(|one| one == name)
                };
                self.settle(taken);
                if to < from && !taken(moving.from) {
                    let (back, _) = self.line(moving.from);
                    *back += u64::from(counts);
                }
                for line in &mut self.0 {
                    if let Line::Column { name, by, .. } = line {
                        let past = moving.at(name).is_some_and(|at| to < at && at <= from);
                        if mover == Mover::Person || past && !taken(name) {
                            *by = By::Other;
                        }
                    }
                }
                if mover == Mover::Person {
                    self.0.retain(|line| !matches!(line, Line::Again(_)));
                    self.0.push(Line::Again(0));
                }
            }
        }
        let (back, by) = self.back(moving.to);
        self.0.retain(|line| !matches!(line, Line::Column { name, .. } if name == moving.to));
        self.0.push(Line::Column { name: moving.to.to_string(), back, by });
        self
    }
}

impl Line {
    /// The column an agent routed the card back from, where this says so.
    fn routed(&self) -> Option<&str> {
        match self {
            Line::Column { name, by: By::Routed, .. } => Some(name),
            _ => None,
        }
    }
}

/// How often, in words.
fn times(count: u64) -> String {
    match count {
        1 => "once".to_string(),
        count => format!("{count} times"),
    }
}

/// A stage's title as a sentence names it: `Review`, of `review`.
fn called(title: &str) -> String {
    let mut letters = title.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}
