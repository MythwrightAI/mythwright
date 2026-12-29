//! A local place ends with its agent or destination. These rows live in
//! the factory journal, even where the project's cards live elsewhere.
use journal::Writing;
use kernel::Source;
use serde_json::{Value, json};

pub const TEAM: &str = "agent.local.team";
pub const KEYS: &str = "agent.local.place";
pub const AUDIT: &str = "agent.local.audit";

fn vacant(team: &mut Value) {
    team["root"] = Value::Null;
    team["scopes"] = Value::Null;
    team["revision"] = json!(team["revision"].as_u64().unwrap_or_default() + 1);
}

/// Reinvitation, stop, leave, removal and a move to another project share
/// this write. Keep the name reserved. That a root goes is said in it, in
/// the factory's own journal, which keeps these rows: its channel is told
/// from that, once (`agents::vacated`).
pub fn end(writing: &mut Writing<'_>, name: &str) -> rusqlite::Result<()> {
    if let Some(key) = writing.kept("agent.local.names", name)?
        && let Some(key) = key.as_str()
        && let Some(place) = writing.kept(KEYS, key)?
        && let Some(project) = place["project"].as_str()
    {
        writing.forget(KEYS, key)?;
        if let Some(mut team) = writing.kept(TEAM, project)? {
            let root = team["root"] == name;
            if root {
                vacant(&mut team);
            } else {
                team["revision"] = json!(team["revision"].as_u64().unwrap_or_default() + 1);
            }
            writing.keep(TEAM, project, &team)?;
            if root {
                let (channel, revision) = (&team["channel"], &team["revision"]);
                writing.say_here(
                    "agent.root.ended",
                    Source::actor("system"),
                    json!({ "slot": name, "project": project, "channel": channel, "revision": revision }),
                )?;
            }
        }
    }
    Ok(())
}

/// The original destination still bounds a promoted agent's key. Its
/// current root channel can also go away independently of that place.
pub fn destination(writing: &mut Writing<'_>, field: &str, id: &str) -> rusqlite::Result<()> {
    let mut rows = writing.transaction().prepare(
        "SELECT json_extract(value,'$.name') FROM kv WHERE namespace=?1 AND json_extract(value,?2)=?3
         UNION SELECT json_extract(value,'$.root') FROM kv WHERE namespace=?4 AND ?2='$.channel'
         AND json_extract(value,'$.channel')=?3 AND json_extract(value,'$.root') IS NOT NULL",
    )?;
    let names = rows
        .query_map([KEYS, &format!("$.{field}"), id, TEAM], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for name in names {
        end(writing, &name)?;
    }
    Ok(())
}

pub(crate) fn trashed(writing: &Writing<'_>, project: &str) -> rusqlite::Result<()> {
    writing.transaction().execute(
        "DELETE FROM kv WHERE namespace=?1 AND json_extract(value,'$.project')=?2",
        [KEYS, project],
    )?;
    if let Some(mut team) = writing.kept(TEAM, project)? {
        vacant(&mut team);
        team["channel"] = Value::Null;
        writing.keep(TEAM, project, &team)?;
    }
    Ok(())
}

pub fn gone(writing: &Writing<'_>, project: &str) -> rusqlite::Result<()> {
    writing.forget(TEAM, project)?;
    writing.transaction().execute(
        "DELETE FROM kv WHERE namespace=?1 AND key>=?2 AND key<?3",
        [AUDIT, &format!("{project}/"), &format!("{project}0")],
    )?;
    Ok(())
}
