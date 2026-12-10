//! A project's parts as rows of the topics table (card 905, B3): one row
//! for each part `typed::parts` says a project has, made and taken
//! away by the keeper alone as the parts come and go, each beside its
//! entry in the factory's small state (`pages.parts`), in one write.
//!
//! **No row and no body holds a part's name.** A row says only the kind of
//! part (`home`) and is called by that kind's word; which part it is, by
//! its key, is in `pages.parts`, which no route hands out. A table kept
//! private has no row, since a row of the topics table is read by anyone
//! who reads pages.
//!
//! **Reconciled, both ways, removing before making**, a project at a time:
//! as the daemon starts, every project there is and every project a part's
//! row names; and as what changes a project's parts is said. Sweep and
//! follower are one task, so two reconciles of one project never
//! interleave, and each write checks its key inside itself besides.
//!
//! **Drawn nowhere until the project's tree is** (B45): every reader of
//! pages leaves a part's row out, no page goes under one, none is moved,
//! and no door but the keeper writes or removes one.

use std::collections::{BTreeMap, BTreeSet};

use kernel::topics::{HOME, PARTS, TOPICS};
use kernel::trash::Kind;
use kernel::{Error, Principal, Result, Source};
use serde_json::{Map, Value, json};
use studio::collections::Say;
use studio::{Collection, Record};
use typed::parts::{Part, Table, part_word, parts_of};

use crate::{FACTORY, Topics};

/// What a project's map says: each part's key, the id of its row.
type Entries = BTreeMap<String, String>;

fn map_of(value: Option<Value>) -> Entries {
    value.and_then(|value| serde_json::from_value(value).ok()).unwrap_or_default()
}

/// What a write that finds its part's row made meanwhile is refused with, writing nothing.
const MEANWHILE: &str = "a part's row made meanwhile";

/// The turn the keeper reconciles a project's parts under.
const RECONCILING: &str = "the rows of the projects' parts";

impl Topics {
    /// Makes room for the topics table's own `home` and where a row is put, where somebody added a column of either
    /// name before: as the daemon starts, before anybody is answered and before anything reads a page (card 1246:
    /// left to the sweep, which runs beside what is answered, a page with that column filled in was read as a part's
    /// row, and the table with the column as it was, until the sweep came to it), and again as the table is made.
    pub async fn room_for_parts(&self) -> Result<()> {
        let Ok(table) = self.studio.collections.get(FACTORY, TOPICS).await else { return Ok(()) };
        self.studio.collections.room_for(&table, &[HOME, kernel::topics::UNPLACED]).await?;
        Ok(())
    }

    /// Makes room for the topics table's own columns (`room_for_parts`), then reconciles every project there is and
    /// every one a part's row names: once, as the daemon starts, and as the table is made.
    pub async fn sweep_parts(&self) -> Result<usize> {
        self.room_for_parts().await?;
        let mut projects: BTreeSet<String> =
            self.studio.projects.list().await?.into_iter().map(|project| project.id).collect();
        let Ok(table) = self.studio.collections.get(FACTORY, TOPICS).await else { return Ok(0) };
        for record in self.studio.collections.records(&table).await? {
            if kernel::topics::home_of(&record.data).is_some()
                && let Some(project) = record.data.get("project").and_then(Value::as_str)
            {
                projects.insert(project.to_string());
            }
        }
        let mut changed = 0;
        for project in projects {
            changed += self.reconcile(&project).await?;
        }
        Ok(changed)
    }

    /// Reconciles the rows of `project`'s parts with what it has: a row taken away for each part it has no longer and
    /// each row its map does not name, then one made for each part with none. How many rows were made or taken away.
    pub async fn reconcile(&self, project: &str) -> Result<usize> {
        let Ok(table) = self.studio.collections.get(FACTORY, TOPICS).await else { return Ok(0) };
        let _turn = self.studio.collections.changing(RECONCILING).await;
        let Some((wanted, trashed)) = self.parts_wanted(project).await? else { return Ok(0) };
        let map = map_of(self.journal.kv_get(PARTS, project).await?);
        let rows: Vec<Record> = self
            .studio
            .collections
            .records(&table)
            .await?
            .into_iter()
            .filter(|record| {
                kernel::topics::home_of(&record.data).is_some()
                    && record.data.get("project").and_then(Value::as_str) == Some(project)
            })
            .collect();
        let mut changed = 0;
        // Taken away first: a row its map does not name, or whose part the project has no longer.
        let wanted_keys: BTreeSet<&str> = wanted.iter().map(|part| part.key.as_str()).collect();
        let kept_ids: BTreeMap<&str, &str> =
            map.iter().map(|(key, id)| (id.as_str(), key.as_str())).collect();
        for row in &rows {
            let key = kept_ids.get(row.id.as_str()).copied();
            // A table in the Trash keeps its row while it is there, and is given it back with it.
            if key.is_some_and(|key| wanted_keys.contains(key) || trashed.contains(key)) {
                continue;
            }
            self.take_part_row(&table, project, row, key.map(str::to_string)).await?;
            changed += 1;
        }
        // Then made: a row for each part with no entry, or whose entry names a row that is not there.
        let there: BTreeSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
        for part in &wanted {
            if map.get(&part.key).is_some_and(|id| there.contains(id.as_str())) {
                continue;
            }
            self.make_part_row(&table, project, part).await?;
            changed += 1;
        }
        Ok(changed)
    }

    /// The parts `project` has, and nothing where its rows are to be left as they are: a project that is not there
    /// and is in the Trash keeps its rows, which come back with it. A project that is not there otherwise has none.
    async fn parts_wanted(&self, project: &str) -> Result<Option<(Vec<Part>, BTreeSet<String>)>> {
        if self.studio.projects.get(project).await.is_err() {
            let trashed = projects::trashed::rows(&self.journal, None).await?;
            if trashed.iter().any(|entry| entry.kind == Kind::Project && entry.thing == project) {
                return Ok(None);
            }
            return Ok(Some((Vec::new(), BTreeSet::new())));
        }
        // The tables and the Trash as of one moment: read apart, a table given back between the two reads was in
        // neither, and its row was taken away and made again with another number.
        let (tables, in_trash) = self.studio.collections.tables_and_trashed(project).await?;
        let trashed: BTreeSet<String> = in_trash
            .iter()
            .flat_map(|thing| [format!("table:{thing}"), format!("mockups:{thing}")])
            .collect();
        let tables: Vec<Table> = tables
            .into_iter()
            .map(|one: Collection| Table {
                name: one.name.clone(),
                store: one.store.as_str().to_string(),
                model: one.model.clone(),
                beside: one.shown.beside.clone(),
                private: one.reads.is_some(),
            })
            .collect();
        Ok(Some((parts_of(&tables), trashed)))
    }

    /// Makes the row of `part` of `project`, with its entry, in one write: none where its key has an entry by then.
    async fn make_part_row(&self, table: &Collection, project: &str, part: &Part) -> Result<()> {
        let word =
            part_word(&part.kind).ok_or_else(|| Error::internal(format!("no word for `{}`", part.kind)))?;
        let mut data = Map::new();
        data.insert("title".into(), json!(word));
        data.insert(HOME.into(), json!(part.kind));
        data.insert("project".into(), json!(project));
        data.insert("workspace".into(), Value::Null);
        data.insert(kernel::topics::PARENT.into(), Value::Null);
        // A cell left out reads as a discussion on: a part's row has none.
        data.insert(kernel::topics::DISCUSSION.into(), json!(false));
        let last = self.studio.collections.last_position(table).await?;
        let system = Principal::system();
        let said = |record: &Record| {
            let mut about = studio::Records::about(record);
            // Told by no history: a part's row is drawn nowhere until its project's tree is.
            about[studio::events::HELD] = json!(true);
            vec![Say::new(
                "record.created",
                (Source::actor(system.actor()).taking(table.reads.as_deref()), about),
            )]
        };
        let (project, key) = (project.to_string(), part.key.clone());
        let also: studio::retired::AlsoOf = Box::new(move |id: &str| {
            let id = id.to_string();
            Box::new(move |writing| {
                let mut map = map_of(writing.kept(PARTS, &project)?);
                if map.contains_key(&key) {
                    // Made meanwhile: nothing is written.
                    return Err(rusqlite::Error::InvalidParameterName(MEANWHILE.into()));
                }
                map.insert(key, id);
                writing.keep(PARTS, &project, &json!(map))
            })
        });
        match self
            .studio
            .collections
            .add_numbered(table, data, (last + 1.0, None), &system, said, Some(also))
            .await
        {
            Err(error) if error.message.contains(MEANWHILE) => Ok(()),
            done => done.map(|_| ()),
        }
    }

    /// Takes the row `row` of `project` away for good, with its entry where it has one (`key`), in one write.
    async fn take_part_row(
        &self,
        table: &Collection,
        project: &str,
        row: &Record,
        key: Option<String>,
    ) -> Result<()> {
        let system = Principal::system();
        let mut about = studio::Records::about(row);
        about[studio::events::HELD] = json!(true);
        let said = vec![Say::new(
            "record.removed",
            (Source::actor(system.actor()).taking(table.reads.as_deref()), about),
        )];
        let (project, id) = (project.to_string(), row.id.clone());
        let also: studio::whole::Also = Box::new(move |writing| {
            let mut map = map_of(writing.kept(PARTS, &project)?);
            if let Some(key) = key
                && map.get(&key) == Some(&id)
            {
                map.remove(&key);
            }
            match map.is_empty() {
                true => writing.forget(PARTS, &project),
                false => writing.keep(PARTS, &project, &json!(map)),
            }
        });
        self.studio.collections.remove_also(table, row, said, also).await
    }

    /// Reconciles each project what is said changes the parts of, for as long as the daemon runs, after the sweep
    /// of every one: one task, so that two reconciles of one project never interleave.
    pub async fn follow_parts(self) {
        let mut heard = self.journal.follow_every(
            self.journal.now(),
            "collection.ensured,collection.removed,collection.restored,collection.forgotten,project.created,\
             project.removed,trash.put,trash.restored,trash.gone",
        );
        let _ = self.sweep_parts().await;
        while let Ok(event) = heard.next().await {
            let said = |key: &str| event.data.get(key).and_then(Value::as_str).map(str::to_string);
            // The topics table made is every project's first chance of rows.
            if event.topic == "collection.ensured" && said("project").as_deref() == Some(FACTORY) {
                if said("name").as_deref() == Some(TOPICS) {
                    let _ = self.sweep_parts().await;
                }
                continue;
            }
            let project = match (event.topic.as_str(), said("kind").as_deref()) {
                (_, Some("project")) if event.topic.starts_with("trash.") => said("thing"),
                _ => said("project"),
            };
            if let Some(project) = project.filter(|project| project != FACTORY) {
                let _ = self.reconcile(&project).await;
            }
        }
    }
}
