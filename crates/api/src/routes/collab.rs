//! The board, records, and agents. Channels are in `talk`.

use agents::SlotSpec;
use axum::extract::{Path, Query, State};
use axum::routing::{delete, get, patch, post, put};
use axum::{Json, Router};
use kernel::Error;
use serde::Deserialize;
use serde_json::{Value, json};
use studio::Changes;
use studio::kept::Over;

use super::{required, text};
use crate::http::ApiResult;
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
        .route("/collections/{project}/{name}/fields/{field}/icon", put(icon_choose).delete(icon_remove))
        .route("/collections/{project}/{name}/title", put(title_choose).delete(title_remove))
        .route("/collections/{project}/{name}/fields", post(column_add))
        .route("/collections/{project}/{name}/fields/{field}", patch(column_change).delete(column_remove))
        .route("/board/{project}/items", post(item_add))
        .route("/board/items/{id}", get(item_get).patch(item_change).delete(item_remove))
        .route("/board/items/{id}/press", post(item_press))
        .route("/board/items/{id}/cost", get(item_cost))
        .route("/agents", get(agents).post(agent_add))
        .route("/agents/{name}", delete(agent_stop).patch(agent_give))
        .route("/agents/{name}/remove", get(agent_removal).post(agent_remove))
        .route("/agents/{name}/turns", get(agent_turns))
        .route("/agents/{name}/try", post(agent_try))
        .route("/providers/{name}/models", get(provider_models).post(provider_models_again))
        .route("/packages", get(extensions).post(extension_add))
        .route("/packages/{name}", delete(extension_remove))
        .route("/packages/{name}/update", post(extension_update))
}

/// An agent as a request to add or change one says it: what it leaves unsaid is as it was, or as a new one's is.
pub(super) fn slot_asked(body: &Value) -> Result<SlotSpec, kernel::Error> {
    Ok(SlotSpec {
        name: required(body, "name")?.to_string(),
        adapter: text(body, "adapter").map(str::to_string),
        model: text(body, "model").map(str::to_string),
        project: text(body, "project").map(str::to_string),
        channel: text(body, "channel").map(str::to_string),
        instructions: text(body, "instructions").map(str::to_string),
        scopes: strings(body, "scopes"),
        permission_mode: text(body, "permission_mode").map(str::to_string),
        signins: strings(body, "signins"),
        role: body.get("role").and_then(Value::as_str).map(str::to_string),
        rank: body.get("rank").and_then(Value::as_i64),
        wall: agents::walled::said(body.get("wall"))?,
        reads: strings(body, "reads"),
        changes: strings(body, "changes"),
        git: text(body, "git").map(str::to_string),
        secrets: strings(body, "secrets"),
        outlives: agents::running::said(body.get("outlives"))?,
        web: agents::running::said_of_the_web(body.get("web"))?,
        steps: agents::running::said_of_steps(body.get("steps"))?,
        commands: strings(body, "commands"),
        on_stop: text(body, "on_stop").map(str::to_string),
        order: text(body, "order").map(str::to_string),
        environment: text(body, "environment").map(str::to_string),
        works: text(body, "works").map(str::to_string),
    })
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
    let said = topics::comments::Saying::read(&body)?;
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

/// What has happened to a record, oldest first. It is there whether or not the record still is.
async fn record_history(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    reads_history(&app, &who, &id).await?;
    Ok(Json(json!({ "history": app.studio.collections.history(&id).await? })))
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
                 the rows a relation names show the rows that name them) or `shown_chart` (the chart they are drawn as \
                 there, or null to list them)",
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
const MOVING: &[&str] = &["before", "note", "fields", "within", "give"];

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
) -> ApiResult<Json<Value>> {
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
            app.studio.board.may_move(&id, status, &who).await?;
            // Why it is closed goes with the move to the last column, in its write (`typed::closing`).
            Some((status, give, typed::closing::Closing::taken(&mut changes.more)))
        }
        None => None,
    };
    let mut item = app.studio.board.update_said(&id, changes, &who, &actor).await?;
    if let Some((status, give, closing)) = moving {
        // What is said as it is moved goes with the move (`note`); moved with a key, it is the key that moved it.
        let (before, note, closing) = (text(&body, "before"), text(&body, "note"), Some(&closing));
        let moving = studio::board::Moving { before, note, give, closing };
        item = app.studio.board.move_said(&id, status, moving, &who, &actor).await?;
    }
    Ok(Json(json!(app.studio.board.seen_one(item, &who).await?)))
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

async fn item_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let trash = app.studio.board.remove(&id, &who).await?;
    Ok(Json(crate::trash::moved(&app, trash).await))
}

async fn agents(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("agents:read")?;
    // Each with what its model is called, as far as is known without asking.
    let mut slots: Vec<Value> = Vec::new();
    // What is running that brings each up and counts it, where something
    // does: its project is that one's, and it is not moved from here.
    let brought = app.agents.bringing(&app.engine).await?;
    // Of the projects whoever asks opens: one of no project is the factory's (decision 0012, D8).
    for slot in app.agents.slots().await?.into_iter().filter(|slot| slot.shown_to(&who)) {
        let mut described = json!(slot);
        described["model_name"] = json!(app.agents.model_name(&slot));
        // The id its program last said it used, so that a message that names it is said by the name above.
        described["model_reported"] = json!(app.agents.model_reported(&slot.name));
        // What its program sees of this device, as walls are held while the daemon runs.
        described["sees"] = json!(app.agents.sees(&slot));
        match brought.get(&slot.name) {
            Some(agents::Brought::By(by)) => described["held_by"] = json!(by.key),
            // One added by hand, with the text of its own it was applied as.
            Some(agents::Brought::Own(own)) => {
                described["instance"] = json!(own.id);
                // The template it was made from, for reading only (`Made from`).
                described["template"] = own.params.get("template").cloned().unwrap_or(Value::Null);
            }
            _ => {}
        }
        // Of one this factory does not start: whether it has joined, and
        // whether an invitation waits for it.
        if slot.external() {
            described["external"] = json!(app.agents.standing(&slot).await?);
        }
        // What it is at and what waits for it, for a page that opened after it began.
        let hand = app.agents.at_hand(&slot.name, &who).await?;
        if let Some(at) = hand.working {
            described["working"] = json!(at);
        }
        if !hand.waiting.is_empty() {
            described["waiting"] = json!(hand.waiting);
        }
        slots.push(described);
    }
    Ok(Json(json!({
        "agents": slots,
        "adapters": app.agents.adapters(),
        "default_adapter": app.agents.default_adapter(),
        // The same, with what a person choosing between them needs to know.
        "providers": app.agents.providers(),
        "permissions": agents::PERMISSIONS.iter().map(|(name, means)| json!({ "name": name, "means": means })).collect::<Vec<_>>(),
    })))
}

#[derive(Deserialize)]
struct ModelsQuery {
    /// Ask the program again instead of answering from memory.
    #[serde(default)]
    fresh: bool,
}

/// The models one provider offers. For a package that asks its program this
/// can take a few seconds the first time, which is why it is its own read
/// and not part of the list of agents.
async fn provider_models(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Query(query): Query<ModelsQuery>,
) -> ApiResult<Json<Value>> {
    who.require("agents:read")?;
    // Reading never runs a program a second time: a page that is only
    // looked at must not be able to set one going with its reader's session.
    if query.fresh {
        return Err(Error::invalid("to have the program asked again, send this as `POST`").into());
    }
    // Asked for the first time, its program is run: that is done for
    // whoever may change agents, and read afterwards by whoever may see them.
    if !app.agents.knows_models(&name) {
        who.require("agents:write")?;
    }
    Ok(Json(json!({ "models": app.agents.models(&name, false).await? })))
}

/// Asks a provider's program again which models it offers.
async fn provider_models_again(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require("agents:write")?;
    Ok(Json(json!({ "models": app.agents.models(&name, true).await? })))
}

async fn extensions(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("agents:read")?;
    // Which of them are not the ones of their names that came with this
    // installation: installed as a copy, each says what it said then.
    // Where each differs is said with it; which of the two is the earlier
    // is not known, and is not said.
    let behind = app.agents.behind_by();
    let installed: Vec<Value> = app
        .agents
        .extensions()
        .iter()
        .map(|extension| {
            let mut info = extension.listed();
            let differs = behind.get(&extension.name);
            info["behind"] = json!(differs.is_some());
            if let Some(differs) = differs {
                info["differs"] = differs.to_json();
            }
            info
        })
        .collect();
    // What came with the product and could be installed with one request.
    let offered: Vec<Value> = app.agents.offered().iter().map(|extension| extension.listed()).collect();
    Ok(Json(json!({ "packages": installed, "offered": offered })))
}

/// Installs a package: one that came with the product, by `{ "name": ... }`,
/// or any other from its manifest, `{ "source": "<the file's text>" }`.
async fn extension_add(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let extension = match text(&body, "name") {
        Some(name) => {
            shaped::packaged::kept(&app.brought, app.agents.add_offered(name, &who).await?, &who).await?
        }
        None => {
            // The files of the package's folder beside its manifest, by
            // where each is in it: what its manifest names is kept.
            let beside: std::collections::BTreeMap<String, String> =
                serde_json::from_value(body.get("files").cloned().unwrap_or_else(|| json!({}))).map_err(
                    |_| kernel::Error::invalid("`files` is each file's place in the package and its text"),
                )?;
            shaped::packaged::install(&app.agents, &app.brought, required(&body, "source")?, &beside, &who)
                .await?
        }
    };
    Ok(Json(extension.listed()))
}

/// Takes the package that came with this installation in place of the
/// installed copy of that name: `updated` says whether anything was
/// replaced, and `differs` where the one that came differed from the copy.
/// It is asked, and never done unasked.
async fn extension_update(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    let taken = app.agents.take_what_came(&name, &who).await?;
    shaped::packaged::kept(&app.brought, taken.extension.clone(), &who).await?;
    let mut info = taken.extension.listed();
    info["updated"] = json!(taken.differs.is_some());
    if let Some(differs) = &taken.differs {
        info["differs"] = differs.to_json();
    }
    Ok(Json(info))
}

async fn extension_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    app.agents.remove_extension(&name, &who).await?;
    Ok(Json(json!({ "ok": true })))
}

async fn agent_add(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let (spec, more) = (slot_asked(&body)?, crate::byhand::more_of(&body));
    let (spec, more) = app.shaped.from_template(text(&body, "template"), spec, more).await?;
    super::fleetheld::may_place(&app, Some(&spec), &spec.name, spec.project.as_deref(), &who).await?;
    let before = app.agents.find(&kernel::text::slug(&spec.name)).await?;
    let project = spec.project.clone().or_else(|| before.as_ref().and_then(|slot| slot.project.clone()));
    let groups = super::grouped::at_the_door(&app, &body, &spec.name, project.as_deref(), &who).await?;
    let slot = crate::byhand::add(&app.engine, &app.agents, spec, more, &who).await?;
    super::grouped::joined_at_the_door(&app, &groups, &slot.name, &who).await?;
    Ok(Json(seen(&app, crate::byhand::answered(before.as_ref(), &slot), &slot)))
}

/// Changes what an agent holds, whole, the project it works in, or both,
/// and nothing else of it: one that is stopped stays stopped. Whoever
/// asks gives nothing they do not hold. The answer says what the change
/// comes to for the work it has in hand (`said`).
async fn agent_give(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    // What it holds, the project it works in, or both, the first first.
    let before = app.agents.find(&kernel::text::slug(&name)).await?;
    let project = match body.get("project") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(project)) => Some(Some(project.clone())),
        Some(_) => {
            return Err(
                Error::invalid("`project` is the project it is to work in, or `null` for none").into()
            );
        }
    };
    let scopes = strings(&body, "scopes");
    let beside =
        body.as_object().is_some_and(|said| said.keys().any(|key| key != "scopes" && key != "project"));
    if (scopes.is_none() && project.is_none()) || beside {
        return Err(Error::invalid(
            "an agent is changed here by `scopes`, what it is to hold, all of it, as a list; by `project`, the \
             project it is to work in, or `null` for none; or by both; nothing else of it is changed",
        )
        .into());
    }
    // Both said, everything either asks is asked before what it holds is
    // given: a move refused then gives nothing.
    if let (Some(scopes), Some(project)) = (&scopes, &project) {
        let both = (scopes.as_slice(), project.as_ref());
        crate::byhand::may_give_and_move(&app.engine, &app.agents, &name, both, &who).await?;
    }
    let mut slot = None;
    if let Some(scopes) = scopes {
        slot = Some(crate::byhand::give(&app.engine, &app.agents, &name, scopes, &who).await?);
    }
    if let Some(project) = project {
        // Made or moved into a project by whoever opens it, an agent that is listed to them (decision 0012, §3).
        if before.as_ref().is_some_and(|slot| !slot.shown_to(&who)) {
            return Err(Error::not_found(format!("there is no agent called `{name}`")).into());
        }
        super::fleetheld::may_place(&app, None, &name, project.as_deref(), &who).await?;
        slot = Some(crate::byhand::move_to(&app.engine, &app.agents, &name, project, &who).await?);
    }
    let slot = slot.expect("one of the two was said");
    Ok(Json(seen(&app, crate::byhand::answered(before.as_ref(), &slot), &slot)))
}

#[derive(Deserialize)]
struct StopQuery {
    /// Let it finish what it has in hand first.
    #[serde(default)]
    idle: bool,
    /// Only if it is this project's: asked by the factory's bot, of what
    /// it is told in that project's channel.
    within: Option<String>,
    /// Stopped at once, what becomes of what waits for it, over its slot's.
    queue: Option<String>,
}

/// Stops an agent: at once, with what it was doing, or with `?idle=true`
/// when it has finished what it has in hand.
async fn agent_stop(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Query(how): Query<StopQuery>,
) -> ApiResult<Json<Value>> {
    who.require("agents:write")?;
    if let Some(project) = &how.within
        && app.agents.slot(&name).await?.project.as_deref() != Some(project.as_str())
    {
        return Err(Error::invalid(format!(
            "`{name}` is not one of `{project}`'s agents, and only that project's were asked for"
        ))
        .into());
    }
    if how.idle {
        return Ok(Json(json!({ "ok": true, "leaving": !app.agents.leave(&name).await? })));
    }
    let queue = how.queue.as_deref().map(kernel::queues::OnStop::of).transpose().map_err(Error::invalid)?;
    let agents::stopping::Stopped { queue, failed, kept, handed } = app.agents.stop_as(&name, queue).await?;
    let handed: Vec<Value> = handed.into_iter().map(|(turn, to)| json!({ "turn": turn, "to": to })).collect();
    Ok(Json(
        json!({ "ok": true, "leaving": false, "queue": queue, "failed": failed, "kept": kept, "handed": handed }),
    ))
}

/// What taking an agent away would come to, asked before it is done:
/// what goes with it, and why it cannot be as things stand. The same
/// people may ask as may do it.
async fn agent_removal(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!(app.agents.remove(&name, &who, &app.engine, true).await?)))
}

/// Takes an agent away for good (`agents::removed`): a person's to do,
/// refused for one that something running counts and for one with work
/// in hand. `DELETE` of an agent stops it and keeps it, as it always did.
async fn agent_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!(app.agents.remove(&name, &who, &app.engine, false).await?)))
}

/// Starts an agent's program as a turn of its would, and asks it what it
/// offers: whether it works where it will work, without giving it any.
/// With a `channel` kept to its members, as a turn asked there would
/// start it: in the home it has for that channel.
async fn agent_try(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    body: Option<Json<Value>>,
) -> ApiResult<Json<Value>> {
    let body = body.map(|Json(body)| body).unwrap_or_default();
    Ok(Json(json!(app.agents.try_program_in(&name, text(&body, "channel"), &who).await?)))
}

async fn agent_turns(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require("agents:read")?;
    // What an agent was asked holds what was said where it listens, and
    // what it answered was said there: both are the channels' to show.
    who.require("channels:read")?;
    // Of an agent listed to whoever asks, and of no other, which is not there for them (decision 0012, D8).
    if let Some(slot) = app.agents.find(&kernel::text::slug(&name)).await?
        && !slot.shown_to(&who)
    {
        return Err(Error::not_found(format!("there is no agent called `{name}`")).into());
    }
    // One asked in a channel kept to its members is shown whole to whoever
    // reads that channel, and to anybody else without its words.
    Ok(Json(json!({ "turns": app.agents.turns_for(&name, 50, &who).await? })))
}

/// An agent as it is answered, with what its program sees of this device as walls are held now.
fn seen(app: &App, mut answer: Value, slot: &agents::Slot) -> Value {
    answer["sees"] = json!(app.agents.sees(slot));
    answer
}
