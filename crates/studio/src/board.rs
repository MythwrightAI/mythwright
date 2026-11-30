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
use serde::Serialize;
use serde_json::{Value, json};

use crate::collections::{Collection, Collections, Field, Record, Say, Spec, Store, View};
use crate::history::Rule;
use crate::models::{CARD, Card};

// What a board does is in a file for each: a card added, changed and
// moved, and what boards were before they were collections. What is
// pressed on a card is `crate::pressed`.
mod adding;
mod approved;
mod changing;
mod legacy;
mod membered;
mod moving;
mod parts;

pub use adding::New;
pub use approved::Approval;
pub use changing::{Changes, Doing};
pub(crate) use legacy::LEGACY;
pub use membered::Membered;
pub(crate) use membered::may_act;
pub use parts::{Named, PART_OF, Parts};

/// The name of the collection that is a project's board, which what a
/// table takes to read and change goes by (`typed`).
pub use ::typed::BOARD;

/// The choice of a card that is the column it is in. A board is its cards
/// by this; what it can be is the board's columns, which the behaviour
/// that makes the board says.
pub const COLUMN: &str = "status";

/// The columns a board has when the behaviour that makes it names none.
pub const DEFAULT_COLUMNS: &[&str] = &["draft", "ready", "doing", "review", "done"];

/// A change a behaviour's step made, and not a person or an agent asking
/// for it: which behaviour, and where in which run. Whose authority it was
/// made with is still whoever applied the behaviour; this is what did it,
/// so that a card's history does not say a person moved a card they never
/// touched.
#[derive(Clone, Debug)]
pub struct Through {
    pub behaviour: String,
    pub source: Source,
    /// The agent whose work it was done from (`agent:<name>`), where the
    /// behaviour was handed that and knew it from what is written: the
    /// architect whose plan a card was added from. It is said, and gives
    /// nobody anything.
    pub wrote: Option<String>,
    /// The agent whose decision it was (`agent:<name>`), where the
    /// behaviour did what an agent decided: a rung of a project's chain.
    /// It is said, and gives nobody anything.
    pub decided: Option<String>,
    /// How many times the card had been moved when the step that moves it
    /// looked at it: where it has been moved since, it is left where it
    /// is and nothing is said. So a step that is kept, done again after a
    /// stop, does not take back a card another stage has taken since.
    pub had: Option<u64>,
    /// Which of the things done under its step's name in its run did it
    /// (`conductor::ActionCx::doing`): said with what a step adds or says
    /// on a record, which the step looks for by it where it is done
    /// again after a stop (`crate::left`). Nothing for no step's doing.
    pub doing: Option<String>,
    /// It sends a card back for something other than a verdict on its
    /// work, which whatever counts how often a card was sent back leaves
    /// out: said with the move.
    pub uncounted: bool,
}

/// Where an event about a card comes from, and what it says did it.
pub(crate) fn told(by: &Principal, through: Option<&Through>, mut data: Value) -> (Source, Value) {
    match through {
        Some(through) => {
            data["through"] = json!(through.behaviour);
            if let Some(wrote) = &through.wrote {
                data["wrote"] = json!(wrote);
            }
            if let Some(decided) = &through.decided {
                data["decided"] = json!(decided);
            }
            (through.source.clone(), data)
        }
        None => (Source::actor(by.actor()), data),
    }
}

/// The same, of a change to a card, which says who made it (`by`): the
/// key, where somebody made it with a key they were given (`said`) and no
/// behaviour's step did; whoever a step acts for, where one did.
pub(crate) fn told_as(
    by: &Principal,
    through: Option<&Through>,
    said: Option<&str>,
    mut data: Value,
) -> (Source, Value) {
    match (through, said) {
        (None, Some(said)) => {
            data["by"] = json!(said);
            (Source::actor(said), data)
        }
        _ => {
            data["by"] = json!(by.actor());
            told(by, through, data)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item {
    /// `<project>-<number>`.
    pub id: String,
    pub project: String,
    pub number: i64,
    /// What it is: its title, the column it is in and the rest, said
    /// beside the others as they always were.
    #[serde(flatten)]
    pub card: Card,
    /// Order within its column; smaller is higher.
    pub position: f64,
    pub created_by: String,
    pub created: i64,
    pub updated: i64,
    /// When it was last edited, and by whom (`windowed::Record::edited`).
    pub edited: i64,
    pub edited_by: Option<String>,
}

/// A card on a board is read as the card it is: `item.title`, and not
/// `item.card.title`, everywhere a card was read before the two were told
/// apart.
impl std::ops::Deref for Item {
    type Target = Card;

    fn deref(&self) -> &Card {
        &self.card
    }
}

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

pub(crate) fn item(record: Record) -> Item {
    Item {
        card: Card::read(record.data),
        id: record.id,
        project: record.project,
        number: record.number,
        position: record.position,
        created_by: record.created_by,
        created: record.created,
        updated: record.updated,
        edited: record.edited,
        edited_by: record.edited_by,
    }
}

/// What a board's records are made of, for columns `columns`: a card's
/// fields, as the model has them. A behaviour that makes a board writes
/// the same out, and is held to it.
pub fn spec(columns: &[String], store: Store) -> Spec {
    Spec {
        fields: CARD
            .fields
            .iter()
            .map(|has| has.field(if has.name == COLUMN { columns.to_vec() } else { Vec::new() }))
            .collect(),
        // The board. Whoever looks at it saves the other ways of laying
        // the same records out: a table, a calendar and the rest.
        views: vec![View {
            name: BOARD.into(),
            kind: "board".into(),
            by: Some(COLUMN.into()),
            saved: false,
            hides: None,
            group: None,
            done: None,
            only: None,
            shown: Default::default(),
            lanes: None,
            sort: None,
            stamps: None,
        }],
        history: rules(),
        store,
        at: None,
        model: Some(CARD.name.into()),
        takes: None,
        reads: None,
        steers: None,
        fields_kept: Default::default(),
        shown: Default::default(),
        through: None,
        anew: false,
    }
}

/// What is kept of a card's journey across its board, and how it is said.
/// A behaviour that makes a board says the same in its own words.
pub fn rules() -> Vec<Rule> {
    let says = |topic: &str, sentence: &str| Rule {
        topic: topic.into(),
        says: (!sentence.is_empty()).then(|| sentence.to_string()),
    };
    vec![
        says("board.item.created", "{actor} added it to {status}"),
        says(
            "board.item.moved",
            "{actor} moved it from {from} to {to}[, saying: {note}][, giving it more rounds: {given}]",
        ),
        says("board.item.updated", kernel::became::NOW_SAID),
        says("board.item.updated.due", "changed its due date from {was} to {now}"),
        says("board.item.removed", "{actor} took it away"),
        // What is said on the card itself: whatever anyone says, and what
        // an agent asked instead of guessing, which a lane says of its card.
        says("record.commented", "{actor} said: {body}"),
        says("card.asked", "{asker} asked: {question}"),
        // Anything else that is said of a card, in the usual words.
        says("board.item.*", ""),
    ]
}

impl Board {
    pub async fn open(journal: Journal, collections: Collections) -> Result<Board> {
        journal.db().migrate("board", LEGACY).await?;
        let board = Board { journal, collections, settled: Default::default(), gives: Default::default() };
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
            Some(board) => Spec {
                fields: board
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
                    .collect(),
                views: board.views.iter().filter(|view| !view.saved).cloned().collect(),
                history: board.history.clone(),
                store,
                at: None,
                model: board.model.clone(),
                takes: board.takes.clone(),
                reads: None,
                steers: board.steers.clone(),
                fields_kept: Default::default(),
                shown: board.shown.clone(),
                through: None,
                anew: false,
            },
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
    pub(crate) async fn card(&self, id: &str) -> Result<(Collection, Record)> {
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
        Ok(self.collections.trash_saying(&board, &record, vec![removed], by).await?.trash)
    }
}

/// What is said to whoever gave one of a card's own fields among the
/// ones its board declared beyond them.
fn own_among(name: &str, done: &str, how: &str) -> String {
    format!("`{name}` is one of a card's own fields and is not {done} among the others; {how}")
}

/// A board's columns: what the column of a card can be, in order.
fn columns_of(board: &Collection) -> Vec<String> {
    board.field(COLUMN).map(|field| field.of.clone()).unwrap_or_default()
}

fn check_status(columns: &[String], status: &str) -> Result<()> {
    if columns.iter().any(|column| column == status) {
        Ok(())
    } else {
        Err(Error::invalid(format!(
            "`{status}` is not a column of this board; its columns are: {}",
            columns.join(", ")
        )))
    }
}

/// The position below the lowest card of a column, that card's being
/// `highest`: where a card goes that goes to the bottom. Where every
/// card of the column stands above nought, it goes at one.
fn lowest(highest: Option<f64>) -> f64 {
    highest.map_or(0.0, |highest| highest.max(0.0)) + 1.0
}

/// A board's cards column by column and top to bottom, of two at one
/// place the one made first first, as they are handed in that order.
fn in_order(board: &Collection, mut items: Vec<Item>) -> Vec<Item> {
    let columns = columns_of(board);
    let column_of =
        |item: &Item| columns.iter().position(|column| *column == item.status).unwrap_or(usize::MAX);
    items.sort_by(|a, b| column_of(a).cmp(&column_of(b)).then(a.position.total_cmp(&b.position)));
    items
}

/// A card as an action returns it.
pub fn item_value(item: &Item) -> Value {
    serde_json::to_value(item).unwrap_or(Value::Null)
}
