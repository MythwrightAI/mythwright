//! What telling somebody asks of the node, for those that tell for the
//! life of it: whoever follows a board, a table, a library, a channel or a
//! project, told of what changes there and of each digest as it is due
//! (`talk::followers`), and each person's inbox, told what happened
//! (`talk::noticing`), told first of a new version running
//! ([`crate::ran`]). Who may hear what was said, what things and people
//! are called, whose a key's doing is, the zone a follower keeps and
//! whether somebody may read a project's environment are asked here.
//!
//! It came out of the daemon (`api`) when that crate was at its ceiling;
//! the daemon starts each for the life of the node ([`Told`]).

use std::sync::Arc;

use behaviour::EventSpec;
use journal::Journal;
use kernel::{BoxFut, Event, Principal, PrincipalKind};
use runner::Engine;
use serde_json::Value;
use studio::{Store, Studio};
use talk::following::May;
use topics::Topics;

/// What telling asks of the node.
#[derive(Clone)]
pub struct Told {
    pub journal: Journal,
    pub engine: Engine,
    pub studio: Studio,
}

impl Told {
    /// Whether whoever is an actor, holding what they hold, may be told of
    /// a change said as `topic` that takes `takes`: as the event stream would.
    pub fn may(&self) -> Arc<May> {
        let (journal, engine) = (self.journal.clone(), self.engine.clone());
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
                // Asked of its scopes alone (`may_hear`). What an event is of is asked of the event itself (`sees`),
                // and of the thing somebody follows in `reads_thing`.
                opens: kernel::Opens::nothing(),
            };
            journal.may_take(actor, held, takes) && engine.may_hear(&who, topic)
        })
    }

    /// Which kind of table `name` of `project` is: its board, a library or a table.
    pub async fn table_kind(&self, project: &str, name: &str) -> Option<&'static str> {
        let table = self.studio.collections.get(project, name).await.ok()?;
        Some(match (table.name == studio::board::BOARD, table.store) {
            (true, _) => "board",
            (false, Store::Documents) => "library",
            _ => "table",
        })
    }

    /// What a project is called, or its id.
    pub async fn project_called(&self, project: &str) -> String {
        self.studio.projects.get(project).await.map_or_else(|_| project.to_string(), |found| found.name)
    }

    /// What the thing `kind` and `thing` name is called, as a line says it.
    pub async fn title_of(&self, kind: &str, thing: &str) -> String {
        let system = Principal::system();
        match kind {
            "page" => {
                let topics = Topics::new(self.journal.clone(), self.studio.clone(), None);
                // A page of a wiki or a library's document, as a page is found (card 735).
                topics
                    .page(thing, &system)
                    .await
                    .map_or_else(|_| thing.to_string(), |page| studio::models::Topic::read(&page.data).title)
            }
            "channel" => self
                .studio
                .channels
                .found(thing, &system)
                .await
                .map_or_else(|_| thing.to_string(), |found| format!("#{}", found.name)),
            "project" => self.project_called(thing).await,
            _ => match thing.split_once('/') {
                Some((project, _)) if kind == "board" => {
                    format!("{} board", self.project_called(project).await)
                }
                Some((project, name)) => format!("{name} of {}", self.project_called(project).await),
                None => thing.to_string(),
            },
        }
    }

    /// What a row or a page is called where it says: its title, or its
    /// name; nothing where it is gone.
    pub async fn label_of(&self, record: &str) -> String {
        let Ok((_, kept)) = self.studio.collections.record(record).await else { return String::new() };
        ["title", "name"]
            .iter()
            .find_map(|field| kept.data.get(*field).and_then(Value::as_str).filter(|said| !said.is_empty()))
            .unwrap_or_default()
            .to_string()
    }

    /// Whose doing what `from` did was, where `from` is a key: its maker's.
    async fn holder(&self, from: &str) -> Option<String> {
        match self.studio.identity.holder(from).await {
            Ok(Some(holder)) => Some(holder.actor()),
            _ => None,
        }
    }

    /// Tells whoever follows what changes, for the life of the node.
    pub async fn followers(self) {
        let (journal, channels, may) = (self.journal.clone(), self.studio.channels.clone(), self.may());
        talk::followers::tell(journal, channels, may, Arc::new(self)).await;
    }

    /// Tells each digest as it is due, for the life of the node.
    pub async fn digests(self) {
        let (journal, channels, may) = (self.journal.clone(), self.studio.channels.clone(), self.may());
        talk::followers::digests(journal, channels, may, Arc::new(self)).await;
    }

    /// Tells each person's inbox what happened, for the life of the node,
    /// having said first whether this program is a version other than
    /// the one the factory last ran ([`crate::ran`]). Where the journal
    /// is is taken as this is asked for, before the node says it started:
    /// telling that never heard anything hears from there, so what is said
    /// of the version is told.
    pub fn notices(self) -> impl Future<Output = ()> + Send + 'static {
        let (journal, channels, may) = (self.journal.clone(), self.studio.channels.clone(), self.may());
        let (begun, before) = (journal.now(), journal.last_seq());
        async move {
            crate::ran::take_up(&journal, folders::place::version(), before).await;
            talk::noticing::tell(journal, channels, may, Arc::new(self), begun).await;
        }
    }

    /// The event of `topic` as this program describes it, or a blueprint
    /// that is loaded.
    pub fn described(&self, topic: &str) -> Option<EventSpec> {
        self.engine.registry().own_events().iter().find(|spec| spec.topic == topic).cloned()
    }
}

impl talk::followers::Named for Told {
    fn table_kind<'a>(&'a self, project: &'a str, name: &'a str) -> BoxFut<'a, Option<&'static str>> {
        Box::pin(Told::table_kind(self, project, name))
    }

    fn title_of<'a>(&'a self, kind: &'a str, thing: &'a str) -> BoxFut<'a, String> {
        Box::pin(Told::title_of(self, kind, thing))
    }

    fn holder<'a>(&'a self, from: &'a str) -> BoxFut<'a, Option<String>> {
        Box::pin(Told::holder(self, from))
    }

    fn zone_of<'a>(&'a self, who: &'a str) -> BoxFut<'a, Option<String>> {
        Box::pin(self.studio.clocked.zone_of(who))
    }
}

impl talk::noticing::Factory for Told {
    fn described(&self, topic: &str) -> Option<EventSpec> {
        Told::described(self, topic)
    }

    fn called<'a>(&'a self, actor: &'a str) -> BoxFut<'a, String> {
        Box::pin(async move {
            match self.studio.identity.holder(actor).await {
                Ok(Some(holder)) => holder.name,
                _ => actor.split_once(':').map_or(actor, |(_, name)| name).to_string(),
            }
        })
    }

    fn project_called<'a>(&'a self, project: &'a str) -> BoxFut<'a, String> {
        Box::pin(Told::project_called(self, project))
    }

    fn holder<'a>(&'a self, from: &'a str) -> BoxFut<'a, Option<String>> {
        Box::pin(Told::holder(self, from))
    }

    /// What is said of a project is seen by whoever opens it (decision 0012, D11), and a project's environment kept
    /// to its members by them, and by whoever manages the project's environments.
    fn sees<'a>(&'a self, actor: &'a str, event: &'a Event) -> BoxFut<'a, bool> {
        Box::pin(async move {
            let text =
                |field: &str| event.data.get(field).and_then(Value::as_str).unwrap_or_default().to_string();
            let (project, name) = (text("project"), text("environment"));
            // Of a project or a channel the actor does not open, nothing is told them (decision 0012, D11). What a
            // process said of neither is its project's, which is waited for where the process is no longer in hand.
            let opened = match journal::by_process(event) {
                Some(_) => {
                    let opens = self.studio.identity.opens_of_actor(actor);
                    self.engine.whose(event).await.is_none_or(|project| opens.project_opened(&project))
                }
                None => self.journal.opened_by(actor, event),
            };
            if !opened {
                return false;
            }
            if !event.topic.starts_with("project.environment.") || project.is_empty() || name.is_empty() {
                return true;
            }
            let held = {
                let actor = actor.to_string();
                self.journal
                    .db()
                    .call(move |connection| people::held(connection, &actor))
                    .await
                    .unwrap_or_default()
            };
            let looking = environments::members::Looking {
                actor: actor.to_string(),
                manages: kernel::principal::covers(&held, environments::members::MANAGES),
                // Asked above: a project the actor does not open is told them nothing.
                opened: true,
            };
            let page = self.engine.environments_page(&project).await.unwrap_or_default();
            match self.engine.environment_of(&project, &name).await {
                Ok(Some(environment)) => looking.sees(&page, &environment),
                _ => looking.sees_page(&page),
            }
        })
    }
}
