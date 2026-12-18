//! A table removed by somebody, whole, into the Trash (`Kind::Table`):
//! a table of plain rows, a library or mockups. Given back where it was,
//! and deleted for good from there.
//!
//! What goes into the Trash is the table's own row of the project's
//! tables, kept there whole, every column as it was, in the one write
//! that takes it out and says so (`collection.removed`). Its rows, their
//! histories, what was said and attached on each and its views stay where
//! they are kept, and are read by nothing while it is in the Trash: every
//! door to a row asks its table first, and finds none. So it is given
//! back whole by its row put back, however many rows it has. A library's
//! documents, and the folders mockups or a table kept as files keep, are
//! files of the project that agents work in, and go into the Trash's
//! folder with it, after the write; where they are the whole of the
//! project's folder, they stay as they are.
//!
//! While it is there no table is made under its name
//! (`projects::trashed::not_trashed`): its rows are kept under their ids,
//! which a new one's would be. Deleted for good, its rows and all that is
//! kept of each go in one write with its row of the Trash, with the rows
//! of it that were in the Trash by themselves.
//!
//! Refused, in a sentence that says what to do first, where something
//! keeps the table: the project's board, a table its settings are kept in,
//! one whose rows the program itself reads (a model's), one a pipeline
//! that is on fills, one whose blueprint declares that it writes the rows
//! (`by_hand: false`) and is still running, and one another
//! of the project's tables names, steers or sits beside. Who may remove one
//! is whoever may make one (`projects:write`) and change its rows and its
//! columns; who gives it back is the same.

use journal::Journal;
use kernel::{Error, Principal, Result, Source};
use rusqlite::types::{Value as Cell, ValueRef};
use serde_json::{Map, Value, json};
use studio::board::BOARD;
use studio::projects::trashed::move_whole;
use studio::trash::{self, Kind, Trashed};
use studio::{Collection, Store};
use typed::contract;

use crate::Trash;

/// What changing what a table is takes, beside what changing its rows does: what adding a column takes.
const SHAPES: &str = kernel::added::SCOPE;

fn missing(project: &str, name: &str) -> Error {
    Error::not_found(format!("the project `{project}` has no collection called `{name}`"))
}

impl Trash {
    /// Removes `name` of `project` into the Trash for `by`, or deletes it at once where the factory keeps
    /// nothing deleted. `settings` is each table a project's settings are kept in, with the settings it
    /// holds (`settings::file::KINDS`), which are refused. Gives back what it is in the Trash.
    pub async fn remove_table(
        &self,
        project: &str,
        name: &str,
        settings: &[(&str, &str)],
        by: &Principal,
    ) -> Result<Option<String>> {
        // What making one takes (`collection.ensure`), what changing its rows takes, and what changing its columns does.
        by.require("projects:write")?;
        by.require("records:write")?;
        by.require(SHAPES)?;
        let found = self.collections.find(project, name).await?;
        let table = found.filter(|table| table.open_to(by).is_ok()).ok_or_else(|| missing(project, name))?;
        table.may_change(by)?;
        let folder = table.folder();
        self.kept_by(&table, settings, by).await?;
        // Its rows go with it: one that has a person asked takes what taking it away alone does (decision 0047).
        if table.fields.iter().any(|field| typed::eased::of(&table, field).is_some()) {
            for row in self.collections.records(&table).await? {
                typed::eased::removal(&table, &row.data, by).map_or(Ok(()), Err)?;
            }
        }
        let rows = match table.store {
            Store::Local => self.collections.count(&table).await? as i64,
            _ => 0,
        };
        let journal = self.collections.journal_of(project);
        let mut entry = trash::new_entry(&self.factory, Kind::Table, name, project, by);
        entry.table = Some(name.to_string());
        // Called what people call it: somebody's title for it first, then what is declared.
        let titles = [&table.shown.title_chosen, &table.shown.title].into_iter().flatten();
        entry.called =
            titles.into_iter().find(|title| !title.trim().is_empty()).cloned().unwrap_or(name.into());
        entry.reads = table.reads.clone();
        let source = Source::actor(by.actor()).taking(table.reads.as_deref());
        let data = json!({
            "project": project, "name": name, "store": table.store.as_str(), "trash": entry.id,
            "by": by.actor(), "rows": rows,
        });
        let (row, called, kept) = (entry.clone(), (project.to_string(), name.to_string()), folder.clone());
        let written = journal.write(move |writing| {
            let Some(whole) = whole(writing.transaction(), &called.0, &called.1)? else { return Ok(None) };
            writing.transaction().execute(
                "DELETE FROM collections WHERE project = ?1 AND name = ?2",
                [&called.0, &called.1],
            )?;
            let mut row = row;
            row.kept = json!({ "row": whole, "folder": kept });
            trash::put_in(writing, &row)?;
            writing.say("collection.removed", source, data)?;
            Ok(Some(row))
        });
        let (entry, _) = written.await?;
        let entry = entry.ok_or_else(|| missing(project, name))?;
        // Its documents or folders, which agents work beside: after the write, so that a stop between leaves
        // them where they were, and given back from there.
        if let (Some(folder), Some(trash)) =
            (folder.filter(|folder| !folder.is_empty()), self.projects.trash_folder())
        {
            let from = self.projects.roots(project)?.resolve(&folder)?;
            if from.exists() {
                let to = trash.join(&entry.id);
                std::fs::create_dir_all(&to)?;
                move_whole(&from, &to.join(trash::KEPT))?;
            }
            self.projects.scan(project).await?;
        }
        if self.kept().await.at_once() {
            self.gone(&journal, &entry, &Principal::system(), "asked").await?;
            return Ok(None);
        }
        Ok(Some(entry.id))
    }

    /// Refuses, in a sentence that says what to do first, where something keeps `table`.
    async fn kept_by(&self, table: &Collection, settings: &[(&str, &str)], by: &Principal) -> Result<()> {
        let (project, name, cli) = (&table.project, table.name.as_str(), brand::CLI);
        let refused = |why: String| Err(Error::conflict(why));
        if name == BOARD {
            return refused(format!(
                "`{name}` is the board of `{project}`, which its work is given out from: it goes only with the \
                 project (`{cli} project forget {project}`)"
            ));
        }
        if let Some((_, kind)) = settings.iter().find(|(one, _)| *one == name) {
            return refused(format!(
                "`{name}` holds the `{kind}` settings of `{project}` (`{cli} settings`): they are changed there, \
                 and the table goes only with the project"
            ));
        }
        if let Some(model) = &table.model {
            return refused(format!(
                "the program itself reads the rows of `{name}` as its {model}s: the table goes with what made it, \
                 or with the project"
            ));
        }
        if let Some(pipeline) = self.filled_by(project, name).await? {
            return refused(format!(
                "`{name}` is filled by the pipeline \"{pipeline}\", which is on: pause it (`{cli} pipeline pause \
                 {project} \"{pipeline}\"`) or remove it (`{cli} pipeline remove {project} \"{pipeline}\"`) first"
            ));
        }
        // What declares that it writes the rows itself (`by_hand: false`), and is still at it: one paused by its
        // settings (a pipeline's, paused) writes nothing until it is applied again, and makes the table again then.
        if let (Some(false), Some(owner), Some(engine)) = (table.shown.by_hand, &table.owner, &self.engine) {
            let read = match engine.process(owner).await {
                Ok(keeper) => Ok(Some((keeper.behaviour, keeper.status.is_live()))),
                Err(gone) if gone.kind == kernel::ErrorKind::NotFound => Ok(None),
                Err(unread) => Err(unread),
            };
            let paused = matches!(read, Ok(Some((_, true)))) && engine.is_paused(owner).await;
            if let Some(why) = writer_holds(name, owner, &read, paused) {
                return refused(why);
            }
        }
        for other in self.collections.list(Some(project)).await? {
            if other.name == name {
                continue;
            }
            let names = other.fields.iter().find(|field| field.points_at() == Some(name));
            let how = match names {
                Some(field) => format!("column `{}` names rows of", field.name),
                None if other.steers.as_deref() == Some(name) => "rows steer".into(),
                None if other.shown.beside.as_deref() == Some(name) => "sits beside".into(),
                None => continue,
            };
            return refused(match other.open_to(by) {
                Ok(()) => format!(
                    "the table `{}`'s {how} `{name}`: take that away, or remove `{}`, before `{name}`",
                    other.name, other.name
                ),
                Err(_) => format!(
                    "a table of `{project}` kept private names `{name}`: whoever may read it takes that away first"
                ),
            });
        }
        Ok(())
    }

    /// The pipeline that is on and fills `name` of `project`, by what it is called, where one does.
    async fn filled_by(&self, project: &str, name: &str) -> Result<Option<String>> {
        let found = self.collections.find(project, contract::TABLE).await?;
        let Some(fills) = found.filter(|fills| fills.model.as_deref() == Some(contract::MODEL)) else {
            return Ok(None);
        };
        for row in self.collections.records(&fills).await? {
            let on = row.data.get(contract::ON).and_then(Value::as_bool) != Some(false);
            let text = row.data.get(contract::CONTRACT).and_then(Value::as_str).unwrap_or_default();
            if let (true, Ok(read)) = (on, contract::read(text))
                && kernel::text::slug(&read.fills) == name
            {
                let title = row.data.get("title").and_then(Value::as_str).map(str::to_string);
                return Ok(Some(title.unwrap_or(read.name)));
            }
        }
        Ok(None)
    }

    /// Gives a table back from the Trash where it was: its files first, then its row in the write that takes
    /// it out of the Trash and says so.
    pub(crate) async fn restore_table(
        &self,
        journal: &Journal,
        entry: &Trashed,
        by: &Principal,
    ) -> Result<()> {
        let (project, name) = (&entry.project, &entry.thing);
        let unreadable = || Error::internal(format!("what is kept of `{name}` cannot be read"));
        let whole = entry.kept["row"].as_object().cloned().ok_or_else(unreadable)?;
        let text = |column: &str| whole.get(column).and_then(Value::as_str).map(str::to_string);
        if let Some(takes) = text("takes") {
            by.require(&takes)?;
        }
        let folder = entry.kept["folder"].as_str().map(str::to_string);
        if self.collections.find(project, name).await?.is_some() {
            return Err(Error::conflict(format!(
                "`{project}` has a table called `{name}` again, and it is not given back over it"
            )));
        }
        let held = self.projects.trash_folder().map(|trash| trash.join(&entry.id));
        let kept = held.as_ref().map(|held| held.join(trash::KEPT)).filter(|kept| kept.exists());
        if let (Some(folder), Some(kept)) = (folder.as_deref().filter(|folder| !folder.is_empty()), kept) {
            let to = self.projects.roots(project)?.resolve(folder)?;
            if to.exists() {
                return Err(Error::conflict(format!(
                    "something is at `{folder}` in `{project}` again, where the files of `{name}` were: move it \
                     away, and give `{name}` back then"
                )));
            }
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent)?;
            }
            move_whole(&kept, &to)?;
        }
        let source = Source::actor(by.actor()).taking(entry.reads.as_deref());
        let data = json!({
            "project": project, "name": name, "store": text("store").unwrap_or_default(), "trash": entry.id,
            "by": by.actor(),
        });
        let (out, actor) = (entry.clone(), by.actor());
        let written = journal.write(move |writing| {
            let columns: Vec<&String> = whole.keys().collect();
            let named: Vec<String> =
                columns.iter().map(|column| format!("\"{}\"", column.replace('"', ""))).collect();
            let at: Vec<String> = (1..=columns.len()).map(|at| format!("?{at}")).collect();
            let cells: Vec<Cell> = whole.values().map(cell).collect();
            let put = format!("INSERT INTO collections ({}) VALUES ({})", named.join(", "), at.join(", "));
            writing.transaction().execute(&put, rusqlite::params_from_iter(cells))?;
            trash::take_out(writing, &out, "trash.restored", &actor, json!({}))?;
            writing.say("collection.restored", source, data)
        });
        written.await?;
        if let Some(held) = held {
            let _ = std::fs::remove_dir_all(held);
        }
        // What reading its files takes, where it keeps them, as a table declared says it.
        let table = self.collections.get(project, name).await?;
        self.projects.keep(project, name, table.folder(), table.reads.as_deref());
        if table.folder().is_some_and(|folder| !folder.is_empty()) {
            self.projects.scan(project).await?;
        }
        Ok(())
    }

    /// The rows of a table deleted for good that went into the Trash by themselves, or what was attached to
    /// them: deleted for good with it, since they could be given back only into it.
    pub(crate) async fn trashed_of_table(&self, journal: &Journal, entry: &Trashed) -> Result<()> {
        for one in trash::rows(journal, None).await? {
            let its = matches!(one.kind, Kind::Record | Kind::Attachment)
                && one.project == entry.project
                && one.table.as_deref() == Some(entry.thing.as_str());
            if its {
                Box::pin(self.gone(journal, &one, &Principal::system(), "table")).await?;
            }
        }
        Ok(())
    }
}

/// Every column of the row of `name` of `project` among the tables, by its name: what puts it back as it was,
/// whatever columns a later program gives that row.
pub(crate) fn whole(
    transaction: &rusqlite::Connection,
    project: &str,
    name: &str,
) -> rusqlite::Result<Option<Map<String, Value>>> {
    let mut statement = transaction.prepare("SELECT * FROM collections WHERE project = ?1 AND name = ?2")?;
    let columns: Vec<String> = statement.column_names().map(str::to_string).collect();
    let mut rows = statement.query([project, name])?;
    let Some(row) = rows.next()? else { return Ok(None) };
    let mut whole = Map::new();
    for (at, column) in columns.into_iter().enumerate() {
        let value = match row.get_ref(at)? {
            ValueRef::Null | ValueRef::Blob(_) => Value::Null,
            ValueRef::Integer(number) => json!(number),
            ValueRef::Real(number) => json!(number),
            ValueRef::Text(text) => json!(String::from_utf8_lossy(text)),
        };
        whole.insert(column, value);
    }
    Ok(Some(whole))
}

/// A column's value as it is written back.
fn cell(value: &Value) -> Cell {
    match value {
        Value::Null => Cell::Null,
        Value::Number(number) => match number.as_i64() {
            Some(whole) => Cell::Integer(whole),
            None => Cell::Real(number.as_f64().unwrap_or_default()),
        },
        Value::String(text) => Cell::Text(text.clone()),
        other => Cell::Text(other.to_string()),
    }
}

/// Takes away, in `writing`, every row of `name` of `project` and all that is kept of each (its history, its
/// earlier words, what was asked of it, what automations did to it, what was attached to it) and each time a form of
/// it was sent, for a table deleted for good. Gives back the ids of what was attached, whose files go after the write.
pub(crate) fn forget_rows(
    writing: &mut journal::Writing<'_>,
    project: &str,
    name: &str,
) -> rusqlite::Result<Vec<String>> {
    let transaction = writing.transaction();
    let of = "SELECT id FROM records WHERE project = ?1 AND collection = ?2";
    let attached: Vec<String> = transaction
        .prepare(&format!("SELECT id FROM record_attachments WHERE record IN ({of})"))?
        .query_map([project, name], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let gone = [
        format!("DELETE FROM record_attachments WHERE record IN ({of})"),
        format!("DELETE FROM record_history WHERE record IN ({of})"),
        format!("DELETE FROM record_earlier WHERE record IN ({of})"),
        format!("DELETE FROM automation_acts WHERE project = ?1 AND record IN ({of})"),
        "DELETE FROM asked WHERE project = ?1 AND collection = ?2".to_string(),
        "DELETE FROM form_sent WHERE project = ?1 AND collection = ?2".to_string(),
        "DELETE FROM records WHERE project = ?1 AND collection = ?2".to_string(),
    ];
    for statement in gone {
        transaction.execute(&statement, [project, name])?;
    }
    Ok(attached)
}

/// Why the table `name`, whose rows the process `owner` declares it writes itself (`by_hand: false`), is not removed
/// now, from what was read of that process: what it runs and whether it is alive, nothing where it is gone, or why
/// it could not be read; and whether it is paused with nothing of it at work (`runner::Engine::is_paused`). A read
/// that failed holds it, as one at work does: "could not check" is never "nothing there".
pub fn writer_holds(
    name: &str,
    owner: &str,
    read: &Result<Option<(String, bool)>>,
    paused: bool,
) -> Option<String> {
    let cli = brand::CLI;
    match read {
        Ok(None) | Ok(Some((_, false))) => None,
        Ok(Some(_)) if paused => None,
        Ok(Some((behaviour, true))) => Some(format!(
            "the rows of `{name}` are written by the blueprint `{}` (`{owner}`), which declares it with \
             `by_hand: false` and is running: stop it first (`{cli} stop {owner}`), and then remove the table",
            kernel::worded::bare(behaviour)
        )),
        Err(unread) => Some(format!(
            "the rows of `{name}` are written by `{owner}`, which declares it with `by_hand: false`, and whether it \
             is still at it could not be read ({}): try again, or stop it first (`{cli} stop {owner}`)",
            unread.message
        )),
    }
}
