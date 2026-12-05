//! Records a model's keeper takes away itself, with what else
//! goes with it in the same write (card 905, B3: a project's parts as rows
//! of the topics table, each beside its entry in the small state), and the
//! numbers of records taken away for good, never given again.
//!
//! **A number taken away is never given again.** What is kept under a
//! record's id after it goes (its history, written by a follower after the
//! events, and who looked at it) would otherwise be another record's: so
//! the highest number taken away for good by [`Collections::remove_also`]
//! is kept, in the same write, in the journal's small state (`RETIRED`, by
//! table), and [`Collections::last_number_of`] counts it, as an explicit
//! number at or under it is refused.
//!
//! Neither door asks what a door of `Records` asks (who may change the
//! table, the fields a model keeps for itself, a record its keeper holds):
//! they are the keeper's own, called by nothing a person or a step reaches.

use journal::Writing;
use kernel::{Error, Result};
use serde_json::json;

use crate::collections::{Collection, Collections, Record, Say};
use crate::whole::Also;
use ::typed::Store;

/// Where the highest number taken away for good of each table is kept, by `<project>/<table>`.
pub const RETIRED: &str = "records.retired";

/// What else the write that adds a record does, made once its id is known.
pub type AlsoOf = Box<dyn FnOnce(&str) -> Also + Send>;

/// The key of `collection` in [`RETIRED`].
pub fn key_of(collection: &Collection) -> String {
    format!("{}/{}", collection.project, collection.name)
}

impl Collections {
    /// The highest number of `collection` taken away for good, which is never given again; 0 for none.
    pub async fn retired_of(&self, collection: &Collection) -> Result<i64> {
        if collection.store != Store::Local {
            return Ok(0);
        }
        let kept = self.rows(&collection.project).kv_get(RETIRED, &key_of(collection)).await?;
        Ok(kept.and_then(|value| value.as_i64()).unwrap_or(0))
    }

    /// Takes a record away for good as its model's keeper does, never through the Trash, with `also` done in the same
    /// write: what the keeper keeps beside it goes with it ([`crate::factory::Written::forgotten`]), and its number
    /// is kept as one never given again. Only a table kept in the journal's database can do it.
    pub async fn remove_also(
        &self,
        collection: &Collection,
        record: &Record,
        say: Vec<Say>,
        also: Also,
    ) -> Result<()> {
        if collection.store != Store::Local {
            return Err(Error::invalid(format!(
                "`{}` keeps its records outside the factory's database, where a record and what goes with it cannot \
                 be taken away as one: this is not done for such a table",
                collection.name
            )));
        }
        let say: Vec<Say> = say.into_iter().map(|said| said.carrying(collection, &record.data)).collect();
        let keeper = self.keeper_of(collection);
        let (id, number, key) = (record.id.clone(), record.number, key_of(collection));
        let counting = self.counted.writing(&collection.project, &collection.name);
        let written = self.rows(&collection.project).write(move |writing: &mut Writing<'_>| {
            let gone = writing.transaction().execute("DELETE FROM records WHERE id = ?1", [&id])?;
            let was = writing.kept(RETIRED, &key)?.and_then(|value| value.as_i64()).unwrap_or(0);
            writing.keep(RETIRED, &key, &json!(was.max(number)))?;
            if let Some(keeper) = keeper {
                keeper.forgotten(writing, std::slice::from_ref(&id))?;
            }
            also(writing)?;
            for Say { topic, source, data } in say {
                writing.say(&topic, source, data)?;
            }
            Ok(gone as i64)
        });
        let (gone, _) = written.await?;
        counting.moved(Some(-gone));
        Ok(())
    }
}
