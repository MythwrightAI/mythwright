//! Who is on a card and what each is to do there (`kernel::members`): the
//! one door that writes a card's `members`, and what an agent set only to
//! read and comment on a card is refused there.
//!
//! A change of members is a change of the card, asked of whoever makes it
//! as any change of it is (`board:write`, and what its table takes), and
//! said in its history as theirs, in the words of what changed
//! (`kernel::members::said`, carried as the field's `worded`). Making one
//! its worker is giving it the card (its assignee), in the same write: the
//! worker is the assignee, and is not kept beside it.

use kernel::members::{self, Member};
use kernel::{Error, Principal, Result};
use serde_json::{Map, Value, json};

use super::{Board, Changes, Item, Through};
use crate::models::{Card, MEMBERS};

/// A change of who is on a card, or of what one of them does there.
#[derive(Clone, Debug)]
pub struct Membered {
    /// Whom it is of: `agent:<name>` or `user:<id>`.
    pub actor: String,
    /// What they are called, in the line of the card's history.
    pub name: String,
    /// Each setting changed, by its name, nothing to leave one unsaid; or
    /// nothing, to take them off the card (`taken`).
    pub set: Map<String, Value>,
    pub taken: bool,
}

/// What a member set to read and comment only is refused, where `by` is
/// that agent acting on the card itself (a behaviour's step that moves it
/// is the stage's doing, not the agent's).
pub(crate) fn may_act(card: &Card, by: &Principal, through: Option<&Through>, card_id: &str) -> Result<()> {
    if through.is_some() || by.kind != kernel::PrincipalKind::Agent {
        return Ok(());
    }
    let all = members::read(&card.members);
    match members::may_change(members::of(&all, &by.actor()), true) {
        (false, _) => Err(Error::denied(format!(
            "{} may only read and comment on {card_id}, as its Members say: whoever may change the card can let it \
             change it there (`{} board members {card_id} set {} --may change`)",
            by.id,
            brand::CLI,
            by.id
        ))),
        (true, _) => Ok(()),
    }
}

impl Board {
    /// Brings somebody onto a card, changes what they do there, or takes
    /// them off it, as `by`: one write of the card, said in its history.
    pub async fn set_members(&self, id: &str, change: Membered, by: &Principal) -> Result<Item> {
        by.require("board:write")?;
        // An agent never sets what it is to do on a card, within what it
        // holds or not: whoever may change the card sets it.
        if by.kind == kernel::PrincipalKind::Agent && by.actor() == change.actor {
            return Err(Error::denied(format!(
                "{} may not change what {id} says it does there: an agent's settings on a card are set by                  whoever else may change the card",
                by.id
            )));
        }
        let _turn = self.collections.changing(id).await;
        let (_, record) = self.card(id).await?;
        let card = Card::read(record.data.clone());
        let all = members::read(&card.members);
        let was = members::of(&all, &change.actor).cloned();
        let assigned = card.assignee.as_deref() == Some(change.actor.as_str());
        let mut now = match change.taken {
            true => None,
            false => Some(was.clone().unwrap_or_else(|| Member::of(&change.actor))),
        };
        // Its worker is its assignee: made worker it is given the card, made
        // anything else, or taken off, it is given it no longer.
        let mut assignee = None;
        if let Some(member) = now.as_mut() {
            for (name, value) in &change.set {
                if name == "role" && value.as_str() == Some("worker") {
                    assignee = (!assigned).then(|| Some(change.actor.clone()));
                    *member = member.clone().set("role", &Value::Null).map_err(Error::invalid)?;
                    continue;
                }
                if name == "role" && assigned {
                    assignee = Some(None);
                }
                *member = member.clone().set(name, value).map_err(Error::invalid)?;
            }
        } else if assigned {
            assignee = Some(None);
        }
        let mut lines: Vec<Member> = all.iter().filter(|one| one.actor != change.actor).cloned().collect();
        if let Some(member) = &now {
            let at = all.iter().position(|one| one.actor == change.actor).unwrap_or(lines.len());
            lines.insert(at.min(lines.len()), member.clone());
        }
        // Said as a worker it is, where it is given the card by this.
        let shown = |member: Option<&Member>, worker: bool| {
            member.cloned().map(|mut one| {
                if worker {
                    one.role = Some("worker".into());
                }
                one
            })
        };
        let worker_now = match &assignee {
            Some(Some(_)) => true,
            Some(None) => false,
            None => assigned,
        };
        let said = members::said(
            shown(was.as_ref(), assigned).as_ref(),
            shown(now.as_ref(), worker_now && now.is_some()).as_ref(),
            &change.name,
        );
        // Whether who sits in its review changed, which its reviewing stage takes in.
        let seats = |all: &[Member]| members::reviewers(all);
        // Said once, by whichever field changed: of both, by its members.
        let kept = members::kept(&lines);
        let regiven = assignee.as_ref().is_some_and(|given| *given != card.assignee);
        let worded = match (kept != card.members, regiven) {
            (true, true) => json!({ MEMBERS: said, "assignee": "" }),
            (false, true) => json!({ "assignee": said }),
            _ => json!({ MEMBERS: said }),
        };
        let mut beside = Map::new();
        beside.insert(kernel::became::WORDED.into(), worded);
        beside.insert("member".into(), json!(change.actor));
        if seats(&all) != seats(&lines) {
            beside.insert("policy".into(), json!(["reviewers"]));
        }
        let changes = Changes { assignee, members: Some(kept), said: beside, ..Changes::default() };
        self.changed_by(id, changes, by).await
    }

    /// A card's change by `by`, for a door of the board's own that holds
    /// the card's turn already.
    async fn changed_by(&self, id: &str, changes: Changes, by: &Principal) -> Result<Item> {
        let doing = super::Doing { by, said_as: by, through: None, said: None, also: None, dry: false };
        Ok(self.change(id, changes, doing).await?.expect("a change that is not dry is written"))
    }
}
