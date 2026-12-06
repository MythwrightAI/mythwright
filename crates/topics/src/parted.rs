//! The doors between a part's row and its part (card 905, B2), and the door that clears a sub-page's `unplaced` mark
//! (B1). A part's row holds no name (B3): which part it is is in `pages.parts`, which no other route hands out, and
//! is handed out here only to whoever may read the part's table. To anyone else, a part gone and an id that is no
//! part's row are the same "nothing there" as a page that is not there.

use kernel::topics::{PARTS, TOPICS, UNPLACED};
use kernel::{Principal, Result, Source};
use serde_json::{Value, json};
use studio::Record;
use studio::collections::Say;

use crate::tree::ARRANGING;
use crate::{FACTORY, Topics};

/// The key a table's part is kept by in `pages.parts`.
fn table_key(name: &str) -> String {
    format!("table:{name}")
}

impl Topics {
    /// Which part the row `id` is the row of: its kind, its project, the word it is called by, and for a table's,
    /// the table, by its name; to whoever may read that table.
    pub async fn part_of(&self, id: &str, by: &Principal) -> Result<Value> {
        let Ok(pages) = self.studio.collections.get(FACTORY, TOPICS).await else {
            return Err(crate::none(id));
        };
        pages.may_read(by).map_err(|_| crate::none(id))?;
        let row = self.studio.collections.record_in(&pages, id).await?.ok_or_else(|| crate::none(id))?;
        let kind = kernel::topics::home_of(&row.data).ok_or_else(|| crate::none(id))?.to_string();
        let project =
            row.data.get("project").and_then(Value::as_str).ok_or_else(|| crate::none(id))?.to_string();
        let map = self.journal.kv_get(PARTS, &project).await?.unwrap_or(Value::Null);
        let key = map
            .as_object()
            .and_then(|map| map.iter().find(|(_, row)| row.as_str() == Some(id)))
            .map(|(key, _)| key.clone())
            .ok_or_else(|| crate::none(id))?;
        let word = typed::parts::part_word(&kind).unwrap_or(kind.as_str()).to_string();
        let mut said = json!({ "page": id, "kind": kind, "project": project, "word": word });
        if let Some(name) = key.strip_prefix("table:") {
            let table = self.studio.collections.get(&project, name).await.map_err(|_| crate::none(id))?;
            table.may_read(by).map_err(|_| crate::none(id))?;
            said["table"] = json!(table.name);
            said["name"] = json!(table.name);
        } else {
            said["name"] = json!(word);
        }
        Ok(said)
    }

    /// Which table the part row `id` is the row of, as its project and name, asked with no reader's leave: for the
    /// forms' page door alone (card 926, F5), which says the table's name only to whoever its form lets in, and is
    /// otherwise the same miss whether or not the row is a table's.
    pub async fn table_of_part(&self, id: &str) -> Option<(String, String)> {
        let pages = self.studio.collections.get(FACTORY, TOPICS).await.ok()?;
        let row = self.studio.collections.record_in(&pages, id).await.ok()??;
        let project = row.data.get("project").and_then(Value::as_str)?.to_string();
        let map = self.journal.kv_get(PARTS, &project).await.ok()??;
        let key = map.as_object()?.iter().find(|(_, row)| row.as_str() == Some(id))?.0.clone();
        Some((project, key.strip_prefix("table:")?.to_string()))
    }

    /// The row of the table `name` of `project`, for a page's table block: to whoever may read the table.
    pub async fn page_of_table(&self, project: &str, name: &str, by: &Principal) -> Result<Value> {
        let missing = || crate::none(&format!("table:{project}/{name}"));
        let table = self.studio.collections.get(project, name).await.map_err(|_| missing())?;
        table.may_read(by).map_err(|_| missing())?;
        let map = self.journal.kv_get(PARTS, project).await?.unwrap_or(Value::Null);
        let id = map.get(table_key(name)).and_then(Value::as_str).ok_or_else(missing)?.to_string();
        let pages = self.studio.collections.get(FACTORY, TOPICS).await.map_err(|_| missing())?;
        self.studio.collections.record_in(&pages, &id).await?.ok_or_else(missing)?;
        Ok(json!({ "page": id, "project": project, "table": name }))
    }

    /// Clears the mark that the page `named` names was taken out of the body of the page it is under (the note's ×):
    /// arranging, which `records:write` stands in for. Said as `topic.unplaced` with `cleared`; nothing where it has
    /// no mark.
    pub async fn clear_unplaced(&self, named: &str, by: &Principal) -> Result<Value> {
        let table = self.arranged_by(by).await?;
        let found = self.find(named, by).await?;
        let _arranging = self.studio.collections.changing(ARRANGING).await;
        let _turn = self.studio.collections.changing_all(&[ARRANGING], std::slice::from_ref(&found.id)).await;
        let Some(mut record) = self.studio.collections.record_in(&table, &found.id).await? else {
            return Err(crate::none(named));
        };
        if record.data.get(UNPLACED).and_then(Value::as_str).is_none_or(str::is_empty) {
            return Ok(crate::shown(&record));
        }
        record.data.insert(UNPLACED.into(), Value::Null);
        let source = Source::actor(by.actor()).taking(table.reads.as_deref());
        let mut said = crate::revised::about(&record.id, &record.data);
        said["parent"] = record.data.get(kernel::topics::PARENT).cloned().unwrap_or(Value::Null);
        said["cleared"] = json!(true);
        said["by"] = json!(by.actor());
        let say = move |_: &[Record]| vec![(0, Say::new("topic.unplaced", (source, said)))];
        let written = self.studio.collections.put_many_saying(&table, vec![record], say).await?;
        Ok(crate::shown(&written[0]))
    }
}
