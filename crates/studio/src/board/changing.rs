//! A card's content changed, without its being moved: what may be
//! changed, who is asked, and what the write says.

use kernel::{Error, Principal, Result};
use serde_json::{Map, Value, json};

use super::{Board, COLUMN, Item, Through, columns_of, item, own_among, told_as};
use crate::collections::{Record, Say};
use crate::models::{CARD, Card, MEMBERS, set_by_name};

/// Fields of a card that can be changed without moving it.
#[derive(Clone, Debug, Default)]
pub struct Changes {
    pub title: Option<String>,
    pub body: Option<String>,
    /// `Some(None)` clears the assignee.
    pub assignee: Option<Option<String>>,
    pub labels: Option<Vec<String>>,
    /// `Some(None)` takes the day it is wanted by away.
    pub due: Option<Option<String>>,
    /// What else its board keeps of it, each field by its name: the
    /// sprint a card is in, on a board whose behaviour declared one.
    pub more: Map<String, Value>,
    /// Who is on it and what each is to do there (`kernel::members`):
    /// handed only by its Members (`Board::set_members`), which is the
    /// field's one door.
    pub members: Option<Vec<String>>,
    /// What the event says beside, of the change: the words a door said a
    /// field's change in (`kernel::became::WORDED`), and what else it says.
    pub said: Map<String, Value>,
}

/// How a card is changed ([`Board::change`]): who every check is asked
/// of, whom it is said of, and what else the write says and does.
pub struct Doing<'a> {
    pub by: &'a Principal,
    pub said_as: &'a Principal,
    pub through: Option<&'a Through>,
    pub said: Option<&'a str>,
    pub also: Option<(Value, crate::whole::Also)>,
    pub dry: bool,
}

impl Changes {
    /// The change of a card's cells, each by its name as a record has it.
    pub fn of(mut fields: Map<String, Value>) -> Changes {
        let text = |value: Value| value.as_str().map(str::to_string).filter(|text| !text.is_empty());
        let mut take = |name: &str| fields.remove(name);
        Changes {
            title: take("title").and_then(text),
            body: take("body").map(|body| body.as_str().unwrap_or_default().to_string()),
            assignee: take("assignee").map(text),
            labels: take("labels").map(|labels| {
                labels
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|one| one.as_str().map(str::to_string))
                    .collect()
            }),
            due: take("due").map(text),
            more: fields,
            ..Changes::default()
        }
    }

    /// What the card holds once they are made, each field they change by its name.
    pub(crate) fn cells(&self) -> Map<String, Value> {
        let mut cells = self.more.clone();
        let mut say = |name: &str, value: Option<Value>| {
            value.into_iter().for_each(|value| drop(cells.insert(name.into(), value)))
        };
        say("title", self.title.as_ref().map(|title| json!(title)));
        say("body", self.body.as_ref().map(|body| json!(body)));
        say("assignee", self.assignee.as_ref().map(|assignee| json!(assignee)));
        say("labels", self.labels.as_ref().map(|labels| json!(labels)));
        say("due", self.due.as_ref().map(|due| json!(due)));
        cells
    }
}

impl Board {
    /// Changes a card's content.
    pub async fn update(&self, id: &str, changes: Changes, by: &Principal) -> Result<Item> {
        self.update_through(id, changes, by, None).await
    }

    /// The same, saying which behaviour's step it was when it was one.
    pub async fn update_through(
        &self,
        id: &str,
        changes: Changes,
        by: &Principal,
        through: Option<&Through>,
    ) -> Result<Item> {
        self.changed(id, changes, by, through, None).await
    }

    /// The same, for a change somebody made with a key they were given:
    /// the event says that key made it, as of a card added with one
    /// (`add_said`).
    pub async fn update_said(&self, id: &str, changes: Changes, by: &Principal, said: &str) -> Result<Item> {
        self.changed(id, changes, by, None, Some(said)).await
    }

    /// The same, only where what its board keeps of it is still `was`,
    /// each field by its name, as it is when its turn comes: one that has
    /// changed since whoever asks read it is left as it is (`None`), so
    /// that what was decided from what was read is not written over what
    /// somebody wrote meanwhile.
    pub async fn update_if(
        &self,
        id: &str,
        changes: Changes,
        was: &Map<String, Value>,
        by: &Principal,
        through: Option<&Through>,
    ) -> Result<Option<Item>> {
        by.require("board:write")?;
        let _turn = self.collections.changing(id).await;
        let (_, record) = self.card(id).await?;
        let now = item(record).card.data();
        if was.iter().any(|(name, value)| !same(now.get(name).unwrap_or(&Value::Null), value)) {
            return Ok(None);
        }
        let doing = Doing { by, said_as: by, through, said: None, also: None, dry: false };
        self.change(id, changes, doing).await
    }

    async fn changed(
        &self,
        id: &str,
        changes: Changes,
        by: &Principal,
        through: Option<&Through>,
        said: Option<&str>,
    ) -> Result<Item> {
        by.require("board:write")?;
        let _turn = self.collections.changing(id).await;
        let doing = Doing { by, said_as: by, through, said, also: None, dry: false };
        Ok(self.change(id, changes, doing).await?.expect("a change that is not dry is written"))
    }

    /// A card's change as `doing` says, by whoever holds its turn: every
    /// check asked of `doing.by`, and what is said of it said as
    /// `doing.said_as`, with what `also` says beside and does in the same
    /// write (an approved change, `told::asks`). Dry, nothing is written,
    /// and a change that would be made is none: a card that is as asked
    /// already is the card.
    pub async fn change(&self, id: &str, mut changes: Changes, doing: Doing<'_>) -> Result<Option<Item>> {
        let Doing { by, said_as, through, said, also, dry } = doing;
        let (board, mut record) = self.card(id).await?;
        // What every cell held before, for the event to say what each it changes was.
        let before = record.data.clone();
        let was = item(record.clone());
        super::may_act(&was.card, by, through, id)?;
        let mut card = was.card.clone();
        // Why it was closed is said only of a card in the board's last column, over what it held (`typed::closing`).
        let closing = typed::closing::Closing::taken(&mut changes.more);
        if closing.is_said() {
            let last = columns_of(&board).last().cloned().unwrap_or_default();
            let held = typed::closing::held(&card.more);
            let (reason, of) =
                typed::closing::changed(id, &card.status, &last, held, &closing).map_err(Error::invalid)?;
            changes.more.extend(
                typed::closing::Closing {
                    reason: Some(reason.unwrap_or_default()),
                    of: Some(of.unwrap_or_default()),
                }
                .fields(),
            );
        }
        // What the event says changed: each field by the name it is known by.
        let mut changed: Vec<String> = Vec::new();
        if let Some(title) =
            changes.title.map(|title| title.trim().to_string()).filter(|title| *title != was.title)
        {
            if title.is_empty() {
                return Err(Error::invalid("a card needs a title"));
            }
            card.title = title;
            changed.push("title".into());
        }
        if let Some(body) = changes.body.filter(|body| *body != was.body) {
            card.body = body;
            changed.push("body".into());
        }
        if let Some(assignee) = changes.assignee.filter(|assignee| *assignee != was.assignee) {
            // Asked of the giving alone: a card that names somebody already is changed in its other cells.
            // An agent whoever gives it is not shown is a name nobody has, of which nothing is asked.
            if let (Some(to), Some(gives)) = (&assignee, self.gives.get())
                && !crate::assigned::hidden(&self.journal, to, by).await?
            {
                gives(was.project.clone(), to.clone()).await?;
            }
            card.assignee = assignee;
            changed.push("assignee".into());
        }
        if let Some(labels) = changes.labels.filter(|labels| *labels != was.labels) {
            card.labels = labels;
            changed.push("labels".into());
        }
        if let Some(due) = changes.due.filter(|due| *due != was.due) {
            card.due = due;
            changed.push("due".into());
        }
        if let Some(members) = changes.members.filter(|members| *members != was.members) {
            card.members = members;
            changed.push(MEMBERS.into());
        }
        let beside = changes.said;
        // What each cell of the board's own held before it was changed.
        let mut held = Map::new();
        let had = card.data();
        for (name, value) in changes.more {
            // Its own review policy, where what its worker asks goes and
            // where it can be tried are set by name, as what its board
            // keeps beyond a card's own is.
            let policy = set_by_name(&name);
            if CARD.has(&name) && !policy {
                let how = if name == COLUMN { "move the card to change it" } else { "change it by its name" };
                return Err(Error::invalid(own_among(&name, "changed", how)));
            }
            let kept = if policy { had.get(&name) } else { card.more.get(&name) }.unwrap_or(&Value::Null);
            // What waits on cards of other boards keeps those its writer never saw (card 1119).
            let value = self.collections.kept_unseen(&board, &name, (kept, value), by).await?;
            if !same(kept, &value) {
                held.insert(name.clone(), kept.clone());
                card.more.insert(name.clone(), value);
                changed.push(name);
            }
        }
        if changed.is_empty() {
            return Ok(Some(was));
        }
        super::rounds::may_count(by, through, id, changed.iter())?;
        // Said by a person, how often it was sent back is what they say: what the board counted beside it begins anew.
        if through.is_none() && changed.iter().any(|name| name == super::rounds::ROUNDS) {
            card.put_back.clear();
        }
        let mut data = Card::read(card.data()).data();
        crate::fields::stamp(&board, &mut data, &changed, by, false)?;
        crate::models::values_refused(&board, changed.iter(), &data)?;
        let given = changed
            .iter()
            .map(|name| (name.as_str(), data.get(name).unwrap_or(&Value::Null), held.get(name)));
        crate::fields::may_set(&board, &data, given, by)?;
        self.collections.steered(&board, by).await?;
        self.collections.may_name(&board, &data, Some(&held), by).await?;
        if dry {
            return Ok(None);
        }
        record.data = data;
        let (more, also) = also.map_or((Value::Null, None), |(more, also)| (more, Some(also)));
        let updated = |record: &Record| {
            let item = item(record.clone());
            let mut data = json!({
                "id": item.id, "project": item.project, "title": item.title, "status": item.status,
                "assignee": item.assignee, "changed": changed,
                // What a card asks is its title and its body: whatever plans
                // it or works it hears that those were changed without going
                // through the names.
                "reworded": changed.iter().any(|name| name == "title" || name == "body"),
            });
            typed::changed::carry(&board, &changed, &before, &record.data, &mut data);
            let (source, mut data) = told_as(said_as, through, said, data);
            for (key, value) in more.as_object().into_iter().flatten().chain(beside.iter()) {
                data[key] = value.clone();
            }
            vec![Say::new("board.item.updated", (source, data))]
        };
        Ok(Some(item(self.collections.put_also(&board, record, updated, also).await?)))
    }
}

/// Whether a field holds what is said: nothing written and nothing kept
/// are the same nothing, no words and a list of none, which a relation
/// keeps as nothing.
fn same(kept: &Value, said: &Value) -> bool {
    let nothing = |value: &Value| {
        value.is_null()
            || value.as_str().is_some_and(str::is_empty)
            || value.as_array().is_some_and(Vec::is_empty)
    };
    kept == said || (nothing(kept) && nothing(said))
}
