//! A project's design worked on together (D8, `docs/working/design.md`,
//! *Designing together*): who has its canvas open and where, its comments
//! pinned to a spot of a frame, and its history and named versions.
//!
//! **Who is here** goes through the rooms of [`crate::live`], one for the
//! design of each project (`design:<project>`): a page with the canvas open
//! says its page of the canvas, its pointer in the board's own
//! coordinates, what it has selected and where it looks (`canvas`), passed
//! on to whoever may read the project's design (`design.live.here`) and
//! never kept. A page not heard from for a minute is gone.
//!
//! **Pinned comments** are records of the project's `design-comments`
//! table, made here as the first is put: each says its frame, the node it
//! is on (by its path) and where on that node, and the last place it was
//! seen on its frame; what is said on it is the record's comments, as a
//! topic's are, with @ names and replies, and Resolve marks it so. Its
//! table's rows are written by what keeps it (`typed::kept`): here, for
//! whoever pins, resolves or moves one, and by nobody at another door.
//!
//! **History and versions** are kept by `design::history`; named and put
//! back here, each said (`design.versioned`, `design.restored`).

use journal::Journal;
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use runner::Engine;
use serde_json::{Map, Value, json};
use studio::Studio;

use crate::live;

/// The table a design's pinned comments are records of.
pub const PINS: &str = "design-comments";
/// The most a page says of where it is on a canvas, as JSON.
pub const MOST_SAID: usize = 8 * 1024;
/// What a page may say of where it is on a canvas.
const SAID: &[&str] = &["page", "pointer", "selection", "view", "following", "making"];

/// The keeper of what is done to a project's design together.
#[derive(Clone)]
pub struct Designs {
    journal: Journal,
    studio: Studio,
    engine: Option<Engine>,
}

/// The room of a project's design among the rooms of topics.
fn room_of(project: &str) -> String {
    format!("design:{project}")
}

impl Designs {
    pub fn new(journal: Journal, studio: Studio, engine: Option<Engine>) -> Designs {
        Designs { journal, studio, engine }
    }

    /// Whoever asks may read the project's design: what reading its canvas takes.
    async fn reads(&self, project: &str, by: &Principal) -> Result<()> {
        by.require("projects:read")?;
        self.studio.projects.get(project).await?;
        self.studio.projects.may_read_path(project, design::CANVAS, by).await
    }

    /// Says where the page `client` of whoever asks is on the project's canvas (`canvas`), or that it went (nothing):
    /// passed on to whoever may read the design (`design.live.here`), held in memory alone; who is here handed back.
    pub async fn here(
        &self,
        rooms: &live::Rooms,
        project: &str,
        client: &str,
        canvas: Option<Value>,
        by: &Principal,
    ) -> Result<Value> {
        self.reads(project, by).await?;
        let room = room_of(project);
        let mut said = json!({ "project": project, "client": client, "by": by.actor() });
        match canvas {
            Some(canvas) => {
                let canvas = said_of(canvas)?;
                let now = live::Here {
                    client: client.to_string(),
                    actor: by.actor(),
                    name: by.name.clone(),
                    field: None,
                    anchor: None,
                    head: None,
                    version: 0,
                    at: self.journal.now_ms(),
                    agent: by.kind == PrincipalKind::Agent,
                    writes: by.can("projects:write"),
                    canvas: Some(canvas),
                };
                // What a page on a canvas is said to be: nothing of a document's places.
                let here = rooms.here(&room, now);
                for key in ["name", "agent", "writes", "canvas"] {
                    said[key] = here[key].clone();
                }
                said["gone"] = json!(false);
            }
            None => {
                rooms.gone(&room, client, self.journal.now_ms());
                said["gone"] = json!(true);
            }
        }
        // Heard by whoever may read the design: what reading its canvas takes, beside reading projects.
        let takes = self.studio.projects.takes_to_read(project, design::CANVAS);
        let source = Source::actor(by.actor()).taking(takes.as_deref());
        self.journal.pass_on("design.live.here", source, said).await?;
        Ok(json!({ "here": present(rooms, &room, self.journal.now_ms()) }))
    }

    /// The changes of the project's design (of the file `path` alone, where it is said), the newest first: each who
    /// made it by name (`who`), and where it came through a designer's card accepted, that card and its agent.
    pub async fn history(&self, project: &str, path: Option<&str>, by: &Principal) -> Result<Vec<Value>> {
        self.reads(project, by).await?;
        let mut changes = design::history::changes(&self.journal, project, path).await?;
        let mut cards: Map<String, Value> = Map::new();
        for change in &mut changes {
            let source = Source {
                actor: change["by"].as_str().map(str::to_string),
                instance: change["through"].as_str().map(str::to_string),
                ..Source::default()
            };
            change["who"] = json!(studio::history::who(&self.studio.identity, &source).await);
            let Some(through) = source.instance else { continue };
            if !cards.contains_key(&through) {
                let card = self.card_of(&through).await;
                cards.insert(through.clone(), card);
            }
            if let Some(card) = cards.get(&through).filter(|card| !card.is_null()) {
                change["card"] = card["card"].clone();
                change["agent"] = card["agent"].clone();
            }
        }
        Ok(changes)
    }

    /// The designer's card a blueprint's instance landed, and the agent that made it, where it was one.
    async fn card_of(&self, instance: &str) -> Value {
        let Some(engine) = &self.engine else { return Value::Null };
        let Ok(info) = engine.process(instance).await else { return Value::Null };
        let Some(card) = info.params.get("ask").and_then(Value::as_str).filter(|card| !card.is_empty())
        else {
            return Value::Null;
        };
        let agent = match self.studio.collections.record(card).await {
            Ok((_, record)) => record.data.get("agent").cloned().unwrap_or(Value::Null),
            Err(_) => Value::Null,
        };
        json!({ "card": card, "agent": agent })
    }

    /// What a change of the history held: its path and text (none where the file was taken away).
    pub async fn change(&self, project: &str, nth: i64, by: &Principal) -> Result<Value> {
        self.reads(project, by).await?;
        let Some((path, text)) = design::history::held(&self.journal, project, nth).await? else {
            return Err(Error::not_found(format!("{project}'s design has no change {nth}")));
        };
        Ok(json!({ "nth": nth, "path": path, "text": text }))
    }

    /// The design as it is now named a version, as whoever asks; refused where one is called that already.
    pub async fn name(&self, project: &str, name: &str, by: &Principal) -> Result<Value> {
        by.require("projects:write")?;
        self.reads(project, by).await?;
        let name = design::history::name_said(name)?;
        let files = design::history::files_now(&self.studio.projects, project).await?;
        if files.is_empty() {
            return Err(Error::invalid(format!(
                "{project} has no design to name a version of: give it a library first (`design init`)"
            )));
        }
        if !self.named(project, &name, &files, by, None).await? {
            return Err(Error::conflict(format!(
                "{project}'s design has a version called “{name}” already: call this one something else"
            )));
        }
        Ok(json!({ "name": name, "files": files.len() }))
    }

    /// Keeps `files` as the version `name`, and says so: whether it was, which it is not where the project has one of
    /// that name.
    async fn named(
        &self,
        project: &str,
        name: &str,
        files: &[(String, String)],
        by: &Principal,
        restored: Option<&str>,
    ) -> Result<bool> {
        let (project_, name_, files_, actor) =
            (project.to_string(), name.to_string(), files.to_vec(), by.actor());
        let restored_ = restored.map(str::to_string);
        let takes = self.studio.projects.takes_to_read(project, design::CANVAS);
        let (added, _) = self
            .journal
            .write(move |writing| {
                let at = writing.ts();
                let added = design::history::name_in(
                    writing.transaction(),
                    (&project_, &name_),
                    &files_,
                    (Some(&actor), at, restored_.as_deref()),
                )?;
                if added {
                    let mut said =
                        json!({ "project": project_, "name": name_, "files": files_.len(), "by": actor });
                    if let Some(restored) = &restored_ {
                        said["restored"] = json!(restored);
                    }
                    let source = Source::actor(&actor).taking(takes.as_deref());
                    writing.say("design.versioned", source, said)?;
                }
                Ok(added)
            })
            .await?;
        Ok(added)
    }

    /// Keeps `files` as a version the factory names `name`, or `name 2`, `name 3`… where that is taken: what it is called.
    async fn named_fresh(
        &self,
        project: &str,
        name: &str,
        files: &[(String, String)],
        by: &Principal,
        restored: Option<&str>,
    ) -> Result<String> {
        let name: String = name.chars().take(design::history::MOST_NAME - 6).collect();
        for nth in 1..1000 {
            let called = if nth == 1 { name.clone() } else { format!("{name} {nth}") };
            if self.named(project, &called, files, by, restored).await? {
                return Ok(called);
            }
        }
        Err(Error::conflict(format!("{project}'s design has too many versions called “{name}”")))
    }

    /// The project's versions, the newest first.
    pub async fn versions(&self, project: &str, by: &Principal) -> Result<Vec<Value>> {
        self.reads(project, by).await?;
        design::history::versions(&self.journal, project).await
    }

    /// A version, with every file of it whole.
    pub async fn version(&self, project: &str, name: &str, by: &Principal) -> Result<Value> {
        self.reads(project, by).await?;
        let files = self.files_of(project, name).await?;
        let files: Map<String, Value> = files.into_iter().map(|(path, text)| (path, json!(text))).collect();
        Ok(json!({ "name": name, "files": files }))
    }

    async fn files_of(&self, project: &str, name: &str) -> Result<Vec<(String, String)>> {
        design::history::version(&self.journal, project, name).await?.ok_or_else(|| {
            Error::not_found(format!(
                "{project}'s design has no version called “{name}”: `design versions {project}` lists them"
            ))
        })
    }

    /// Puts the design back as the version `name` has it, losing nothing: what it is now is named a version first
    /// (`Before restoring “…”`), then the files are written back (`design::history::restore`), and what that comes
    /// to is named a version of its own (`“…” restored`). Said as `design.restored`.
    pub async fn restore(&self, project: &str, name: &str, by: &Principal) -> Result<Value> {
        by.require("projects:write")?;
        self.reads(project, by).await?;
        let files = self.files_of(project, name).await?;
        let now = design::history::files_now(&self.studio.projects, project).await?;
        let before = self.named_fresh(project, &format!("Before restoring “{name}”"), &now, by, None).await?;
        let (written, removed) = design::history::restore(&self.studio.projects, project, &files, by).await?;
        let restored = design::history::files_now(&self.studio.projects, project).await?;
        let after =
            self.named_fresh(project, &format!("“{name}” restored"), &restored, by, Some(name)).await?;
        let takes = self.studio.projects.takes_to_read(project, design::CANVAS);
        let said = json!({
            "project": project, "name": name, "before": before, "version": after,
            "written": written, "removed": removed, "by": by.actor(),
        });
        self.journal
            .emit("design.restored", Source::actor(by.actor()).taking(takes.as_deref()), said.clone())
            .await?;
        Ok(said)
    }

    /// Puts a comment on a spot of a frame (`said`: its `frame`, the `node` it is on by its path, `x` and `y` on that
    /// node, where on the frame that is now as `px` and `py`, and `body`): a record of the project's `design-comments`,
    /// made where it is not yet, with `body` the first thing said on it.
    pub async fn pin(&self, project: &str, said: &Value, by: &Principal) -> Result<Value> {
        by.require("records:write")?;
        self.reads(project, by).await?;
        if let Some(pin) = said["pin"].as_str() {
            return self.pin_changed(project, pin, said, by).await;
        }
        let body =
            said["body"].as_str().map(str::trim).filter(|body| !body.is_empty()).ok_or_else(|| {
                Error::invalid("`body` is what is said on the spot: a comment is something")
            })?;
        let frame = said["frame"].as_str().filter(|frame| !frame.is_empty()).ok_or_else(|| {
            Error::invalid(
                "`frame` is the frame the comment is pinned on, as the canvas knows it (`sign-in`)",
            )
        })?;
        let number =
            |key: &str| said[key].as_f64().filter(|value| value.is_finite()).map(|value| value.round());
        let (Some(x), Some(y)) = (number("x"), number("y")) else {
            return Err(Error::invalid(
                "`x` and `y` are where on its node (or its frame) the comment is pinned, in pixels",
            ));
        };
        self.table(project, by).await?;
        let title: String = body.lines().next().unwrap_or(body).chars().take(80).collect();
        let mut fields = Map::new();
        fields.insert("title".into(), json!(title));
        fields.insert("frame".into(), json!(frame));
        fields.insert("node".into(), json!(said["node"].as_str().unwrap_or_default()));
        fields.insert("x".into(), json!(x));
        fields.insert("y".into(), json!(y));
        fields.insert("px".into(), json!(number("px").unwrap_or(x)));
        fields.insert("py".into(), json!(number("py").unwrap_or(y)));
        fields.insert("resolved".into(), json!(false));
        // The table is kept by this, its page's own door, for whoever pins (`typed::kept`).
        let record = self.studio.records.keeping().add(project, PINS, fields, by, None).await?;
        self.studio.records.comment(&record.id, body, false, by, None).await?;
        Ok(json!({ "id": record.id, "number": record.number }))
    }

    /// A pin resolved or opened again (`resolved`), or seen elsewhere on its frame now (`px`, `py`): the
    /// only cells of one that change, here, where its table is kept.
    async fn pin_changed(&self, project: &str, pin: &str, said: &Value, by: &Principal) -> Result<Value> {
        let (table, _) = self.studio.collections.record(pin).await?;
        if table.project != project || table.name != PINS {
            return Err(Error::invalid(format!("`{pin}` is no comment pinned on `{project}`'s design")));
        }
        let mut fields = Map::new();
        if let Some(resolved) = said["resolved"].as_bool() {
            fields.insert("resolved".into(), json!(resolved));
        }
        for at in ["px", "py"] {
            if let Some(value) = said[at].as_f64().filter(|value| value.is_finite()) {
                fields.insert(at.into(), json!(value.round()));
            }
        }
        if fields.is_empty() {
            return Err(Error::invalid(
                "a pin is changed by `resolved`, or by `px` and `py`, and nothing else",
            ));
        }
        let record = self.studio.records.keeping().update(pin, fields, by, None).await?;
        Ok(json!({ "id": record.id, "number": record.number }))
    }

    /// The table pinned comments are records of, declared where the project has not got it.
    async fn table(&self, project: &str, by: &Principal) -> Result<()> {
        if self.studio.collections.get(project, PINS).await.is_ok() {
            return Ok(());
        }
        let declared = json!({
            "title": "Design comments",
            "description": "What is said on a spot of a frame of the project's design, each pinned to its node.",
            "by_hand": false,
            "fields": {
                "title": { "type": "text", "required": true },
                "frame": { "type": "text" },
                "node": { "type": "text" },
                "x": { "type": "number" },
                "y": { "type": "number" },
                "px": { "type": "number" },
                "py": { "type": "number" },
                "resolved": { "type": "flag" },
            },
            "views": { "comments": { "kind": "table", "hides": ["x", "y", "px", "py"] } },
            "history": {
                "record.created": "{actor} pinned a comment on {frame}",
                "record.updated": "{actor} {changes}",
                "record.commented": "{actor} said: {body}",
                "record.removed": "{actor} took it away",
            },
        });
        let args = declared.as_object().cloned().unwrap_or_default();
        let spec = studio::declared(&args, "design")?;
        self.studio.collections.ensure(project, PINS, spec, None, by).await?;
        Ok(())
    }
}

/// What a page says of where it is on a canvas, held to what it may say and how much.
fn said_of(canvas: Value) -> Result<Value> {
    let Value::Object(said) = canvas else {
        return Err(Error::invalid(
            "`canvas` says where the page is on the canvas: its `page`, `pointer`, `selection`, `view` and whom it is `following`",
        ));
    };
    if let Some(other) = said.keys().find(|key| !SAID.contains(&key.as_str())) {
        return Err(Error::invalid(format!(
            "`canvas` says {}, and not `{other}`",
            SAID.iter().map(|one| format!("`{one}`")).collect::<Vec<_>>().join(", ")
        )));
    }
    let canvas = Value::Object(said);
    if canvas.to_string().len() > MOST_SAID {
        return Err(Error::invalid(format!(
            "`canvas` is {MOST_SAID} bytes at most: say where the page is, not what it shows"
        )));
    }
    Ok(canvas)
}

/// Who is here in a room now.
fn present(rooms: &live::Rooms, room: &str, now: i64) -> Vec<Value> {
    rooms.present(room, now)
}
