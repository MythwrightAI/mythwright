//! Plain words and figures of a board's cards that need nothing of where
//! the board is kept: what is said of a card's own fields, whether a
//! column is one of the board's, and where a card that goes to the
//! bottom of a column stands; what a card is read as ([`Item`]), what a
//! board's records are made of ([`spec`]), how a card's journey is said
//! ([`rules`]) and a board's cards in order. The studio's board asks them
//! and offers them under the names they had (`studio::board`).

use kernel::worded::Rule;
use kernel::{Error, Result};
use serde::Serialize;
use serde_json::Value;
use windowed::Record;

use crate::models::{CARD, Card};
use crate::{BOARD, Collection, Spec, Store, View};

/// What is said to whoever gave one of a card's own fields among the
/// ones its board declared beyond them.
pub fn own_among(name: &str, done: &str, how: &str) -> String {
    format!("`{name}` is one of a card's own fields and is not {done} among the others; {how}")
}

/// Whether `status` is one of a board's `columns`, or why not.
pub fn check_status(columns: &[String], status: &str) -> Result<()> {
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
pub fn lowest(highest: Option<f64>) -> f64 {
    highest.map_or(0.0, |highest| highest.max(0.0)) + 1.0
}

/// The choice of a card that is the column it is in. A board is its cards
/// by this; what it can be is the board's columns, which the behaviour
/// that makes the board says.
pub const COLUMN: &str = "status";

/// The columns a board has when the behaviour that makes it names none.
pub const DEFAULT_COLUMNS: &[&str] = &["draft", "ready", "doing", "review", "done"];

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
    /// How many of the cards it names are kept from whoever it was read for (`windowed::Record::withheld`).
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub withheld: std::collections::BTreeMap<String, u64>,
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

/// A board's record read as the card it is.
pub fn item(record: Record) -> Item {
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
        withheld: record.withheld,
    }
}

/// What a board's records are made of, for columns `columns`: a card's
/// fields, as the model has them. A behaviour that makes a board writes
/// the same out, and is held to it.
pub fn spec(columns: &[String], store: Store) -> Spec {
    let fields = CARD
        .fields
        .iter()
        .map(|has| has.field(if has.name == COLUMN { columns.to_vec() } else { Vec::new() }))
        .collect();
    // The board. Whoever looks at it saves the other ways of laying
    // the same records out: a table, a calendar and the rest.
    let views =
        vec![View { name: BOARD.into(), kind: "board".into(), by: Some(COLUMN.into()), ..View::default() }];
    let mut spec = Spec::of(fields, views, store);
    (spec.history, spec.model) = (rules(), Some(CARD.name.into()));
    spec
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
        says("board.item.updated.try", "changed where it can be tried from {was} to {now}"),
        says("board.item.removed", "{actor} took it away"),
        // What is said on the card itself: whatever anyone says, and what
        // an agent asked instead of guessing, which a lane says of its card.
        says("record.commented", "{actor} said: {body}"),
        says("card.asked", "{asker} asked: {question}"),
        // Anything else that is said of a card, in the usual words.
        says("board.item.*", ""),
    ]
}

/// A board's columns: what the column of a card can be, in order.
pub fn columns_of(board: &Collection) -> Vec<String> {
    board.field(COLUMN).map(|field| field.of.clone()).unwrap_or_default()
}

/// A board's cards column by column and top to bottom, of two at one
/// place the one made first first, as they are handed in that order.
pub fn in_order(board: &Collection, mut items: Vec<Item>) -> Vec<Item> {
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
