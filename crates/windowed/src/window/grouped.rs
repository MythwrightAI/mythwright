//! A view's filter as parts joined by "and" or by "or", as Notion's filter
//! groups are (card 1227): each part a condition ([`Condition`]) or a
//! group of parts that are all to hold (`{ all: [...] }`) or any one of
//! them (`{ any: [...] }`), a group holding groups at most [`MOST_DEPTH`]
//! deep. A filter is a list of parts every one of which holds, so a filter
//! saved before groups were (a list of conditions) reads unchanged, and a
//! filter "where any of" is a list of one group, `[{ any: [...] }]`.
//!
//! The same groups join what else is filtered by conditions: which of an
//! event's items a pipeline writes (`typed::contract`, `[source] where`),
//! each part there a condition of an item ([`Clause`] of another kind).
//!
//! A condition given nothing to go by is left out of its group, as a rule
//! just added is, and a group left with nothing is left out of its own:
//! one empty rule in a group "any of" would otherwise show every row.

use serde::{Deserialize, Serialize};

use super::filter::Condition;

/// How deep groups go: a group in a group in a group, and no deeper.
pub const MOST_DEPTH: usize = 3;
/// The most conditions one filter says, in every group together.
pub const MOST_CONDITIONS: usize = 100;

/// One part of a filter: a condition, or a group of parts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Clause<C = Condition> {
    One(C),
    Group(Group<C>),
}

/// Parts that are all to hold, or any one of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Group<C = Condition> {
    All(Vec<Clause<C>>),
    Any(Vec<Clause<C>>),
}

impl<C> Group<C> {
    /// Whether any one of its parts is enough.
    pub fn any(&self) -> bool {
        matches!(self, Group::Any(_))
    }

    /// Its parts.
    pub fn of(&self) -> &[Clause<C>] {
        match self {
            Group::All(of) | Group::Any(of) => of,
        }
    }

    fn of_mut(&mut self) -> &mut Vec<Clause<C>> {
        match self {
            Group::All(of) | Group::Any(of) => of,
        }
    }
}

impl<C> Clause<C> {
    /// Whether it holds, each condition by `holds`: a group of all of them holds where it is empty, one of any
    /// of them does not.
    pub fn holds(&self, holds: &impl Fn(&C) -> bool) -> bool {
        match self {
            Clause::One(condition) => holds(condition),
            Clause::Group(Group::All(of)) => of.iter().all(|one| one.holds(holds)),
            Clause::Group(Group::Any(of)) => of.iter().any(|one| one.holds(holds)),
        }
    }
}

impl From<Condition> for Clause {
    fn from(condition: Condition) -> Clause {
        Clause::One(condition)
    }
}

/// Every condition of `clauses`, those in groups too, in the order they are written.
pub fn leaves<C>(clauses: &[Clause<C>]) -> Vec<&C> {
    let mut all = Vec::new();
    for clause in clauses {
        match clause {
            Clause::One(condition) => all.push(condition),
            Clause::Group(group) => all.extend(leaves(group.of())),
        }
    }
    all
}

/// Each condition of `clauses`, those in groups too, given to `change`.
pub fn each_mut<C>(clauses: &mut [Clause<C>], change: &mut impl FnMut(&mut C)) {
    for clause in clauses {
        match clause {
            Clause::One(condition) => change(condition),
            Clause::Group(group) => each_mut(group.of_mut(), change),
        }
    }
}

/// `clauses` with only the conditions `keep` keeps: a group they leave empty goes too.
pub fn retain<C>(clauses: &mut Vec<Clause<C>>, keep: &impl Fn(&C) -> bool) {
    clauses.retain_mut(|clause| match clause {
        Clause::One(condition) => keep(condition),
        Clause::Group(group) => {
            retain(group.of_mut(), keep);
            !group.of().is_empty()
        }
    });
}

/// How deep the groups of `clauses` go: none is 0.
pub fn depth<C>(clauses: &[Clause<C>]) -> usize {
    clauses
        .iter()
        .map(|clause| match clause {
            Clause::One(_) => 0,
            Clause::Group(group) => 1 + depth(group.of()),
        })
        .max()
        .unwrap_or(0)
}

/// Says what is wrong with how `clauses` are put together, as a sentence, where anything is: groups past
/// [`MOST_DEPTH`], or more than [`MOST_CONDITIONS`] conditions. What each condition says is the column's to check.
pub fn shape<C>(clauses: &[Clause<C>]) -> Result<(), String> {
    if depth(clauses) > MOST_DEPTH {
        return Err(format!(
            "its groups go {} deep, and a group holds groups at most {MOST_DEPTH} deep",
            depth(clauses)
        ));
    }
    let many = leaves(clauses).len();
    if many > MOST_CONDITIONS {
        return Err(format!("it says {many} conditions, and a filter says at most {MOST_CONDITIONS}"));
    }
    Ok(())
}
