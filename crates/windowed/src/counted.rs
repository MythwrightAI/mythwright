//! How many records a table kept in a database has, kept by the daemon in memory (`Counted`), and a write of a table
//! under way as it is told of it (`Writing`): a count is kept only where nothing that could move it was under way
//! between asking for it and having it. What counts a table's rows is `studio::counted`, which offers these under the
//! names they had.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

pub type Key = (String, String);

#[derive(Default)]
pub struct Kept {
    pub count: Option<i64>,
    /// Writes of the table begun and not yet ended.
    pub writing: u32,
    /// Moved each time a write begins or ends.
    pub turns: u64,
}

#[derive(Clone, Default)]
pub struct Counted(Arc<Mutex<HashMap<Key, Kept>>>);

impl Counted {
    pub fn with<T>(&self, key: &Key, then: impl FnOnce(&mut Kept) -> T) -> T {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        then(kept.entry(key.clone()).or_default())
    }

    /// A write of `project`'s table `table` that may add a row or take
    /// one away, begun: said to have ended by [`Writing::moved`].
    pub fn writing(&self, project: &str, table: &str) -> Writing {
        let key = (project.to_string(), table.to_string());
        self.with(&key, |kept| {
            kept.writing += 1;
            kept.turns += 1;
        });
        Writing { counted: self.clone(), key, ended: false }
    }

    /// A mark of how far the table's rows have been written: it moves
    /// with each write of them the daemon makes. Nothing while one is
    /// under way, since what is read meanwhile may be of either side of
    /// it. What is worked out of the rows is kept by it (`studio::window`).
    pub fn mark(&self, project: &str, table: &str) -> Option<u64> {
        let key = (project.to_string(), table.to_string());
        self.with(&key, |kept| (kept.writing == 0).then_some(kept.turns))
    }
}

/// A write under way, as [`Counted`] is told of it.
pub struct Writing {
    counted: Counted,
    key: Key,
    ended: bool,
}

impl Writing {
    /// The write ended, and moved the table's count by `by` rows; or, where
    /// it failed, by nothing anybody knows.
    pub fn moved(mut self, by: Option<i64>) {
        self.ended = true;
        self.end(by);
    }

    fn end(&self, by: Option<i64>) {
        self.counted.with(&self.key, |kept| {
            kept.writing -= 1;
            kept.turns += 1;
            kept.count = match (kept.count, by) {
                (Some(count), Some(by)) => Some(count + by),
                _ => None,
            };
        });
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        if !self.ended {
            self.end(None);
        }
    }
}
