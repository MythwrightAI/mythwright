//! A project's councils kept in one pair of tables (card 962): the sessions of every council of the project in one
//! table, Review councils, and their seats' answers in another, each row saying its council (`council`), with a view
//! of each table for each council (`@<council>`, shared). `council.carried`, decided by `std/council` (version 3), saves
//! a council's views where it has none, and carries what a council kept in tables of its own before (`<channel>-
//! <council>-sessions` and `-seats`) into the one pair, once: the sessions first, in one write, each given its next
//! number there and its council; then the seats, in one write, each naming its session by its new id. Each row
//! carried is said as made where it is now (`record.created`, with `carried`, the id it had) and as taken away where
//! it was (`record.removed`, with `carried`, the id it has now), in the write that moves it. The emptied tables go to
//! the Trash, the seats' first (they name the sessions'), from where they are given back as any table is, empty.
//!
//! What the old rows' histories and what was said on them is kept under the ids they had: it is not carried.
//!
//! Not while a session of the council is under way: it writes to the tables it was begun with, by the ids it was
//! given. Asked so, it carries nothing and says so (`carried: false`), and the council asks again as it is next
//! asked or the daemon next starts.

use std::collections::BTreeMap;

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{Error, Fields, Principal, Source};
use runner::{ActionCx, ActionResult, InstanceFilter, Registry};
use serde_json::{Map, Value, json};
use studio::{Collection, Record};

use crate::Agents;
use crate::actions::text;

/// The field of each row that says which council it is of.
pub const COUNCIL: &str = "council";
/// What a session of a council runs.
const SESSION: &str = "std/council-session";

/// Adds `council.carried` to what a behaviour can do.
pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    let spec = ActionSpec::new(
        "council.carried",
        "Give a council its views of its project's tables of councils' sessions and seats, and carry what it kept in \
         tables of its own before into them, once, the emptied tables into the Trash.",
    )
    .required("project", T::String, "the project the tables are of")
    .required("council", T::String, "what the council is called")
    .required("sessions", T::String, "the project's table of every council's sessions")
    .required("seats", T::String, "the project's table of every council's seats' answers")
    .arg("from_sessions", T::String, "the table of its own its sessions were kept in before, where it had one")
    .arg("from_seats", T::String, "the table of its own its seats' answers were kept in before, where it had one")
    .output("carried", "whether what it kept before is carried by now (false while one of its sessions is under way)")
    .output("sessions", "how many sessions were carried")
    .output("seats", "how many seats' answers were carried")
    .output("trash", "the Trash's entries of the emptied tables")
    .capability("projects:write")
    .idempotent();
    crate::actions::add(registry, agents, spec, |agents, cx, args| async move {
        carried(&agents, &cx, &args).await
    });
}

async fn carried(agents: &Agents, cx: &ActionCx, args: &Fields) -> ActionResult {
    let need = |key: &str| {
        text(args, key)
            .filter(|said| !said.is_empty())
            .ok_or_else(|| Error::invalid(format!("`{key}` is needed")))
    };
    let (project, council) = (need("project")?, need("council")?);
    let (sessions, seats) = (need("sessions")?, need("seats")?);
    let collections = &agents.inner.studio.collections;
    let by = cx.principal();
    for table in [&sessions, &seats] {
        viewed(agents, &project, table, &council, by).await?;
    }
    let from = |key: &str| text(args, key).filter(|said| !said.is_empty());
    let (Some(from_sessions), from_seats) = (from("from_sessions"), from("from_seats")) else {
        return Ok(json!({ "carried": true, "sessions": 0, "seats": 0, "trash": [] }));
    };
    let old = collections.find(&project, &from_sessions).await?;
    let Some(old) = old.filter(|old| old.name != sessions) else {
        return Ok(json!({ "carried": true, "sessions": 0, "seats": 0, "trash": [] }));
    };
    // A session under way writes where it was begun: carried once it is over.
    let below = InstanceFilter {
        parent: Some(cx.instance().to_string()),
        live_only: true,
        limit: 1000,
        ..Default::default()
    };
    let under_way =
        cx.engine().instances(below).await?.iter().filter(|one| one.behaviour.starts_with(SESSION)).count();
    if under_way > 0 {
        return Ok(json!({ "carried": false, "under_way": under_way }));
    }
    let to_sessions = collections.get(&project, &sessions).await?;
    let to_seats = collections.get(&project, &seats).await?;
    let (sessions_moved, ids) = moved(agents, (&old, &to_sessions), &council, &BTreeMap::new(), by).await?;
    let mut seats_moved = 0;
    let mut trash = Vec::new();
    if let Some(old_seats) = from_seats.as_deref().filter(|name| *name != seats)
        && let Some(old_seats) = collections.find(&project, old_seats).await?
    {
        seats_moved = moved(agents, (&old_seats, &to_seats), &council, &ids, by).await?.0;
        trash.extend(emptied(agents, &project, &old_seats.name, by).await?);
    }
    trash.extend(emptied(agents, &project, &old.name, by).await?);
    Ok(json!({ "carried": true, "sessions": sessions_moved, "seats": seats_moved, "trash": trash }))
}

/// Saves the shared view of `table` that shows the council's rows alone, where it has none of that name.
async fn viewed(
    agents: &Agents,
    project: &str,
    table: &str,
    council: &str,
    by: &Principal,
) -> kernel::Result<()> {
    let collections = &agents.inner.studio.collections;
    let name = format!("@{council}");
    if collections.get(project, table).await?.views.iter().any(|view| view.name == name) {
        return Ok(());
    }
    // What the table leaves out of its views is left out of this one too: a session's channel and thread.
    let hidden: Vec<String> = collections
        .get(project, table)
        .await?
        .fields
        .iter()
        .filter(|field| field.hidden)
        .map(|field| field.name.clone())
        .collect();
    let view: studio::View = serde_json::from_value(json!({
        "name": name, "kind": "table", "by": null, "only": { COUNCIL: [council] }, "hides": hidden,
    }))
    .map_err(|why| Error::internal(format!("a council's view: {why}")))?;
    let saving = studio::whose::Saving { was: None, share: true };
    collections.save_view(project, table, view, &saving, by).await?;
    Ok(())
}

/// Moves every row of `from` into `to` in one write, each with its council and its next number there, a field
/// naming a session named by the id it has now (`ids`): how many, and each id it had beside the one it has.
async fn moved(
    agents: &Agents,
    (from, to): (&Collection, &Collection),
    council: &str,
    ids: &BTreeMap<String, String>,
    by: &Principal,
) -> kernel::Result<(usize, BTreeMap<String, String>)> {
    let collections = &agents.inner.studio.collections;
    let rows = collections.records(from).await?;
    if rows.is_empty() {
        return Ok((0, BTreeMap::new()));
    }
    // Numbered as a new record of `to` is, under the turn that gives its numbers: two councils carried at once, or a
    // session of another council writing its row, each take theirs in turn.
    let _numbering = collections.changing(&format!("a new record of {}/{}", to.project, to.name)).await;
    let first = collections.last_number_of(to).await? + 1;
    let (project, name) = (to.project.clone(), to.name.clone());
    let mut carried: Vec<(Record, String)> = Vec::new();
    let mut map = BTreeMap::new();
    for (at, row) in rows.into_iter().enumerate() {
        let number = first + at as i64;
        let id = studio::collections::record_id(&project, &name, number);
        let mut data: Map<String, Value> = row.data.clone();
        data.insert(COUNCIL.into(), json!(council));
        for value in data.values_mut() {
            if let Some(now) = value.as_str().and_then(|was| ids.get(was)) {
                *value = json!(now);
            }
        }
        map.insert(row.id.clone(), id.clone());
        let was = row.id.clone();
        carried.push((
            Record { id, collection: name.clone(), project: project.clone(), number, data, ..row },
            was,
        ));
    }
    let count = carried.len();
    let (source_to, source_from) = (
        Source::actor(by.actor()).taking(to.reads.as_deref()),
        Source::actor(by.actor()).taking(from.reads.as_deref()),
    );
    let from_name = from.name.clone();
    let written = collections.journal_of(&project).write(move |writing| {
        // Numbers given meanwhile are passed over.
        let there: i64 = writing.transaction().query_row(
            "SELECT coalesce(max(number), 0) FROM records WHERE project = ?1 AND collection = ?2",
            [&project, &name],
            |row| row.get(0),
        )?;
        if there >= first {
            return Err(rusqlite::Error::InvalidParameterName(format!(
                "rows of `{name}` were added meanwhile"
            )));
        }
        for (row, was) in &carried {
            ::windowed::put_record(writing.transaction(), row, false)?;
            writing.transaction().execute("DELETE FROM records WHERE id = ?1", [was])?;
            let made = json!({ "id": row.id, "project": project, "collection": name, "carried": was });
            writing.say("record.created", source_to.clone(), made)?;
            let gone = json!({ "id": was, "project": project, "collection": from_name, "carried": row.id });
            writing.say("record.removed", source_from.clone(), gone)?;
        }
        Ok(())
    });
    written.await?;
    Ok((count, map))
}

/// The emptied table `name` into the Trash: its entry.
async fn emptied(
    agents: &Agents,
    project: &str,
    name: &str,
    by: &Principal,
) -> kernel::Result<Option<String>> {
    let studio = &agents.inner.studio;
    trash::emptied::emptied(&studio.collections, &agents.inner.journal, project, name, by).await
}
