//! FTS5 over a connection of its own, held by whoever asks: the engine as
//! it is driven with no factory, in a test or a measuring run, entries put
//! in and queries asked on the caller's thread.
//!
//! It asks the same functions of a connection ([`crate::fts`]) that the
//! factory's search runs on its database's thread, on tables made by the
//! same steps ([`crate::fts::SCHEMA`]), so what it finds is what the
//! factory's index finds of the same entries. What it does not do is the
//! factory's: write a few entries at a time so that a search never waits
//! long behind them, and keep which steps a database has run (a database
//! it is given is new, or one it made).

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::Asked;
use crate::fts::{self, NAME};
use crate::index::{Asking, Entry, Found, Gone, Index};

pub struct Held {
    connection: Mutex<Connection>,
}

/// A failure of the database, as the interface says one.
fn failed(err: rusqlite::Error) -> kernel::Error {
    kernel::Error::internal(format!("the search's database failed: {err}"))
}

impl Held {
    /// The index in a database in memory, its tables made.
    pub fn memory() -> kernel::Result<Arc<Held>> {
        Held::made(Connection::open_in_memory().map_err(failed)?)
    }

    /// The index in a new database file at `path`, its tables made.
    pub fn file(path: &Path) -> kernel::Result<Arc<Held>> {
        Held::made(Connection::open(path).map_err(failed)?)
    }

    /// The index over `connection`, a new database: every step of the
    /// search's tables run on it, in order, in one transaction.
    pub fn made(mut connection: Connection) -> kernel::Result<Arc<Held>> {
        let transaction = connection.transaction().map_err(failed)?;
        for step in fts::SCHEMA {
            transaction.execute_batch(step).map_err(failed)?;
        }
        transaction.commit().map_err(failed)?;
        Ok(Arc::new(Held { connection: Mutex::new(connection) }))
    }

    /// Does `work` with the connection, answered at once: nothing here waits.
    fn with<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Connection) -> rusqlite::Result<T>,
    ) -> Asked<'_, T> {
        let done = work(&mut self.connection.lock().expect("search connection")).map_err(failed);
        Box::pin(std::future::ready(done))
    }
}

impl Index for Held {
    fn name(&self) -> &'static str {
        NAME
    }

    fn put(&self, entries: Vec<Entry>) -> Asked<'_, ()> {
        self.with(move |connection| fts::put(connection, &entries))
    }

    fn take_out(&self, gone: Vec<Gone>) -> Asked<'_, ()> {
        self.with(move |connection| fts::take_out(connection, gone))
    }

    fn find(&self, asking: Asking) -> Asked<'_, Vec<Found>> {
        self.with(move |connection| fts::find(connection, &asking))
    }

    fn stamps(&self) -> Asked<'_, HashMap<String, String>> {
        self.with(|connection| fts::stamps(connection))
    }

    fn count(&self) -> Asked<'_, usize> {
        self.with(|connection| fts::count(connection))
    }

    fn words_from(&self, first: char, most: usize) -> Asked<'_, Vec<(String, u64)>> {
        self.with(move |connection| fts::words_from(connection, first, most))
    }

    fn analyse(&self, analysis: Vec<String>) -> Asked<'_, ()> {
        self.with(move |connection| fts::analyse(connection, &analysis))
    }

    fn clear(&self) -> Asked<'_, ()> {
        self.with(|connection| fts::clear(connection))
    }
}
