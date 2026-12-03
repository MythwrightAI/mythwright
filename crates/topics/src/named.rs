//! What names a row (card 851): the rows of its project's tables whose
//! relation names it, as `GET /api/records/{id}/named` answers. Without a
//! table and a column, each relation turned on to show on the row's table
//! (`shown_on`, `studio::chosen::shown_on`), with the rows that name it, of
//! the tables whoever asks may read: a week says its days. With them, that
//! one relation, turned on or not: what a page's Linked entries block shows.
//! Nothing is kept for it: it is read from the rows as they are, so it is in
//! step with them as they change.

use kernel::{Error, Principal, Result};
use serde_json::{Value, json};
use studio::Studio;

/// What names the record `id`: of the relation `table`'s `field`, or of each shown on its table where neither is said.
pub async fn of(
    studio: &Studio,
    id: &str,
    table: Option<&String>,
    field: Option<&String>,
    by: &Principal,
) -> Result<Value> {
    let record = studio.records.get(id, by).await?;
    let tables = studio.collections.list(Some(&record.project)).await?;
    let relations = match (table, field) {
        (Some(table), Some(field)) => {
            let one = tables.iter().find(|one| one.name == *table).ok_or_else(|| {
                Error::not_found(format!("`{}` has no table called `{table}`", record.project))
            })?;
            let named =
                one.field(field).filter(|named| named.points_at() == Some(record.collection.as_str()));
            let named = named.ok_or_else(|| {
                Error::invalid(format!(
                    "`{field}` of `{table}` does not name rows of `{}`: name a column of `{table}` that is a \
                     relation to it",
                    record.collection
                ))
            })?;
            vec![(one, named)]
        }
        (None, None) => studio::chosen::shown_on(&tables, &record.collection),
        _ => {
            return Err(Error::invalid(
                "`table` and `field` are said together: the table, and its column that names the row",
            ));
        }
    };
    let mut said = Vec::new();
    for (one, named) in relations {
        let rows = studio.records.naming(&record.project, &one.name, &named.name, id, by).await;
        // Of those shown on the row, a table whoever asks may not read says nothing, as if it named nothing.
        let rows = match rows {
            Ok(rows) => rows,
            Err(_) if table.is_none() => continue,
            Err(refused) => return Err(refused),
        };
        said.push(json!({ "table": one.name, "field": named.name, "rows": rows }));
    }
    Ok(json!({ "record": id, "named": said }))
}
