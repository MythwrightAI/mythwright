//! How often a card may be sent back, by the project's own rows: how many
//! rounds a card has not got to be sent back once more, and whether an agent
//! may have it worked again by a move of its own.
//!
//! The first is asked where a person sends a card back once more from a place that
//! does not say how often that was, a message that lists it (`told::press`), so that their word gives it the round it
//! has not got (card 1696). The second holds a loop between two agents to its number whichever way the card is moved:
//! what is decided is `kernel::putback`'s, and this reads the rows for it.
//!
//! How often a card may be sent back is a cell of the project's own rows, read as it is asked:
//! those of a table that sits beside the board, is about its columns and says `rounds`, which a fleet's `stages` is.
//! Only an agent's own move reads them; a person's and a stage's cost what a move costs.

use kernel::putback::{Allowed, Does, Move, Mover, PutBack, Rules, Stage, USUAL};
use kernel::{Error, Principal, PrincipalKind, Result};
use serde_json::{Map, Value};
use typed::depends::BEGUN;

use super::{Board, Item, Through, columns_of};
use crate::collections::Collection;
use crate::models::{Card, PUT_BACK};

/// The field that says how often a card was sent back, as `std/cards` counts it.
pub(super) const ROUNDS: &str = "rounds";

/// A count a cell says, as a number or as words; nothing for anything that is not one.
fn count(cell: Option<&Value>) -> Option<u64> {
    let cell = cell?;
    cell.as_u64()
        .or_else(|| cell.as_f64().filter(|said| *said >= 0.0).map(|said| said as u64))
        .or_else(|| cell.as_str()?.trim().parse().ok())
}

/// What a row about a column says: the column, and its cells.
struct Row {
    column: String,
    cells: Map<String, Value>,
}

/// What a card's move leaves on its row of its being put back, and whether it is said to be no sending back.
#[derive(Debug, Default)]
pub(super) struct Went {
    pub put_back: Option<Vec<String>>,
    pub uncounted: bool,
}

/// Whether a move is an agent's own: one it makes itself, from outside too, or a step that carries its decision. A
/// stage's own is not, whoever applied it, and a person's key is the person.
pub(super) fn own(by: &Principal, through: Option<&Through>) -> bool {
    match through {
        Some(through) => through.decided.is_some(),
        None => by.kind == PrincipalKind::Agent,
    }
}

impl Board {
    /// The rows about the columns of `project`'s board that say how often a card may be sent back, in order.
    async fn about_columns(&self, project: &str) -> Result<Vec<Row>> {
        let mut found = Vec::new();
        for table in self.collections.list(Some(project)).await? {
            let Some(about) = table.shown.about.clone() else { continue };
            let beside = table.shown.beside.as_deref() == Some(super::BOARD);
            if !beside || table.field(ROUNDS).is_none() || table.field("fail").is_none() {
                continue;
            }
            for row in self.collections.records(&table).await? {
                let said =
                    |field: &str| row.data.get(field).and_then(Value::as_str).unwrap_or_default().trim();
                // A row that says no column is about the one it is called after.
                let column = if said(&about).is_empty() { said("title") } else { said(&about) }.to_string();
                found.push(Row { column, cells: row.data });
            }
        }
        Ok(found)
    }

    /// How many rounds the card lacks, in the column it is in, to be sent back once more, by the row about that column:
    /// none where no row says how often it may be.
    pub async fn rounds_lacked(&self, card: &Item) -> Result<u64> {
        let rounds = count(card.more.get(ROUNDS)).unwrap_or(0);
        let rows = self.about_columns(&card.project).await?;
        Ok(rows
            .iter()
            .find(|row| row.column == card.status)
            .map_or(0, |row| crate::cards::rounds_lacked(count(row.cells.get(ROUNDS)), rounds, card.given)))
    }

    /// The stages of `project`, as its rows say them, one a column: a row that says nothing of what is done there looks
    /// cards over, and one that says no `rounds` sends them back as often as is usual.
    async fn stages(&self, project: &str) -> Result<Vec<Stage>> {
        let mut stages: Vec<Stage> = Vec::new();
        for Row { column, cells } in self.about_columns(project).await? {
            if column.is_empty() || stages.iter().any(|stage| stage.column == column) {
                continue;
            }
            let said = |field: &str| cells.get(field).and_then(Value::as_str).unwrap_or_default().trim();
            let does = match said("does") {
                "" | "review" => Does::Looks,
                "work" => Does::Works,
                _ => Does::Other,
            };
            let title = if said("title").is_empty() { &column } else { said("title") }.to_string();
            let rounds = count(cells.get(ROUNDS)).unwrap_or(USUAL);
            stages.push(Stage { title, column, does, rounds });
        }
        Ok(stages)
    }

    /// Whether `by` may move `card` (its id) to `to`, and what the move leaves on its row of its being put back
    /// (`kernel::putback`): refused where it is an agent's own and has the card worked or looked at again past the
    /// number the project's rows say. `counts` is whether the move is counted where it sends the card back.
    pub(super) async fn went(
        &self,
        board: &Collection,
        (id, card, to): (&str, &Card, &str),
        (by, through): (&Principal, Option<&Through>),
        counts: bool,
    ) -> Result<Went> {
        // A board whose own behaviour keeps something else under that name is left what it keeps.
        if card.status == to || board.field(PUT_BACK).is_none_or(|field| field.kind != "list") {
            return Ok(Went::default());
        }
        let kept = PutBack::read(&card.put_back);
        let columns = columns_of(board);
        let moving = Move { card: id, columns: &columns, from: &card.status, to };
        // A card moved before that its board frees, once what it waited on is done, is asked of as an agent's own is: put
        // aside by an agent and made to wait on another card, it would otherwise go round by that way.
        let freed = through.is_some_and(|step| step.behaviour == super::FREED_BY) && !kept.is_empty();
        let allowed = match own(by, through) || freed {
            true => Some(self.asked_of(board, card, &kept, &moving).await?),
            false => None,
        };
        let mover = match &allowed {
            Some(allowed) => Mover::Agent(allowed),
            None if through.is_none() && by.kind == PrincipalKind::User => Mover::Person,
            None => Mover::Stage,
        };
        Ok(Went {
            put_back: Some(kept.moved(&moving, mover, counts).kept()),
            uncounted: allowed.is_some_and(|allowed| allowed.uncounted),
        })
    }

    async fn asked_of(
        &self,
        board: &Collection,
        card: &Card,
        kept: &PutBack,
        moving: &Move<'_>,
    ) -> Result<Allowed> {
        let stages = self.stages(&board.project).await?;
        let rounds = count(card.more.get(ROUNDS)).unwrap_or(0);
        let rules = Rules { stages: &stages, hand: BEGUN, rounds, given: card.given };
        kept.asked(moving, &rules, brand::CLI).map_err(Error::denied)
    }
}

/// How often a card was sent back is the board's to count: an agent's own change of it is refused, or it would give
/// itself the rounds only a person gives.
pub(super) fn may_count<'a>(
    by: &Principal,
    through: Option<&Through>,
    id: &str,
    mut changed: impl Iterator<Item = &'a String>,
) -> Result<()> {
    if own(by, through) && changed.any(|name| name == ROUNDS) {
        return Err(Error::denied(format!(
            "`{ROUNDS}` of {id} is how often it was sent back, which the board counts and an agent may not change. A \
             person gives a card more with `{} board move {id} <column> --give 1`.",
            brand::CLI
        )));
    }
    Ok(())
}
