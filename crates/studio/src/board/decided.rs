//! A card's questions share a message's syntax and answers. Like a page's,
//! the answers live in the factory journal so the author's line is part
//! of the same write even when the project keeps its own records.

use kernel::principal::covers;
use kernel::topics::decide::{self, Decide};
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use rusqlite::params;
use serde_json::{Value, json};
use talk::decided::{answers, handed};
use talk::inbox::{self, Kind, Tell};

use super::{Item, item};
use crate::Studio;

pub(super) const STEP: &str = "
    CREATE TABLE card_decided (
        project TEXT NOT NULL,
        card TEXT NOT NULL,
        block TEXT NOT NULL,
        nth INTEGER NOT NULL,
        question TEXT NOT NULL,
        choice TEXT,
        comment TEXT,
        by TEXT NOT NULL,
        name TEXT NOT NULL,
        at INTEGER NOT NULL,
        PRIMARY KEY (card, block, nth)
    );
    CREATE INDEX card_decided_project ON card_decided (project);
";

fn read(connection: &rusqlite::Connection, id: &str, blocks: &[Decide]) -> rusqlite::Result<Vec<Value>> {
    let mut statement = connection.prepare_cached(
        "SELECT block, nth, choice, comment, by, name, at FROM card_decided WHERE card = ?1 ORDER BY block, nth",
    )?;
    Ok(handed(blocks, &answers(&mut statement, id)?))
}

impl Studio {
    async fn readable_card(&self, id: &str, by: &Principal) -> Result<(crate::Collection, Item)> {
        by.require("board:read")?;
        let (table, row) = self.board.card(id).await?;
        table.may_read_row(id, &row.data, by)?;
        Ok((table, item(row)))
    }

    pub async fn card_questions(&self, id: &str, by: &Principal) -> Result<Value> {
        let (_, card) = self.readable_card(id, by).await?;
        let most = self.channels.decide_limits().await?.most;
        let blocks = decide::decides_within(&card.body, most);
        let found = self.board.journal.db().call(move |db| read(db, &card.id, &blocks)).await?;
        Ok(json!({"card": id, "blocks": found}))
    }

    pub async fn answer_card(
        &self,
        id: &str,
        block: &str,
        choices: &[String],
        comment: Option<&str>,
        by: &Principal,
    ) -> Result<Value> {
        let comment = decide::asked(!choices.is_empty(), comment).map_err(Error::invalid)?;
        let _turn = self.collections.changing(id).await;
        let (table, card) = self.readable_card(id, by).await?;
        let most = self.channels.decide_limits().await?.most;
        let wanted = decide::decide_of_within(&card.body, block, most)
            .map_err(|why| Error::invalid(why.replace("the page has", "the card has")))?;
        if let Some(wrong) = &wanted.wrong {
            return Err(Error::invalid(format!("`{block}` cannot be answered as it is written: {wrong}.")));
        }
        if let Some(why) = decide::refused(
            &wanted,
            by.kind == PrincipalKind::User,
            by.kind == PrincipalKind::Agent,
            !choices.is_empty(),
        ) {
            return Err(Error::denied(why));
        }
        table.may_change(by)?;
        if !choices.is_empty() {
            super::Board::may_decide(&card, by)?;
        }
        let choice = if choices.is_empty() {
            None
        } else {
            Some(decide::kept_as(&wanted.chosen(choices).map_err(Error::invalid)?))
        };
        let journal = &self.board.journal;
        let (actor, name, at) = (by.actor(), by.name.clone(), journal.now_ms());
        let says = decide::said(&name, choice.as_deref(), comment.as_deref(), &wanted.question, id);
        let source = Source::actor(&actor).taking(table.reads.as_deref());
        let takes = table.reading();
        let inbox = self.channels.inbox.clone();
        let (answered, _) = journal.write(move |writing| {
            let db = writing.transaction();
            let nth: i64 = db.query_row(
                "SELECT coalesce(max(nth), 0) + 1 FROM card_decided WHERE card = ?1 AND block = ?2",
                params![card.id, wanted.id], |row| row.get(0),
            )?;
            db.execute(
                "INSERT INTO card_decided (project, card, block, nth, question, choice, comment, by, name, at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![card.project, card.id, wanted.id, nth, wanted.question, choice, comment, actor, name, at],
            )?;
            let data = json!({
                "id": card.id, "project": card.project, "block": wanted.id, "question": wanted.question,
                "nth": nth, "choice": choice, "comment": comment, "by": actor, "by_name": name,
            });
            writing.say_here("board.item.decided", source, data)?;
            let owner = card.created_by;
            if owner != actor && inbox::owns(&owner) {
                let held = inbox.held(writing.transaction(), &owner)?;
                if covers(&held, inbox::READ) && takes.iter().all(|scope| covers(&held, scope)) {
                    let tell = Tell {
                        owner, kind: Kind::Decided, about: format!("{}#{}", card.id, wanted.id),
                        place: card.id.clone(), from: actor, why: "card".into(), says: Some(says),
                        said_by: Some(format!("{}#{}#{nth}", card.id, wanted.id)),
                        parts: None, agent: None, noticed: None, project: None,
                    };
                    inbox.tell_in(writing, &tell, at)?;
                }
            }
            Ok(read(writing.transaction(), &card.id, &[wanted])?.pop())
        }).await?;
        Ok(json!({"card":id,"block":answered}))
    }
}

impl crate::Collections {
    /// A card in the Trash keeps its answers until it is deleted for good.
    pub async fn forget_card_answers(&self, id: &str) -> Result<()> {
        let id = id.to_string();
        self.factory()
            .write(move |writing| {
                projects::local::destination(writing, "card", &id)?;
                writing.transaction().execute("DELETE FROM card_decided WHERE card = ?1", [id])
            })
            .await?;
        Ok(())
    }
}
