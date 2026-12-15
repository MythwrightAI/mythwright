//! Where a project is drawn in the side panel: under another project, in a
//! group of the panel's that has a name, or at the top. It is a setting of
//! the project's own, kept for everybody, and has nothing to do with where
//! its folder is on the disk (card 1476): a checkout anywhere on the
//! machine can stand under the project it belongs with, and none of its
//! files moves. A project under another stays a project of its own: its
//! board, fleet, channels and library are as they were.
//!
//! It is kept in the factory's small durable state ([`PLACES`], by the
//! project's id), written with what is said of it (`project.drawn`) in one
//! write of the factory's journal, where the projects' rows are. A project
//! is never put under itself, nor under one that is under it. One forgotten
//! takes its own place with it, and what was under it goes to the top in
//! the same write. A project given another id takes its place with it
//! (`folders::renamed` carries every key that is the id), and what was
//! under it follows it in the write that makes the old id an alias.

use super::*;

/// Where each project is drawn, by its id: `{"under": <project>}` or `{"group": <name>}`. No key is the top.
pub const PLACES: &str = "project.drawn";

/// The most letters a group's name has.
pub const LONGEST_GROUP: usize = 80;

/// Where a project is to be drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    Top,
    Under(String),
    Group(String),
}

impl Place {
    fn kept(&self) -> Option<serde_json::Value> {
        match self {
            Place::Top => None,
            Place::Under(project) => Some(json!({ "under": project })),
            Place::Group(name) => Some(json!({ "group": name })),
        }
    }

    fn read(kept: Option<&serde_json::Value>) -> Place {
        let said = |key: &str| kept.and_then(|kept| kept[key].as_str()).filter(|said| !said.is_empty());
        match (said("under"), said("group")) {
            (Some(under), _) => Place::Under(under.to_string()),
            (None, Some(group)) => Place::Group(group.to_string()),
            (None, None) => Place::Top,
        }
    }

    /// What kind of place it is, as `project.drawn` says it.
    fn word(&self) -> &'static str {
        match self {
            Place::Top => "top",
            Place::Under(_) => "under",
            Place::Group(_) => "group",
        }
    }

    /// The project it is under and the group it is in, each empty where it is not: as a project is handed out.
    fn parts(&self) -> (String, String) {
        match self {
            Place::Top => (String::new(), String::new()),
            Place::Under(project) => (project.clone(), String::new()),
            Place::Group(name) => (String::new(), name.clone()),
        }
    }
}

/// What a group is to be called, trimmed, or why `name` is not that.
pub fn grouped(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::invalid("a group is called something: say what it is to be called"));
    }
    if name.chars().any(char::is_control) || name.contains('/') {
        return Err(Error::invalid("a group's name is one line of words, with no `/` in it"));
    }
    let letters = name.chars().count();
    if letters > LONGEST_GROUP {
        return Err(Error::invalid(format!(
            "a group's name is {LONGEST_GROUP} letters at most, and this one is {letters}"
        )));
    }
    Ok(name.to_string())
}

/// Where each project is drawn, by its id, as kept: what is at the top is not there.
pub(crate) fn kept_places(connection: &rusqlite::Connection) -> rusqlite::Result<HashMap<String, Place>> {
    let mut statement = connection.prepare("SELECT key, value FROM kv WHERE namespace = ?1")?;
    let rows =
        statement.query_map([PLACES], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
    let mut places = HashMap::new();
    for row in rows {
        let (project, value) = row?;
        let place = Place::read(serde_json::from_str(&value).ok().as_ref());
        places.insert(project, place);
    }
    Ok(places)
}

/// In the write that forgets `project`: its own place goes, and whatever was under it is at the top.
pub(crate) fn forgotten(transaction: &rusqlite::Savepoint<'_>, project: &str) -> rusqlite::Result<()> {
    transaction.execute(
        "DELETE FROM kv WHERE namespace = ?1 AND (key = ?2 OR json_extract(value, '$.under') = ?2)",
        [PLACES, project],
    )?;
    Ok(())
}

/// In the write that makes `was` an alias of `now`: what was under it is under it by its id now.
pub(crate) fn renamed(transaction: &rusqlite::Savepoint<'_>, was: &str, now: &str) -> rusqlite::Result<()> {
    transaction.execute(
        "UPDATE kv SET value = json_object('under', ?3) WHERE namespace = ?1 AND json_extract(value, '$.under') = ?2",
        [PLACES, was, now],
    )?;
    Ok(())
}

impl Project {
    /// The project as `who` is shown it: one drawn under a project they do not open is not said to be, since that
    /// would say the other is there (decision 0012).
    pub fn seen_by(mut self, who: &Principal) -> Project {
        if !who.opens(&self.under) {
            self.under.clear();
        }
        self
    }
}

impl Projects {
    /// Puts a project where it is drawn in the side panel, for everybody,
    /// as `by`, who may write projects: under another project, in a group,
    /// or at the top. Refused under itself or under one that is under it.
    /// Where it is already, it is no write and says nothing.
    pub async fn place(&self, id: &str, to: Place, by: &Principal) -> Result<Project> {
        by.require("projects:write")?;
        let to = match to {
            Place::Group(name) => Place::Group(grouped(&name)?),
            Place::Under(other) => Place::Under(self.get(&other).await?.id),
            Place::Top => Place::Top,
        };
        let key = self.get(id).await?.id;
        let actor = by.actor();
        let (came, _) = self
            .journal
            .write(move |writing| {
                let places = kept_places(writing.transaction())?;
                let was = places.get(&key).cloned().unwrap_or(Place::Top);
                if was == to {
                    return Ok(Ok(()));
                }
                // Up from where it is to go: it is never above itself.
                let mut above = to.clone();
                let mut seen = 0;
                while let Place::Under(parent) = above {
                    if parent == key {
                        let refusal = match &to {
                            Place::Under(other) if *other != key => format!(
                                "`{other}` is under `{key}`, so `{key}` cannot be under it: put `{other}` elsewhere first"
                            ),
                            _ => format!("`{key}` cannot be under itself"),
                        };
                        return Ok(Err(Error::invalid(refusal)));
                    }
                    seen += 1;
                    if seen > places.len() {
                        break;
                    }
                    above = places.get(&parent).cloned().unwrap_or(Place::Top);
                }
                match to.kept() {
                    Some(kept) => writing.keep(PLACES, &key, &kept)?,
                    None => writing.forget(PLACES, &key)?,
                }
                // Not which project: whoever opens this one hears it, and may not open that one (decision 0012).
                let said = json!({ "project": key, "to": to.word(), "was": was.word(), "by": actor });
                writing.say_here("project.drawn", Source::actor(actor.clone()), said)?;
                Ok(Ok(()))
            })
            .await?;
        came?;
        self.get(id).await
    }

    /// Where each project is drawn, by its id.
    pub(crate) async fn places(&self) -> Result<HashMap<String, Place>> {
        Ok(self.journal.db().call(|connection| kept_places(connection)).await?)
    }

    /// A project as it is handed out, saying where it is drawn.
    pub(crate) fn drawn(mut project: Project, places: &HashMap<String, Place>) -> Project {
        (project.under, project.group) = places.get(&project.id).map(Place::parts).unwrap_or_default();
        project
    }
}
