//! A table whose rows were carried into another, into the Trash whole
//! (`Kind::Table`), as a person's table removed is (`tabled`): its row of
//! the project's tables kept there in the one write that takes it out and
//! says so (`collection.removed`), and given back from there as any is.
//! For what carried the rows (a council's tables made one, card 962),
//! which keeps the table and may not stop to be refused for it, and for a
//! table of plain rows alone: never deleted for good here, whatever the
//! factory keeps.

use journal::Journal;
use kernel::{Error, Principal, Result, Source};
use serde_json::json;
use studio::Store;
use studio::collections::Collections;
use studio::trash::{self, Kind};

/// Puts `name` of `project`, a table of plain rows, into the Trash for `by`: the Trash's entry, or nothing where
/// there is no such table.
pub async fn emptied(
    collections: &Collections,
    factory: &Journal,
    project: &str,
    name: &str,
    by: &Principal,
) -> Result<Option<String>> {
    let Some(table) = collections.find(project, name).await? else { return Ok(None) };
    if table.store != Store::Local {
        return Err(Error::invalid(format!("`{name}` keeps its rows elsewhere than the factory's database")));
    }
    let rows = collections.count(&table).await? as i64;
    let journal = collections.journal_of(project);
    let mut entry = trash::new_entry(factory, Kind::Table, name, project, by);
    entry.table = Some(name.to_string());
    let titles = [&table.shown.title_chosen, &table.shown.title].into_iter().flatten();
    entry.called = titles.into_iter().find(|title| !title.trim().is_empty()).cloned().unwrap_or(name.into());
    entry.reads = table.reads.clone();
    let source = Source::actor(by.actor()).taking(table.reads.as_deref());
    let data = json!({
        "project": project, "name": name, "store": table.store.as_str(), "trash": entry.id,
        "by": by.actor(), "rows": rows,
    });
    let called = (project.to_string(), name.to_string());
    let written = journal.write(move |writing| {
        let Some(whole) = crate::tabled::whole(writing.transaction(), &called.0, &called.1)? else {
            return Ok(None);
        };
        writing
            .transaction()
            .execute("DELETE FROM collections WHERE project = ?1 AND name = ?2", [&called.0, &called.1])?;
        let mut row = entry;
        row.kept = json!({ "row": whole, "folder": null });
        trash::put_in(writing, &row)?;
        writing.say("collection.removed", source, data)?;
        Ok(Some(row.id))
    });
    Ok(written.await?.0)
}
