//! A forum's topics beside the channels: the keeper
//! of the factory's own table of them.
//!
//! A topic is a row of `topics` at the factory's own place for tables
//! (`kernel::place::FACTORY`), declared by `std/topics`, which is applied
//! as the first topic is made by whoever manages the factory. Its body is
//! a document kept in the row, what is said on it is its replies, each of
//! which may answer another, and it is a workspace's or a project's, as a
//! channel is.
//!
//! **Every change of a topic is one write with what goes with it**, by
//! whatever door: the keeper installs into the studio what more the write
//! of a topic's row does ([`revised`]), a revision where what it says
//! changed and what its status came to, so that nothing of it is kept true
//! only by its being written here.
//!
//! **Its own doors** are where it is, who follows it and what answered it
//! (`place`, `follow`, `answered`): where it is and who follows it are
//! written by nothing else, and every other door refuses them, naming
//! these (`studio::models::own_refused`).
//!
//! **Where each is** is brought about as a channel's is ([`Topics::settle`]):
//! one that says a project that is gone, a workspace that is gone, or
//! nothing, is made the own of the usual workspace, or of the workspace
//! a removed one's things went to, each said as the system.
//!
//! Topics are open to whoever may read records for now: who may
//! view one (its access, groups) is still to be built.

pub mod asked;
mod attached;
mod branched;
mod carried;
pub mod comments;
pub mod context;
pub mod decided;
pub mod designs;
mod erased;
pub mod events;
mod filed;
mod followed;
mod graph;
mod laid;
mod libraryheld;
mod linked;
pub mod live;
mod made;
pub mod named;
mod narrowed;
pub mod onarticle;
mod parted;
mod partrows;
mod picked;
mod placed;
mod placing;
pub mod printed;
pub mod reacted;
mod revised;
pub mod rowlinked;
mod rowpage;
mod shelf;
mod tree;
pub mod visuals;

use std::sync::Arc;

use journal::Journal;
use kernel::topics::{CATEGORIES, OPEN, PARENT, Place, TOPICS, Tree};
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use runner::{Apply, Engine, RunStatus};
use serde_json::{Map, Value, json};
use studio::collections::Say;
use studio::models::Topic;
use studio::records::Checking;
use studio::whereto::{self, Goes};
use studio::{Belongs, Collection, Record, Studio};

pub use narrowed::Narrowed;

/// The behaviour that declares the topics' tables.
pub const BEHAVIOUR: &str = "std/topics";
const FACTORY: &str = kernel::place::FACTORY;

/// What this crate says, among what the factory describes.
pub fn register(registry: &mut runner::Registry, journal: &Journal, studio: &Studio) {
    registry.emits(events::events());
    visuals::register(registry, Topics::new(journal.clone(), studio.clone(), None));
    picked::register(registry, Topics::new(journal.clone(), studio.clone(), None));
    made::register(registry, Topics::new(journal.clone(), studio.clone(), None));
}

/// A topic as it is handed out: its row, and where it is, its visuals each as an object. Its `status` is
/// null where it has none.
pub fn shown(record: &Record) -> Value {
    let mut data = Value::Object(record.data.clone());
    data["status"] = json!(kernel::topics::status_of(&record.data));
    data[kernel::topics::DISCUSSION] = json!(kernel::topics::discussion_of(&record.data));
    // Its visuals as they are, each kept as JSON as a record keeps a list's items.
    if let Some(held) = record.data.get(kernel::topics::visual::VISUALS) {
        data[kernel::topics::visual::VISUALS] = json!(kernel::topics::visual::visuals_of(Some(held)));
    }
    json!({
        "id": record.id,
        "number": record.number,
        "position": record.position,
        "data": data,
        "created": record.created,
        "created_by": record.created_by,
        "updated": record.updated,
    })
}

/// A reply, as the topic's page and `page show` read it: on a few words of the
/// topic where `on` says which, marking what was said on them resolved or
/// open again where `resolved` says so.
fn reply_of(line: &studio::history::Line) -> Value {
    json!({
        "seq": line.seq,
        "parent": line.data.get("parent"),
        "by": line.actor,
        "who": line.who,
        "body": line.data.get("body"),
        "at": line.ts,
        "on": line.data.get(studio::records::ANCHOR),
        "resolved": line.data.get(studio::records::RESOLVED),
        "changes": line.data.get(comments::CHANGES),
        "deleted": line.data.get(comments::GONE),
        "reactions": line.data.get(reacted::REACTIONS),
    })
}

/// The keeper of the factory's topics.
#[derive(Clone)]
pub struct Topics {
    journal: Journal,
    studio: Studio,
    /// What applies `std/topics` where it is not yet: nothing in a test
    /// that makes its tables itself.
    engine: Option<Engine>,
}

impl Topics {
    /// Opens the keeper's tables and has every write of a topic write
    /// what goes with it, from now on: once, as a node starts.
    pub async fn open(journal: &Journal, studio: &Studio) -> Result<()> {
        journal.db().migrate("topics", kernel::topics::STEPS).await?;
        studio.collections.written_with(Arc::new(revised::Revised));
        Ok(())
    }

    pub fn new(journal: Journal, studio: Studio, engine: Option<Engine>) -> Topics {
        Topics { journal, studio, engine }
    }

    /// The table of topics, applying `std/topics` as `by` where the
    /// factory has none yet: that takes `admin`, and somebody who does
    /// not hold it is told who does.
    async fn table(&self, by: &Principal) -> Result<Collection> {
        if let Ok(table) = self.studio.collections.get(FACTORY, TOPICS).await {
            return Ok(table);
        }
        let Some(engine) = &self.engine else {
            return Err(Error::not_found("this factory has no pages"));
        };
        if !by.can("admin") {
            return Err(Error::denied(
                "this factory has no pages yet: whoever manages it makes the first one, which sets them up",
            ));
        }
        let mut asked = Apply::new(BEHAVIOUR, by.clone());
        asked.environment = Some(String::new());
        let applied = engine.apply(asked).await?;
        if let Some(run) = &applied.run {
            let finished = engine.wait_run(run).await?;
            if finished.status != RunStatus::Ok {
                return Err(Error::internal(
                    finished.error.unwrap_or_else(|| format!("applying `{BEHAVIOUR}` did not finish well")),
                ));
            }
        }
        self.studio.collections.get(FACTORY, TOPICS).await
    }

    /// The place a topic is to be: the one said, held to `by` opening it, or
    /// the usual workspace where nothing is, held to the same
    /// (`studio::whereto`): asked before anything is made or moved.
    async fn place_said(
        &self,
        workspace: Option<&str>,
        project: Option<&str>,
        by: &Principal,
    ) -> Result<Place> {
        let belongs =
            match (workspace.filter(|said| !said.is_empty()), project.filter(|said| !said.is_empty())) {
                (Some(_), Some(_)) => {
                    return Err(Error::invalid(
                        "a page is a workspace's or a project's, and not both: say `workspace` or `project`",
                    ));
                }
                (Some(workspace), None) => Belongs::Workspace(workspace),
                (None, Some(project)) => Belongs::Project(project),
                (None, None) => Belongs::Nothing,
            };
        match (belongs, whereto::opened(&self.studio, Goes::Page, belongs, by).await?) {
            (Belongs::Project(_), Some(project)) => Ok(Place::Project(project)),
            (_, Some(workspace)) => Ok(Place::Workspace(workspace)),
            (_, None) => Err(Error::invalid(
                "this factory has no workspace for a page to be in yet: its owner registers first",
            )),
        }
    }

    /// Makes a page, called `title`, with `body`, where it is said to be:
    /// a wiki of its own, after every page there is. It has a discussion
    /// where `discussion` says so or a `status` is said (`open` or
    /// `standing`: a question is a discussion), and none otherwise.
    pub async fn make(
        &self,
        title: &str,
        body: &str,
        (workspace, project): (Option<&str>, Option<&str>),
        made: (Option<&str>, bool),
        by: &Principal,
    ) -> Result<Value> {
        self.make_with(title, body, (workspace, project), made, Map::new(), by).await
    }

    /// The same, with `more` of what a page holds (its icon) written as it is made.
    pub(crate) async fn make_with(
        &self,
        title: &str,
        body: &str,
        (workspace, project): (Option<&str>, Option<&str>),
        made: (Option<&str>, bool),
        more: Map<String, Value>,
        by: &Principal,
    ) -> Result<Value> {
        by.require("records:write")?;
        let title = kernel::topics::titled(title).map_err(Error::invalid)?;
        let status = kernel::topics::made_status(made.0).map_err(Error::invalid)?;
        let place = self.place_said(workspace, project, by).await?;
        let table = self.table(by).await?;
        table.may_change(by)?;
        make_in(self, &table, (title, body, status, made.1), (place, None), more, by).await
    }

    /// The topic `named` names: its id, or its title whatever its capitals.
    pub async fn find(&self, named: &str, by: &Principal) -> Result<Record> {
        by.require("records:read")?;
        if let Some(shelved) = self.shelved(named, by).await? {
            return Err(shelved.refused("moved, followed, answered or given visuals as a page of a wiki is"));
        }
        let table = self.studio.collections.get(FACTORY, TOPICS).await.map_err(|_| none(named))?;
        table.may_read(by)?;
        if named.starts_with(&format!("{FACTORY}-{TOPICS}-")) {
            return self.studio.records.get(named, by).await;
        }
        let key = kernel::topics::title_key(named);
        let called: Vec<Record> = self
            .studio
            .collections
            .records(&table)
            .await?
            .into_iter()
            // A part's row is called by its kind's word, as many are: it is found by its id alone (card 905, B3).
            // So is a branch, called by its page's title (card 1221, P7).
            .filter(|record| !kernel::topics::branch::apart(&record.data))
            .filter(|record| kernel::topics::title_key(&Topic::read(&record.data).title) == key)
            // Found by its place, as a page is read (decision 0012, D5).
            .filter(|record| by.opens.row_opened(FACTORY, TOPICS, &record.data))
            .collect();
        match called.as_slice() {
            [one] => Ok(one.clone()),
            [] => Err(none(named)),
            several => Err(Error::conflict(format!(
                "{} pages are called `{named}`: say which by its id ({})",
                several.len(),
                several.iter().map(|record| record.id.as_str()).collect::<Vec<_>>().join(", ")
            ))),
        }
    }

    /// Every topic, as it is handed out, with how many replies each has.
    /// And the pages of every library they may read, after them (`shelf`).
    pub async fn list(&self, by: &Principal) -> Result<Vec<Value>> {
        by.require("records:read")?;
        let mut pages = Vec::new();
        let mut held = Default::default();
        if let Ok(table) = self.studio.collections.get(FACTORY, TOPICS).await {
            table.may_read(by)?;
            let replies = self.studio.records.commented(FACTORY, TOPICS, by).await?;
            let records = self.studio.collections.records(&table).await?;
            // A part's row is drawn nowhere until its project's tree is (card 905, B3); and a page is listed by its
            // place (decision 0012, D5).
            // Nor is a branch, which is reached from its page (card 1221, P7).
            let records = records.iter().filter(|record| !kernel::topics::branch::apart(&record.data));
            let records: Vec<&Record> =
                records.filter(|record| by.opens.row_opened(FACTORY, TOPICS, &record.data)).collect();
            held = libraryheld::listed_holders(records.iter().copied());
            pages.extend(records.into_iter().map(|record| {
                let mut topic = shown(record);
                topic["replies"] = json!(replies.get(&record.id).copied().unwrap_or(0));
                topic
            }));
        }
        let mut shelf = self.shelf(by).await?;
        // A library placed among the pages is listed under the page that holds it, for whoever reads that page (card 1474).
        libraryheld::place_listed(&mut shelf, &held);
        pages.extend(shelf);
        Ok(pages)
    }

    /// A topic whole: its row, its replies, oldest first, each with what
    /// it answers, where it is in its wiki (`path`, the pages above it from
    /// its wiki down, each its id and title) and the pages directly under
    /// it (`pages`, in the order they stand, each with how it stands).
    pub async fn read(&self, named: &str, by: &Principal) -> Result<Value> {
        if let Some(shelved) = self.shelved(named, by).await? {
            return self.read_shelved(shelved, by).await;
        }
        let record = self.find(named, by).await?;
        let (path, under) = self.whereabouts(&record.id).await?;
        let replies = self.replies(&record.id).await?;
        let (branches, branched) = self.branches_beside(&record).await?;
        Ok(json!({
            "page": shown(&record), "replies": replies, "path": path, "pages": under,
            "branches": branches, "branched": branched,
        }))
    }

    /// What was said on a page, oldest first, each with what it answers: what it is read with.
    async fn replies(&self, id: &str) -> Result<Vec<Value>> {
        self.said_on(id, &self.journal).await
    }

    /// What was said on a library's document, as `replies`, from the journal of its project: and, where it was moved
    /// (card 735), under the ids it had too, until the keeper of histories has kept those lines under its new one
    /// (`studio::Collections::carry_lines`), each once.
    pub(crate) async fn document_replies(&self, record: &Record) -> Result<Vec<Value>> {
        let journal = self.studio.collections.journal_of(&record.project);
        let mut said = self.said_on(&record.id, &journal).await?;
        for was in were(&journal, &record.id).await? {
            for one in self.said_on(&was, &journal).await? {
                if !said.iter().any(|had| had["seq"] == one["seq"]) {
                    said.push(one);
                }
            }
        }
        said.sort_by_key(|one| one["seq"].as_u64());
        Ok(said)
    }

    /// What was said on the record `id`, oldest first, with what `journal` says was said a moment ago.
    async fn said_on(&self, id: &str, journal: &Journal) -> Result<Vec<Value>> {
        let lines = self.studio.collections.history(id).await?;
        let mut replies: Vec<Value> =
            lines.iter().filter(|line| line.topic == studio::records::COMMENTED).map(reply_of).collect();
        // What was said a moment ago, which the keeper of histories has not
        // written yet: so that whoever replied reads what they said.
        let query = journal::EventQuery {
            after: lines.last().map_or(0, |line| line.seq),
            topics: studio::records::COMMENTED.to_string(),
            limit: 500,
            newest_first: true,
            ..Default::default()
        };
        for event in journal.read(query).await?.into_iter().rev() {
            if event.data.get("id").and_then(Value::as_str) == Some(id) {
                let actor = event.source.actor.clone().unwrap_or_default();
                let who = actor.split_once(':').map_or(actor.as_str(), |(_, name)| name).to_string();
                replies.push(json!({
                    "seq": event.seq, "parent": event.data.get("parent"), "by": event.source.actor,
                    "who": who, "body": event.data.get("body"), "at": event.ts,
                    "on": event.data.get(studio::records::ANCHOR),
                    "resolved": event.data.get(studio::records::RESOLVED),
                }));
            }
        }
        Ok(replies)
    }

    /// The pages above `id` from its wiki down, and those directly under it,
    /// each its id and title (and of those under it, how it stands): what a
    /// page's page draws, and what an agent asked there is told of it.
    pub async fn whereabouts(&self, id: &str) -> Result<(Vec<Value>, Vec<Value>)> {
        let table = self.studio.collections.get(FACTORY, TOPICS).await?;
        let (pages, lines) = self.pages(&table).await?;
        let tree = Tree::read(&lines);
        let page = |id: &str| pages.iter().find(|page| page.id == id);
        let said = |id: &str, more: bool| {
            let mut said = json!({ "id": id, "title": page(id).map(tree::Page::title) });
            if more {
                said["status"] = json!(page(id).and_then(|page| kernel::topics::status_of(&page.cells)));
                // Its block taken out of the body (card 905, B1): who took it out, nothing where that is not known.
                if let Some(by) = page(id).and_then(|page| page.text(kernel::topics::UNPLACED)) {
                    said["unplaced"] = json!((by != kernel::topics::UNPLACED_BY_NOBODY).then_some(by));
                }
            }
            said
        };
        let path = tree.path(id);
        let above = path[..path.len().saturating_sub(1)].iter().map(|id| said(id, false)).collect();
        let under = tree.beside(Some(id)).iter().map(|line| said(&line.id, true)).collect();
        Ok((above, under))
    }

    /// Says something in a page's discussion, under the reply it answers or
    /// the page itself: the number it was said at. A page whose discussion is
    /// off refuses it (`Revised::quiet`, asked of every door).
    pub async fn reply(&self, named: &str, body: &str, parent: Option<u64>, by: &Principal) -> Result<u64> {
        let record = match self.shelved(named, by).await? {
            Some(shelf::Shelved::Document(_, record)) => *record,
            Some(other) => return Err(other.refused("replied to: what is said is said on its documents")),
            None => self.find(named, by).await?,
        };
        Ok(self.studio.records.reply(&record.id, body, parent, by, None).await?.1)
    }

    /// Writes a topic's own cells and says what is said of that, in one
    /// write, under the topic's turn.
    async fn own(
        &self,
        named: &str,
        by: &Principal,
        change: impl FnOnce(&mut Map<String, Value>) -> Result<Option<(&'static str, Value)>>,
    ) -> Result<Value> {
        by.require("records:write")?;
        let found = self.page(named, by).await?;
        // Before the turn is taken, so that a write refused never holds it.
        not_a_part(&found)?;
        let _turn = self.studio.collections.changing(&found.id).await;
        let (table, mut record) = self.studio.collections.record(&found.id).await?;
        table.may_change(by)?;
        held_as_page(&table, &mut record.data);
        let Some((topic, more)) = change(&mut record.data)? else {
            return Ok(shown_of(&table, &record));
        };
        let source = Source::actor(by.actor()).taking(table.reads.as_deref());
        let said = |record: &Record| {
            let mut data = revised::about_of(record);
            data["by"] = json!(by.actor());
            for (key, value) in more.as_object().into_iter().flatten() {
                data[key] = value.clone();
            }
            vec![Say::new(topic, (source.clone(), data))]
        };
        let record = self.studio.collections.put_saying(&table, record, said).await?;
        Ok(shown_of(&table, &record))
    }

    /// Whether `by` may follow the page `id` (`follows`), or follow it no
    /// longer: asked before anything of a follow is written, so that what is
    /// refused leaves nothing half done.
    pub async fn may_follow(&self, id: &str, follows: bool, by: &Principal) -> Result<()> {
        by.require("records:write")?;
        let (table, mut page) = self.studio.collections.record(id).await?;
        table.may_change(by)?;
        not_a_part(&page)?;
        held_as_page(&table, &mut page.data);
        if follows && !kernel::topics::discussion_of(&page.data) {
            let title = Topic::read(&page.data).title;
            return Err(Error::invalid(kernel::topics::no_discussion(brand::CLI, &title, id)));
        }
        Ok(())
    }

    /// Whoever asks follows a page's discussion, or follows it no longer:
    /// only a page that has one is begun to be followed.
    pub async fn follow(&self, named: &str, follows: bool, by: &Principal) -> Result<Value> {
        if by.kind == PrincipalKind::Agent {
            return Err(Error::invalid(
                "an agent follows no page: it is asked in one by being named in a reply",
            ));
        }
        let actor = by.actor();
        self.own(named, by, move |data| {
            let mut followers = Topic::read(data).followers;
            if followers.contains(&actor) == follows {
                return Ok(None);
            }
            if follows && !kernel::topics::discussion_of(data) {
                let title = Topic::read(data).title;
                return Err(Error::invalid(kernel::topics::no_discussion(brand::CLI, &title, named)));
            }
            followers.retain(|one| *one != actor);
            if follows {
                followers.push(actor);
            }
            data.insert("followers".into(), json!(followers));
            Ok(Some(("topic.followed", json!({ "follows": follows }))))
        })
        .await
    }

    /// Marks the reply said at `reply` as what answered a topic, which is
    /// then answered, in one write; or, with nothing, opens it again. A
    /// topic with no status is no question, and is refused either way:
    /// marking an answer is not how one is given a status.
    pub async fn answered(&self, named: &str, reply: Option<u64>, by: &Principal) -> Result<Value> {
        by.require("records:write")?;
        let found = self.page(named, by).await?;
        // How it stands is read under its turn, so that a status taken
        // away meanwhile is not given back by marking an answer.
        let _turn = self.studio.collections.changing(&found.id).await;
        let (table, mut now) = self.studio.collections.record(&found.id).await?;
        held_as_page(&table, &mut now.data);
        let title = Topic::read(&now.data).title;
        if !kernel::topics::discussion_of(&now.data) {
            return Err(Error::invalid(kernel::topics::no_discussion(brand::CLI, &title, &now.id)));
        }
        if kernel::topics::status_of(&now.data).is_none() {
            return Err(Error::invalid(kernel::topics::not_a_question(brand::CLI, &title, &now.id)));
        }
        let mut fields = Map::new();
        match reply {
            Some(reply) => {
                // A reply said a moment ago may not be a line of the history yet (`Records::said_on`).
                if !self.studio.records.said_on(&now, reply).await? {
                    return Err(Error::not_found(format!(
                        "nothing was said in `{title}` at {reply}: what answered a page is one of its replies"
                    )));
                }
                fields.insert("status".into(), json!("answered"));
                fields.insert("answer".into(), json!(reply.to_string()));
            }
            None => {
                fields.insert("status".into(), json!(OPEN));
                fields.insert("answer".into(), Value::Null);
            }
        }
        let record = match self.studio.records.checked(&found.id, fields, by).await? {
            Checking::Same(record) => *record,
            Checking::Change(checked) => self.studio.records.write(*checked, by, None).await?,
        };
        Ok(shown_of(&table, &record))
    }

    /// Saves what a topic's page says of it, as the page saves itself while
    /// it is written (`PATCH /api/topics/{id}`): `fields` as any change of
    /// its row has them, `base` what the page began from of each document
    /// it saves (its body, its summary), and the `sitting` it is part of
    /// (`kernel::topics::folds`). Where a document was changed elsewhere
    /// meanwhile (another person, an agent's whole text), the two are put
    /// together a line at a time (`kernel::merged`). Where both changed the
    /// same lines differently nothing is written, and never both kept
    /// silently: each such document is handed back (`conflicts`) with what
    /// it says now (`there`) and its places (`kernel::merged::places`),
    /// each place both changed with both sides, for whoever saves to
    /// choose and save again from what is there now.
    ///
    /// What the same sitting saved itself since its base is no change made
    /// elsewhere (`rooms`, `live::Rooms::own`): a page saves as it is typed,
    /// and what it sends now is newer than anything it sent before, however
    /// the daemon came to keep that (a library's document as its file reads
    /// it back). Only a save written as it was sent is taken so: one put
    /// together with a change made elsewhere is merged with again, so that the
    /// change is not lost (card 847).
    pub async fn save(
        &self,
        rooms: &live::Rooms,
        named: &str,
        mut fields: Map<String, Value>,
        base: &Map<String, Value>,
        sitting: Option<String>,
        by: &Principal,
    ) -> Result<(Record, Map<String, Value>)> {
        by.require("records:write")?;
        // A row's page (card 1114): saved as the row's field.
        if let Some((_, row)) = self.row_paged(named, by).await? {
            return self.save_row(rooms, &row, fields, base, sitting, by).await;
        }
        let found = match self.shelved(named, by).await? {
            Some(shelf::Shelved::Document(_, record)) => *record,
            Some(other) => return Err(other.refused("written: what it says is its documents'")),
            None => self.find(named, by).await?,
        };
        let _turn = self.studio.collections.changing(&found.id).await;
        let (table, now) = self.studio.collections.record(&found.id).await?;
        table.may_change(by)?;
        // What a page's cover may be, as the topics' model holds it at every door: a document's is held here.
        if table.store == studio::Store::Documents {
            let mut held = now.data.clone();
            held.extend(fields.clone());
            for name in fields.keys() {
                kernel::topics::fits(&held, name).map_err(Error::invalid)?;
            }
        }
        let sent = fields.clone();
        let mut conflicts = Map::new();
        for field in ["body", "summary"] {
            let (Some(Value::String(mine)), Some(Value::String(began))) =
                (fields.get(field), base.get(field))
            else {
                continue;
            };
            let there = now.data.get(field).and_then(Value::as_str).unwrap_or_default();
            if there == began || there == mine {
                continue;
            }
            if sitting.as_deref().is_some_and(|sitting| rooms.own(&found.id, field, sitting, there)) {
                continue;
            }
            // A change of sub-page blocks alone, on either side, never conflicts (card 905, B1).
            if field == "body"
                && let Some(text) = self.blocks_merged(&table, &found.id, (began, mine, there)).await?
            {
                fields.insert(field.to_string(), json!(text));
                continue;
            }
            let merged = kernel::merged::merge_both(began, mine, there);
            if merged.conflicts > 0 {
                conflicts.insert(
                    field.to_string(),
                    json!({ "there": there, "places": kernel::merged::places(began, mine, there) }),
                );
            }
            fields.insert(field.to_string(), json!(merged.text));
        }
        if !conflicts.is_empty() {
            return Ok((now, conflicts));
        }
        // Each document written as it was sent: what it reads as now is that sitting's own.
        let unmerged: Vec<&str> = ["body", "summary"]
            .into_iter()
            .filter(|field| fields.get(*field).is_some() && fields.get(*field) == sent.get(*field))
            .collect();
        let says = fields.clone();
        let record = match self.studio.records.checked(&found.id, fields, by).await? {
            Checking::Same(record) => *record,
            Checking::Change(checked) => {
                let _asked = revised::asking(self.journal.factory(), &found.id, sitting.clone(), &says);
                self.studio.records.write(*checked, by, None).await?
            }
        };
        let (_, kept) = self.studio.collections.record(&found.id).await?;
        for field in ["body", "summary"].into_iter().filter(|field| says.contains_key(*field)) {
            let read = kept.data.get(field).and_then(Value::as_str).unwrap_or_default();
            rooms.wrote(&found.id, field, sitting.as_deref().filter(|_| unmerged.contains(&field)), read);
        }
        Ok((record, conflicts))
    }

    /// Joins the document `field` of a topic open to be written by several at
    /// once (`live`): the text the room's steps go from and the version it is
    /// at, the steps since, the version they come to, and who is here. `client` is the page that joins. Where it was
    /// written by another door since and somebody is in it, what they bring of that is waited for a moment.
    pub async fn join(
        &self,
        rooms: &live::Rooms,
        named: &str,
        (field, client): (&str, &str),
        by: &Principal,
    ) -> Result<Value> {
        let until = self.journal.now_ms() + live::BROUGHT_WITHIN_MS;
        loop {
            // What is kept is read again each time: what is waited for may be a save.
            let stirred = rooms.stirred();
            let (record, field) = match self.row_paged(named, by).await? {
                Some((_, row)) => (row, rowpage::paged_field(field)?),
                None => (self.page(named, by).await?, live_field(field)?),
            };
            let saved = record.data.get(field).and_then(Value::as_str).unwrap_or_default();
            let now = self.journal.now_ms();
            if let Some(joined) = rooms.join((&record.id, field), saved, client, now, now >= until) {
                return Ok(self.joined(rooms, &record.id, field, &joined));
            }
            tokio::select! {
                () = stirred => {}
                () = self.journal.clock().sleep_until(until) => {}
            }
        }
    }

    /// What a page that joins a document is answered.
    fn joined(&self, rooms: &live::Rooms, id: &str, field: &str, joined: &live::Joined) -> Value {
        json!({
            "page": id, "field": field, "room": joined.room, "base": joined.base, "based": joined.based, "doc": joined.doc,
            "version": joined.version, "steps": joined.steps.iter().map(stepped).collect::<Vec<_>>(),
            "here": rooms.present(id, self.journal.now_ms()),
        })
    }

    /// Steps of the document `field` of a topic, sent by the page `client`
    /// at `version` of the room `room`: taken, and passed on to whoever may read it
    /// (`topic.live.steps`, never kept); or what the page is to do first:
    /// take the steps it has not seen (`steps`, to `version`), join afresh
    /// (`rejoin`), or save (`save`).
    pub async fn send(
        &self,
        rooms: &live::Rooms,
        named: &str,
        (field, room, client, version): (&str, &str, &str, u64),
        (steps, took_out): (Vec<Value>, &[String]),
        by: &Principal,
    ) -> Result<Value> {
        by.require("records:write")?;
        if let Some((table, row)) = self.row_paged(named, by).await? {
            return self.send_row(rooms, (&table, &row), (field, room, client, version), steps, by).await;
        }
        let record = self.page(named, by).await?;
        // Steps taken into a part's row's room would be typing that is never kept (card 905, B3).
        not_a_part(&record)?;
        let (table, _) = self.studio.collections.record(&record.id).await?;
        table.may_change(by)?;
        let field = live_field(field)?;
        let saved = record.data.get(field).and_then(Value::as_str).unwrap_or_default();
        match rooms.send(&record.id, field, saved, (room, client), version, steps) {
            Ok((now, taken)) => {
                // Which sub-pages' blocks these steps took out, for the note that says so and the mark (card 905, B1).
                if field == "body" && !took_out.is_empty() {
                    placed::took_out(self.journal.factory(), &record.id, took_out, &by.actor());
                }
                let mut said = revised::about_of(&record);
                said["field"] = json!(field);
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
                "taken": false, "version": version, "steps": steps.iter().map(stepped).collect::<Vec<_>>(),
            })),
            Err(live::Refused::Unknown) => Ok(json!({ "taken": false, "rejoin": true })),
            Err(live::Refused::Full) => Ok(json!({ "taken": false, "save": true })),
        }
    }

    /// Says where the page `client` of whoever asks is in a topic (`here`:
    /// the document, its cursor and the other end of its selection, at a
    /// version), or that it went (`here` nothing): passed on to whoever may
    /// read the topic (`topic.live.here`), and held in memory alone.
    pub async fn here(
        &self,
        rooms: &live::Rooms,
        named: &str,
        client: &str,
        here: Option<live::Said>,
        by: &Principal,
    ) -> Result<Value> {
        if let Some((table, row)) = self.row_paged(named, by).await? {
            return self.here_row(rooms, (&table, &row), client, here, by).await;
        }
        let record = self.page(named, by).await?;
        let (table, _) = self.studio.collections.record(&record.id).await?;
        let mut said = revised::about_of(&record);
        match here {
            Some((field, anchor, head, version)) => {
                let field = field.as_deref().map(live_field).transpose()?.map(str::to_string);
                let now = live::Here {
                    client: client.to_string(),
                    actor: by.actor(),
                    name: by.name.clone(),
                    field,
                    anchor,
                    head,
                    version,
                    at: self.journal.now_ms(),
                    agent: by.kind == PrincipalKind::Agent,
                    writes: by.can("records:write") && table.may_change(by).is_ok(),
                    canvas: None,
                };
                for (key, value) in rooms.here(&record.id, now).as_object().into_iter().flatten() {
                    said[key] = value.clone();
                }
                said["gone"] = json!(false);
            }
            None => {
                rooms.gone(&record.id, client, self.journal.now_ms());
                said["client"] = json!(client);
                said["by"] = json!(by.actor());
                said["gone"] = json!(true);
            }
        }
        let source = Source::actor(by.actor()).taking(table.reads.as_deref());
        self.journal.pass_on("topic.live.here", source, said).await?;
        Ok(json!({ "here": rooms.present(&record.id, self.journal.now_ms()) }))
    }

    /// Each revision of a topic, oldest first, each with who made it by
    /// name (`who`), as a record's history names them.
    /// A library's document's are its file's history in its project's git (`filed`); its library and a folder of it
    /// have none.
    pub async fn revisions(&self, named: &str, by: &Principal) -> Result<Vec<Value>> {
        match self.shelved(named, by).await? {
            Some(shelf::Shelved::Document(library, record)) => {
                return self.filed(&library, &record, by).await;
            }
            Some(_) => return Ok(Vec::new()),
            None => {}
        }
        let record = self.find(named, by).await?;
        let id = record.id.clone();
        let mut revisions: Vec<Value> = self
            .journal
            .db()
            .call(move |connection| {
                connection
                    .prepare(
                        "SELECT nth, title, body, summary, by, through, at, branch, branch_name FROM topic_revisions \
                         WHERE topic = ?1 ORDER BY nth",
                    )?
                    .query_map([&id], |row| {
                        // The branch it was chosen from, where it was one (card 1221, P7), by its name as it was then.
                        let branch = row.get::<_, Option<String>>(7)?.map(|branch| {
                            json!({ "id": branch, "name": row.get::<_, Option<String>>(8).ok().flatten() })
                        });
                        Ok(json!({
                            "nth": row.get::<_, i64>(0)?, "title": row.get::<_, String>(1)?,
                            "body": row.get::<_, String>(2)?, "summary": row.get::<_, String>(3)?,
                            "by": row.get::<_, Option<String>>(4)?, "through": row.get::<_, Option<String>>(5)?,
                            "at": row.get::<_, i64>(6)?, "branch": branch,
                        }))
                    })?
                    .collect()
            })
            .await?;
        for revision in &mut revisions {
            let source = Source {
                actor: revision["by"].as_str().map(str::to_string),
                instance: revision["through"].as_str().map(str::to_string),
                ..Source::default()
            };
            revision["who"] = json!(studio::history::who(&self.studio.identity, &source).await);
        }
        Ok(revisions)
    }
}

/// The ids a library's document had before it was moved, the latest first, as `journal` (its project's) said.
async fn were(journal: &Journal, id: &str) -> Result<Vec<String>> {
    let query = journal::EventQuery {
        topics: "document.moved".to_string(),
        limit: 500,
        newest_first: true,
        ..Default::default()
    };
    let mut were: Vec<String> = Vec::new();
    let mut now = id.to_string();
    for event in journal.read(query).await? {
        if event.data.get("record").and_then(Value::as_str) == Some(now.as_str())
            && let Some(was) = event.data.get("was").and_then(Value::as_str)
        {
            now = was.to_string();
            were.push(now.clone());
        }
    }
    Ok(were)
}

/// A page's row as a page's is read, whatever it is a row of: a library's document says whether its discussion is on
/// as a page of a wiki does, which it reads as off where it says nothing (`typed::documents::discussion_of`).
fn held_as_page(table: &Collection, data: &mut Map<String, Value>) {
    if table.store == studio::Store::Documents {
        let on = typed::documents::discussion_of(data);
        data.insert(kernel::topics::DISCUSSION.into(), json!(on));
    }
}

/// A page as it is handed out: a topic's row, or a document of a library as the page it is.
fn shown_of(table: &Collection, record: &Record) -> Value {
    match table.store {
        studio::Store::Documents => shelf::shown(table, record, true),
        _ => shown(record),
    }
}

/// A document of a topic written by several at once: its body or its summary.
fn live_field(field: &str) -> Result<&'static str> {
    match field {
        "body" => Ok("body"),
        "summary" => Ok("summary"),
        other => Err(Error::invalid(format!(
            "a page is written together as its `body` or its `summary`, not `{other}`"
        ))),
    }
}

/// A step as it is handed to a page: the version it made, what it says, and which page sent it.
pub(crate) fn stepped(one: &live::Stepped) -> Value {
    json!({ "version": one.version, "step": one.step, "client": one.client })
}

/// Makes a topic of `table`, at `place`, under the page `under` where one
/// is said: after every row of the table, so after every page beside it.
async fn make_in(
    topics: &Topics,
    table: &Collection,
    (title, body, status, discussion): (String, &str, Option<&str>, bool),
    (place, under): (Place, Option<&str>),
    more: Map<String, Value>,
    by: &Principal,
) -> Result<Value> {
    let (workspace, project) = place.cells();
    let mut data = more;
    data.insert("title".into(), json!(title));
    data.insert("body".into(), json!(body));
    data.insert("status".into(), json!(status));
    data.insert(kernel::topics::DISCUSSION.into(), json!(discussion || status.is_some()));
    data.insert("workspace".into(), workspace);
    data.insert("project".into(), project);
    data.insert(PARENT.into(), json!(under));
    let collections = &topics.studio.collections;
    let last = collections.last_position(table).await?;
    let said = |record: &Record| {
        let about = studio::Records::about(record);
        vec![Say::new("record.created", (Source::actor(by.actor()).taking(table.reads.as_deref()), about))]
    };
    let record = collections.add_saying(table, data, last + 1.0, by, said).await?;
    Ok(shown(&record))
}

/// Where a topic is, as `topic.placed` says where it was.
fn said_place(place: &Place) -> String {
    match place {
        Place::Workspace(id) => format!("workspace:{id}"),
        Place::Project(id) => format!("project:{id}"),
    }
}

/// What is said of a topic that is not there.
fn none(named: &str) -> Error {
    Error::not_found(format!("there is no page `{named}`: `{} page list` says which there are", brand::CLI))
}

/// The keeper's own tables, by the name they are migrated under, with
/// how many steps of them this build knows; and each table, which goes
/// into a copy of the factory as it is.
pub const KNOWS: &[(&str, usize)] = &[("topics", kernel::topics::STEPS.len())];
/// A design's history and versions (`designs`, `design::history`) are kept beside them, and go too; so do the answers
/// to pages' questions (`decided`).
pub const TABLES_COPIED: &[&str] =
    &["topic_revisions", "design_revisions", "design_versions", "topic_decided"];

/// The keeper's own tables, each with how its rows are told apart by
/// project: a revision of a topic is the factory's, whatever project the
/// topic is of, since a topic is a row of the factory's own table; a
/// change or a version of a design is its project's, as its row says.
pub const APART: &[(&str, journal::apart::Told)] = &[
    ("topic_revisions", journal::apart::Told::Factory),
    ("design_revisions", journal::apart::Told::Says("project")),
    ("design_versions", journal::apart::Told::Says("project")),
    ("topic_decided", journal::apart::Told::Factory),
];

/// The categories' table is the topics' too: what `std/topics` declares.
pub const TABLES: &[&str] = &[TOPICS, CATEGORIES];

/// Refuses writing a part's row (card 905, B3), by any of the keeper's own doors: it is written by the keeper alone
/// until its project's tree is drawn, in the words every other door says it in (`studio::records`).
pub(crate) fn not_a_part(record: &Record) -> Result<()> {
    match kernel::topics::home_of(&record.data) {
        None => Ok(()),
        Some(_) => Err(Error::invalid(format!(
            "`{}`'s page is written once the project's tree is drawn",
            Topic::read(&record.data).title
        ))),
    }
}
