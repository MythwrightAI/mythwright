//! The board and records. Agents and packages are `agented`'s; channels are in `talk`.

use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use kernel::Error;
use kernel::looked::{self, Looked, SEEN};
use serde::Deserialize;
use serde_json::{Value, json};
use studio::Changes;
use studio::kept::Over;

use super::{required, text};
use crate::http::{ApiError, ApiResult};
use crate::state::{App, Auth, Said};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/board/{project}", get(board))
        .route("/collections", get(collections))
        .route("/collections/{project}/{name}/records", get(records).post(record_add))
        .route("/collections/{project}/{name}/commented", get(commented))
        .route("/records/{id}", get(record).patch(record_change).delete(record_remove))
        .route("/records/{id}/history", get(record_history))
        .route("/records/{id}/earlier/{seq}", get(record_earlier))
        .route("/records/{id}/named", get(record_named))
        .route("/records/{id}/comments", post(record_comment))
        .route("/records/{id}/comments/{seq}", patch(comment_change).delete(comment_change))
        .route("/records/{id}/comments/{seq}/reactions/{emoji}", put(comment_react).delete(comment_react))
        .route("/collections/{project}/{name}/fields/{field}/icon", put(icon_choose).delete(icon_remove))
        .route("/collections/{project}/{name}/title", put(title_choose).delete(title_remove))
        .route("/collections/{project}/{name}/fields", post(column_add))
        .route("/collections/{project}/{name}/fields/{field}", patch(column_change).delete(column_remove))
        .route("/board/{project}/items", post(item_add))
        .route("/board/items/{id}", get(item_get).patch(item_change).delete(item_remove))
        .route("/board/items/{id}/press", post(item_press))
        .route("/board/items/{id}/cost", get(item_cost))
}

pub(super) use channelled::strings;

#[derive(Deserialize)]
struct CollectionsQuery {
    project: Option<String>,
}

/// The collections behaviours have declared: of one project, or of all.
async fn collections(
    State(app): State<App>,
    Auth(who): Auth,
    Query(query): Query<CollectionsQuery>,
) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    // One that is kept private is not there for whoever may not read it.
    let mut collections = app.studio.collections.list(query.project.as_deref()).await?;
    collections.retain(|collection| collection.open_to(&who).is_ok());
    // Each as the asker sees it: the views they see, and what they changed of each (`views`).
    Ok(Json(
        json!({ "collections": super::views::seen(&app, collections, &who, query.project.as_deref()).await? }),
    ))
}

/// The records of one collection, in the order they were made: what a
/// field that names one of them is chosen from, and shown by.
async fn records(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let listed = app.studio.records.list(&project, &name, &who).await;
    // A table the project has not got, which a project may start with:
    // whoever asked for its records is told how it is given, as whoever
    // asks to add one is. A project an agent added has no library, and
    // the first thing the notes have somebody ask of one is its documents.
    Ok(Json(
        json!({ "records": listed.map_err(|refused| crate::usual::lacking(&crate::usual::shipped(&app.engine), &project, &name, refused))? }),
    ))
}

/// How many things were said on each record of one collection, by the
/// record's id, with nothing for a record nothing was said on: what a
/// list of them shows of each, asked once for the table and not of each
/// record's history. It is read by whoever may read the records.
async fn commented(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "commented": app.studio.records.commented(&project, &name, &who).await? })))
}

/// What a record is given or changed to: `fields`, each by its name.
fn fields_of(body: &Value) -> Result<serde_json::Map<String, Value>, Error> {
    body.get("fields")
        .and_then(Value::as_object)
        .cloned()
        .ok_or_else(|| Error::invalid("`fields` is needed: what the record holds, each field by its name"))
}

/// Adds a record to a collection. A board's cards are added to the board.
/// `?override=true` here, of a change and of a removal, mends a row of a
/// table written by what keeps it, by hand (`typed::kept`).
async fn record_add(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
    Query(over): Query<Over>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let before = crate::taken::mark(&app, &project);
    let added = app.studio.records.mending(over.on).add(&project, &name, fields_of(&body)?, &who, None).await;
    // A table the project has not got, which a project may start with:
    // whoever asked is told how it is given.
    let added = added.map_err(|refused| {
        crate::usual::lacking(&crate::usual::shipped(&app.engine), &project, &name, refused)
    })?;
    let mut answer = json!(added);
    crate::taken::said(&app, (&project, &name), before, &mut answer).await;
    Ok(Json(answer))
}

async fn record(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let record = app.studio.records.get(&id, &who).await?;
    app.analytics.viewed(&who, &record.project, &record.collection, Some(&record.id)).await;
    Ok(Json(json!(record)))
}

/// Changes the fields named, and leaves the others as they are.
async fn record_change(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(over): Query<Over>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let fields = fields_of(&body)?;
    let (collection, _) = app.studio.collections.record(&id).await?;
    let before = crate::taken::mark(&app, &collection.project);
    let mut answer = json!(app.studio.records.mending(over.on).update(&id, fields, &who, None).await?);
    crate::taken::said(&app, (&collection.project, &collection.name), before, &mut answer).await;
    Ok(Json(answer))
}

async fn record_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(over): Query<Over>,
) -> ApiResult<Json<Value>> {
    // What it is in the Trash, where it is kept to be given back, and how
    // many records went with it there (the pages under a page).
    let (collection, _) = app.studio.collections.record(&id).await?;
    let before = crate::taken::mark(&app, &collection.project);
    let gone = app.studio.records.mending(over.on).removing(&id, &who, None).await?;
    let mut answer = crate::trash::moved(&app, gone.trash).await;
    if gone.with > 0 {
        answer["with"] = json!(gone.with);
    }
    crate::taken::said(&app, (&collection.project, &collection.name), before, &mut answer).await;
    Ok(Json(answer))
}

/// Says something on a record, a card included. It is kept in the
/// record's history; what follows from it is its behaviour's to say.
/// `public` beside the words marks it so, and it is private without: a
/// mark that is neither yes nor no is refused, since what was meant to be
/// kept in must not go out on a guess, nor the other way. `anchor` says
/// which words of a document it is about (`kernel::anchor`); without it,
/// it is about the whole record. `parent` makes it a reply to what was
/// said on the record at that number, put in that comment's thread.
async fn record_comment(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let mut said = topics::comments::Saying::read(&body)?;
    if let Some(line) = body.get("line") {
        if said.anchor.is_some() || said.parent.is_some() {
            return Err(kernel::Error::invalid("Choose a line, a quote or a reply.").into());
        }
        let line = line.as_str().ok_or_else(|| kernel::Error::invalid("Give a line as attachment:line."))?;
        said.anchor = Some(app.studio.records.line_anchor(&id, line, &who).await?);
    }
    let marked = (said.public, said.anchor.as_ref(), said.resolved);
    let said = app.studio.records.comment_under(&id, &said.body, marked, said.parent, &who, None);
    Ok(Json(json!(said.await?.0)))
}

/// Edits, redacts or deletes what was said on a record at that number, as
/// whoever asks may (`topics::comments`): with words, and with none, deletes.
async fn comment_change(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, seq)): Path<(String, u64)>,
    method: axum::http::Method,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let asked = topics::comments::Asked::read(&body, method == axum::http::Method::DELETE)?;
    let comments = topics::comments::Comments::new(app.journal.clone(), app.studio.clone());
    Ok(Json(comments.change(&id, seq, asked, &who).await?))
}

/// Puts an emoji on what was said on a record at that number (`PUT`), or takes back whoever asks's (`DELETE`), as
/// whoever may read the record may (`topics::reacted`): whether that changed anything, and its reactions now.
async fn comment_react(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, seq, emoji)): Path<(String, u64, String)>,
    method: axum::http::Method,
) -> ApiResult<Json<Value>> {
    let comments = topics::comments::Comments::new(app.journal.clone(), app.studio.clone());
    let (changed, reactions) =
        comments.react((&id, seq), &emoji, method == axum::http::Method::PUT, &who).await?;
    Ok(Json(json!({ "record": id, "comment": seq, "changed": changed, "reactions": reactions })))
}

/// What has happened to a record, oldest first. It is there whether or not the record still is.
async fn record_history(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    reads_history(&app, &who, &id).await?;
    Ok(Json(json!({ "history": app.studio.record_history(&id).await? })))
}

/// What a record's field of words said before and after the change at the
/// line `seq` of its history (`studio::earlier`): read as its history is.
async fn record_earlier(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, seq)): Path<(String, u64)>,
) -> ApiResult<Json<Value>> {
    reads_history(&app, &who, &id).await?;
    Ok(Json(json!({ "record": id, "seq": seq, "fields": app.studio.collections.earlier(&id, seq).await? })))
}

/// What names a record (`topics::named`, card 851): `?table=&field=` for one relation, else those shown on its table.
async fn record_named(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(asked): Query<std::collections::BTreeMap<String, String>>,
) -> ApiResult<Json<Value>> {
    Ok(Json(topics::named::of(&app.studio, &id, asked.get("table"), asked.get("field"), &who).await?))
}

/// Whether `who` may read the history of the record `id`.
async fn reads_history(app: &App, who: &kernel::Principal, id: &str) -> kernel::Result<()> {
    // A record's history is the record's: a card's is read by whoever may
    // read the board, any other by whoever may read records. Of one that
    // is gone, which of the two it was is no longer known, and it takes both.
    if !who.can("board:read") {
        who.require("records:read")?;
    }
    match app.studio.collections.record(id).await {
        Ok((collection, _)) => collection.may_read(who)?,
        Err(_) => {
            who.require("board:read")?;
            who.require("records:read")?;
            // And of one that was a private table's, what that table takes.
            for collection in app.studio.collections.list(None).await? {
                if collection.owns(id) {
                    collection.open_to(who)?;
                }
            }
        }
    }
    Ok(())
}

/// Chooses the icon a field's column is drawn with, by its name: the
/// field's, for everybody who opens the table.
async fn icon_choose(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name, field)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    // Whatever text was sent is the name's own check to refuse, in its own words.
    let icon = body.get("icon").and_then(Value::as_str).ok_or_else(|| {
        Error::invalid(
            "`icon` is needed: the name of the icon the column is drawn with, as in `calendar-days`. \
             A choice is taken away by asking the same address with DELETE",
        )
    })?;
    Ok(Json(
        super::views::one(
            &app,
            app.studio.collections.choose_icon(&project, &name, &field, Some(icon), &who).await?,
            &who,
        )
        .await?,
    ))
}

/// Takes the choice away: the column is drawn as its table's declaration says.
async fn icon_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name, field)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(
        super::views::one(
            &app,
            app.studio.collections.choose_icon(&project, &name, &field, None, &who).await?,
            &who,
        )
        .await?,
    ))
}

/// Calls a table something else for people, for everybody: `{ "title": ... }`. Its name is as it was.
async fn title_choose(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let title = body.get("title").and_then(Value::as_str).ok_or_else(|| {
        Error::invalid(
            "`title` is needed: what the table is to be called. It is called by its name again by asking the same \
             address with DELETE",
        )
    })?;
    Ok(Json(
        super::views::one(
            &app,
            app.studio.collections.title(&project, &name, Some(title), &who).await?,
            &who,
        )
        .await?,
    ))
}

/// Takes that away: the table is called what it is declared to be, or by its name.
async fn title_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(
        super::views::one(&app, app.studio.collections.title(&project, &name, None, &who).await?, &who)
            .await?,
    ))
}

/// Adds a column to a table, for everybody who opens it: what it is
/// called and what kind of thing it holds (`label`, `kind`, and `of` for
/// what a choice offers or the table a record is of), or the column it
/// is a copy of (`like`); and where it stands in a view (`place`).
async fn column_add(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let place = body.get("place").filter(|place| place.is_object()).map(|place| studio::added::Place {
        view: text(place, "view").unwrap_or_default().to_string(),
        kind: text(place, "kind").unwrap_or_default().to_string(),
        order: strings(place, "order").unwrap_or_default(),
        before: text(place, "before").filter(|before| !before.is_empty()).map(str::to_string),
    });
    let new = studio::added::New {
        label: text(&body, "label").unwrap_or_default().to_string(),
        kind: text(&body, "kind").unwrap_or("text").to_string(),
        of: strings(&body, "of").unwrap_or_default(),
        like: text(&body, "like").filter(|like| !like.is_empty()).map(str::to_string),
        place,
        button: body.get("button").cloned(),
    };
    let (table, field) = app.studio.collections.add_column(&project, &name, new, &who).await?;
    Ok(Json(json!({ "table": super::views::one(&app, table, &who).await?, "field": field })))
}

/// Changes a column, saying one thing of it: what it is called (`label`,
/// or `null` for its name again), what kind of thing it holds (`kind`,
/// with `of`), what a choice offers and in what order (`of` alone), or
/// one thing it offers called something else (`rename`: `from`, `to`),
/// whether its words name a file (`file`, or `null` for as declared), what
/// a press of a button does (`button`), the colour of each option of a
/// choice (`colours`: `{"failed": "red"}`, `null` for as declared), what it and
/// its options say of themselves (`description`, `descriptions`, `labels`), or of
/// a board's dependency what moving a blocked card does (`blocked_start`) and what becomes of a card freed
/// (`freed`), or of a relation whether the
/// rows it names show the rows that name them (`shown_on`, card 851) and as what chart (`shown_chart`, card 886).
async fn column_change(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name, field)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    use studio::added::Change;
    let of = || strings(&body, "of").unwrap_or_default();
    let change = match (body.get("label"), text(&body, "kind"), body.get("rename")) {
        _ if typed::placed::asks(&body) => Change::Placed(typed::placed::read(&body)?),
        _ if body.get("file").is_some() => Change::File(body["file"].as_bool()),
        _ if body.get("button").is_some() => Change::Button(body["button"].clone()),
        _ if body.get("colours").is_some() => Change::Colours(body["colours"].clone()),
        _ if ["description", "descriptions", "labels"].iter().any(|key| body.get(key).is_some()) => {
            Change::Described(body.clone())
        }
        _ if body.get("shown_on").is_some() => Change::ShownOn(body["shown_on"].as_bool().unwrap_or(false)),
        _ if body.get("shown_chart").is_some() => Change::ShownChart(body["shown_chart"].clone()),
        _ if body.get("blocked_start").is_some() => {
            Change::BlockedStart(text(&body, "blocked_start").unwrap_or("").into())
        }
        _ if body.get("freed").is_some() => Change::Freed(text(&body, "freed").unwrap_or("").into()),
        (Some(Value::Null), None, None) => Change::Label(None),
        (Some(Value::String(label)), None, None) => Change::Label(Some(label.clone())),
        (None, Some(kind), None) => Change::Kind { kind: kind.to_string(), of: of() },
        (None, None, Some(rename)) => Change::Renamed {
            from: required(rename, "from")?.to_string(),
            to: required(rename, "to")?.to_string(),
        },
        (None, None, None) if body.get("of").is_some_and(Value::is_array) => Change::Options(of()),
        _ => {
            return Err(Error::invalid(
                "say one thing of the column: `label` (what it is called, or null for its name again), `kind` (what it \
                 holds, with `of` where that kind needs it), `of` (what a choice offers, in order) or `rename` (one \
                 thing it offers called something else: `from` and `to`), `file` (whether its words name a file), `button` (what \
                 a press of a button does), `colours` (the colour of each option of a choice), `shown_on` (whether \
                 the rows a relation names show the rows that name them), `shown_chart` (the chart they are drawn as \
                 there, or null to list them) or where it stands among the table's columns (`after` a column, \
                 `first: true` or `last: true`)",
            )
            .into());
        }
    };
    Ok(Json(
        super::views::one(
            &app,
            app.studio.collections.change_column(&project, &name, &field, change, &who).await?,
            &who,
        )
        .await?,
    ))
}

/// Takes away a column somebody added, with what the rows hold there.
async fn column_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name, field)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(
        super::views::one(
            &app,
            app.studio.collections.remove_column(&project, &name, &field, &who).await?,
            &who,
        )
        .await?,
    ))
}

/// The board: its columns and its cards, every one of them, or each
/// column's first window where `first` says how many (`super::lanes`).
async fn board(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Query(firsts): Query<super::lanes::Firsts>,
) -> ApiResult<Json<Value>> {
    who.require("board:read")?;
    app.analytics.viewed(&who, &project, studio::board::BOARD, None).await;
    let columns = app.studio.board.columns(&project).await?;
    let colours = super::kinds::coloured(app.studio.board.colours(&project).await?);
    let items = app.studio.board.list_for(&project, &who).await?;
    if firsts.asked() {
        let mut answer = super::lanes::firsts(&app, &project, &columns, items, &firsts).await?;
        (answer["project"], answer["columns"], answer["colours"]) = (json!(project), json!(columns), colours);
        return Ok(Json(answer));
    }
    Ok(Json(json!({ "project": project, "columns": columns, "colours": colours, "items": items })))
}

/// One card as the board lists it: what a page that has the board in
/// hand reads of a card it heard was changed, in place of the board.
async fn item_get(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    who.require("board:read")?;
    Ok(Json(json!(app.studio.board.get_for(&id, &who).await?)))
}

async fn item_add(
    State(app): State<App>,
    Said { who, actor }: Said,
    Path(project): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    super::membered::may_split(&app, &who).await?;
    let card = studio::board::New {
        title: required(&body, "title")?.to_string(),
        body: text(&body, "body").unwrap_or_default().to_string(),
        status: text(&body, "status").map(str::to_string),
        labels: strings(&body, "labels").unwrap_or_default(),
        // What else the board keeps of a card, each field by its name.
        more: body.get("fields").and_then(Value::as_object).cloned().unwrap_or_default(),
    };
    // Added with a key somebody made, it is the key that added it, as it
    // is the key that moves one: what follows may rest on what whoever
    // did it holds.
    let made = app.studio.board.add_said(&project, card, &who, &actor).await?;
    Ok(Json(json!(app.studio.board.seen_one(made, &who).await?)))
}

/// Changes a card: its content, its column (with a `note`, what is said as
/// it is moved), or its place in the column.
/// What a change to a card says by name beside a card's own fields
/// (`studio::models::CARD`): how it is moved, and the fields its board
/// declared beyond a card's own, given together.
const MOVING: &[&str] = &["before", "note", "fields", "within", "give", "sent_back"];

/// What a card cost, by round: each time it was worked and looked over,
/// the agents' turns of it, what they say they took, and what was
/// decided at its end (`crate::spent`). For whoever may read the board.
async fn item_cost(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    Ok(Json(served::spent::of(&app.studio, &app.agents, &id, &who).await?))
}

async fn item_change(
    State(app): State<App>,
    Said { who, actor }: Said,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    // Asked to be done only if the card is one project's (`within`: the
    // factory's bot, asked in that project's channel). Whether whoever
    // asks may change a card at all is said first, in the words it always
    // was; only somebody who may is told whose the card is.
    if let Some(project) = text(&body, "within") {
        who.require("board:write")?;
        if app.studio.board.get(&id).await?.project != project {
            return Err(Error::invalid(format!(
                "`{id}` is not a card of `{project}`, and only that project's were asked for"
            ))
            .into());
        }
    }
    // `"assignee": null` or `""` clears it; leaving it out keeps it. A
    // bare word is an agent by its name or a person by their handle or
    // email, and refused where it is nobody's.
    let assignee = match body.get("assignee").map(|value| value.as_str().filter(|who| !who.is_empty())) {
        Some(Some(word)) => {
            let agents: Vec<String> = app.agents.slots().await?.into_iter().map(|slot| slot.name).collect();
            let accounts = app.studio.identity.accounts().await?;
            Some(Some(studio::handle::assignee(word, &agents, &accounts).map_err(Error::invalid)?))
        }
        said => said.map(|_| None),
    };
    // The commit whoever moves it looked at (`seen`), and where its branch is; and whether that is what `seen` says.
    let (looked, names_a_commit) = match (text(&body, "status"), body.get(SEEN)) {
        (Some(_), Some(_)) => looked_at(&app, &who, &id, &body).await?,
        _ => (None, false),
    };
    let mut changes = Changes {
        title: text(&body, "title").map(str::to_string),
        body: body.get("body").and_then(Value::as_str).map(str::to_string),
        assignee,
        labels: strings(&body, "labels"),
        // The same for the day it is wanted by.
        due: body.get("due").map(|value| value.as_str().filter(|day| !day.is_empty()).map(str::to_string)),
        // Anything else is a field the board's behaviour declared beyond
        // a card's own, by its name; the board says so if it is not. They
        // may also be given together as `fields`, as they are when a card
        // is added.
        more: body
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(name, _)| {
                (studio::models::set_by_name(name) || !studio::models::CARD.has(name))
                    && !MOVING.contains(&name.as_str())
                    && !(names_a_commit && name.as_str() == SEEN)
            })
            .chain(body.get("fields").and_then(Value::as_object).into_iter().flatten())
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect(),
        ..Changes::default()
    };
    // Changed and moved, it is changed first; everything the move asks is
    // asked before that, so that a move refused leaves the card as it was.
    let moving = match text(&body, "status") {
        Some(status) => {
            // How many more rounds than its stage allows it is given:
            // `give`, a count, written as a number or as words.
            let give = match body.get("give") {
                None | Some(Value::Null) => Some(0),
                Some(Value::Number(count)) => count.as_u64(),
                Some(Value::String(count)) => count.trim().parse().ok(),
                Some(_) => None,
            }
            .ok_or_else(|| {
                Error::invalid("`give` is how many more rounds the card is given: a count, such as 1")
            })?;
            // Why it is closed goes with the move to the last column, in its write (`typed::closing`).
            let closing = typed::closing::Closing::taken(&mut changes.more);
            let with = (Some(&closing), &changes, give);
            app.studio.board.may_move(&id, status, &who, Some(&actor), with).await?;
            // Asked last before anything is written: neither what is changed with the move nor the move is.
            if let Some(looked) = looked.as_ref().filter(|looked| !looked.stands()) {
                return Ok(super::reviewed::later(&id, looked));
            }
            Some((status, give, closing))
        }
        None => None,
    };
    let mut item = app.studio.board.update_said(&id, changes, &who, &actor).await?;
    if let Some((status, give, closing)) = moving {
        // What is said as it is moved goes with the move (`note`); moved with a key, it is the key that moved it.
        let (before, note, closing) = (text(&body, "before"), text(&body, "note"), Some(&closing));
        // Sent back with the client's Send back (`sent_back`), it is said so and not as a move.
        let did = (body.get("sent_back") == Some(&json!(true))).then_some(kernel::worded::SENT_BACK);
        let looked = looked.as_ref();
        let moving = studio::board::Moving { before, note, give, did, closing, release: None, looked };
        item = app.studio.board.move_said(&id, status, moving, &who, &actor).await?;
    }
    Ok(Json(json!(app.studio.board.seen_one(item, &who).await?)).into_response())
}

/// What `seen` says of a card that is moved: the commit of its branch that was looked at, with where the branch is, and
/// that it says one. On a board that keeps a field of its own by that name, what is no commit's whole id is that
/// field's, as it was before a move could name a commit.
async fn looked_at(
    app: &App,
    who: &kernel::Principal,
    id: &str,
    body: &Value,
) -> Result<(Option<Looked>, bool), Error> {
    who.require("board:write")?;
    let (board, record) = app.studio.board.card(id).await?;
    if board.field(SEEN).is_some() && !body[SEEN].as_str().is_some_and(|said| looked::is_whole(said.trim())) {
        return Ok((None, false));
    }
    // Where its branch is, is told to whoever may read the card.
    board.may_read_row(id, &record.data, who)?;
    let tip = async |card: &studio::Item| super::reviewed::tip(app, card).await;
    Ok((told::decided::looked(who, &studio::board::item(record), body, tip).await?, true))
}

/// Presses something a card's column offers on it, or takes a press back
/// (`back`): as whoever asks, and with a key, as that key. Who may is what
/// the action's row says (`studio::pressed`).
async fn item_press(
    State(app): State<App>,
    Said { who, actor }: Said,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let action =
        text(&body, "action").ok_or_else(|| Error::invalid("which action? give `action`, its name"))?;
    // As for a change (`within`): only one project's card was asked for.
    if let Some(project) = text(&body, "within") {
        who.require("board:write")?;
        if app.studio.board.get(&id).await?.project != project {
            return Err(Error::invalid(format!(
                "`{id}` is not a card of `{project}`, and only that project's were asked for"
            ))
            .into());
        }
    }
    let back = body.get("back").and_then(Value::as_bool).unwrap_or(false);
    let pressing = app.studio.board.press(&id, (action, back), &who, (None, Some(&actor), None)).await?;
    Ok(Json(json!(pressing)))
}

/// Why a card an agent has in hand is not taken away, and what to do: wait for the turn, or move the card off,
/// which calls its round off.
fn in_hand_said(card: &studio::Item, first: &str, held: &Value) -> String {
    let doing = match held["does"].as_str() {
        Some("works") => "working it",
        Some("looks") => "looking it over",
        Some("plans") => "planning it",
        Some("contends") => "working one of its tries",
        Some("judges") => "judging its tries",
        _ => "on it",
    };
    let (id, slot, at) = (&card.id, held["slot"].as_str().unwrap_or("an agent"), &card.card.status);
    format!(
        "{slot} has {id} in hand just now, {doing}, and it is not taken away from under it: wait for its turn to \
         end, or move {id} out of {at} first, which calls its round off (`{cli} board move {id} {first}`), and take \
         it away then",
        cli = brand::CLI
    )
}

/// A card taken to the Trash, saying the cards not done that waited on it (`waited`, each as whoever asks may read
/// it, and how many more they may not, `unseen`), which it frees (card 1342). With `?in_hand=refuse` it is refused
/// where an agent has it in hand, as `mw board remove` asks (card 1341); `allow`, the usual, takes it from the agent,
/// whose round is called off as a card taken away calls it off.
async fn item_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(asked): Query<std::collections::BTreeMap<String, String>>,
) -> ApiResult<Json<Value>> {
    match asked.get("in_hand").map(String::as_str) {
        None | Some("allow") => {}
        Some("refuse") => {
            // Nothing of who has it is said to whoever may not take it away, nor read it.
            who.require("board:write")?;
            let (board, record) = app.studio.board.card(&id).await?;
            board.may_read_row(&id, &record.data, &who)?;
            let card = studio::board::item(record);
            if let Some(held) = app.agents.holding_card(&id).await? {
                let first =
                    app.studio.board.columns(&card.project).await?.into_iter().next().unwrap_or_default();
                return Err(Error::conflict(in_hand_said(&card, &first, &held)).into());
            }
        }
        Some(other) => {
            return Err(Error::invalid(format!(
                "`in_hand={other}` is not a way: `refuse` refuses a card an agent has in hand, `allow` takes it"
            ))
            .into());
        }
    }
    let removed = app.studio.board.remove(&id, &who).await?;
    app.agents.card_removed(&id).await;
    let mut answer = crate::trash::moved(&app, removed.trash).await;
    answer["waited"] = json!(removed.waited);
    answer["unseen"] = json!(removed.unseen);
    Ok(Json(answer))
}
