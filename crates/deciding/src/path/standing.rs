//! What a card waits for where it is, out of everything that may hold it
//! there: which one is given where several hold at once.
//!
//! The order is the one the guide to the fleet writes down, and is tested a
//! pair at a time. Work stopped for the whole project is first. Then comes
//! what somebody has to undo or do: an agent stopped, a question open, a
//! card given to a person or left for one, a rule wrong or paused, a role
//! empty, places withheld, something to press. Last is what passes by
//! itself: the cards it is behind, and its turn.
//!
//! A card that is being worked, looked over or planned waits for nothing,
//! nor does one that passes through its column or is finished.

use serde_json::{Map, Value};

use super::waits::{Halted, Places, ToPress, Waits};
use super::{At, DOING, Walk};
use crate::rules::{Driver, Ruled, Takes, Taking, a_person, an_agent, takes};

/// What holds a card where it is that neither its board's rules nor its own
/// fields say: read by whoever asks, and nothing where it is not known.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    /// The work of its project is stopped, or being stopped.
    pub halted: Option<Halted>,
    /// An agent's turn on it is under way.
    pub at_work: bool,
    /// What whoever it is given to is called.
    pub assignee_name: String,
    /// What its column holds it for that is not pressed.
    pub press: Vec<ToPress>,
    /// The cards it waits on that are not done, by id.
    pub after: Vec<String>,
    /// Those worked from its column before it and not merged, where its
    /// column takes the next only once they are.
    pub unmerged: Vec<String>,
    /// How many of either whoever asks may not read: counted, never named.
    pub unread: usize,
    pub places: Places,
}

impl Walk<'_> {
    /// What the card waits for where it is now, if it waits.
    pub(super) fn standing(&self) -> Option<Waits> {
        let asked = self.asked;
        let facts = &asked.facts;
        if self.last() == Some(asked.status.as_str()) {
            return None;
        }
        if let Some(halted) = facts.halted.as_ref().filter(|_| !facts.at_work) {
            return Some(Waits::Stopped(halted.clone()));
        }
        let doing = asked.status == DOING;
        let taken = if doing { asked.taken.clone() } else { String::new() };
        let rule = self.rule_of(&At { column: asked.status.clone(), taken });
        let left = !doing && asked.left && rule.is_some_and(|rule| rule.ruled.does != "work");
        if !doing && !left && rule.is_some_and(|rule| self.passing(&rule.ruled).is_some()) {
            return None;
        }
        let in_hand = rule.filter(|rule| doing && rule.ruled.does == "work");
        if let Some(rule) = in_hand.filter(|_| asked.stopped) {
            return Some(Waits::AgentStopped { agent: self.worker(&rule.ruled) });
        }
        let kept = kernel::cards::Kept::of(&asked.status, &asked.card);
        if !kept.question.is_empty() && !facts.at_work {
            return Some(Waits::Answer { asked_by: kept.asker });
        }
        if let Some(rule) = in_hand {
            return self.in_hand(&rule.ruled, &kept.waiting);
        }
        match rule {
            None => (!doing).then_some(Waits::Move { left: false }),
            Some(_) if left => Some(Waits::Move { left: true }),
            Some(rule) => self.held_by(&rule.ruled, rule.cells, true),
        }
    }

    /// The same of a card in hand, whose agent was not stopped and asks nothing.
    fn in_hand(&self, ruled: &Ruled, waiting: &str) -> Option<Waits> {
        let asked = self.asked;
        if asked.assignee.is_empty() {
            let role = ruled.role.clone();
            return Some(match self.role_count(&ruled.role) {
                0 => Waits::Role { role, person: false },
                _ => Waits::Worker { role },
            });
        }
        if asked.facts.at_work {
            return None;
        }
        if a_person(&asked.assignee) {
            return Some(self.own(&asked.assignee));
        }
        // Its round is over, and it is a person's to move: what the row keeps of its rounds says so.
        let again = asked.card.get("again").and_then(|again| again.get(0)).and_then(Value::as_str);
        if again == Some("left") {
            return Some(Waits::Move { left: true });
        }
        // Answered or sent back, it asks for a place again before it is taken up.
        if asked.facts.places.queued && !asked.facts.places.paused.is_empty() {
            return Some(self.turn(ruled));
        }
        let behind = kernel::cards::waits_on_others(waiting).then(|| self.behind(&[])).flatten();
        behind.or_else(|| asked.facts.places.queued.then(|| self.turn(ruled)))
    }

    /// What it waits for once only a place of its column is missing.
    fn turn(&self, ruled: &Ruled) -> Waits {
        let places = &self.asked.facts.places;
        match places.paused.is_empty() {
            true => {
                Waits::Turn { role: ruled.role.clone(), limit: places.limit, behind: places.held.clone() }
            }
            false => Waits::NoPlaces { why: places.paused.clone() },
        }
    }

    fn own(&self, who: &str) -> Waits {
        Waits::Own { who: who.to_string(), who_name: self.asked.facts.assignee_name.clone() }
    }

    /// The cards it is behind, where there are any: those it waits on, and `unmerged`.
    fn behind(&self, unmerged: &[String]) -> Option<Waits> {
        let facts = &self.asked.facts;
        let done = facts.after.clone();
        let merged: Vec<String> = unmerged.iter().filter(|id| !done.contains(id)).cloned().collect();
        if done.is_empty() && merged.is_empty() && facts.unread == 0 {
            return None;
        }
        Some(Waits::Cards { done, merged, unread: facts.unread })
    }

    /// What holds a card in the column of `ruled`: by the rule and its role
    /// alone, or, where the card is there now (`here`), by everything known.
    pub(super) fn held_by(&self, ruled: &Ruled, cells: &Map<String, Value>, here: bool) -> Option<Waits> {
        let facts = &self.asked.facts;
        let works = ruled.does == "work";
        let role = ruled.role.clone();
        let by_rule = match ruled.does.as_str() {
            "work" => self.untaken(ruled),
            "review" => self.short(ruled, cells),
            "plan" if here && !facts.at_work && self.role_count(&role) == 0 => {
                Some(Waits::Role { role: role.clone(), person: false })
            }
            _ => None,
        };
        if by_rule.is_some() {
            return by_rule;
        }
        if !here {
            return works.then(|| Waits::Turn { role, limit: 0, behind: Vec::new() });
        }
        if facts.at_work && !works {
            return None;
        }
        let places = &facts.places;
        // Where cards are worked each waits for a place; elsewhere only one that asked for a place and has none.
        let queued = works || places.queued;
        if queued && !places.paused.is_empty() {
            return Some(self.turn(ruled));
        }
        if !facts.press.is_empty() {
            return Some(Waits::Press { press: facts.press.clone() });
        }
        if works && let Some(behind) = self.behind(&facts.unmerged) {
            return Some(behind);
        }
        queued.then(|| self.turn(ruled))
    }

    /// Why the rule of a column where cards are worked does not take this one, where it does not.
    fn untaken(&self, ruled: &Ruled) -> Option<Waits> {
        let asked = self.asked;
        let taking = Taking {
            driven: ruled.driven.clone(),
            paused: ruled.paused,
            gives: ruled.gives.clone(),
            assignee: asked.assignee.clone(),
        };
        let staffed = self.role_count(&ruled.role) > 0 || an_agent(&asked.assignee).is_some();
        match takes(&taking) {
            Err(why) => Some(Waits::Rule { rule: ruled.id.clone(), why }),
            Ok(Takes::Paused) => Some(Waits::Paused { rule: ruled.id.clone() }),
            Ok(Takes::ByHand(Driver::Agent(agent))) => Some(Waits::Agent { agent }),
            Ok(Takes::ByHand(_)) => Some(Waits::Move { left: false }),
            Ok(Takes::Held(_)) => Some(self.own(&asked.assignee)),
            Ok(Takes::Unpicked) => Some(Waits::ToBeGiven),
            Ok(Takes::Take) => (!staffed).then(|| Waits::Role { role: ruled.role.clone(), person: false }),
        }
    }

    /// Why its council cannot be seated, or could never pass it, where that is so.
    pub(super) fn short(&self, ruled: &Ruled, cells: &Map<String, Value>) -> Option<Waits> {
        let role = ruled.role.clone();
        let has = self.role_count(&role);
        let (seats, needed) = self.council(cells, has);
        match has {
            0 => Some(Waits::Role { role, person: true }),
            _ if seats > has || needed > seats => Some(Waits::Seats { role, seats, needed, has }),
            _ => None,
        }
    }
}
