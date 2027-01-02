//! A live table (card 947, L1): one table through one of its views, as a
//! stream of server-sent events, for custom software and for `mw record
//! list --follow`.
//!
//! `GET /live/{project}/{table}?view=<name>&fields=a,b` sends:
//!
//! 1. the **snapshot**: every row the view shows, as the view is saved
//!    (never somebody's unsaved draft), read a window at a time from one
//!    place taken before the first window; each a `row` frame, and then
//!    `ready`. A write landing meanwhile is in a window still to come or in
//!    a diff after that place, so what the subscriber holds converges. Past
//!    [`MOST`] rows it refuses, in a sentence, and asks for a narrower view;
//! 2. **diffs**, in the journal's order, of every event the catalog of
//!    events says is of a row (`EventSpec::of`, marked where each is
//!    described): the rows of the events that came together read in one
//!    call by id, each tested against the view's filter, and sent as a
//!    `row` where the view shows it and as `gone` where it no longer does,
//!    or is gone; then `ready`, with the place it got to as the frame's id;
//! 3. **read-again** (`again`, then a snapshot, from its own place): where
//!    the journal says events at or after the place it follows from were
//!    taken out (J1, `Behind::Taken`), where an event of the table changes
//!    what its rows are or what the view shows of them (its declaration,
//!    its columns, the view itself), and where what the subscriber may read
//!    changed;
//! 4. **ended**, a sentence, where the table is taken away (after a `gone`
//!    for each row it had sent), or can no longer be read by them.
//!
//! Gone on from a place (`since`, or the id a browser hands back), it
//! sends only what was said since, through the same test. It keeps nothing:
//! what it holds in memory (the ids it sent) goes with the stream.
//!
//! Refused, each in a sentence: a table that is not kept in the journal
//! (its rows change with no event of a row), and a view whose filter is
//! worked out at the moment it is read (`since`, or a day said by a word),
//! whose rows leave with nothing said of them.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{Path, Query, State};
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::routing::get;
use behaviour::events::Of;
use futures_util::{FutureExt, Stream};
use journal::{Behind, Places};
use kernel::{Error, Event, Principal};
use serde::Deserialize;
use serde_json::{Value, json};
use studio::collections::Store;
use studio::window::{Asked, Reading};

use crate::http::ApiResult;
use crate::state::{App, Bearing};

pub fn routes() -> Router<App> {
    Router::new().route("/live/{project}/{name}", get(live))
}

/// The most rows a snapshot sends: as many as a page holds of a table it reads whole (the classic client's `src/rowsread.ts`).
pub const MOST: usize = 5_000;

/// What says a line was written in a row's history: where it is a line of what was said on the row, how many
/// things were said on it, which a row is handed with (`commented`), has changed. The line is written after the
/// row's `record.commented`, by what keeps histories, so it is this and not that which the count is read again on.
const HISTORY: &str = "collection.history";

/// The most events whose rows are read in one call by id.
const TOGETHER: usize = 200;

#[derive(Deserialize, Default)]
struct LiveQuery {
    view: Option<String>,
    fields: Option<String>,
    since: Option<String>,
}

/// The topics the catalog says are of a row or of a table, read once from what is described.
fn kinds(app: &App) -> Arc<HashMap<String, Of>> {
    let described = app.engine.registry().own_events();
    Arc::new(described.iter().filter_map(|spec| spec.of.map(|of| (spec.topic.clone(), of))).collect())
}

/// The table, where it may be followed live by `who`: read, kept in the journal, and seen through a view whose
/// filter moves with nothing said of the rows.
async fn followable(
    app: &App,
    project: &str,
    name: &str,
    view: Option<&str>,
    who: &Principal,
) -> Result<(), Error> {
    let table = app.studio.records.readable_table(project, name, who).await?;
    if table.store != Store::Local {
        return Err(Error::invalid(format!(
            "`{name}` keeps its rows outside the journal ({}), where they change with nothing said of a row, so it \
             cannot be followed live: read it, and read it again as its files change",
            table.store.as_str()
        )));
    }
    let Some(view) = view else { return Ok(()) };
    let saved = table
        .views
        .iter()
        .find(|one| one.name == view && one.seen_by(&who.actor()))
        .ok_or_else(|| Error::not_found(format!("`{name}` has no view called `{view}`")))?;
    let filter = saved.filtered_by(&table.fields);
    for condition in windowed::window::grouped::leaves(&filter) {
        let kind =
            table.fields.iter().find(|field| field.name == condition.field).map(|field| field.kind.as_str());
        if windowed::window::filter::moves_with_time(condition, kind.unwrap_or_default()) {
            return Err(Error::invalid(format!(
                "the view `{view}` is held to `{}` by a day or a time worked out as it is read, so rows leave it \
                 with nothing said of them, and it cannot be followed live: follow a view held to dates written \
                 out, or the table",
                condition.field
            )));
        }
    }
    Ok(())
}

/// A frame of the stream.
fn frame(kind: &str, data: Value) -> SseEvent {
    SseEvent::default().event(kind).json_data(data).unwrap_or_default()
}

async fn live(
    State(app): State<App>,
    Path((project, name)): Path<(String, String)>,
    Query(query): Query<LiveQuery>,
    parts: axum::http::request::Parts,
) -> ApiResult<Sse<impl Stream<Item = Result<SseEvent, Infallible>>>> {
    // As the stream of events does: listening for withdrawals before asking who this is.
    let withdrawn = app.studio.identity.withdrawn();
    let bearing = Bearing::of(&parts, &app);
    let who = crate::state::who(&parts, &app).await?;
    let name = kernel::text::slug(&name);
    let view = query.view.as_deref().map(str::trim).filter(|view| !view.is_empty()).map(str::to_string);
    followable(&app, &project, &name, view.as_deref(), &who).await?;
    let resumed = parts
        .headers
        .get("last-event-id")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| journal::cursor::read(value).ok());
    let from = resumed.or(journal::cursor::said(query.since.as_deref())?);
    let fields = query.fields.as_deref().map(|said| {
        said.split(',').map(str::trim).filter(|one| !one.is_empty()).map(str::to_string).collect()
    });
    let asked = Asked { view, fields, limit: windowed::window::MOST, ..Asked::default() };
    let kinds = kinds(&app);
    let mut topics: Vec<&str> = kinds.keys().map(String::as_str).collect();
    topics.push(HISTORY);
    let topics = topics.join(",");
    let since = from.clone().unwrap_or_else(|| app.journal.now());
    let follow = app.journal.follow_every(since, topics.clone());
    let mut live = Live {
        app,
        who,
        bearing,
        withdrawn,
        project,
        name,
        asked,
        kinds,
        topics,
        follow,
        sent: BTreeSet::new(),
        out: VecDeque::new(),
        again: None,
        done: false,
    };
    // Gone on from a place, what was said since goes through the same test; otherwise the view is read whole first.
    if from.is_none() {
        live.snapshot(None).await.map_err(Error::invalid)?;
    }
    let stream = futures_util::stream::unfold(live, |mut live| async move {
        let frame = live.next().await?;
        Some((Ok(frame), live))
    });
    Ok(Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(20)).text("still here")))
}

/// One live table's stream, as it goes.
struct Live {
    app: App,
    who: Principal,
    bearing: Option<Bearing>,
    withdrawn: tokio::sync::watch::Receiver<u64>,
    project: String,
    name: String,
    asked: Asked,
    kinds: Arc<HashMap<String, Of>>,
    topics: String,
    follow: journal::FollowEvery,
    /// The ids of the rows the subscriber holds: what a removal is said of, and what is taken away when the table is.
    sent: BTreeSet<String>,
    out: VecDeque<SseEvent>,
    /// Why the view is to be read again, before anything else.
    again: Option<&'static str>,
    /// Ended: nothing more is sent once what is waiting is.
    done: bool,
}

impl Live {
    /// The next frame to send, reading on as it needs to; nothing once the stream has ended.
    async fn next(&mut self) -> Option<SseEvent> {
        loop {
            if let Some(frame) = self.out.pop_front() {
                return Some(frame);
            }
            if self.done {
                return None;
            }
            if let Some(why) = self.again.take() {
                if let Err(said) = self.snapshot(Some(why)).await {
                    self.end(&said);
                }
                continue;
            }
            self.read_on().await?;
        }
    }

    /// What the view shows, read whole from one place taken before its first window, and followed on from there.
    async fn snapshot(&mut self, why: Option<&'static str>) -> Result<(), String> {
        followable(&self.app, &self.project, &self.name, self.asked.view.as_deref(), &self.who)
            .await
            .map_err(|err| err.message)?;
        let since: Places = self.app.journal.now();
        let mut rows = Vec::new();
        let mut reading = Reading::Start;
        loop {
            let asked = Asked { reading, ..self.asked.clone() };
            let answer = self
                .app
                .studio
                .records
                .window(&self.project, &self.name, &asked, &self.who)
                .await
                .map_err(|err| err.message)?;
            let next = answer.after.clone().filter(|_| !answer.short && !answer.rows.is_empty());
            rows.extend(answer.rows);
            if rows.len() > MOST {
                return Err(format!(
                    "the view shows more than {MOST} rows, more than a live table sends at once: follow a view \
                     that shows fewer"
                ));
            }
            match next {
                Some(after) => reading = Reading::After(after),
                None => break,
            }
        }
        if let Some(why) = why {
            self.out.push_back(frame("again", json!({ "why": why })));
        }
        self.sent.clear();
        for row in rows {
            let id = row["id"].as_str().unwrap_or_default().to_string();
            self.sent.insert(id.clone());
            self.out.push_back(frame("row", json!({ "id": id, "row": row })));
        }
        let cursor = journal::cursor::for_reader(&self.app.journal, &since, &self.who);
        self.out.push_back(frame("ready", json!({ "rows": self.sent.len() })).id(cursor));
        // Followed on from where it was read: nothing said before that is in what is followed (J1's council).
        self.follow = self.app.journal.follow_every(since, self.topics.clone());
        Ok(())
    }

    /// Ends the stream with a sentence, after a removal of each row the subscriber holds.
    fn end(&mut self, said: &str) {
        for id in std::mem::take(&mut self.sent) {
            self.out.push_back(frame("gone", json!({ "id": id })));
        }
        self.out.push_back(frame("ended", json!({ "said": said })));
        self.done = true;
    }

    /// Reads on: the next events, and what they come to. Nothing where whoever asked may no longer be told anything.
    async fn read_on(&mut self) -> Option<()> {
        let first = tokio::select! {
            biased;
            changed = self.withdrawn.changed() => {
                changed.ok()?;
                // What they hold may have changed: who they are is asked again, and the view read again.
                if let Some(bearing) = &self.bearing {
                    self.who = bearing.who(&self.app).await.ok()?;
                }
                self.again = Some("what you may read changed");
                return Some(());
            }
            next = self.follow.next_for(&self.who) => next.ok()?,
        };
        let mut events = Vec::new();
        match first {
            Err(Behind::Taken) => {
                self.again = Some("events after where it had got to were taken out of the journal");
                return Some(());
            }
            // A row's events are never passed on and not kept: what it fell behind on is in the log it reads back.
            Err(Behind::Lagged) => return Some(()),
            Ok(event) => events.push(event),
        }
        // And what came with it, read together.
        while events.len() < TOGETHER {
            match self.follow.next_for(&self.who).now_or_never() {
                Some(Ok(Ok(event))) => events.push(event),
                Some(Ok(Err(Behind::Taken))) => {
                    self.again = Some("events after where it had got to were taken out of the journal");
                    break;
                }
                _ => break,
            }
        }
        self.heard(events).await;
        Some(())
    }

    /// What `events` come to: the rows they are of, read again by id, and what is said of the table itself.
    async fn heard(&mut self, events: Vec<Arc<Event>>) {
        let mut ids: Vec<String> = Vec::new();
        let mut last = None;
        for event in events {
            if !self.app.may_hear(&self.who, &event) || !self.ours(&event) {
                continue;
            }
            // A line of what was said on a row: the row, by its id, read again for its count.
            if event.topic == HISTORY {
                if event.data.get("topic").and_then(Value::as_str) == Some("record.commented")
                    && let Some(id) = event.data.get("record").and_then(Value::as_str)
                    && !ids.iter().any(|one| one == id)
                {
                    ids.push(id.to_string());
                    last = Some(event);
                }
                continue;
            }
            match self.kinds.get(&event.topic) {
                Some(Of::Row) => {
                    if let Some(id) = event.data.get("id").and_then(Value::as_str)
                        && !ids.iter().any(|one| one == id)
                    {
                        ids.push(id.to_string());
                    }
                    last = Some(event);
                }
                Some(Of::Table) => {
                    self.rows_of(&ids).await;
                    ids.clear();
                    match event.topic.as_str() {
                        "collection.removed" | "collection.forgotten" => {
                            self.end(&format!("`{}` was taken away", self.name));
                            return;
                        }
                        // A view saved or taken away is read again only where it is the one followed.
                        "collection.views"
                            if event.data.get("view").and_then(Value::as_str)
                                != self.asked.view.as_deref() => {}
                        _ => self.again = Some("the table or its view changed"),
                    }
                    if self.again.is_some() {
                        return;
                    }
                }
                None => {}
            }
        }
        if self.rows_of(&ids).await
            && let Some(event) = last
        {
            let place = journal::cursor::for_reader(&self.app.journal, &self.follow.after(&event), &self.who);
            self.out.push_back(frame("ready", json!({ "rows": self.sent.len() })).id(place));
        }
    }

    /// Whether an event is of this table: of its project, and called by its name (the board's rows by their topic).
    fn ours(&self, event: &Event) -> bool {
        let said = |key: &str| event.data.get(key).and_then(Value::as_str);
        if said("project") != Some(self.project.as_str()) {
            return false;
        }
        if event.topic.starts_with("board.item.") {
            return self.name == "board";
        }
        said("collection").or_else(|| said("name")) == Some(self.name.as_str())
    }

    /// Each of `ids` as the view shows it now: a row where it does, gone where it no longer does or is gone.
    /// Whether anything was read; where the table cannot be read any more, the stream ends.
    async fn rows_of(&mut self, ids: &[String]) -> bool {
        if ids.is_empty() {
            return false;
        }
        let read =
            self.app.studio.records.window_ids(&self.project, &self.name, &self.asked, ids, &self.who).await;
        let rows = match read {
            Ok(rows) => rows,
            Err(err) => {
                self.end(&err.message);
                return false;
            }
        };
        for one in rows {
            let id = one["id"].as_str().unwrap_or_default().to_string();
            if one["in"] == true {
                self.sent.insert(id.clone());
                self.out.push_back(frame("row", json!({ "id": id, "row": one["row"] })));
            } else if self.sent.remove(&id) {
                self.out.push_back(frame("gone", json!({ "id": id })));
            }
        }
        true
    }
}
