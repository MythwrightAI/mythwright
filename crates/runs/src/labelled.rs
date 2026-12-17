//! What a person added to the labels of a process, and took from them,
//! kept on its row (`labelled`, `conductor 27`) beside what its blueprint
//! labels its processes (`behaviour::Meta::labels`): written in one write
//! with what is said of it.

use kernel::Result;
use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::store::Store;
use crate::together::{Say, said};

/// What a person added to a process's labels, and took from them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Labelled {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
}

impl Labelled {
    /// Whether a person said nothing of its labels.
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty()
    }

    /// Its labels: what its blueprint says (`labels`), with what was added
    /// and without what was taken; each once, in the order they came.
    pub fn of(&self, labels: &[String]) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        for one in labels.iter().chain(&self.added) {
            if !self.removed.contains(one) && !all.contains(one) {
                all.push(one.clone());
            }
        }
        all
    }

    /// What it comes to with `add` added and `remove` taken: a label taken
    /// that was added is no longer added, and one added that was taken is
    /// no longer taken.
    pub fn with(&self, add: &[String], remove: &[String]) -> Labelled {
        let mut now = self.clone();
        for one in add {
            now.removed.retain(|taken| taken != one);
            if !now.added.contains(one) {
                now.added.push(one.clone());
            }
        }
        for one in remove {
            now.added.retain(|added| added != one);
            if !now.removed.contains(one) {
                now.removed.push(one.clone());
            }
        }
        now
    }
}

impl Store {
    /// Writes what a person added to the labels of `id` and took from
    /// them, saying `says` in the same write: whether it wrote.
    pub async fn label(&self, id: &str, labelled: &Labelled, says: Vec<Say>) -> Result<bool> {
        let id = id.to_string();
        let kept = (!labelled.is_empty()).then(|| serde_json::to_string(labelled).unwrap_or_default());
        let wrote = self.journal.write(move |writing| {
            let written = writing
                .transaction()
                .execute("UPDATE instances SET labelled = ?2 WHERE id = ?1", params![id, kept])?;
            if written == 1 {
                said(writing, &says)?;
            }
            Ok(written == 1)
        });
        Ok(wrote.await?.0)
    }
}
