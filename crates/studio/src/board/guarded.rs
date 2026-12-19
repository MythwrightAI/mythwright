//! The guards of a board, asked at the one move and the one add every door
//! goes through: a card is taken from before a guarded column to it or past
//! it only by the step that went through the guard's stage's list to its
//! end, by whoever the guard's row names, or closed for a reason the row
//! names (`kernel::guarded`, with its cases); and only with what the row
//! `requires` written on it, whoever moves it.
//!
//! This is safety, not policy, as a scope or a card's Members are: what is
//! guarded, who passes and in what words are cells of the project's own
//! rows, read at every move; what is here only keeps a mover from deciding
//! for itself that it may, which nothing after the write could undo unseen.

use ::typed::guards;
use ::typed::models::GUARD;
use kernel::guarded::{Crossing, Guard, Let, Mover, lacks, passes};
use kernel::{Error, Principal, Result, Source};
use serde_json::{Map, Value, json};

use super::{Board, Through, columns_of};
use crate::collections::Collection;
use crate::records::COMMENTED;

/// A move as the guards read it: the card, where from (nothing for one added), where to, and why it is closed.
pub(crate) struct Move<'a> {
    pub card: &'a str,
    pub from: Option<&'a str>,
    pub to: &'a str,
    pub closed_as: Option<&'a str>,
    /// What the card holds, as it is moved or added: what a row requires is read of it.
    pub holds: &'a Map<String, Value>,
}

impl Board {
    /// The guards of `board`: the rows of its project's table that is a guard's
    /// (`typed::guards::HOME`, which is one without saying) where it sits
    /// beside the board, that guard a column. One table looked up by its name
    /// and its rows read: a move asks it, so it reads no other table.
    pub(crate) async fn guards_of(&self, board: &Collection) -> Result<Vec<Guard>> {
        let Some(table) = self.collections.find(&board.project, guards::HOME).await? else {
            return Ok(Vec::new());
        };
        let beside = table.shown.beside.as_deref() == Some(board.name.as_str());
        let guarding = table.model.as_deref().is_none_or(|model| model == GUARD.name);
        if !(beside && guarding) {
            return Ok(Vec::new());
        }
        let mut found = Vec::new();
        for record in self.collections.records(&table).await? {
            let guard = guards::read(&record.id, &record.data);
            if !guard.column.is_empty() {
                found.push(guard);
            }
        }
        Ok(found)
    }

    /// The blueprints a project's conductor runs to check a card that went
    /// past one of its gates: what each row that guards names in `ready`
    /// (`std/ready` where it names none), each once; none where nothing
    /// guards, and none of a project with no board.
    pub async fn checkers(&self, project: &str) -> Result<Vec<String>> {
        let Some(board) = self.collections.find(project, super::BOARD).await? else {
            return Ok(Vec::new());
        };
        let Some(table) = self.collections.find(project, guards::HOME).await? else {
            return Ok(Vec::new());
        };
        if table.shown.beside.as_deref() != Some(board.name.as_str()) {
            return Ok(Vec::new());
        }
        let mut named = Vec::new();
        for record in self.collections.records(&table).await? {
            // A row that only says what a card must have written is no gate: nothing is to be checked after it.
            let guard = guards::read(&record.id, &record.data);
            let guarding = !guard.column.is_empty() && guard.gates();
            let checker = guards::checker(&record.data);
            if guarding && !named.contains(&checker) {
                named.push(checker);
            }
        }
        Ok(named)
    }

    /// What a move of a card comes to against its board's guards, as `by`,
    /// through `through` where a step moves it, said as `said` where a key
    /// did: the guards a row lets it past, or refused in the row's words.
    pub(crate) async fn guarded(
        &self,
        board: &Collection,
        moving: Move<'_>,
        by: &Principal,
        (through, said): (Option<&Through>, Option<&str>),
    ) -> Result<Vec<Let>> {
        let rows = self.guards_of(board).await?;
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        let blueprint = through.map(|through| through.behaviour.clone()).filter(|name| !name.is_empty());
        let listed =
            through.filter(|through| self.goes_through(through)).and_then(|through| through.listed.clone());
        let mover =
            Mover { actor: said.map(str::to_string).unwrap_or_else(|| by.actor()), blueprint, listed };
        let columns = columns_of(board);
        let crossing = Crossing {
            card: moving.card,
            columns: &columns,
            from: moving.from,
            to: moving.to,
            closed_as: moving.closed_as,
        };
        let written = |field: &str| guards::written(field, moving.holds, &board.fields);
        if let Some(lacked) = lacks(&rows, &crossing, brand::CLI, &written) {
            if let Some(kept) = lacked.kept {
                let who = through.map(|through| through.behaviour.as_str()).filter(|name| !name.is_empty());
                let words = kept.replace("{who}", who.unwrap_or(&by.name));
                self.keep_refused(&board.project, moving.card, &words).await;
            }
            return Err(Error::invalid(lacked.told));
        }
        passes(&rows, crossing, &mover, brand::CLI).map_err(Error::denied)
    }
}

/// How many of the last things said and moved in a project are looked through for what was last kept on a card.
const LATELY: usize = 200;
/// What says a card was refused for what is not written on it, as its line names it.
const BY: &str = "the board's rows";

impl Board {
    /// Keeps on the card why it was not let in, as something the factory says in its comments (card 1669): whoever
    /// moved it was told, and whoever opens the card later reads it there. Refused again with nothing said on it and
    /// nowhere moved since, it is not said twice. A card refused is refused whether or not this is kept.
    async fn keep_refused(&self, project: &str, card: &str, words: &str) {
        let journal = self.journal.of(Some(project));
        let lately = journal::EventQuery {
            topics: format!("{COMMENTED},board.item.moved"),
            newest_first: true,
            limit: LATELY,
            ..Default::default()
        };
        let before = journal.read(lately).await.unwrap_or_default();
        let last = before.iter().find(|event| event.data["id"] == card);
        if last.is_some_and(|event| event.topic == COMMENTED && event.data["body"] == words) {
            return;
        }
        let data = json!({
            "id": card, "project": project, "collection": super::BOARD, "body": words, "by": "system",
            "through": BY,
        });
        let _ = journal.emit(COMMENTED, Source::actor("system"), data).await;
    }

    /// Whether a step's word that it went through a stage's list is taken: it is one of the blueprints the daemon
    /// said go through one ([`Board::lists_gone_through_by`]).
    pub(crate) fn goes_through(&self, through: &Through) -> bool {
        self.lists.get().is_some_and(|lists| lists.contains(&through.behaviour))
    }
}

/// What a move said of the guards a row let it past, for its event and the card's history: each row, who it let
/// by and why.
pub(crate) fn let_past(lets: &[Let]) -> Option<Value> {
    (!lets.is_empty()).then(|| {
        json!(
            lets.iter()
                .map(
                    |one| json!({ "row": one.row, "title": one.title, "by": one.by, "because": one.because })
                )
                .collect::<Vec<_>>()
        )
    })
}
