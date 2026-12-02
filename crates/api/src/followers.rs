//! Whoever follows a board, a table, a library, a channel or a project is
//! told of what changes in it, and whoever is told hourly or daily is told
//! once the hour or the day is over (`talk::followers`): what is asked of
//! the node for that, which is who may hear what was said and what things
//! are called.

use std::sync::Arc;

use kernel::{BoxFut, Event, Principal, PrincipalKind, Source};
use serde_json::Value;
use studio::Store;
use talk::following::May;
use topics::Topics;

use crate::state::App;

/// Whether whoever is an actor, holding what they hold, may be told of a
/// change said as `topic` that takes `takes`: as the event stream would.
pub(crate) fn may(app: &App) -> Arc<May> {
    let (journal, engine) = (app.journal.clone(), app.engine.clone());
    Arc::new(move |actor: &str, held: &[String], topic: &str, takes: Option<&str>| {
        let (kind, id) = actor.split_once(':').unwrap_or(("user", actor));
        let kind = if kind == "agent" { PrincipalKind::Agent } else { PrincipalKind::User };
        let who = Principal {
            kind,
            id: id.into(),
            name: id.into(),
            scopes: held.to_vec(),
            key: None,
            held_back: Vec::new(),
        };
        let event = Event {
            seq: 0,
            ts: 0,
            topic: topic.into(),
            source: Source::default().taking(takes),
            data: Value::Null,
        };
        journal.may_tell_as(actor, held, &event) && engine.may_hear(&who, topic)
    })
}

/// Which kind of table `name` of `project` is: its board, a library, or a table.
pub(crate) async fn table_kind(app: &App, project: &str, name: &str) -> Option<&'static str> {
    let table = app.studio.collections.get(project, name).await.ok()?;
    Some(match (table.name == studio::board::BOARD, table.store) {
        (true, _) => "board",
        (false, Store::Documents) => "library",
        _ => "table",
    })
}

/// What a project is called, or its id.
async fn project_called(app: &App, project: &str) -> String {
    app.studio.projects.get(project).await.map_or_else(|_| project.to_string(), |found| found.name)
}

/// What the thing `kind` and `thing` name is called, as a line says it.
pub(crate) async fn title_of(app: &App, kind: &str, thing: &str) -> String {
    let system = Principal::system();
    match kind {
        "page" => {
            let topics = Topics::new(app.journal.clone(), app.studio.clone(), None);
            topics
                .page(thing, &system)
                .await
                .map_or_else(|_| thing.to_string(), |page| studio::models::Topic::read(&page.data).title)
        }
        "channel" => app
            .studio
            .channels
            .found(thing, &system)
            .await
            .map_or_else(|_| thing.to_string(), |found| format!("#{}", found.name)),
        "project" => project_called(app, thing).await,
        _ => match thing.split_once('/') {
            Some((project, _)) if kind == "board" => format!("{} board", project_called(app, project).await),
            Some((project, name)) => format!("{name} of {}", project_called(app, project).await),
            None => thing.to_string(),
        },
    }
}

/// What a row or a page is called where it says: its title, or its name;
/// nothing where it is gone.
pub(crate) async fn label_of(app: &App, record: &str) -> String {
    let Ok((_, kept)) = app.studio.collections.record(record).await else { return String::new() };
    ["title", "name"]
        .iter()
        .find_map(|field| kept.data.get(*field).and_then(Value::as_str).filter(|said| !said.is_empty()))
        .unwrap_or_default()
        .to_string()
}

/// What things are called, whose a key's doing is and the zone a follower
/// keeps, as telling followers asks them (`talk::followers::Named`).
struct Named(App);

impl talk::followers::Named for Named {
    fn table_kind<'a>(&'a self, project: &'a str, name: &'a str) -> BoxFut<'a, Option<&'static str>> {
        Box::pin(table_kind(&self.0, project, name))
    }

    fn title_of<'a>(&'a self, kind: &'a str, thing: &'a str) -> BoxFut<'a, String> {
        Box::pin(title_of(&self.0, kind, thing))
    }

    fn holder<'a>(&'a self, from: &'a str) -> BoxFut<'a, Option<String>> {
        Box::pin(async move {
            match self.0.studio.identity.holder(from).await {
                Ok(Some(holder)) => Some(holder.actor()),
                _ => None,
            }
        })
    }

    fn zone_of<'a>(&'a self, who: &'a str) -> BoxFut<'a, Option<String>> {
        Box::pin(self.0.studio.clocked.zone_of(who))
    }
}

/// Tells whoever follows what changes, and each digest as it is due, for
/// the life of the node.
pub(crate) async fn tell(app: App) {
    let (journal, channels, may) = (app.journal.clone(), app.studio.channels.clone(), may(&app));
    talk::followers::tell(journal, channels, may, Arc::new(Named(app))).await;
}

/// Tells each digest as it is due, for the life of the node.
pub(crate) async fn digests(app: App) {
    let (journal, channels, may) = (app.journal.clone(), app.studio.channels.clone(), may(&app));
    talk::followers::digests(journal, channels, may, Arc::new(Named(app))).await;
}
