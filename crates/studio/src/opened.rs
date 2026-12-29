//! A row found by its id for somebody (card 1849).
//!
//! `Collections::record` finds a row and asks nobody: it is for what the
//! factory does itself. The pages, and the asks of agents, are rows of one
//! table of the factory's own place, which everybody opens, each held to a
//! place of its own (decision 0012, D5); and the layer before the routes
//! (`api::doors`) sees only the ids a path says. So whatever takes an id
//! from somebody in a body, a query or a cell finds its row here, before it
//! asks anything else of it: a row they do not open is found as one that is
//! not there, so that no answer after it can tell the two apart.
//!
//! What is asked is where the row is and what its table is kept private
//! under, and nothing of what is to be done with it: whoever changes a row
//! asks `Collection::may_change` beside this, and whoever hands it out
//! `Collection::may_read`, since somebody may hold the one without the other.

use kernel::{Error, Principal, Result};

use crate::collections::{Collection, Collections, Record};

impl Collections {
    /// One record by its id, with the collection it is in, where `by` opens
    /// it: refused as [`Collections::record`] refuses an id nobody has where
    /// they do not.
    pub async fn record_for(&self, id: &str, by: &Principal) -> Result<(Collection, Record)> {
        let (table, record) = self.record(id).await?;
        match table.opens_row(&record.data, by) {
            true => Ok((table, record)),
            false => Err(Error::not_found(format!("there is no record `{id}`"))),
        }
    }

    /// The same, asked only where the row itself is (decision 0012, D5): one
    /// of a table kept private under a scope they do not hold is still
    /// handed, for a door that says in its own words that it is kept
    /// private, as that of what is attached to a record does.
    pub async fn record_opened(&self, id: &str, by: &Principal) -> Result<(Collection, Record)> {
        let (table, record) = self.record(id).await?;
        match by.opens.row_opened(&table.project, &table.name, &record.data) {
            true => Ok((table, record)),
            false => Err(Error::not_found(format!("there is no record `{id}`"))),
        }
    }

    /// The row `id` of `table`, where it has one and `by` opens it.
    pub async fn row_for(&self, table: &Collection, id: &str, by: &Principal) -> Result<Option<Record>> {
        if !table.owns(id) {
            return Ok(None);
        }
        // A document is known by where its file is, and has no number in its id (`shop-docs:notes`).
        let number = id.rsplit_once('-').and_then(|(_, number)| number.parse::<i64>().ok());
        let found = self.one(table, id, number.unwrap_or(0)).await?;
        Ok(found.filter(|record| table.opens_row(&record.data, by)))
    }

    /// Each of `ids` as [`Collections::row_for`] finds it, in the order asked.
    pub async fn rows_for(
        &self,
        table: &Collection,
        ids: &[String],
        by: &Principal,
    ) -> Result<Vec<Option<Record>>> {
        let mut found = Vec::with_capacity(ids.len());
        for id in ids {
            found.push(self.row_for(table, id, by).await?);
        }
        Ok(found)
    }
}
