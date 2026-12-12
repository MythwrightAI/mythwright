//! The board: work items and where they stand.
//!
//! A card is a piece of work with a status. Moving a card is an event
//! (`board.item.moved`), and that is the hook the rest of the factory hangs
//! on: a fleet behaviour can open a lane when a card becomes ready, post to a
//! channel when one is done, or anything else a handler can do.
//!
//! A board is not something a project is born with. It is a collection that
//! a behaviour declared (`std/board`), called `board`, with a view of it by
//! its `status`; the behaviour also says where its cards are kept. This
//! module is what a board does with that collection: columns, the order of
//! cards in them, and the events that say a card moved.
//!
//! What a card is made of is said once, in `models`: its fields, and the
//! struct this module reads them through. Nothing here reads a card's
//! field out of its record by name.

use journal::Journal;
use kernel::{Error, Principal, Result, Source};
use serde_json::{Value, json};

use crate::collections::{Collection, Collections, Field, Record, Say, Spec, Store};
use crate::models::Card;

// What a board does is in a file for each: a card added, changed and
// moved, and what boards were before they were collections. What is
// pressed on a card is `crate::pressed`.
mod adding;
mod approved;
mod changing;
mod freed;
mod hued;
mod legacy;
mod membered;
mod moving;
mod parts;

pub use adding::New;
pub use approved::Approval;
pub use changing::{Changes, Doing};
pub use freed::FREED_BY;
pub use legacy::LEGACY;
pub use membered::Membered;
pub(crate) use membered::may_act;
pub use moving::Moving;
pub use parts::{Named, PART_OF, Parts};

/// The name of the collection that is a project's board, which what a
/// table takes to read and change goes by (`typed`).
pub use ::typed::BOARD;
use ::typed::boarded::{check_status, columns_of, in_order, lowest, own_among};
// What a card is read as, a board's records and how its journey is said, are plain values (`typed::boarded`).
pub use ::typed::boarded::{COLUMN, DEFAULT_COLUMNS, Item, item, item_value, rules, spec};

// What a behaviour's step did, and who a row it wrote is credited to, are
// plain values (`typed::through`).
pub use ::typed::through::Through;
pub(crate) use ::typed::through::{told, told_as};

#[derive(Clone)]
pub struct Board {
    pub(crate) journal: Journal,
    pub(crate) collections: Collections,
    /// The boards looked at since this daemon started for what was
    /// written and never said (`crate::unsaid`): each once for a start.
    pub(crate) settled: std::sync::Arc<tokio::sync::Mutex<std::collections::HashSet<String>>>,
    /// What says whether a card of a project may be given to somebody
    /// (`gives_with`); nothing until whoever keeps the agents says it.
    pub(crate) gives: std::sync::Arc<std::sync::OnceLock<Gives>>,
    /// Who an actor is now, with what they hold now: whom the bot moves a
    /// card a board frees as (`freed`); said as the studio opens.
    pub(crate) holders: std::sync::Arc<std::sync::OnceLock<people::Identity>>,
}

/// What answers whether a card may be given to somebody: handed the
/// card's project and who it is to be given to, as an actor. Who an
/// agent works for is not the studio's to know, so whoever keeps the
/// agents says it, and refuses in its own sentence.
pub type Gives = std::sync::Arc<
    dyn Fn(String, String) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send>>
        + Send
        + Sync,
>;

impl Board {
    pub async fn open(journal: Journal, collections: Collections) -> Result<Board> {
        journal.db().migrate("board", LEGACY).await?;
        let (settled, gives, holders) = Default::default();
        let board = Board { journal, collections, settled, gives, holders };
        board.adopt_legacy().await?;
        Ok(board)
    }

    /// The board for reading its cards, with nothing of who a card may be
    /// given to: for what the channels hold to read a column by. What
    /// answers that holds where projects belong, which holds the channels,
    /// and the board held there whole held itself, so that no studio was
    /// given back.
    pub(crate) fn reading(&self) -> Board {
        Board { gives: Default::default(), ..self.clone() }
    }

    /// Makes a project's board, or changes its columns: what `std/board`
    /// does by declaring the collection itself.
    pub async fn make(
        &self,
        project: &str,
        columns: Vec<String>,
        store: Store,
        owner: Option<&str>,
        by: &Principal,
    ) -> Result<Vec<String>> {
        by.require("board:write")?;
        let columns: Vec<String> =
            columns.iter().map(|column| kernel::text::slug(column)).filter(|c| !c.is_empty()).collect();
        if columns.is_empty() {
            return Err(Error::invalid("a board needs at least one column"));
        }
        // A board that is there keeps everything its behaviour said of it
        // but its columns: the fields it declared beyond a card's own, the
        // views, and what is kept as a card's history. Declared again as
        // a board is when nothing is said, it would lose them, and what
        // its cards hold of those fields with them.
        let spec = match self.collections.find(project, BOARD).await? {
            Some(board) => {
                let fields = board
                    .fields
                    .iter()
                    .cloned()
                    .map(|field| match field.name.as_str() {
                        // Arranged by somebody, the order is theirs: it is kept as the order
                        // they chose, which the board's behaviour applied again does not put back,
                        // and a column they added is kept with it.
                        // What was added here is kept beside it, so that a declaration said
                        // again takes away only what was its own, and never a column added here.
                        COLUMN => Field {
                            of: columns.clone(),
                            of_chosen: columns.clone(),
                            of_added: crate::added::added_to(&field, &columns),
                            ..field
                        },
                        _ => field,
                    })
                    .collect();
                let views = board.views.iter().filter(|view| !view.saved).cloned().collect();
                let mut spec = Spec::of(fields, views, store);
                (spec.history, spec.model, spec.takes) =
                    (board.history.clone(), board.model.clone(), board.takes.clone());
                (spec.steers, spec.shown) = (board.steers.clone(), board.shown.clone());
                spec
            }
            None => spec(&columns, store),
        };
        self.collections.ensure(project, BOARD, spec, owner, &Principal::system()).await?;
        let data = json!({ "project": project, "columns": columns });
        let _ = self.journal.emit("board.columns", Source::actor(by.actor()), data).await;
        Ok(columns)
    }

    /// The collection that is a project's board.
    pub(crate) async fn of(&self, project: &str) -> Result<Collection> {
        self.collections.get(project, BOARD).await.map_err(|_| {
            Error::not_found(format!(
                "`{project}` has no board yet: apply `std/board` to it, the board that ships (`{} apply \
                 std/board --project {project}`)",
                brand::CLI
            ))
        })
    }

    /// The cards of a board, in the order they were made.
    pub(crate) async fn cards(&self, board: &Collection) -> Result<Vec<Item>> {
        Ok(self.collections.records(board).await?.into_iter().map(item).collect())
    }

    /// Whether a project has a board.
    pub async fn exists(&self, project: &str) -> bool {
        self.collections.get(project, BOARD).await.is_ok()
    }

    /// A project's columns, left to right.
    pub async fn columns(&self, project: &str) -> Result<Vec<String>> {
        Ok(columns_of(&self.of(project).await?))
    }

    /// A board's columns, left to right, and what each of its choices
    /// offers now, by the field's name, in the order they stand (its
    /// priorities, and any other its blueprint or a person gave it), read
    /// together.
    pub async fn columns_and_choices(
        &self,
        project: &str,
    ) -> Result<(Vec<String>, serde_json::Map<String, Value>)> {
        let board = self.of(project).await?;
        let choices = board
            .fields
            .iter()
            .filter(|field| field.kind == "choice")
            .map(|field| (field.name.clone(), json!(field.of)))
            .collect();
        Ok((columns_of(&board), choices))
    }

    /// Changes a board's columns. One that still has cards in it stays.
    pub async fn set_columns(
        &self,
        project: &str,
        columns: Vec<String>,
        by: &Principal,
    ) -> Result<Vec<String>> {
        let board = self.of(project).await?;
        self.make(project, columns, board.store, None, by).await
    }

    pub async fn get(&self, id: &str) -> Result<Item> {
        Ok(item(self.card(id).await?.1))
    }

    /// A project's cards, column by column and top to bottom.
    pub async fn list(&self, project: &str) -> Result<Vec<Item>> {
        let board = self.of(project).await?;
        let items = self.cards(&board).await?;
        Ok(in_order(&board, items))
    }

    /// The cards of one column, top to bottom, without the rest of the
    /// board being read: what [`Board::list`] has of that column.
    pub async fn column(&self, project: &str, column: &str) -> Result<Vec<Item>> {
        let board = self.of(project).await?;
        Ok(self.collections.in_column(&board, column).await?.into_iter().map(item).collect())
    }

    /// The cards that say they wait on other cards, in the order of the
    /// board, without the rest of it being read; and none of a board that
    /// keeps nothing of what a card waits for. Whoever goes by what a card
    /// says it waits for ([`crate::cards`]) reads these, and the board
    /// whole only where it does not say.
    pub async fn waiting(&self, project: &str) -> Result<Vec<Item>> {
        let board = self.of(project).await?;
        let items = self.collections.waiting_on_others(&board).await?.into_iter().map(item).collect();
        Ok(in_order(&board, items))
    }

    /// Every card of every board, for indexing. A board whose store is
    /// not answering is left out: one project's database being down must
    /// not be why nothing can be found in the others.
    pub async fn all(&self) -> Result<Vec<Item>> {
        let mut items = Vec::new();
        for collection in self.collections.list(None).await? {
            if collection.name != BOARD {
                continue;
            }
            match self.collections.records(&collection).await {
                Ok(records) => items.extend(records.into_iter().map(item)),
                Err(err) if err.kind == kernel::ErrorKind::Unavailable => {}
                Err(err) => return Err(err),
            }
        }
        Ok(items)
    }

    /// Says what answers whether a card may be given to somebody. Said
    /// once, as the daemon starts; with nothing said a card is given to
    /// anybody, as it always was.
    pub fn gives_with(&self, gives: Gives) {
        let _ = self.gives.set(gives);
    }

    /// A card and the board it is on.
    pub async fn card(&self, id: &str) -> Result<(Collection, Record)> {
        let missing = || Error::not_found(format!("there is no card `{id}`"));
        // A board whose store could not be asked has not said the card is
        // not there, and that is passed on as it is.
        let (collection, record) = self.collections.record(id).await.map_err(|err| match err.kind {
            kernel::ErrorKind::NotFound => missing(),
            _ => err,
        })?;
        if collection.name == BOARD { Ok((collection, record)) } else { Err(missing()) }
    }

    /// Deletes a card, into the Trash: what it is there, where it is kept.
    pub async fn remove(&self, id: &str, by: &Principal) -> Result<Option<String>> {
        by.require("board:write")?;
        let (board, record) = self.card(id).await?;
        let card = Card::read(record.data.clone());
        may_act(&card, by, None, id)?;
        let data = json!({ "id": record.id, "project": record.project, "status": card.status });
        let removed = Say::new("board.item.removed", (Source::actor(by.actor()), data));
        // What it waited on is no card's once it is gone: let go of under the turn a ring is looked for under, and
        // each card of another board that waited on it is told to look again (card 1079).
        let across = self.collections.holding_across().await?;
        let trash = self.collections.trash_saying(&board, &record, vec![removed], by).await?.trash;
        self.collections.across.kept(&record.id, &record.project, Vec::new());
        drop(across);
        let board = self.clone();
        tokio::spawn(async move {
            if let Ok(waiting) = board.collections.waiting_on(&record.id).await {
                board.tell_elsewhere(&item(record), &waiting).await;
            }
        });
        Ok(trash)
    }
}
