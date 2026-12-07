//! The rows a link of a page is (card 1048): where a page links to an address outside, and the address is a text of a
//! row of a table of the page's project (its own, or that of the nearest page over it that is one's), word for word as the page writes it (as a bookmark keeps it,
//! `kernel::bookmarks`), that row, shown at the top of the drawer the link is read beside, as Notion's side peek shows a
//! database page's properties. Only rows whoever asks may read, of tables they may read: a private table says nothing,
//! as if it held nothing. Asked of each table's rows by what they hold (`studio::Records::holding`), never by reading
//! a table whole. Nothing is kept for it.

use kernel::{Error, Principal, Result};
use serde_json::{Value, json};

use crate::Topics;

/// The most rows answered: one is shown, and more are said to be there.
pub const MOST: usize = 5;

/// The rows of `page`'s project one of whose texts is `url`, as whoever asks may read them: `rows`, each with its
/// `table` and the `field` that holds the address, at most [`MOST`], and `more` where there are others.
pub async fn rows(topics: &Topics, page: &str, url: &str, by: &Principal) -> Result<Value> {
    let url = url.trim();
    let read = topics.page(page, by).await?;
    // Only an address the page says: a person asks of rows only by what a page they read links to.
    let says = ["body", "summary"].iter().filter_map(|field| read.data.get(*field).and_then(Value::as_str));
    if url.is_empty() || !says.into_iter().any(|said| said.contains(url)) {
        return Err(Error::invalid(format!(
            "the page {page} has no link to {url}: a row is found by a link of a page you read"
        )));
    }
    // A page of no project's is the link of no row.
    let Some(project) = topics.project_of(&read).await? else {
        return Ok(json!({ "project": null, "url": url, "rows": [], "more": false }));
    };
    let studio = &topics.studio;
    let tables = studio.collections.list(Some(&project)).await?;
    let mut found = Vec::new();
    for table in &tables {
        let texts: Vec<&str> = table
            .fields
            .iter()
            .filter(|field| field.kind == "text")
            .map(|field| field.name.as_str())
            .collect();
        if texts.is_empty() || table.may_read(by).is_err() {
            continue;
        }
        // A table whoever asks may not read says nothing, as if it held nothing.
        let Ok(rows) = studio.records.holding((&project, &table.name), url, MOST + 1, by).await else {
            continue;
        };
        for row in rows {
            let Some(field) =
                texts.iter().find(|field| row.data.get(**field).and_then(Value::as_str) == Some(url))
            else {
                continue;
            };
            found.push(json!({ "table": table.name, "field": field, "row": row }));
        }
    }
    let more = found.len() > MOST;
    found.truncate(MOST);
    Ok(json!({ "project": project, "url": url, "rows": found, "more": more }))
}
