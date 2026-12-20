//! A card added to a board: by a person, with a key they were given, or
//! by a behaviour's step.

use kernel::{Error, Principal, Result};
use serde_json::{Map, Value, json};

use super::{Board, Item, Through, check_status, columns_of, item, lowest, own_among, told_as};
use crate::collections::{Record, Say};
use crate::models::{CARD, Card, set_by_name};

/// A card as it is added.
#[derive(Clone, Debug, Default)]
pub struct New {
    pub title: String,
    pub body: String,
    /// The column it goes to the bottom of; the first, when none is said.
    pub status: Option<String>,
    pub labels: Vec<String>,
    /// What else its board keeps of a card: the fields the board's
    /// behaviour declared beyond a card's own. A board that needs one of
    /// them is given a card no other way.
    pub more: Map<String, Value>,
}

impl Board {
    /// Adds a card at the bottom of `status` (the first column if not given).
    pub async fn add(
        &self,
        project: &str,
        title: &str,
        body: &str,
        status: Option<&str>,
        labels: Vec<String>,
        by: &Principal,
    ) -> Result<Item> {
        let card = New {
            title: title.to_string(),
            body: body.to_string(),
            status: status.map(str::to_string),
            labels,
            more: Map::new(),
        };
        self.add_new(project, card, by).await
    }

    /// The same, with everything that can be said of a card as it is added.
    pub async fn add_new(&self, project: &str, card: New, by: &Principal) -> Result<Item> {
        self.added(project, card, by, None, None).await
    }

    /// The same, saying which behaviour's step it was: the card's history
    /// then says the behaviour added it, and whose work it was added from
    /// where the behaviour knew that, and not whoever applied the
    /// behaviour, whose authority it was added with all the same.
    pub async fn add_through(
        &self,
        project: &str,
        card: New,
        by: &Principal,
        through: &Through,
    ) -> Result<Item> {
        self.added(project, card, by, Some(through), None).await
    }

    /// The same, for a card somebody added with a key they were given:
    /// the event says that key added it (`said`, `key:<id>`), and not the
    /// account the key is of, which may hold more than the key does.
    /// Whatever then asks what whoever added it holds is answered for the
    /// key.
    pub async fn add_said(&self, project: &str, card: New, by: &Principal, said: &str) -> Result<Item> {
        self.added(project, card, by, None, Some(said)).await
    }

    async fn added(
        &self,
        project: &str,
        card: New,
        by: &Principal,
        through: Option<&Through>,
        said: Option<&str>,
    ) -> Result<Item> {
        let New { title, body, status, labels, more } = card;
        let status = status.as_deref();
        by.require("board:write")?;
        let board = self.of(project).await?;
        let title = title.trim();
        if title.is_empty() {
            return Err(Error::invalid("a card needs a title"));
        }
        let columns = columns_of(&board);
        let status = match status {
            Some(status) => {
                check_status(&columns, status)?;
                status.to_string()
            }
            None => columns.first().cloned().unwrap_or_default(),
        };
        // The bottom of its column, asked of the column alone.
        let position = lowest(self.collections.highest_in(&board, &status, None, None).await?);
        if let Some(own) = more.keys().find(|name| CARD.has(name) && !set_by_name(name)) {
            return Err(Error::invalid(own_among(own, "written", "give it by its name")));
        }
        // Its own review policy is given by name as the rest is, and read
        // into the card's own fields.
        let card = Card { title: title.to_string(), body, status, labels, more, ..Card::default() };
        let card = Card::read(card.data());
        let holds = card.data();
        crate::models::values_refused(&board, holds.keys(), &holds)?;
        // Added past a column a row guards only as the row lets it, as a move from before every column is, and with
        // what it requires written.
        let moving = super::guarded::Move {
            card: "A new card",
            from: None,
            to: &card.status,
            closed_as: None,
            holds: &holds,
        };
        let lets = self.guarded(&board, moving, by, (through, said)).await?;
        let created = |record: &Record| {
            let item = item(record.clone());
            let mut data =
                json!({ "id": item.id, "project": item.project, "title": item.title, "status": item.status });
            crate::left::mark(through, &mut data);
            if let Some(past) = super::guarded::let_past(&lets) {
                data["let_past"] = past;
            }
            vec![Say::new("board.item.created", told_as(by, through, said, data))]
        };
        Ok(item(self.collections.add_saying(&board, holds.clone(), position, by, created).await?))
    }
}
