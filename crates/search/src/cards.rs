//! The cards of every board as a source: found by their title and what
//! they say, with their column, labels, who has each and who made it to
//! hold a search to. Read by whoever may read boards.

use std::sync::Arc;

use kernel::{Event, Principal};
use serde_json::json;

use crate::index::{Entry, Gone};
use crate::sources::{Changes, Pending, Source, by, text};
use crate::{Asked, Card, Hit, Kept};

const HEARS: &[&str] = &["board.item.*"];

pub(crate) fn entry(card: &Card) -> Entry {
    let labels: Vec<String> = card.labels.iter().map(|label| label.to_lowercase()).collect();
    Entry {
        reference: format!("item:{}", card.id),
        stamp: card.updated.to_string(),
        kind: "card".into(),
        project: Some(card.project.clone()),
        title: format!("{} · {}", card.title, card.status),
        body: card.body.clone(),
        link: json!({ "id": card.id }),
        by: by(&card.created_by, ""),
        fields: crate::fts::fields([
            ("status".into(), json!(card.status)),
            ("assignee".into(), json!(card.assignee)),
            ("due".into(), json!(card.due)),
            ("id".into(), json!(card.id)),
        ]),
        labels,
        updated: card.updated,
    }
}

pub(crate) struct Cards {
    pub(crate) kept: Arc<Kept>,
}

impl Source for Cards {
    fn name(&self) -> &'static str {
        "cards"
    }

    fn holds(&self, kind: &str) -> bool {
        kind == "card"
    }

    fn prefix(&self) -> &'static str {
        "item:"
    }

    fn hears(&self) -> &'static [&'static str] {
        HEARS
    }

    fn everything(&self) -> Asked<'_, Vec<Pending>> {
        Box::pin(async move {
            Ok(self.kept.studio.cards().await?.iter().map(|card| Pending::ready(entry(card))).collect())
        })
    }

    fn heard<'a>(&'a self, event: &'a Event) -> Asked<'a, Changes> {
        Box::pin(async move {
            let id = text(event, "id");
            if event.topic == "board.item.removed" {
                return Ok(Changes::gone(vec![Gone::One(format!("item:{id}"))]));
            }
            Ok(match self.kept.studio.card(&id).await {
                Ok(card) => Changes::put(vec![Pending::ready(entry(&card))]),
                Err(_) => Changes::default(),
            })
        })
    }

    fn readable<'a>(&'a self, who: &'a Principal, hits: &'a [Hit]) -> Asked<'a, Vec<bool>> {
        Box::pin(async move { Ok(vec![who.can("board:read"); hits.len()]) })
    }
}
