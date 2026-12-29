//! What is kept of each project's settings files, and the three doors:
//! looking (the file and the rows brought together where one moved),
//! exporting (the file asked for, written from the rows) and applying
//! (the file written into the rows).

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use journal::Writing;
use kernel::{Error, Principal, Result, Source};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use studio::laid::{Refused, Wanted};
use studio::{Collection, Record, Store, Studio};

use crate::file::{self, Change, Kind, Rows, Said, Table};
use crate::versions::{self, Version};

/// Where what is kept of a project's settings files is, in the journal
/// that keeps its records: under `<project>/<kind>`.
pub const NAMESPACE: &str = "settings";

/// What is kept of one file of a project's: which version of the rows it
/// was last written from or applied as, and what it said of them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    pub version: i64,
    /// What it said beyond its kind and version (`file::body`).
    pub body: String,
    /// Who last wrote the rows it says, as an actor.
    #[serde(default)]
    pub by: String,
    #[serde(default)]
    pub at: i64,
    /// What it said when it was last said to differ, so that is said once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub differs: Option<String>,
    /// The versions the rows have been at lately, and what changed at each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub versions: Vec<Version>,
}

/// A file as it is now: what the rows say, and what is on the disk.
#[derive(Clone, Debug, Serialize)]
pub struct Shown {
    pub kind: String,
    pub path: String,
    /// The version the rows are at, as the file says it.
    pub version: i64,
    /// The file as the rows say it now.
    pub text: String,
    /// Whether the file is kept with the rows: asked for once, and
    /// written whenever they change since.
    pub kept: bool,
    /// Whether the file on the disk says what the rows do.
    pub same: bool,
    /// The versions the rows have been at lately, the latest last.
    pub versions: Vec<Version>,
}

/// What applying a file came to.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Applied {
    pub kind: String,
    pub path: String,
    pub version: i64,
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
    /// The file as it was written again, as the rows now say it.
    pub text: String,
}

/// What a look at a file and its rows came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Looked {
    /// The project never asked for this file.
    NotKept,
    /// The file says what the rows do.
    Same,
    /// The rows changed, and the file was written from them.
    Written(i64),
    /// The file was changed and not applied, or both were changed.
    Differs { rows: bool },
    /// The file was changed and is followed: applied, at this version.
    Applied(i64),
    /// The file was changed and is followed, and was refused.
    Refused,
}

/// The settings files of every project, as one keeper.
#[derive(Clone)]
pub struct Settings {
    studio: Studio,
    /// What says whether a cell that names a behaviour or a behaviour
    /// names one there is ([`crate::named`]); nothing is checked so
    /// without it.
    pub(crate) engine: Option<runner::Engine>,
    /// One turn for each project: a look, an export and an apply of one
    /// project's files never meet.
    turns: Arc<Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>>,
}

/// Who did something, as an event names them: a key as itself.
fn actor_of(by: &Principal) -> String {
    match &by.key {
        Some(key) => format!("key:{key}"),
        None => by.actor(),
    }
}

impl Settings {
    pub fn new(studio: &Studio) -> Settings {
        Settings { studio: studio.clone(), engine: None, turns: Arc::default() }
    }

    /// The same, checking with `engine` that what a file names is there.
    pub fn naming(mut self, engine: &runner::Engine) -> Settings {
        self.engine = Some(engine.clone());
        self
    }

    pub(crate) fn studio(&self) -> &Studio {
        &self.studio
    }

    async fn turn(&self, project: &str) -> tokio::sync::OwnedMutexGuard<()> {
        let turn = self.turns.lock().expect("settings turns").entry(project.to_string()).or_default().clone();
        turn.lock_owned().await
    }

    fn key(project: &str, kind: &Kind) -> String {
        format!("{project}/{}", kind.name)
    }

    /// What is kept of a file of `project`'s, where it was ever asked for.
    pub async fn kept(&self, project: &str, kind: &Kind) -> Result<Option<Kept>> {
        let journal = self.studio.collections.journal_of(project);
        let kept = journal.kv_get(NAMESPACE, &Self::key(project, kind)).await?;
        Ok(kept.and_then(|kept| serde_json::from_value(kept).ok()))
    }

    /// A table declared by another blueprint, or with a guard removed,
    /// cannot supply instructions to the supervised instance.
    pub fn guarded_reminders(table: &Collection) -> bool {
        let scopes = kernel::principal::watcher_scopes();
        table.owner.as_deref() == Some("std/keep-moving")
            && table.takes.as_deref() == Some("admin")
            && ["title", "find", "ask", "work", "minutes", "every", "asks", "tell", "on"]
                .iter()
                .all(|name| table.field(name).is_some_and(|field| scopes.iter().all(|s| field.takes.has(s))))
    }

    /// The application and a project importing its rules use the same table.
    /// Only the application project runs the watcher.
    pub async fn ensure_reminders(&self, project: &str, by: &Principal) -> Result<()> {
        by.require("projects:write")?;
        let tables = &self.studio.collections;
        let application = self.studio.projects.is_application(project);
        let existing = tables.find(project, "reminders").await?;
        if existing.is_none() || (application && !existing.as_ref().is_some_and(Self::guarded_reminders)) {
            let mut table = json!({
                "fields": {
                    "title":{"type":"text"}, "find":{"type":"text"}, "ask":{"type":"text"},
                    "work":{"type":"text"}, "minutes":{"type":"number"}, "every":{"type":"number"},
                    "asks":{"type":"number"}, "tell":{"type":"text"}, "on":{"type":"flag"}
                },
                "anew":true, "by_hand":true, "views":{"all":{"kind":"table"}}
            });
            if application {
                kernel::principal::may_direct_watcher(by)?;
                table["takes"] = json!("admin");
                for field in table["fields"].as_object_mut().unwrap().values_mut() {
                    field["takes"] = json!(kernel::principal::watcher_scopes());
                }
                // Never carry an opt-in from the formerly unguarded table.
                // Do this before declaring it protected so a restart retries it.
                if let Some(old) = existing.filter(|t| t.owner.as_deref() == Some("std/keep-moving")) {
                    for row in tables.records(&old).await? {
                        if row.data.get("find") == Some(&json!("watcher")) {
                            self.studio
                                .records
                                .update(&row.id, Map::from_iter([("on".into(), json!(false))]), by, None)
                                .await?;
                        }
                    }
                }
            }
            let spec = studio::declared(table.as_object().unwrap(), "")?;
            tables.ensure(project, "reminders", spec, Some("std/keep-moving"), &Principal::system()).await?;
        }
        Ok(())
    }

    /// Gives `project` the table a file of `kind` says where it is one a
    /// project is given only as it is first asked for: how long its runs
    /// are kept (`crate::runs_kept`), how its work is run
    /// (`crate::run_mode`) or its reminders, as its file is written or applied,
    /// by whoever may change the project.
    async fn given(&self, project: &str, kind: &Kind, by: &Principal) -> Result<()> {
        if kind.tables == ["reminders"] {
            self.ensure_reminders(project, by).await?;
        }
        if kind.tables == [typed::runs_kept::TABLE] {
            by.require("projects:write")?;
            crate::runs_kept::given(&self.studio, project).await?;
        }
        if kind.tables == [typed::run_mode::TABLE] {
            by.require("projects:write")?;
            crate::run_mode::given(&self.studio, project).await?;
        }
        Ok(())
    }

    /// The tables of `project` a file of `kind` says, with their rows.
    /// One kept private is left out: a file is read by whoever reads the
    /// project's files. So is one kept outside the factory's database.
    async fn tables(&self, project: &str, kind: &Kind) -> Result<Vec<(Collection, Vec<Record>)>> {
        let mut tables = Vec::new();
        for name in kind.tables {
            let Some(collection) = self.studio.collections.find(project, name).await? else { continue };
            if collection.reads.is_some() || collection.store != Store::Local {
                continue;
            }
            let records = self.studio.collections.records(&collection).await?;
            tables.push((collection, records));
        }
        Ok(tables)
    }

    fn said(tables: &[(Collection, Vec<Record>)], columns: Option<Vec<String>>) -> Rows {
        let tables = tables.iter().map(|(collection, records)| file::table_of(collection, records)).collect();
        Rows { columns, colours: None, tables, channel: None, blocked_start: None, freed: None }
    }

    /// What a file of `kind` says of `project`'s rows now: the tables, the
    /// board's columns where it says them, and where the fleet reports
    /// where it says that ([`crate::reports`]).
    async fn rows_now(&self, project: &str, kind: &Kind, tables: &[(Collection, Vec<Record>)]) -> Rows {
        let mut said = Self::said(tables, self.columns(project, kind).await);
        if kind.channel {
            said.channel = self.channel_said(project).await;
        }
        if kind.columns {
            said.blocked_start = self.blocked_start(project).await;
            said.freed = self.freed(project).await;
            if said.columns.is_some() {
                said.colours =
                    self.studio.board.colours(project).await.ok().filter(|colours| !colours.is_empty());
            }
        }
        said
    }

    /// What drawing the board's columns as `wanted` changes of the colours
    /// chosen of them, where the file says their colours: a column drawn
    /// otherwise than it is chosen so, and one it leaves out that was
    /// chosen a colour drawn as its board declares again. Refused, before
    /// anything is written, for a column the board will not have.
    async fn colours_wanted(
        &self,
        project: &str,
        wanted: &[(String, String)],
        (now, columns): (&Rows, &[String]),
    ) -> std::result::Result<Map<String, Value>, String> {
        let drawn: BTreeMap<&str, &str> =
            now.colours.iter().flatten().map(|(column, hue)| (column.as_str(), hue.as_str())).collect();
        let board = self.studio.collections.find(project, typed::BOARD).await.ok().flatten();
        let status = board.as_ref().and_then(|board| board.field(typed::boarded::COLUMN));
        let mut changes = Map::new();
        for (column, hue) in wanted {
            typed::boarded::check_status(columns, column).map_err(|why| why.message)?;
            if drawn.get(column.as_str()) != Some(&hue.as_str()) {
                changes.insert(column.clone(), json!(hue));
            }
        }
        let chosen = status.map(|status| status.colours_chosen.keys().cloned().collect::<Vec<_>>());
        for column in chosen.unwrap_or_default() {
            if columns.contains(&column) && !wanted.iter().any(|(said, _)| *said == column) {
                changes.insert(column, Value::Null);
            }
        }
        Ok(changes)
    }

    /// The board's dependency, by its field's name, and what moving a card
    /// it says is blocked to where cards are begun does; nothing where the
    /// board has none.
    async fn dependency(&self, project: &str) -> Option<(String, typed::depends::Start)> {
        let board = self.studio.collections.find(project, typed::BOARD).await.ok()??;
        let pair = typed::depends::pair(&board.fields)?;
        Some((pair.by.clone(), board.field(&pair.by).map(typed::depends::Start::of).unwrap_or_default()))
    }

    /// What the board's file says of a blocked card's start: nothing for
    /// the usual (`allow`), as a file says nothing of what is as it always was.
    async fn blocked_start(&self, project: &str) -> Option<String> {
        let (_, start) = self.dependency(project).await?;
        (start != typed::depends::Start::Allow).then(|| start.word().to_string())
    }

    /// What the board's file says of a card freed: `ready` where the board
    /// moves it there; nothing for the usual.
    async fn freed(&self, project: &str) -> Option<String> {
        let board = self.studio.collections.find(project, typed::BOARD).await.ok()??;
        let pair = typed::depends::pair(&board.fields)?;
        board.field(&pair.by).and_then(typed::depends::Freed::moving).map(|freed| freed.to.clone())
    }

    /// The board's columns, where a file of `kind` says them and the
    /// project has a board kept in the factory's database.
    async fn columns(&self, project: &str, kind: &Kind) -> Option<Vec<String>> {
        if !kind.columns {
            return None;
        }
        let board = self.studio.collections.find(project, typed::BOARD).await.ok()??;
        if board.store != Store::Local {
            return None;
        }
        self.studio.board.columns(project).await.ok()
    }

    /// The file as it is on the disk, where it is there.
    async fn disk(&self, project: &str, kind: &Kind) -> Option<String> {
        self.studio.projects.read(project, &file::path_of(kind, project)).await.ok()
    }

    async fn put_file(&self, project: &str, kind: &Kind, text: &str) -> Result<()> {
        self.studio
            .projects
            .write(project, &file::path_of(kind, project), text, &Principal::system())
            .await
            .map(|_| ())
    }

    /// Keeps `kept` of the file, and says `said` with it, as one write.
    async fn keep(&self, project: &str, kind: &Kind, kept: &Kept, said: Option<(&str, Value)>) -> Result<()> {
        let (key, kept) = (Self::key(project, kind), json!(kept));
        let said = said.map(|(topic, data)| (topic.to_string(), data));
        let journal = self.studio.collections.journal_of(project);
        journal
            .write(move |writing: &mut Writing<'_>| {
                writing.keep(NAMESPACE, &key, &kept)?;
                if let Some((topic, data)) = said {
                    writing.say(&topic, Source::actor("system"), data)?;
                }
                Ok(())
            })
            .await
            .map(|_| ())
    }

    /// The file of `kind` as `project`'s rows say it now, and whether the
    /// file on the disk says the same; for whoever may read records.
    pub async fn show(&self, project: &str, kind: &Kind, by: &Principal) -> Result<Shown> {
        by.require("records:read")?;
        self.studio.projects.get(project).await?;
        let tables = self.tables(project, kind).await?;
        let kept = self.kept(project, kind).await?;
        let said = self.rows_now(project, kind, &tables).await;
        let version = match &kept {
            Some(kept) if kept.body == file::body(&said) => kept.version,
            Some(kept) => kept.version + 1,
            None => 1,
        };
        let text = file::render(kind, project, version, &said);
        let same = self.disk(project, kind).await.as_deref() == Some(text.as_str());
        Ok(Shown {
            kind: kind.name.into(),
            path: file::path_of(kind, project),
            version,
            text,
            same,
            versions: kept.as_ref().map(|kept| kept.versions.clone()).unwrap_or_default(),
            kept: kept.is_some(),
        })
    }

    /// Writes the file of `kind` from `project`'s rows, and keeps it with
    /// them from then on. A file there that says what the rows do not,
    /// and was not written from them, is not written over unless `over`.
    pub async fn export(&self, project: &str, kind: &Kind, by: &Principal, over: bool) -> Result<Shown> {
        by.require("records:read")?;
        by.require("projects:write")?;
        self.studio.projects.get(project).await?;
        let _turn = self.turn(project).await;
        self.given(project, kind, by).await?;
        let tables = self.tables(project, kind).await?;
        if tables.is_empty() {
            return Err(Error::not_found(format!(
                "`{project}` has none of the tables a {} file says ({}), so there is nothing to write",
                kind.name,
                kind.tables.join(", ")
            )));
        }
        let said = self.rows_now(project, kind, &tables).await;
        let body = file::body(&said);
        let kept = self.kept(project, kind).await?;
        let path = file::path_of(kind, project);
        if !over && let Some(there) = self.disk(project, kind).await {
            let collections: Vec<Collection> =
                tables.iter().map(|(collection, _)| collection.clone()).collect();
            let theirs = file::read(kind, &there, &collections)
                .ok()
                .map(|read| file::body(&with_unnamed(read, &said)));
            let ours = [Some(&body), kept.as_ref().map(|kept| &kept.body)];
            if !ours.contains(&theirs.as_ref()) {
                return Err(Error::conflict(format!(
                    "`{path}` of `{project}` says what its rows do not, and was not written from them: apply it to \
                     have the rows say it (`{cli} settings apply {project} {kind}`), or write the rows over it with \
                     `--over`",
                    cli = brand::CLI,
                    kind = kind.name
                )));
            }
        }
        let version = match &kept {
            Some(kept) if kept.body == body => kept.version,
            Some(kept) => kept.version + 1,
            None => 1,
        };
        let text = file::render(kind, project, version, &said);
        self.put_file(project, kind, &text).await?;
        let now = self.studio.collections.journal_of(project).now_ms();
        let was = kept.map(|kept| kept.versions).unwrap_or_default();
        let wrote =
            Version { version, by: actor_of(by), at: now, said: vec!["was written from the rows".into()] };
        let versions =
            if was.iter().any(|kept| kept.version == version) { was } else { versions::with(was, wrote) };
        let kept =
            Kept { version, body, by: actor_of(by), at: now, differs: None, versions: versions.clone() };
        let data = json!({ "project": project, "kind": kind.name, "path": path, "version": version });
        self.keep(project, kind, &kept, Some(("settings.written", data))).await?;
        Ok(Shown { kind: kind.name.into(), path, version, text, kept: true, same: true, versions })
    }

    /// Applies `text` as `project`'s file of `kind` (what is on the disk,
    /// where none is handed), as `by`: every row it adds, changes and takes
    /// away, in one write, or none. A file written from an earlier version
    /// than the rows are at, or while they changed, is refused unless
    /// `over`.
    pub async fn apply(
        &self,
        project: &str,
        kind: &Kind,
        text: Option<&str>,
        by: &Principal,
        over: bool,
    ) -> Result<Applied> {
        by.require("records:write")?;
        self.studio.projects.get(project).await?;
        let _turn = self.turn(project).await;
        self.apply_held(project, kind, text, by, over).await
    }

    /// [`Settings::apply`], by whoever holds the project's turn.
    async fn apply_held(
        &self,
        project: &str,
        kind: &Kind,
        text: Option<&str>,
        by: &Principal,
        over: bool,
    ) -> Result<Applied> {
        by.require("records:write")?;
        if kind.tables == ["reminders"] && self.studio.projects.is_application(project) {
            kernel::principal::may_direct_watcher(by)?;
        }
        let path = file::path_of(kind, project);
        let text = match text {
            Some(text) => text.to_string(),
            None => self.disk(project, kind).await.ok_or_else(|| {
                Error::not_found(format!(
                    "`{project}` has no `{path}` to apply: write one, or have the rows written there first with \
                     `{cli} settings export {project} {kind}`",
                    cli = brand::CLI,
                    kind = kind.name
                ))
            })?,
        };
        self.given(project, kind, by).await?;
        let tables = self.tables(project, kind).await?;
        let collections: Vec<Collection> = tables.iter().map(|(collection, _)| collection.clone()).collect();
        let read = file::read(kind, &text, &collections).map_err(|wrong| not_applied(&path, &wrong))?;
        if let Some(engine) = &self.engine {
            let wrong = crate::named::unnamed(engine, project, &read);
            if !wrong.is_empty() {
                return Err(not_applied(&path, &wrong));
            }
        }
        let said_now = self.rows_now(project, kind, &tables).await;
        let kept = self.kept(project, kind).await?;
        if !over && let Some(kept) = &kept {
            let from = read.version.unwrap_or(0);
            if from < kept.version || kept.body != file::body(&said_now) {
                return Err(Error::conflict(moved_on(project, kind, from, kept)));
            }
        }
        let columns = read.rows.columns.clone().filter(|columns| Some(columns) != said_now.columns.as_ref());
        if columns.is_some() {
            // Checked before anything is written: the rows are written first.
            by.require("board:write")?;
        }
        // And where the fleet reports, the same: a channel that cannot be
        // reported in, or a project with no fleet, refuses the whole file.
        let channel = read.rows.channel.clone();
        let moves = kind.channel && channel != said_now.channel;
        if moves {
            self.may_move(project, channel.as_deref(), by).await?;
        }
        // And what a blocked card's start is, of a board that has dependencies.
        // Said nothing of, it is the usual.
        let start = (kind.columns && read.rows.blocked_start != said_now.blocked_start)
            .then(|| read.rows.blocked_start.clone().unwrap_or_else(|| "allow".into()));
        if start.is_some() {
            if self.dependency(project).await.is_none() {
                return Err(not_applied(
                    &path,
                    &[format!(
                        "`blocked_start` is what moving a blocked card does, and `{project}`'s board has no dependencies"
                    )],
                ));
            }
            by.require(kernel::added::SCOPE)?;
        }
        // And what becomes of a card freed, chosen as whoever applies it, who may move cards.
        let freed = (kind.columns && read.rows.freed != said_now.freed)
            .then(|| read.rows.freed.clone().unwrap_or_else(|| typed::depends::Freed::WORDS[0].into()));
        if freed.is_some() {
            if self.dependency(project).await.is_none() {
                return Err(not_applied(
                    &path,
                    &[format!(
                        "`freed` is what becomes of a card freed, and `{project}`'s board has no dependencies"
                    )],
                ));
            }
            by.require(kernel::added::SCOPE)?;
            by.require("board:write")?;
        }
        // And the colours its columns are drawn in, of the columns it will have.
        let colours =
            match (&read.rows.colours, &read.rows.columns.clone().or_else(|| said_now.columns.clone())) {
                (Some(wanted), Some(columns)) if kind.columns => {
                    let wanted = self.colours_wanted(project, wanted, (&said_now, columns)).await;
                    let wanted = wanted.map_err(|why| not_applied(&path, &[why]))?;
                    if !wanted.is_empty() {
                        by.require("board:write")?;
                        by.require(kernel::added::SCOPE)?;
                    }
                    Some(wanted).filter(|wanted| !wanted.is_empty())
                }
                _ => None,
            };
        let mut changes: Vec<Change> = Vec::new();
        for (collection, records) in &tables {
            let empty = Table { name: collection.name.clone(), ..Table::default() };
            let table = read.rows.tables.iter().find(|table| table.name == collection.name).unwrap_or(&empty);
            changes.extend(file::changes(table, collection, records));
        }
        let after = with_unnamed(read, &said_now);
        let body = file::body(&after);
        let version = kept.as_ref().map_or(0, |kept| kept.version) + 1;
        let at = self.studio.collections.journal_of(project).now_ms();
        let mut said = versions::between(&said_now, &after);
        if let Some(columns) = &columns {
            said.insert(0, format!("made the board's columns {}", columns.join(", ")));
        }
        let was = kept.as_ref().map(|kept| kept.versions.clone()).unwrap_or_default();
        let versions = versions::with(was, Version { version, by: actor_of(by), at, said });
        let kept_now = Kept { version, body, by: actor_of(by), at, differs: None, versions };
        let wanted: Vec<Wanted> = changes.iter().map(wanted_of).collect();
        let (added, changed, removed) = counted(&changes);
        let data = json!({
            "project": project, "kind": kind.name, "path": path, "version": version,
            "added": added, "changed": changed, "removed": removed, "over": over, "by": actor_of(by),
        });
        let (key, kept_value, by_actor) = (Self::key(project, kind), json!(kept_now), actor_of(by));
        let also: studio::whole::Also = Box::new(move |writing| {
            writing.keep(NAMESPACE, &key, &kept_value)?;
            writing.say("settings.applied", Source::actor(by_actor), data)?;
            Ok(())
        });
        let laid = self.studio.records.lay(project, wanted, (by, None), Some(also)).await;
        let laid = laid.map_err(|refused| refused_row(&path, &changes, refused))?;
        // The board's columns are its declaration, written by the board as
        // a write of their own after the rows: a column that still has
        // cards stays, and what the board then says is what the file is
        // written as.
        let mut after = after;
        if let Some(columns) = columns {
            after.columns = Some(self.studio.board.set_columns(project, columns, by).await?);
        }
        // The colours of its columns, once it has them.
        if let Some(colours) = colours {
            let drawn = self.studio.board.set_colours(project, &colours, by).await?;
            after.colours = Some(drawn).filter(|drawn| !drawn.is_empty());
        }
        // A blocked card's start is said of the board's dependency, after
        // the rows, as the columns are.
        if let (Some(start), Some((field, _))) = (start, self.dependency(project).await) {
            let change = studio::added::Change::BlockedStart(start);
            self.studio.collections.change_column(project, typed::BOARD, &field, change, by).await?;
            after.blocked_start = self.blocked_start(project).await;
        }
        if let (Some(freed), Some((field, _))) = (freed, self.dependency(project).await) {
            let change = studio::added::Change::Freed(freed);
            self.studio.collections.change_column(project, typed::BOARD, &field, change, by).await?;
            after.freed = self.freed(project).await;
        }
        // Where the fleet reports is its own setting: it is applied again
        // with the channel, after the rows, as the columns are written.
        if moves {
            self.moved_to(project, channel.as_deref(), by).await?;
            after.channel = self.channel_said(project).await;
        }
        let text = file::render(kind, project, version, &after);
        self.put_file(project, kind, &text).await?;
        Ok(Applied {
            kind: kind.name.into(),
            path,
            version,
            added: laid.added,
            changed: laid.changed,
            removed: laid.removed,
            text,
        })
    }

    /// Brings `project`'s file of `kind` and its rows together, where it
    /// is kept: written from the rows where they changed and the file did
    /// not, and said to differ where the file changed (and was not
    /// applied) or both did.
    pub async fn look(&self, project: &str, kind: &Kind) -> Result<Looked> {
        self.look_after(project, kind, None).await
    }

    /// The same, after `by` wrote something of the rows, where that is known.
    async fn look_after(&self, project: &str, kind: &Kind, by: Option<&str>) -> Result<Looked> {
        let _turn = self.turn(project).await;
        let Some(kept) = self.kept(project, kind).await? else { return Ok(Looked::NotKept) };
        let tables = self.tables(project, kind).await?;
        let said = self.rows_now(project, kind, &tables).await;
        let body = file::body(&said);
        let collections: Vec<Collection> = tables.iter().map(|(collection, _)| collection.clone()).collect();
        let there = self.disk(project, kind).await;
        let read = there.as_deref().map(|there| file::read(kind, there, &collections));
        let theirs = match &read {
            Some(Ok(read)) => Some(file::body(&with_unnamed(read.clone(), &said))),
            _ => None,
        };
        let path = file::path_of(kind, project);
        // The file says what the rows do: written again only where its
        // version or its layout is not what the rows' is.
        if theirs.as_ref() == Some(&body) {
            let version = match &read {
                Some(Ok(read)) => read.version.unwrap_or(0).max(kept.version),
                _ => kept.version,
            };
            let text = file::render(kind, project, version, &said);
            if there.as_deref() != Some(text.as_str()) {
                self.put_file(project, kind, &text).await?;
            }
            if kept.body != body || kept.version != version {
                let kept = Kept { version, body, differs: None, ..kept };
                let data = json!({ "project": project, "kind": kind.name, "path": path, "version": version });
                self.keep(project, kind, &kept, Some(("settings.written", data))).await?;
            }
            return Ok(Looked::Same);
        }
        let unchanged = there.is_none() || theirs.as_ref() == Some(&kept.body);
        if unchanged {
            // Only the rows moved, or the file is gone: written from them.
            let version = if kept.body == body { kept.version } else { kept.version + 1 };
            let text = file::render(kind, project, version, &said);
            self.put_file(project, kind, &text).await?;
            let mut versions = kept.versions.clone();
            if version != kept.version {
                let before = file::read(kind, &kept.body, &collections).ok().map(|read| read.rows);
                let what = before.map(|before| versions::between(&before, &said)).unwrap_or_default();
                let at = self.studio.collections.journal_of(project).now_ms();
                let by = by.unwrap_or_default().to_string();
                versions = versions::with(versions, Version { version, by, at, said: what });
            }
            let kept = Kept { version, body, differs: None, versions, ..kept };
            let data = json!({ "project": project, "kind": kind.name, "path": path, "version": version });
            self.keep(project, kind, &kept, Some(("settings.written", data))).await?;
            return Ok(Looked::Written(version));
        }
        // The file was changed and not applied: applied as it is heard,
        // where the project's files are followed and the rows did not
        // change meanwhile; refused, said once.
        let rows = kept.body != body;
        if !rows && let Some(follower) = self.follower(project).await {
            return match self.apply_held(project, kind, None, &follower, false).await {
                Ok(applied) => Ok(Looked::Applied(applied.version)),
                Err(refused) => {
                    self.refused(project, kind, kept, there.unwrap_or_default(), &refused.message).await?;
                    Ok(Looked::Refused)
                }
            };
        }
        // Or not followed, or the rows changed too: said once for each way
        // it differs, and nothing written over.
        let differs = format!("{rows}\n{}", there.unwrap_or_default());
        if kept.differs.as_ref() != Some(&differs) {
            let version = kept.version;
            let kept = Kept { differs: Some(differs), ..kept };
            let data = json!({ "project": project, "kind": kind.name, "path": path, "version": version, "rows": rows });
            self.keep(project, kind, &kept, Some(("settings.differs", data))).await?;
        }
        Ok(Looked::Differs { rows })
    }

    /// Says once that a file heard changed was refused, and why: in the
    /// journal, with which text it was kept, and in the project's channel.
    async fn refused(&self, project: &str, kind: &Kind, kept: Kept, text: String, why: &str) -> Result<()> {
        let differs = format!("refused\n{text}");
        if kept.differs.as_ref() == Some(&differs) {
            return Ok(());
        }
        let path = file::path_of(kind, project);
        let data = json!({ "project": project, "kind": kind.name, "path": path, "version": kept.version, "why": why });
        let kept = Kept { differs: Some(differs), ..kept };
        self.keep(project, kind, &kept, Some(("settings.refused", data))).await?;
        // Said where the project talks, as the factory's bot: where its fleet
        // reports, else a channel of its name; a channel kept to its members
        // is not one the factory speaks in for nobody.
        let channels = &self.studio.channels;
        let talks = self.channel_said(project).await.unwrap_or_else(|| project.to_string());
        if let Ok(reader) = channels.may_find(&talks, &Principal::system()).await {
            let body = format!(
                "{why}\nThe file stays as it was written until it is put right; the rows are as they were."
            );
            let place = studio::Place { about: Some(project), ..studio::Place::default() };
            let _ = channels.post_speaker(&reader, &talks, &body, place).await;
        }
        Ok(())
    }

    /// Looks at every file of every project that is kept: what a start
    /// does, for whatever changed while nobody was looking.
    pub async fn look_everywhere(&self) {
        let Ok(projects) = self.studio.projects.list().await else { return };
        for project in projects {
            for kind in file::KINDS {
                let _ = self.look(&project.id, kind).await;
            }
        }
    }

    /// What [`Settings::follow`] hears, from now: asked for before
    /// [`Settings::look_everywhere`] at a start, so that nothing written
    /// between is missed.
    pub fn hear(journal: &journal::Journal) -> journal::FollowEvery {
        const HEARD: &str = "record.created,record.updated,record.removed,collection.ensured,project.file.changed,settings.followed,settings.written,project.moved,fleet.arranged";
        journal.follow_every(journal.now(), HEARD)
    }

    /// Follows what is written of every project for as long as the daemon
    /// runs: a row of a table a file says, a table declared again, a file
    /// of a project's settings written through the factory, and the folder
    /// of the files of each project that keeps one, as the system tells
    /// of its changes. Each has the file it is of looked at
    /// ([`Settings::look`]).
    pub async fn follow(self, mut heard: journal::FollowEvery, files: hosting::Watch) {
        // Which folders are watched is asked again only where that may
        // have changed: following turned on or off, or a file written
        // (which may be the first, and its folder new). The same changes
        // follow them all the while, so that what is written while
        // anything else is heard or looked at is told after it; and a
        // folder is looked at once after it is watched, for what was
        // written before (a person's edit just after following began,
        // after a start or after the folder moved, was never applied).
        let mut folders = self.folders().await;
        let named: Vec<&std::path::Path> = folders.iter().map(|(_, folder)| folder.as_path()).collect();
        let mut changes = files.within(&named).or_looking_slowly();
        self.look_at(folders.iter().map(|(project, _)| project)).await;
        loop {
            tokio::select! {
                () = changes.next(), if !folders.is_empty() => {
                    self.look_at(folders.iter().map(|(project, _)| project)).await;
                }
                event = heard.next() => {
                    let Ok(event) = event else { return };
                    // And where a project's folder went, its files are followed there.
                    if event.topic.starts_with("settings.") || event.topic == "project.moved" {
                        folders = self.folders().await;
                        let named: Vec<&std::path::Path> =
                            folders.iter().map(|(_, folder)| folder.as_path()).collect();
                        let new = files.within_now(&mut changes, &named);
                        let anew = folders.iter().filter(|(_, folder)| new.contains(&folder.as_path()));
                        self.look_at(anew.map(|(project, _)| project)).await;
                        continue;
                    }
                    let Some(project) = event.data["project"].as_str() else { continue };
                    let kind = match (event.topic.as_str(), event.data["name"].as_str()) {
                        ("project.file.changed", _) => event.data["path"]
                            .as_str()
                            .and_then(file::at)
                            .filter(|(_, named)| *named == project)
                            .map(|(kind, _)| kind),
                        // The board declared again is its columns, which the board's file says.
                        ("collection.ensured", Some(typed::BOARD)) => file::kind("board"),
                        // And so is what moving a blocked card does, said on its dependency.
                        ("collection.fields", Some(typed::BOARD)) => file::kind("board"),
                        ("collection.ensured", name) => name.and_then(file::of_table),
                        // The fleet applied again, perhaps to report elsewhere, which the team's file says.
                        ("fleet.arranged", _) => file::kind("team"),
                        _ => event.data["collection"].as_str().and_then(file::of_table),
                    };
                    if let Some(kind) = kind {
                        let _ = self.look_after(project, kind, event.source.actor.as_deref()).await;
                    }
                }
            }
        }
    }

    /// Looks at every file of each of these projects, once each.
    async fn look_at(&self, projects: impl Iterator<Item = &String>) {
        let mut projects: Vec<&String> = projects.collect();
        projects.sort();
        projects.dedup();
        for project in projects {
            for kind in file::KINDS {
                let _ = self.look(project, kind).await;
            }
        }
    }

    /// The folder of the settings files of each project whose files are
    /// followed, where it is there.
    async fn folders(&self) -> Vec<(String, std::path::PathBuf)> {
        let mut folders = Vec::new();
        let Ok(projects) = self.studio.projects.list().await else { return folders };
        for project in projects {
            if !matches!(self.following(&project.id).await, Ok(Some(_))) {
                continue;
            }
            if let Some(dir) = self.studio.projects.dir_of(&project.id) {
                for kind in file::KINDS {
                    let folder = dir.join(file::folder()).join(kind.folder);
                    if folder.is_dir() {
                        folders.push((project.id.clone(), folder));
                    }
                }
            }
        }
        folders
    }
}

/// The tables a file says, each with as many rows not said as the
/// table has: what the rows would say once the file is applied.
fn with_unnamed(read: Said, now: &Rows) -> Rows {
    let columns = read.rows.columns.clone().or_else(|| now.columns.clone());
    // Where the fleet reports is what the file says: said nothing, the
    // project's own.
    let channel = read.rows.channel.clone();
    let tables = now
        .tables
        .iter()
        .map(|table| {
            let said = read.rows.tables.iter().find(|said| said.name == table.name).cloned();
            let mut said = said.unwrap_or_else(|| Table { name: table.name.clone(), ..Table::default() });
            said.order = table.order.clone();
            said.unnamed = table.unnamed;
            said
        })
        .collect();
    // And a blocked card's start, the usual where it says nothing.
    let (blocked_start, freed) = (read.rows.blocked_start.clone(), read.rows.freed.clone());
    // The colours its columns are drawn in, as they are now where it says
    // none, and left to right as the columns are where it does.
    let colours = match read.rows.colours {
        None => now.colours.clone(),
        Some(mut colours) => {
            let at =
                |column: &str| columns.iter().flatten().position(|one| one == column).unwrap_or(usize::MAX);
            colours.sort_by_key(|(column, _)| at(column));
            Some(colours).filter(|colours| !colours.is_empty())
        }
    };
    Rows { columns, colours, tables, channel, blocked_start, freed }
}

fn wanted_of(change: &Change) -> Wanted {
    match change {
        Change::Add { table, cells, .. } => Wanted::Add { table: table.clone(), cells: cells.clone() },
        Change::Change { id, cells, .. } => Wanted::Change { id: id.clone(), cells: cells.clone() },
        Change::Remove { id, .. } => Wanted::Remove { id: id.clone() },
    }
}

fn counted(changes: &[Change]) -> (usize, usize, usize) {
    let of = |is: fn(&Change) -> bool| changes.iter().filter(|change| is(change)).count();
    (
        of(|change| matches!(change, Change::Add { .. })),
        of(|change| matches!(change, Change::Change { .. })),
        of(|change| matches!(change, Change::Remove { .. })),
    )
}

/// A file refused for what it says, each sentence naming its line.
fn not_applied(path: &str, wrong: &[String]) -> Error {
    let said: Vec<String> = wrong.iter().map(|one| format!("- {one}")).collect();
    Error::invalid(format!("`{path}` was not applied, and nothing of it was written:\n{}", said.join("\n")))
}

/// A file refused for a row a write of it would refuse: the row's line
/// and what was refused.
fn refused_row(path: &str, changes: &[Change], refused: Refused) -> Error {
    let Some(change) = refused.at.and_then(|at| changes.get(at)) else {
        return Error {
            message: format!(
                "`{path}` was not applied, and nothing of it was written: {}",
                refused.error.message
            ),
            ..refused.error
        };
    };
    let said = match change {
        Change::Add { table, line, cells } => {
            format!("line {line}, the row `{}` of `{table}`, which is to be added", called(cells))
        }
        Change::Change { table, line, cells, .. } => {
            let names: Vec<&str> = cells.keys().map(String::as_str).collect();
            format!("line {line}, the row of `{table}` whose {} is to change", names.join(", "))
        }
        Change::Remove { table, called, .. } => {
            format!("the row `{called}` of `{table}`, which the file does not say and so is to be taken away")
        }
    };
    let message =
        format!("`{path}` was not applied, and nothing of it was written: {said}: {}", refused.error.message);
    Error { message, ..refused.error }
}

fn called(cells: &serde_json::Map<String, Value>) -> String {
    ["title", "name"]
        .iter()
        .find_map(|key| cells.get(*key).and_then(Value::as_str))
        .unwrap_or_default()
        .to_string()
}

/// Why a file written from an earlier version than the rows are at is
/// not applied over what changed since.
fn moved_on(project: &str, kind: &Kind, from: i64, kept: &Kept) -> String {
    let path = file::path_of(kind, project);
    format!(
        "`{path}` was written from version {from} of `{project}`'s rows, and they have changed since (they are at \
         version {}, last written by {}): apply it over what changed with `--over`, or have the file say the rows \
         again with `{cli} settings export {project} {kind} --over` and make the change there",
        kept.version.max(from + 1),
        if kept.by.is_empty() { "the factory" } else { &kept.by },
        cli = brand::CLI,
        kind = kind.name
    ) + &match versions::since(&kept.versions, from) {
        since if since.is_empty() => String::new(),
        since => format!(". Since version {from}: {since}"),
    }
}
