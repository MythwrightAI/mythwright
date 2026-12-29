//! A card approved by whoever passed it (`card.approved`, a line of its
//! history), said in the write of what the approval lets follow: the
//! move or the press a told line's part says (`told::press`), so that a
//! daemon stopped anywhere has a card approved and moved or pressed, or
//! neither, and never one approved and left where it was. Everything the
//! move or the press asks is asked in its turn before that one write;
//! and a card that somebody else moved after whoever passed it looked at
//! it is not approved for what they saw.

use kernel::looked::{Looked, SEEN};
use kernel::{Error, Principal, Result, Source};
use serde_json::{Value, json};

use super::{Board, Item};
use crate::collections::{Record, Say};
use crate::models::Card;

/// What an approval says, or a fail that moves the card nowhere, and the card as whoever decided it saw it.
#[derive(Clone, Copy, Debug)]
pub struct Approval<'a> {
    /// What was said with it; nothing where nothing was.
    pub words: &'a str,
    /// The card as it was looked at when it was passed.
    pub seen: &'a Item,
    /// The commit of its branch they looked at, where they named one, and where the branch is now.
    pub looked: Option<&'a Looked>,
}

impl Approval<'_> {
    /// Refused where the card is no longer where it was seen: in another
    /// column, or moved since, even back to the same one; or where its
    /// branch is no longer at the commit they named.
    pub(crate) fn still(&self, record: &Record) -> Result<()> {
        self.still_here(&Card::read(record.data.clone()), &record.id)
    }

    fn still_here(&self, now: &Card, id: &str) -> Result<()> {
        if now.status == self.seen.status && now.moved == self.seen.moved {
            return self.looked.map_or(Ok(()), |looked| looked.holds(id));
        }
        Err(Error::conflict(format!(
            "{} was moved since it was looked at: it is in `{}` now. Look at it again, and decide it from there",
            id, now.status
        )))
    }

    /// The approval, by `by` and with the key it was done with (`said`),
    /// said of `record` in the write that keeps what follows it.
    pub(crate) fn says(&self, record: &Record, by: &Principal, said: Option<&str>) -> Say {
        Say::new("card.approved", self.told(record, by, said))
    }

    /// Who it is said by, and what it says.
    pub(crate) fn told(&self, record: &Record, by: &Principal, said: Option<&str>) -> (Source, Value) {
        let actor = said.map(str::to_string).unwrap_or_else(|| by.actor());
        let mut data =
            json!({ "card": record.id, "project": record.project, "by": by.name, "words": self.words });
        if let Some(looked) = self.looked {
            data[SEEN] = json!(looked.seen);
        }
        (Source::actor(actor), data)
    }
}

impl Board {
    /// Whether to offer a decision to this reader. Check the current membership
    /// again under the card's turn when they decide.
    pub fn may_decide(item: &Item, by: &Principal) -> Result<()> {
        by.require("board:write")?;
        super::may_act(&item.card, by, None, &item.id)
    }

    /// Approves a card with nothing to follow: said in its turn, once it
    /// is where it was seen.
    pub async fn approve(
        &self,
        id: &str,
        by: &Principal,
        said: Option<&str>,
        approval: &Approval<'_>,
    ) -> Result<()> {
        by.require("board:write")?;
        let _turn = self.collections.changing(id).await;
        let (_, record) = self.card(id).await?;
        let card = Card::read(record.data.clone());
        super::may_act(&card, by, None, id)?;
        approval.still_here(&card, id)?;
        let (source, mut data) = approval.told(&record, by, said);
        // With nothing to follow, its history says where that leaves it.
        data[kernel::worded::STAYS] = json!(approval.seen.status);
        self.journal.emit("card.approved", source, data).await.map(drop)
    }

    /// Fails a card where it stands, moving it nowhere: kept as what it was decided, with the words said, once it is
    /// where it was seen. Whoever has it next is told them (`kernel::parts::discussed`).
    pub async fn fail(
        &self,
        id: &str,
        by: &Principal,
        said: Option<&str>,
        approval: &Approval<'_>,
    ) -> Result<()> {
        by.require("board:write")?;
        let _turn = self.collections.changing(id).await;
        let (_, record) = self.card(id).await?;
        let card = Card::read(record.data.clone());
        super::may_act(&card, by, None, id)?;
        approval.still_here(&card, id)?;
        let (source, mut data) = approval.told(&record, by, said);
        data[kernel::worded::STAYS] = json!(approval.seen.status);
        self.journal.emit(kernel::parts::FAILED, source, data).await.map(drop)
    }
}
