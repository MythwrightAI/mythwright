//! Local approvals. A place key is deliberately outside general authentication.
//! Its digest and the project's versioned choice change in the slot transaction.
use crate::Agents;
use kernel::{Error, Result, Source};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub use studio::projects::local::{KEYS, TEAM};

pub fn channel_scopes() -> Vec<String> {
    vec!["channels:read".into(), "channels:write".into(), "inbox:read".into()]
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Place {
    pub name: String,
    pub project: String,
    pub channel: Option<String>,
    pub card: Option<String>,
    pub root: bool,
    pub revision: u64,
    pub created: i64,
    pub scopes: Vec<String>,
}

fn similar(name: &str) -> String {
    kernel::text::slug(name).replace('-', "").replace('0', "o").replace(['1', 'i'], "l")
}

fn taken(db: &rusqlite::Connection, name: &str) -> rusqlite::Result<bool> {
    let mut names = db.prepare(
        "SELECT name FROM slots
         UNION SELECT subject FROM credentials WHERE kind='agent'
         UNION SELECT json_extract(data,'$.slot') FROM events
            WHERE topic IN ('agent.slot.created','agent.slot.removed')
         UNION SELECT key FROM kv WHERE namespace='agent.local.names'",
    )?;
    let wanted = similar(name);
    for other in names.query_map([], |row| row.get::<_, Option<String>>(0))? {
        if other?.is_some_and(|s| similar(&s) == wanted) {
            return Ok(true);
        }
    }
    Ok(false)
}

impl Agents {
    pub async fn fresh_name(&self, name: &str) -> Result<()> {
        kernel::joined::named(name, brand::CLI).map_err(Error::invalid)?;
        self.not_the_speakers(name)?;
        let n = name.to_owned();
        if self.inner.journal.db().call(move |db| taken(db, &n)).await? || self.last_of_name(name).await? != 0
        {
            return Err(Error::conflict("This name or a similar one has been used. Ask with another name."));
        }
        Ok(())
    }

    pub async fn team(&self, project: &str) -> Result<Value> {
        Ok(self.inner.journal.kv_get(TEAM, project).await?.unwrap_or(json!({"revision":0})))
    }

    pub async fn paired(&self, digest: &str) -> Result<Place> {
        let denied = || Error::unauthenticated("This place key is no longer active.");
        let value = self.inner.journal.kv_get(KEYS, digest).await?.ok_or_else(denied)?;
        let mut place: Place = serde_json::from_value(value).map_err(|_| denied())?;
        let slot = self.slot(&place.name).await?;
        if !slot.external()
            || !slot.active
            || slot.leaving
            || slot.project.as_ref() != Some(&place.project)
            || slot.created != place.created
        {
            return Err(denied());
        }
        let studio = &self.inner.studio;
        studio.projects.get(&place.project).await.map_err(|_| denied())?;
        if let Some(card) = &place.card
            && studio.board.get(card).await.map_err(|_| denied())?.project != place.project
        {
            return Err(denied());
        }
        let team = self.team(&place.project).await?;
        let main = team["channel"].as_str().filter(|_| team["root"] == place.name);
        let reader = studio::Channels::daemon("check the exact open channel of a local place");
        for id in place
            .channel
            .as_deref()
            .into_iter()
            .chain(main.filter(|id| Some(*id) != place.channel.as_deref()))
        {
            let c = studio.channels.get(&reader, id).await.map_err(|_| denied())?;
            if c.id != id || c.kept || c.project.as_ref() != Some(&place.project) {
                return Err(denied());
            }
        }
        place.root = team["root"] == place.name;
        if place.root {
            place.channel = team["channel"].as_str().map(String::from);
            place.scopes = serde_json::from_value(team["scopes"].clone()).map_err(|_| denied())?;
        } else if place.card.is_none() {
            // A former root keeps only the channel rights originally shown.
            let channel = channel_scopes();
            place.scopes.retain(|scope| channel.contains(scope));
        } else {
            place.scopes.retain(|scope| scope == "board:read");
        }
        place.revision = team["revision"].as_u64().unwrap_or_default();
        Ok(place)
    }

    /// Compare the review's revision inside the same savepoint as all its effects.
    pub async fn change_team(
        &self,
        mut place: Place,
        digest: String,
        by: &kernel::Principal,
        action: &'static str,
    ) -> Result<()> {
        let _held = self.inner.choosing.lock().await;
        if action == "join" {
            self.fresh_name(&place.name).await?;
        }
        let joined = place.name.clone();
        let journal = &self.inner.journal;
        let channels = &self.inner.studio.channels;
        let identity = self.inner.studio.identity.clone();
        let actor = by.actor();
        let arrivals = channels.arrivals();
        let mut leaving = None;
        let mut turn = None;
        if action == "leave" {
            leaving = Some(channels.leaving(&format!("agent:{joined}")).await);
        } else {
            turn = Some(arrivals.membership_turn().lock_owned().await);
        }
        let left = leaving.as_ref().map(|l| l.left());
        let result = journal
            .write_to_the_disk(move |writing| {
                change(writing, &mut place, &digest, actor, action, move |writing, place, actor| {
                    if let Some(left) = left {
                        crate::picking::stop_in(writing, &identity, &place.name)?;
                        studio::Channels::leave_all(writing, &left)?;
                    } else {
                        if let Some(channel) = &place.channel
                            && !arrivals.place_in(writing, channel, &place.project, &place.name, actor)?
                        {
                            return Ok(false);
                        }
                        if action == "join" {
                            identity.membered().made_slot(
                                writing,
                                &place.name,
                                Some(&place.project),
                                &studio::membered::Whole::ProjectOnly,
                                &Source::actor(actor),
                            )?;
                        }
                    }
                    Ok(true)
                })
            })
            .await;
        drop(turn);
        if !matches!(result, Ok((true, _)))
            && let Some(leaving) = leaving
        {
            channels.stayed(leaving);
        }
        let (ok, _) = result?;
        if !ok {
            return Err(Error::conflict("The team changed. Review the place and role again."));
        }
        if action == "join" {
            self.inner.hand.is_outside(&joined, true);
        }
        Ok(())
    }
}

fn change(
    writing: &mut journal::Writing<'_>,
    place: &mut Place,
    digest: &str,
    actor: String,
    action: &str,
    membership: impl FnOnce(&mut journal::Writing<'_>, &Place, &str) -> rusqlite::Result<bool>,
) -> rusqlite::Result<bool> {
    let project = &place.project;
    let name = &place.name;
    let mut team = writing.kept(TEAM, project)?.unwrap_or(json!({"revision": 0}));
    if team["revision"] != place.revision {
        return Ok(false);
    }
    let db = writing.transaction();
    let now = writing.ts();
    if !db
        .query_row("SELECT EXISTS(SELECT 1 FROM projects WHERE id=?1)", [project], |r| r.get::<_, bool>(0))?
    {
        return Ok(false);
    }
    let joining = action == "join";
    if joining {
        if taken(db, name)? || (place.root && place.revision != 0) {
            return Ok(false);
        }
    } else if writing.kept("agent.local.names", name)? != Some(json!(digest))
        || writing.kept(KEYS, digest)?.is_none()
        || !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM slots WHERE name=?1 AND project=?2 AND adapter='external'
             AND active=1 AND leaving=0 AND created=?3)",
            params![name, project, place.created],
            |r| r.get::<_, bool>(0),
        )?
    {
        return Ok(false);
    }
    if !membership(writing, place, &actor)? {
        return Ok(false);
    }
    if joining {
        // No general credential and no ambient scopes. The place door alone
        // constructs a principal for the particular operation it accepts.
        place.created = now;
        db.execute(
            "INSERT INTO slots(name,adapter,project,instructions,scopes,permission_mode,active,created,updated,git)
             VALUES(?1,'external',?2,'','[]','read',1,?3,?3,'off')",
            params![name,project,now],
        )?;
        writing.keep(KEYS, digest, &json!(place))?;
        writing.keep("agent.local.names", name, &json!(digest))?;
    }
    if action == "leave" {
        team = writing.kept(TEAM, project)?.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
    } else if place.root {
        team["channel"] = json!(place.channel);
        team["root"] = json!(name);
        team["scopes"] = json!(place.scopes);
    }
    if action != "leave" {
        team["revision"] = json!(place.revision + 1);
        writing.keep(TEAM, project, &team)?;
    }
    // The event may go to the project's own journal after this commit.
    // Keep the authorization with the grant even across that boundary.
    writing.keep(
        studio::projects::local::AUDIT,
        &format!("{project}/{}", place.revision + 1),
        &json!({
            "actor":actor, "action":action, "at":now, "place":place, "team":team
        }),
    )?;
    let topic = if joining { "agent.slot.created" } else { "agent.slot.updated" };
    writing.say(
        topic,
        Source::actor(actor),
        json!({
            "slot":name,"project":project,"adapter":"external","action":action,
            "channel":place.channel,"card":place.card,"root":team["root"],"revision":team["revision"]
        }),
    )?;
    Ok(true)
}
