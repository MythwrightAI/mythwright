//! The views of a table as whoever asks sees them (`typed::whose`): every
//! shared view, and their own private ones; and what they changed of a
//! shared view and keep to themselves until they save it for everybody
//! (`people::drafted`), which they alone are handed.
//!
//! Every answer that hands a table out says it as the asker sees it
//! ([`seen`]): nobody is handed somebody else's private view, nor its
//! name, by any route here or in `collab`.

use axum::extract::{Path, State};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use kernel::{Error, Principal};
use serde_json::{Value, json};
use studio::views::Visibility;
use studio::whose::Saving;
use studio::{Collection, View};

use super::text;
use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/collections/{project}/{name}/views", get(listed).post(save))
        .route("/collections/{project}/{name}/views/{view}", delete(remove))
        .route("/collections/{project}/{name}/views/{view}/share", post(share))
        .route("/collections/{project}/{name}/views/{view}/draft", put(draft_keep).delete(draft_forget))
        .route("/collections/{project}/{name}/views/{view}/draft/save", post(draft_save))
}

/// Tables as `who` is handed them: the views they see, and beside them
/// (`drafts`) what they changed of each and keep to themselves, each as
/// the view it is a draft of would be with it. All of `who`'s drafts of
/// the project (or of every project) are read once.
pub(crate) async fn seen(
    app: &App,
    tables: Vec<Collection>,
    who: &Principal,
    project: Option<&str>,
) -> Result<Vec<Value>, Error> {
    let drafts = app.studio.drafted.of(who, project).await?;
    let actor = who.actor();
    Ok(tables
        .into_iter()
        .map(|table| {
            // A draft of a view somebody else keeps to themselves stands for nothing here.
            let theirs =
                |name: &str| table.views.iter().any(|view| view.name == name && !view.seen_by(&actor));
            let mine: Vec<Value> = drafts
                .iter()
                .filter(|one| {
                    one.project == table.project && one.collection == table.name && !theirs(&one.view)
                })
                .filter_map(|one| serde_json::from_value::<View>(one.draft.clone()).ok())
                .map(|mut draft| {
                    let of = table.views.iter().find(|view| view.name == draft.name);
                    (draft.visibility, draft.owner) =
                        of.map_or((Visibility::Shared, None), |of| (of.visibility, of.owner.clone()));
                    json!(draft)
                })
                .collect();
            let mut said = json!(table.seen_by(&actor));
            said["drafts"] = Value::Array(mine);
            said
        })
        .collect())
}

/// One table as `who` is handed it ([`seen`]).
pub(crate) async fn one(app: &App, table: Collection, who: &Principal) -> Result<Value, Error> {
    let project = table.project.clone();
    Ok(seen(app, vec![table], who, Some(&project)).await?.pop().unwrap_or(Value::Null))
}

/// A view as a page or a command sends it, under `name`.
fn view_of(body: &Value, name: &str) -> Result<View, Error> {
    Ok(View {
        name: name.to_string(),
        kind: text(body, "kind").unwrap_or("table").to_string(),
        by: text(body, "by").map(str::to_string),
        saved: true,
        // The fields it leaves out; said or not, a view somebody saves is kept with which.
        hides: body
            .get("hides")
            .and_then(Value::as_array)
            .map(|names| names.iter().filter_map(Value::as_str).map(str::to_string).collect()),
        group: text(body, "group").filter(|field| !field.is_empty()).map(str::to_string),
        done: text(body, "done").filter(|field| !field.is_empty()).map(str::to_string),
        only: View::held_to(name, body.get("only"))?,
        // The order of its columns, which it is frozen up to and the figures at their feet, as a behaviour says them.
        shown: match body.as_object() {
            Some(said) => kernel::columns::Columns::read(name, said)?,
            None => Default::default(),
        },
        lanes: View::lanes_of(name, body.get("lanes"))?,
        // The order its records are shown in where nothing else orders them; as placed is nothing said.
        sort: text(body, "sort").filter(|sort| !sort.is_empty() && *sort != "placed").map(str::to_string),
        // What every row has that it shows: not said, it was never offered them; said empty, it said no.
        stamps: View::stamps_read(name, body.get("stamps"))?,
        // Whose it is and who sees it are the table's to say (`whose::put`), never what is sent.
        ..View::default()
    })
}

/// The table, read for whoever asks: one they may not read is not there for them.
async fn readable(app: &App, project: &str, name: &str, who: &Principal) -> Result<Collection, Error> {
    let table = app.studio.collections.get(project, name).await?;
    if table.open_to(who).is_err() {
        return Err(Error::not_found(format!("`{project}` has no table called `{name}`")));
    }
    table.may_read(who)?;
    Ok(table)
}

/// The views of a table whoever asks sees, each with who sees it, and
/// what they changed of each and keep to themselves.
async fn listed(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let table = one(&app, readable(&app, &project, &name, &who).await?, &who).await?;
    Ok(Json(json!({ "views": table["views"], "drafts": table["drafts"] })))
}

/// Saves a view of a collection: a way of laying it out, under a name. A
/// new one is its maker's alone; one that was saved under another name
/// until now (`was`) is that one, renamed, and anybody's drafts of it
/// follow it.
async fn save(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let view = view_of(&body, text(&body, "name").unwrap_or_default())?;
    let was = text(&body, "was").filter(|was| *was != view.name.trim()).map(str::to_string);
    let saving = Saving { was: was.clone(), share: false };
    let kept = app.studio.collections.save_view(&project, &name, view.clone(), &saving, &who).await?;
    if let Some(was) = was {
        let now = kept.views.iter().find(|one| one.seen_by(&who.actor()) && one.name == view.name.trim());
        app.studio.drafted.moved(&who, &project, &name, &was, now.map(|one| one.name.as_str())).await?;
    }
    Ok(Json(one(&app, kept, &who).await?))
}

/// Takes a view away, with everybody's drafts of it.
async fn remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name, view)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    let left = app.studio.collections.remove_view(&project, &name, &view, &who).await?;
    app.studio.drafted.moved(&who, &project, &name, &view, None).await?;
    Ok(Json(one(&app, left, &who).await?))
}

/// Shares one's own private view with everybody who may read the table:
/// whoever may change the table does.
async fn share(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name, view)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    let table = readable(&app, &project, &name, &who).await?;
    let found = table.views.iter().find(|one| one.name == view && one.seen_by(&who.actor()));
    let found =
        found.cloned().ok_or_else(|| Error::not_found(format!("`{name}` has no view called `{view}`")))?;
    let saving = Saving { was: None, share: true };
    let kept = app.studio.collections.save_view(&project, &name, found, &saving, &who).await?;
    Ok(Json(one(&app, kept, &who).await?))
}

/// Keeps the view as the asker changed it, theirs alone until they save
/// it for everybody: anybody who may read the table may.
async fn draft_keep(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name, view)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let table = readable(&app, &project, &name, &who).await?;
    if table.views.iter().any(|one| one.name == view && !one.seen_by(&who.actor())) {
        return Err(Error::not_found(format!("`{name}` has no view called `{view}`")).into());
    }
    let draft = view_of(&body, &view)?.into_saved();
    draft.check(&table.fields)?;
    draft.shows(&table.fields)?;
    app.studio.drafted.keep(&who, &project, &name, &view, &json!(draft)).await?;
    Ok(Json(one(&app, table, &who).await?))
}

/// Forgets what the asker changed of the view: it is as it is saved again.
async fn draft_forget(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name, view)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    let table = readable(&app, &project, &name, &who).await?;
    app.studio.drafted.forget(&who, &project, &name, &view).await?;
    Ok(Json(one(&app, table, &who).await?))
}

/// Saves what the asker changed of the view for everybody, as any change
/// to the view is saved, and forgets it as theirs. A view nobody has saved
/// yet (the look a table has where it keeps none) is saved shared.
async fn draft_save(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name, view)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    let table = readable(&app, &project, &name, &who).await?;
    let draft = app.studio.drafted.one(&who, &project, &name, &view).await?;
    let draft: View = draft.and_then(|draft| serde_json::from_value(draft).ok()).ok_or_else(|| {
        Error::not_found(format!("you have changed nothing of `{view}` of `{name}` that is not saved"))
    })?;
    let own =
        table.views.iter().any(|one| one.name == view && one.private_to() == Some(who.actor().as_str()));
    let saving = Saving { was: None, share: !own };
    let kept = app
        .studio
        .collections
        .save_view(&project, &name, View { name: view.clone(), ..draft }, &saving, &who)
        .await?;
    app.studio.drafted.forget(&who, &project, &name, &view).await?;
    Ok(Json(one(&app, kept, &who).await?))
}
