//! What a blueprint or a package puts in the index of its own, as a
//! source: each one of a kind of its own (`recipe`, `ticket`, never one
//! of the kinds the factory keeps), of the project it runs for, put in
//! with `search.put` and taken out with `search.drop`, read as the
//! project's files are read (by whoever may read projects).
//!
//! What is put is kept beside the journal that keeps the project's
//! records, as a row of its small durable state (`search.own`), in the
//! write that says it was put (`search.put`): the index is made from it,
//! and is read from it again whenever it is made again, so nothing put
//! is lost to an index rebuilt or another index chosen.

use std::sync::Arc;

use kernel::{Error, Event, Principal, Result, Source as Said};
use serde_json::{Map, Value, json};

use crate::index::{Entry, Gone};
use crate::sources::{Changes, Pending, Source, by, text};
use crate::{Asked, Hit, Kept};

/// Where what is put is kept, in a journal's small durable state.
const NAMESPACE: &str = "search.own";
const HEARS: &[&str] = &["search.put", "search.dropped"];
/// The kinds the factory keeps itself, which nothing put is.
pub const KEPT_KINDS: &[&str] = &[
    "file", "document", "message", "card", "record", "topic", "project", "channel", "person", "agent", "run",
];
/// The longest a kind or an id is.
const LONGEST: usize = 80;

/// What a blueprint puts in.
#[derive(Clone, Debug, Default)]
pub struct Putting {
    pub project: Option<String>,
    pub kind: String,
    pub id: String,
    pub title: String,
    pub body: String,
    /// What the client is handed to open it, beside its id and kind.
    pub link: Map<String, Value>,
    pub fields: Map<String, Value>,
    pub labels: Vec<String>,
}

/// What it is known by: of its project (or the factory's own place), its kind and its id.
pub fn reference(project: Option<&str>, kind: &str, id: &str) -> String {
    format!("own:{}/{kind}/{id}", project.unwrap_or(kernel::place::FACTORY))
}

fn word(name: &str, said: &str) -> Result<()> {
    let fits = !said.is_empty()
        && said.chars().count() <= LONGEST
        && said.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':'));
    if fits {
        Ok(())
    } else {
        Err(Error::invalid(format!(
            "`{name}` is a word of letters, digits, `_`, `-`, `.` and `:`, at most {LONGEST} long; it was given `{said}`"
        )))
    }
}

/// Refuses a kind that is not one of its own.
pub fn own_kind(kind: &str) -> Result<()> {
    word("kind", kind)?;
    if KEPT_KINDS.contains(&kind) {
        return Err(Error::invalid(format!(
            "`{kind}` is a kind the factory keeps itself: what is put in is of a kind of its own, such as `recipe`"
        )));
    }
    Ok(())
}

fn entry(putting: &Putting, by_actor: &str, at: i64) -> Entry {
    let mut link = putting.link.clone();
    link.insert("id".into(), json!(putting.id));
    link.insert("kind".into(), json!(putting.kind));
    Entry {
        reference: reference(putting.project.as_deref(), &putting.kind, &putting.id),
        stamp: at.to_string(),
        kind: putting.kind.clone(),
        project: putting.project.clone(),
        title: putting.title.clone(),
        body: putting.body.clone(),
        link: Value::Object(link),
        by: by(by_actor, ""),
        labels: putting.labels.iter().map(|label| label.to_lowercase()).collect(),
        fields: putting.fields.clone(),
        updated: at,
    }
}

fn read_entry(value: Value) -> Option<Entry> {
    let said = |key: &str| value[key].as_str().unwrap_or_default().to_string();
    let listed = |key: &str| -> Vec<String> {
        value[key]
            .as_array()
            .map(|all| all.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default()
    };
    Some(Entry {
        reference: said("reference"),
        stamp: said("stamp"),
        kind: said("kind"),
        project: value["project"].as_str().map(str::to_string),
        title: said("title"),
        body: said("body"),
        link: value["link"].clone(),
        by: listed("by"),
        labels: listed("labels"),
        fields: value["fields"].as_object().cloned().unwrap_or_default(),
        updated: value["updated"].as_i64().unwrap_or(0),
    })
    .filter(|entry| !entry.reference.is_empty())
}

/// Puts `putting` in, as `by`: kept, and said with `search.put`, in one write.
pub(crate) async fn put(kept: &Kept, putting: Putting, by_actor: &str) -> Result<Entry> {
    own_kind(&putting.kind)?;
    word("id", &putting.id)?;
    let journal = kept.journal.records_of(putting.project.as_deref());
    let entry = entry(&putting, by_actor, journal.now_ms());
    let reference = entry.reference.clone();
    let value = serde_json::to_string(&entry).map_err(|err| Error::internal(err.to_string()))?;
    let put = entry.clone();
    let data =
        json!({ "project": putting.project, "kind": putting.kind, "id": putting.id, "reference": reference });
    let source = Said::actor(by_actor);
    let key = reference.clone();
    journal
        .write(move |writing| {
            writing.transaction().execute(
                "INSERT INTO kv (namespace, key, value) VALUES (?1, ?2, ?3)
                 ON CONFLICT (namespace, key) DO UPDATE SET value = excluded.value",
                rusqlite::params![NAMESPACE, key, value],
            )?;
            writing.say("search.put", source, data)
        })
        .await?;
    Ok(put)
}

/// Takes out what was put of `kind` in `project`: the one `id` names, or
/// every one where none. Gives how many went.
pub(crate) async fn drop(
    kept: &Kept,
    project: Option<&str>,
    kind: &str,
    id: Option<&str>,
    by_actor: &str,
) -> Result<usize> {
    own_kind(kind)?;
    if let Some(id) = id {
        word("id", id)?;
    }
    let journal = kept.journal.records_of(project);
    let under = reference(project, kind, id.unwrap_or_default());
    let whole = id.is_some();
    let data = json!({ "project": project, "kind": kind, "id": id.unwrap_or_default(), "reference": under });
    let source = Said::actor(by_actor);
    let (went, _) = journal
        .write(move |writing| {
            let went = if whole {
                writing.transaction().execute(
                    "DELETE FROM kv WHERE namespace = ?1 AND key = ?2",
                    rusqlite::params![NAMESPACE, under],
                )?
            } else {
                writing.transaction().execute(
                    "DELETE FROM kv WHERE namespace = ?1 AND key >= ?2 AND key < ?2 || char(1114111)",
                    rusqlite::params![NAMESPACE, under],
                )?
            };
            if went > 0 {
                let mut data = data;
                data["went"] = json!(went);
                writing.say("search.dropped", source, data)?;
            }
            Ok(went)
        })
        .await?;
    Ok(went)
}

pub(crate) struct Own {
    pub(crate) kept: Arc<Kept>,
}

impl Source for Own {
    fn name(&self) -> &'static str {
        "own"
    }

    fn holds(&self, kind: &str) -> bool {
        !KEPT_KINDS.contains(&kind)
    }

    fn prefix(&self) -> &'static str {
        "own:"
    }

    fn hears(&self) -> &'static [&'static str] {
        HEARS
    }

    fn everything(&self) -> Asked<'_, Vec<Pending>> {
        Box::pin(async move {
            let mut all = Vec::new();
            for journal in self.kept.journal.every_records() {
                for (_, value) in journal.kv_list(NAMESPACE).await? {
                    all.extend(read_entry(value).map(Pending::ready));
                }
            }
            Ok(all)
        })
    }

    fn heard<'a>(&'a self, event: &'a Event) -> Asked<'a, Changes> {
        Box::pin(async move {
            let reference = text(event, "reference");
            let project = event.data["project"].as_str();
            Ok(match event.topic.as_str() {
                "search.put" => {
                    let journal = self.kept.journal.records_of(project);
                    match journal.kv_get(NAMESPACE, &reference).await?.and_then(read_entry) {
                        Some(entry) => Changes::put(vec![Pending::ready(entry)]),
                        None => Changes::default(),
                    }
                }
                "search.dropped" if text(event, "id").is_empty() => {
                    Changes::gone(vec![Gone::Under(reference)])
                }
                "search.dropped" => Changes::gone(vec![Gone::One(reference)]),
                _ => Changes::default(),
            })
        })
    }

    fn readable<'a>(&'a self, who: &'a Principal, hits: &'a [Hit]) -> Asked<'a, Vec<bool>> {
        Box::pin(async move { Ok(vec![who.can("projects:read"); hits.len()]) })
    }
}
