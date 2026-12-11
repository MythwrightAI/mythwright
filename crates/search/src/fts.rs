//! The index that ships, SQLite's FTS5, on the search's own database and
//! its thread: what it keeps and how it is asked are the engine's
//! ([`sifted::fts`], offered here under the names they always had); what
//! is the factory's is the thread each is asked on, each write a whole of
//! the transaction it holds open (`journal::whole`), the steps kept with
//! the database's others, and writing a few entries at a time.

use std::collections::HashMap;
use std::sync::Arc;

use journal::{Db, whole};
use rusqlite::Connection;
pub use sifted::fts::*;

use crate::Asked;
use crate::index::{Asking, Entry, Found, Gone, Index, Unread};

/// Entries written in one transaction: few, so the index's thread is
/// never busy for long and a search never waits behind a big batch.
const BATCH: usize = 25;

pub struct Fts {
    db: Db,
}

/// `work` as one whole of what the thread holds open.
fn one_whole(
    connection: &mut Connection,
    work: impl FnOnce(&Connection) -> rusqlite::Result<()>,
) -> rusqlite::Result<()> {
    let transaction = whole(connection)?;
    work(&transaction)?;
    transaction.commit()
}

impl Fts {
    /// The index over the search's own database, its tables made or
    /// brought up to date.
    pub async fn open(db: Db) -> kernel::Result<Arc<dyn Index>> {
        db.migrate("search", SCHEMA).await?;
        Ok(Arc::new(Fts { db }))
    }
}

impl Index for Fts {
    fn name(&self) -> &'static str {
        NAME
    }

    fn put(&self, entries: Vec<Entry>) -> Asked<'_, ()> {
        Box::pin(async move {
            for batch in entries.chunks(BATCH) {
                let batch = batch.to_vec();
                self.db.call(move |connection| one_whole(connection, |within| put(within, &batch))).await?;
                tokio::task::yield_now().await;
            }
            Ok(())
        })
    }

    fn take_out(&self, gone: Vec<Gone>) -> Asked<'_, ()> {
        Box::pin(async move {
            if gone.is_empty() {
                return Ok(());
            }
            self.db.call(move |connection| one_whole(connection, |within| take_out(within, gone))).await
        })
    }

    fn find(&self, asking: Asking) -> Asked<'_, Vec<Found>> {
        Box::pin(self.db.call(move |connection| find(connection, &asking)))
    }

    fn rank(&self, asking: Asking) -> Asked<'_, Vec<Unread>> {
        Box::pin(self.db.call(move |connection| rank(connection, &asking)))
    }

    fn read(&self, asking: Asking, unread: Vec<Unread>) -> Asked<'_, Vec<Found>> {
        Box::pin(self.db.call(move |connection| read(connection, &asking, unread)))
    }

    fn stamps(&self) -> Asked<'_, HashMap<String, String>> {
        Box::pin(self.db.call(|connection| stamps(connection)))
    }

    fn count(&self) -> Asked<'_, usize> {
        Box::pin(self.db.call(|connection| count(connection)))
    }

    fn words_from(&self, first: char, most: usize) -> Asked<'_, Vec<(String, u64)>> {
        Box::pin(self.db.call(move |connection| words_from(connection, first, most)))
    }

    fn analyse(&self, analysis: Vec<String>) -> Asked<'_, ()> {
        Box::pin(self.db.call(move |connection| one_whole(connection, |within| analyse(within, &analysis))))
    }

    fn clear(&self) -> Asked<'_, ()> {
        Box::pin(self.db.call(|connection| clear(connection)))
    }
}
