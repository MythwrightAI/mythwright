//! A row's page written in place and together (card 1114, decision 0022): as Notion's database rows are pages, the
//! page every row of a table the journal keeps has under its properties (`typed::paged`) is written as a page of a
//! wiki's body is, through the same doors (`PATCH /api/pages/{id}` and its live room), by the row's id.
//!
//! It is the row's field: a save is a change of the row (`Records::checked` and `write`, so its history, its earlier
//! text, the Trash and whoever may write the row and what keeps its table hold as for any field of it). What a page
//! keeps of its own beyond that (a revision a sitting, sub-pages, visuals) a row's page does not have: its history is
//! the row's. What was changed elsewhere meanwhile is put together with a save a line at a time, as a page's is.

use kernel::{Error, Principal, Result, Source};
use serde_json::{Map, Value, json};
use studio::records::Checking;
use studio::{Collection, Record};
use typed::paged::PAGE;

use crate::{FACTORY, Topics, live};

impl Topics {
    /// The row `named` is and its table, where it is a row of a table whose rows have a page of their own, as `by`
    /// may read it; nothing where it is a page of a wiki, a library's document, or no row at all. A row of a table
    /// that keeps its rows outside the factory is refused, saying so.
    pub(crate) async fn row_paged(
        &self,
        named: &str,
        by: &Principal,
    ) -> Result<Option<(Collection, Record)>> {
        if named.starts_with(&format!("{FACTORY}-{}-", kernel::topics::TOPICS)) {
            return Ok(None);
        }
        let Ok((table, _)) = self.studio.collections.record(named).await else { return Ok(None) };
        if table.page_field().is_none() {
            return match typed::paged::refused(&table) {
                Some(refused) => Err(Error::invalid(refused)),
                None => Ok(None),
            };
        }
        let record = self.studio.records.get(named, by).await?;
        Ok(Some((table, record)))
    }

    /// Saves a row's page as it is written (`fields` its `page` alone, `base` what the page began from), put
    /// together with what was written elsewhere meanwhile; where both changed the same lines differently nothing is
    /// written, and the page is handed back as a page's documents are (`conflicts`).
    pub(crate) async fn save_row(
        &self,
        rooms: &live::Rooms,
        found: &Record,
        mut fields: Map<String, Value>,
        base: &Map<String, Value>,
        sitting: Option<String>,
        by: &Principal,
    ) -> Result<(Record, Map<String, Value>)> {
        by.require("records:write")?;
        if let Some(other) = fields.keys().find(|name| *name != PAGE) {
            return Err(Error::invalid(format!(
                "a row's page is saved here as its `{PAGE}`, and `{other}` is another field of the row: change it \
                 as any row's (`PATCH /api/records/{}`)",
                found.id
            )));
        }
        let _turn = self.studio.collections.changing(&found.id).await;
        let (_, now) = self.studio.collections.record(&found.id).await?;
        let sent = fields.clone();
        let mut conflicts = Map::new();
        if let (Some(Value::String(mine)), Some(Value::String(began))) = (fields.get(PAGE), base.get(PAGE)) {
            let there = now.data.get(PAGE).and_then(Value::as_str).unwrap_or_default();
            let own = sitting.as_deref().is_some_and(|sitting| rooms.own(&found.id, PAGE, sitting, there));
            if there != began && there != mine && !own {
                let merged = kernel::merged::merge_both(began, mine, there);
                if merged.conflicts > 0 {
                    let places = kernel::merged::places(began, mine, there);
                    conflicts.insert(PAGE.into(), json!({ "there": there, "places": places }));
                    return Ok((now, conflicts));
                }
                fields.insert(PAGE.into(), json!(merged.text));
            }
        }
        let unmerged = fields.get(PAGE).is_some() && fields.get(PAGE) == sent.get(PAGE);
        let record = match self.studio.records.checked(&found.id, fields, by).await? {
            Checking::Same(record) => record,
            Checking::Change(checked) => self.studio.records.write(*checked, by, None).await?,
        };
        let kept = record.data.get(PAGE).and_then(Value::as_str).unwrap_or_default();
        rooms.wrote(&found.id, PAGE, sitting.as_deref().filter(|_| unmerged), kept);
        Ok((record, conflicts))
    }

    /// Joins a row's page open to be written by several at once: as a page's document is joined.
    pub(crate) fn join_row(&self, rooms: &live::Rooms, record: &Record, field: &str) -> Result<Value> {
        paged_field(field)?;
        let saved = record.data.get(PAGE).and_then(Value::as_str).unwrap_or_default();
        let joined = rooms.join(&record.id, PAGE, saved);
        Ok(json!({
            "page": record.id, "field": PAGE, "room": joined.room, "base": joined.base, "based": joined.based, "doc": joined.doc,
            "version": joined.version, "steps": joined.steps.iter().map(crate::stepped).collect::<Vec<_>>(),
            "here": rooms.present(&record.id, self.journal.now_ms()),
        }))
    }

    /// Steps of a row's page, as a page's are sent: refused to whoever may not write the row, and of a table whose
    /// rows only what keeps it writes.
    pub(crate) async fn send_row(
        &self,
        rooms: &live::Rooms,
        (table, record): (&Collection, &Record),
        (field, room, client, version): (&str, &str, &str, u64),
        steps: Vec<Value>,
        by: &Principal,
    ) -> Result<Value> {
        by.require("records:write")?;
        paged_field(field)?;
        writes_row(table, by)?;
        match rooms.send(&record.id, PAGE, (room, client), version, steps) {
            Ok((now, taken)) => {
                let mut said = about_row(table, record);
                said["field"] = json!(PAGE);
                said["from"] = json!(version);
                said["version"] = json!(now);
                said["steps"] = json!(taken.iter().map(|one| one.step.clone()).collect::<Vec<_>>());
                said["client"] = json!(client);
                said["room"] = json!(room);
                said["by"] = json!(by.actor());
                let source = Source::actor(by.actor()).taking(table.reads.as_deref());
                self.journal.pass_on("topic.live.steps", source, said).await?;
                Ok(json!({ "taken": true, "version": now }))
            }
            Err(live::Refused::Behind { steps, version }) => Ok(json!({
                "taken": false, "version": version, "steps": steps.iter().map(crate::stepped).collect::<Vec<_>>(),
            })),
            Err(live::Refused::Unknown) => Ok(json!({ "taken": false, "rejoin": true })),
            Err(live::Refused::Full) => Ok(json!({ "taken": false, "save": true })),
        }
    }

    /// Where somebody is in a row's page, or that they went, as on a page.
    pub(crate) async fn here_row(
        &self,
        rooms: &live::Rooms,
        (table, record): (&Collection, &Record),
        client: &str,
        here: Option<live::Said>,
        by: &Principal,
    ) -> Result<Value> {
        let mut said = about_row(table, record);
        match here {
            Some((field, anchor, head, version)) => {
                if let Some(field) = field.as_deref() {
                    paged_field(field)?;
                }
                let now = live::Here {
                    client: client.to_string(),
                    actor: by.actor(),
                    name: by.name.clone(),
                    field: field.map(|_| PAGE.to_string()),
                    anchor,
                    head,
                    version,
                    at: self.journal.now_ms(),
                    agent: by.kind == kernel::PrincipalKind::Agent,
                    writes: by.can("records:write") && writes_row(table, by).is_ok(),
                    canvas: None,
                };
                for (key, value) in rooms.here(&record.id, now).as_object().into_iter().flatten() {
                    said[key] = value.clone();
                }
                said["gone"] = json!(false);
            }
            None => {
                rooms.gone(&record.id, client);
                said["client"] = json!(client);
                said["by"] = json!(by.actor());
                said["gone"] = json!(true);
            }
        }
        let source = Source::actor(by.actor()).taking(table.reads.as_deref());
        self.journal.pass_on("topic.live.here", source, said).await?;
        Ok(json!({ "here": rooms.present(&record.id, self.journal.now_ms()) }))
    }
}

/// Whether `by` may write a row of `table`'s page: as any field of it, and not where what keeps the table alone
/// writes its rows.
fn writes_row(table: &Collection, by: &Principal) -> Result<()> {
    table.may_change(by)?;
    if !table.shown.written_by_hand() {
        return Err(typed::kept::refused(table, None, None, "written in"));
    }
    Ok(())
}

/// What every event of a row's page says of it: the row, what it is called, its project and table.
fn about_row(table: &Collection, record: &Record) -> Value {
    json!({
        "record": record.id, "title": typed::changed::known_by(table, record),
        "project": table.project, "table": table.name,
    })
}

fn paged_field(field: &str) -> Result<()> {
    if field == PAGE {
        return Ok(());
    }
    Err(Error::invalid(format!("a row's page is written together as its `{PAGE}`, not `{field}`")))
}
