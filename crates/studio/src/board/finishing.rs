//! A board's Finish epics row (card 1661). Like a card freed by its last
//! blocker, a parent is moved after the part's turn, and looked at again
//! on restart. A move back only leaves a line on the parent.

use kernel::{ErrorKind, Principal, Result, Source};
use serde_json::{Value, json};
use typed::guards::{FINISH_PARTS, HOME};

use super::{Board, Item, KIND, Moving, PART_OF, Through, columns_of, item};
use crate::collections::{Collection, Say};

const BY: &str = "the board's Finish parts";

impl Board {
    /// Read the rule afresh, under the authority of whoever set it.
    async fn finishing(&self, board: &Collection, id: &str) -> Result<Option<(Item, Principal)>> {
        let Some(parent) = self.collections.record_of(board, id).await? else { return Ok(None) };
        let Some(kind) = parent.data.get(KIND).and_then(Value::as_str) else { return Ok(None) };
        let Some(name) = board.field(KIND).and_then(|field| field.points_at()) else { return Ok(None) };
        let Some(kinds) = self.collections.find(&board.project, name).await? else { return Ok(None) };
        let Some(row) = self.collections.record_of(&kinds, kind).await? else { return Ok(None) };
        let Some(table) = self.collections.find(&board.project, HOME).await? else { return Ok(None) };
        if table.shown.beside.as_deref() != Some(&board.name) || table.field(FINISH_PARTS).is_none() {
            return Ok(None);
        }
        let Some(identity) = self.holders.get() else { return Ok(None) };
        for rule in self.collections.records(&table).await? {
            let Some(word) = rule.data.get(FINISH_PARTS).and_then(Value::as_str).map(str::trim) else {
                continue;
            };
            let matches = |key: &str| {
                row.data.get(key).and_then(Value::as_str).is_some_and(|name| name.eq_ignore_ascii_case(word))
            };
            if word.is_empty() || (word != kind && !matches("title") && !matches("shipped")) {
                continue;
            }
            let writer = rule.edited_by.as_ref().unwrap_or(&rule.created_by);
            if let Some(by) = identity.holder(writer).await?
                && board.may_read_row(id, &parent.data, &by).is_ok()
                && by.require("board:read").is_ok()
                && by.require("board:write").is_ok()
            {
                return Ok(Some((item(parent), by)));
            }
        }
        Ok(None)
    }

    pub(crate) async fn finish_parents(&self, part: &Item) -> Result<()> {
        let Some(mut id) = part.more.get(PART_OF).and_then(Value::as_str).map(str::to_owned) else {
            return Ok(());
        };
        let board = self.of(&part.project).await?;
        let columns = columns_of(&board);
        let Some(done) = columns.last() else { return Ok(()) };
        let mut child = part.id.clone();
        while let Some((parent, by)) = self.finishing(&board, &id).await? {
            if columns.first() != Some(&parent.status) || !parent.moved.is_empty() || parent.status == *done {
                break;
            }
            let parts = self.parts(&id, &by).await?;
            if parts.done != parts.parts.len() || !parts.parts.iter().any(|one| one.id == child) {
                break;
            }
            // Two parts may finish together. Only the first move passes
            // this check under the parent's turn, even after a manual move back.
            let through = Through {
                behaviour: BY.into(),
                source: Source::actor(by.actor()),
                had: Some(0),
                ..Default::default()
            };
            let moving = Moving { note: Some("all its parts are done"), ..Default::default() };
            let (moved, from) = match self
                .moved_here(&id, done, moving, &by, Some(&through), (None, None))
                .await
            {
                Ok(result) => result,
                // A guard can refuse this move. That must not prevent the
                // rest of the board from being settled on a restart.
                Err(err) if !matches!(err.kind, ErrorKind::Internal | ErrorKind::Unavailable) => {
                    let data = json!({
                        "id": id, "project": parent.project, "title": parent.title, "status": parent.status,
                        "why": err.message, "through": BY,
                        kernel::became::CHANGES: format!("left it in {} though all its parts are done: {}", parent.status, err.message),
                    });
                    self.journal.emit("board.item.stays", Source::actor("system"), data).await?;
                    break;
                }
                Err(err) => return Err(err),
            };
            if from == *done {
                break;
            }
            let waiting = self.collections.waiting_on(&id).await?;
            self.tell_elsewhere(&part.project, &waiting).await;
            self.frees(&waiting, super::FREED_DONE).await;
            let Some(next) = moved.more.get(PART_OF).and_then(Value::as_str) else { break };
            child = id;
            id = next.to_owned();
        }
        Ok(())
    }

    /// Kept with the part's move so a restart neither loses nor repeats the line.
    pub(super) async fn returned_part(
        &self,
        board: &Collection,
        part: &str,
        id: &str,
        done: &str,
    ) -> Result<Option<Say>> {
        let Some((parent, _)) = self.finishing(board, id).await? else { return Ok(None) };
        if parent.status != done {
            return Ok(None);
        }
        let data = json!({
            "id": id, "project": board.project, "title": parent.title, "status": done,
            "why": "a returned part does not reopen its parent", "through": BY,
            kernel::became::CHANGES: format!("left it in {done} when its part {part} came back from {done}"),
        });
        Ok(Some(Say::new("board.item.stays", (Source::actor("system"), data))))
    }
}
