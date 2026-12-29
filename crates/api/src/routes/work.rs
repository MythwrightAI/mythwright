//! Projects and their files; what is applied, instances and runs.

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::{Error, ErrorKind};
use runner::{Apply, ProcessFilter};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{required, text};
use crate::handed;
use crate::http::ApiResult;
use crate::state::{App, Auth, Door};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/projects", get(projects).post(project_create))
        .route("/projects/{id}", get(project).patch(project_rename).delete(project_forget))
        .route("/projects/{id}/trust", post(project_trust))
        .route("/projects/{id}/move", post(project_move))
        .route("/projects/{id}/place", post(project_place))
        .route("/projects/{id}/fleet", post(fleet_init))
        .route("/projects/{id}/starts", post(project_starts))
        .route("/starts", get(starts_settings))
        .route("/projects/{id}/scan", post(scan))
        .route("/preview", post(page_preview))
        .route("/actions", get(actions))
        .route("/apply", post(apply))
        .route("/processes", get(processes))
        .route("/processes/{id}", get(process))
        .route("/processes/{id}/versions", get(process_versions))
        .route("/processes/{id}/apply", post(process_apply))
        .route("/processes/{id}/stop", post(process_stop))
        .route("/processes/{id}/labels", axum::routing::put(process_labels))
        .route("/runs", get(runs))
        .route("/runs/{id}", get(run))
        .route("/runs/{id}/steps/{step}/log", get(step_log))
}

async fn projects(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    // Where the factory makes projects, said to whoever may read their
    // paths: the folders a person arranged them in under it are a client's
    // to list them by.
    let made_in = app.studio.projects.made_in().to_string_lossy().into_owned();
    // The projects whoever asks opens, and no other (decision 0012, D8).
    let mut listed = app.studio.projects.list().await?;
    listed.retain(|project| who.opens(&project.id));
    // One made over another of its id, from before that was refused: said to whoever opens everything, and nobody else.
    let twice = match who.opens.every() {
        true => app.studio.projects.twice().await?,
        false => projects::Twice::default(),
    };
    let listed: Vec<Value> = listed
        .into_iter()
        .map(|project| {
            // Its work stopped for a while is said with it, wherever it is shown (decision 0048).
            let stopped =
                app.engine.hold_of(&project.id).filter(|hold| hold.stands != runner::Stands::GoingOn);
            let mixed = twice.mixed(&project.id);
            let mut said = json!(project.seen_by(&who));
            if let Some(stopped) = stopped {
                said["stopped"] = json!(stopped);
            }
            if let Some(mixed) = mixed {
                said["mixed"] = mixed;
            }
            said
        })
        .collect();
    Ok(Json(json!({ "projects": listed, "projects_folder": made_in })))
}

async fn project_create(
    State(app): State<App>,
    Auth(who): Auth,
    Door(door): Door,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let path = text(&body, "path").map(std::path::PathBuf::from);
    // Read before anything is made: a request that names something no
    // project starts with adds nothing.
    let mut asked = crate::usual::asked(&app.engine, &body).await?;
    // And where its fleet is to report, where that is not a channel of
    // its own: checked before anything is made, and handed to the fleet.
    if let Some(channel) = text(&body, "channel") {
        let name = required(&body, "name")?;
        reporting_in(&app, asked.as_deref_mut(), name, channel, &who).await?;
    }
    let documents = crate::usual::documents(asked.as_deref());
    // And the workspace it is to be in, where one was said: a project is
    // not made for one there is not, nor for one whoever asks does not
    // open (card 1854). With none said it is in the usual one. Either way
    // its place is written with its row.
    let workspace = match text(&body, "workspace") {
        Some(workspace) => {
            who.require("projects:write")?;
            let said = studio::Belongs::Workspace(workspace);
            studio::whereto::opened(&app.studio, studio::whereto::Goes::Project, said, &who).await?
        }
        None => None,
    };
    let (name, projects) = (required(&body, "name")?, &app.studio.projects);
    // What it is to be given is written with its row, and owed until it is begun (`setup::owed`, card 1416).
    let owed = asked.as_deref().and_then(|rows| setup::owed::owing(rows, &who));
    // And through which door it was asked for, kept with whoever asked (card 1462).
    let given = projects::Given { owed, through: Some(door), ..projects::Given::default() };
    let (project, first_commit) =
        projects.create_given(name, path, &who, documents, workspace.as_deref(), given).await?;
    let mut answer = json!(project);
    // Whether what the factory started it with is its first commit, and
    // what to do where it is not.
    if let Some(first_commit) = first_commit {
        answer["first_commit"] = json!(first_commit);
    }
    if let Some(workspace) = app.studio.workspaces.of_project(&project.id).await? {
        answer["workspace"] = json!(workspace);
    }
    // What it started with: each row applied as whoever added the
    // project, said by its name with its instance. What it was not given
    // is said (`left`), and is no reason for the project not to have been
    // added; asked for nothing (`false`), it is said to have been given
    // nothing, so that what was set up is always in the answer.
    answer["set_up"] = match asked {
        Some(asked) => {
            let given = crate::usual::give(&app.engine, &project, &who, &asked).await;
            setup::owed::paid(&app.journal, &project.id).await;
            given
        }
        None => json!({}),
    };
    // Where its fleet reports, where it was made to report elsewhere.
    if text(&body, "channel").is_some() {
        answer["reports"] = json!(app.settings.channel_said(&project.id).await);
    }
    Ok(Json(answer))
}

/// Has the fleet a project is made with report in `channel`, a channel
/// there is, in place of one of its own (`channel` of `POST
/// /api/projects`): its row of what the project is set up with is handed
/// the channel's id, and told no channel of the project's. Refused where
/// no fleet is asked for, and for a channel a fleet may not report in
/// (`settings::Settings::channel_for`).
async fn reporting_in(
    app: &App,
    asked: Option<&mut [deciding::setups::Row]>,
    name: &str,
    channel: &str,
    who: &kernel::Principal,
) -> kernel::Result<()> {
    let fleet = |row: &&mut deciding::setups::Row| {
        row.on && [deciding::setups::FLEET, deciding::setups::FLEET_SHIPS].contains(&row.behaviour.as_str())
    };
    let Some(row) = asked.and_then(|rows| rows.iter_mut().find(fleet)) else {
        return Err(Error::invalid(format!(
            "a project made to have its fleet report in #{channel} needs its fleet: ask for it with the project \
             (leave out `--bare` and `--without fleet`), or give it one later and say where it reports then \
             (`{cli} fleet channel <project> {channel}`)",
            cli = brand::CLI
        )));
    };
    // Handing the fleet a channel is applying it: asked by its name (decision 0033).
    who.require_apply(deciding::setups::FLEET_SHIPS)?;
    let handed = app.settings.channel_for(&kernel::text::slug(name), Some(channel), who).await?;
    row.told.retain(|told| told != "channel");
    row.with.insert("channel".into(), json!(handed));
    Ok(())
}

async fn project(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    Ok(Json(json!(app.studio.projects.get(&id).await?.seen_by(&who))))
}

/// Calls a project something else: `{ "name": ... }`, what people read
/// it as; and with `"id"`, gives it another id from the daemon's next
/// start, which is asked at once where something keeps the daemon running
/// (`folders::renamed`), its folder moved with it where `"move_folder"`
/// says so. Either may be said alone.
async fn project_rename(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let name = body.get("name").and_then(Value::as_str);
    let new_id = body.get("id").and_then(Value::as_str);
    if name.is_none() && new_id.is_none() {
        return Err(Error::invalid(
            "`name` is needed: what the project is to be called (or `id`, the id it is to have)",
        )
        .into());
    }
    if let Some(to) = new_id {
        // Refused before its name is changed, so that a request refused changes nothing.
        who.require("admin")?;
        if let Some(why) = app.studio.projects.new_id_refused(&id, to) {
            return Err(Error::invalid(why).into());
        }
    }
    let mut answer = match name {
        Some(name) => json!(app.studio.projects.rename(&id, name, &who).await?.seen_by(&who)),
        None => json!(app.studio.projects.get(&id).await?.seen_by(&who)),
    };
    if let Some(to) = new_id {
        let move_folder = body.get("move_folder").and_then(Value::as_bool).unwrap_or(false);
        let movers = folders::project_folder::Movers {
            studio: &app.studio,
            agents: &app.agents,
            hosting: &app.hosting,
        };
        let asked = folders::renamed::change_id(&movers, &id, to, move_folder, &who).await?;
        if let Some(moved) = &asked.moved {
            answer["path"] = json!(moved.path);
        }
        let restarts = app.restarting.ask();
        let said = match restarts {
            true => format!(
                "`{id}` becomes `{to}` now: the factory starts again to carry it, and `{id}` answers for it as an \
                 alias for {} days",
                app.studio.projects.alias_days()
            ),
            false => format!(
                "`{id}` becomes `{to}` as the factory next starts (nothing keeps this one running to start it \
                 again now: `{cli} down`, then `{cli} up`), and `{id}` answers for it as an alias for {} days from then",
                app.studio.projects.alias_days(),
                cli = brand::CLI
            ),
        };
        answer["id_change"] = json!({
            "to": asked.to, "restarts": restarts, "moved": asked.moved, "folder": asked.folder, "said": said,
        });
    }
    Ok(Json(answer))
}

/// Says whether a project's own files may stand in for the behaviours
/// that ship: `{ "trusted": true }`, or `false` to take it back.
async fn project_trust(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let trusted = body
        .get("trusted")
        .and_then(Value::as_bool)
        .ok_or_else(|| Error::invalid("`trusted` is needed: true, or false to take it back"))?;
    Ok(Json(json!(app.studio.projects.trust(&id, trusted, &who).await?.seen_by(&who))))
}

/// Puts a project where it is drawn in the side panel, for everybody: `{ "under": "<project>" }`, `{ "group":
/// "<name>" }`, or neither for the top (card 1476). Its folder stays where it is. The project as it is now.
async fn project_place(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let to = match (text(&body, "under"), text(&body, "group")) {
        (Some(_), Some(_)) => {
            return Err(Error::invalid(
                "a project is under another project or in a group, not both: say one",
            )
            .into());
        }
        (Some(under), None) => {
            // One the caller does not open is answered as one that is not there (decision 0012, D8).
            if !who.opens(under) {
                return Err(Error::not_found(format!("there is no project `{under}`")).into());
            }
            projects::Place::Under(under.to_string())
        }
        (None, Some(group)) => projects::Place::Group(group.to_string()),
        (None, None) => projects::Place::Top,
    };
    Ok(Json(json!(app.studio.projects.place(&id, to, &who).await?.seen_by(&who))))
}

/// Moves a project's folder: `{ "to": "/a/whole/path" }`, a folder that
/// is not there or is empty. What came of it (`projects::Moved`).
async fn project_move(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let to = text(&body, "to").ok_or_else(|| Error::invalid("`to` is needed: where the folder is to go"))?;
    let movers =
        folders::project_folder::Movers { studio: &app.studio, agents: &app.agents, hosting: &app.hosting };
    let moved =
        folders::project_folder::move_folder(&movers, &id, std::path::Path::new(to), &who, None).await?;
    let mut answer = json!(app.studio.projects.get(&id).await?.seen_by(&who));
    answer["moved"] = json!(moved);
    answer["said"] = json!(moved.sentence());
    Ok(Json(answer))
}

async fn project_forget(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    // With where it was: its channels are its workspace's own from the
    // write that forgets it, and no workspace lists it.
    let channels = channels_of(&app, &id, &who).await;
    // Deleted at once, it takes what runs for it and its agents with it:
    // whoever deletes it is asked what that takes before anything goes.
    let bin = crate::trash::of(&app);
    if bin.kept().await.at_once() {
        who.require("projects:write")?;
        bin.may_take_down(&id, &who).await?;
    }
    let trash = app.studio.projects.forget(&id, &who).await?;
    // What the factory runs for it, its conductor and what keeps its runs, goes as it is forgotten and not once
    // the factory's conductor hears it went: so what is listed once this is answered names neither, and one a
    // run of its conductor applies from here is refused for the project gone (card 1378).
    conducting::actions::let_go(&app.engine, &app.conducting, &id).await?;
    if trash.is_none() {
        // Deleted at once, as the factory keeps nothing that is deleted:
        // its environments and forks go with it now.
        crate::trash::of(&app).project_gone(&id).await?;
    }
    let mut running = still_running(&app, &id, &who).await;
    if let Some(channels) = channels {
        running["channels"] = channels;
    }
    // What it is in the Trash, where it is kept to be given back.
    let mut answer = crate::trash::moved(&app, trash).await;
    answer["running"] = running;
    Ok(Json(answer))
}

/// What goes on for a project that was just forgotten: what was applied
/// for it and is alive, and the agents that are its and are up. The
/// channels that were its are read before it is forgotten
/// ([`channels_of`]).
///
/// Forgetting a project stops nothing, and is not refused for what runs:
/// a project is let go of and taken up again with its fleet where it was,
/// and a folder is forgotten so as to be added under another name. But it
/// said only that the files were where they were, and a project forgotten
/// with its fleet up left a fleet's instances, its agents and its channel
/// with nothing to say whose they had been. So the answer says them, each
/// to whoever may read that kind of thing and nothing of it to anybody
/// else: what holds `projects:write` need not hold the rest.
async fn still_running(app: &App, project: &str, who: &kernel::Principal) -> Value {
    let mut still = json!({});
    if who.can("blueprints:read") {
        // What somebody applied for it: stopping one stops what it started.
        let filter = ProcessFilter {
            live_only: true,
            roots_only: true,
            project: Some(project.to_string()),
            limit: 200,
            ..ProcessFilter::default()
        };
        let applied = app.engine.processes(filter).await.unwrap_or_default();
        let one =
            |one: &runner::ProcessInfo| json!({ "id": one.id, "blueprint": one.behaviour, "key": one.key });
        // But its conductor, which nobody applied and which the factory's stops as the project goes, and what keeps
        // its runs, which goes with it.
        let theirs = [behaviours::conducts::KEY, conducting::kept::KEY];
        let applied = applied.iter().filter(|one| !theirs.contains(&one.key.as_str()));
        still["instances"] = json!(applied.map(one).collect::<Vec<_>>());
    }
    if who.can("agents:read") {
        let slots = app.agents.slots().await.unwrap_or_default();
        let its = slots.iter().filter(|slot| slot.active && slot.project.as_deref() == Some(project));
        still["agents"] = json!(its.map(|slot| slot.name.clone()).collect::<Vec<_>>());
    }
    still
}

/// The channels that are a project's, by what each is called: only those
/// whoever asks reads, which is asked of the channels themselves, and
/// nothing where they read none. Read before the project is forgotten:
/// from that write they are its workspace's own and say no project.
async fn channels_of(app: &App, project: &str, who: &kernel::Principal) -> Option<Value> {
    let read = app.studio.channels.readable(who).await.ok()?;
    let its = read.iter().filter(|channel| channel.project.as_deref() == Some(project));
    Some(json!(its.map(|channel| channel.name.clone()).collect::<Vec<_>>()))
}

async fn fleet_init(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require("projects:write")?;
    let project = app.studio.projects.get(&id).await?;
    Ok(Json(setup::given::fleet_for(&app.engine, &app.studio, &project, &who).await?))
}

/// What each row a project may be set up with may be handed as the
/// project is added: its behaviour's params, less what it is told of the
/// project (`crate::usual::settings`), for the dialog that adds one to
/// draw a form of under each, as the drawer that applies a behaviour
/// draws one. They are what reading the behaviours says: of the
/// factory's default, or of a setup it keeps (`?setup=<name>`).
async fn starts_settings(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<StartsQuery>,
) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    let rows = match asked.setup {
        Some(setup) => crate::usual::of_setup(&app.engine, &setup).await?,
        None => crate::usual::the_usual(&app.engine).await?,
    };
    Ok(Json(crate::usual::settings(&app.engine, &rows, &who)))
}

#[derive(Deserialize)]
struct StartsQuery {
    setup: Option<String>,
}

/// Gives a project that is there what it may be set up with (`{ "names":
/// [...] }`, of the factory's default's rows, or rows of its own): each
/// applied as whoever asks, as it is when a project is added with it. What
/// the project has already is said to be there and is not applied again,
/// and what was left out is said with why.
async fn project_starts(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    // Before anything is said of the project, or of what was named: this is applying, of what was named, which
    // is asked by name once it is read (`usual::give_later`).
    who.require_applying()?;
    let asked = crate::usual::asked_later(&app.engine, &body).await?;
    let project = app.studio.projects.get(&id).await?;
    Ok(Json(crate::usual::give_later(&app.engine, &project, &who, &asked).await?))
}

async fn scan(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    Ok(Json(json!({ "changes": app.studio.projects.scan(&id).await? })))
}

/// Every action a behaviour can decide on this device, with its
/// arguments, and every event it can hear, with what it carries.
async fn actions(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    Ok(Json(json!({
        "actions": app.engine.registry().all_specs(),
        "events": app.engine.registry().events().specs(),
    })))
}

async fn apply(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    Ok(Json(applying(&app, who, &body).await?))
}

/// Applies a blueprint as `who`, as `body` asks: `mw apply`'s door, and
/// the one an offer of a conductor's message is taken through
/// ([`super::offered`]), so a person's apply is one thing however it is asked.
pub(crate) async fn applying(app: &App, who: kernel::Principal, body: &Value) -> kernel::Result<Value> {
    let project = text(body, "project").map(str::to_string);
    // A project that is not there is said so now. Applied all the same,
    // the instance was started under a name nothing answers to: a
    // misspelt project ran, and what it did went nowhere anybody looks.
    if let Some(project) = &project
        && (!who.opens(project) || app.studio.projects.get(project).await.is_err())
    {
        return Err(Error::not_found(format!(
            "there is no project `{project}`, so nothing was applied; `{} project list` says which there are",
            brand::CLI
        )));
    }
    who.require_applying()?;
    if let Some(name) = text(body, "blueprint") {
        who.require_apply(name)?;
    }
    let asks = who.clone();
    // A behaviour, by its name. What a program from before was handed as a
    // text, or a file of a project's, is refused as one this runs no more.
    if text(body, "path").is_some() || body.get("source").is_some_and(|source| !source.is_null()) {
        return Err(Error::invalid(format!(
            "a text or a file is not applied: this program runs blueprints only. Give the name of one \
             (`{} blueprint list`), or load your own as JavaScript (`blueprint load`)",
            brand::CLI
        )));
    }
    let name =
        text(body, "blueprint").ok_or_else(|| Error::invalid("give `blueprint`, the name of a blueprint"))?;
    // Said by whoever applies it, of everything measured under it: what a
    // behaviour that called this one would say with `labels:`.
    let labels = match body.get("labels") {
        None | Some(Value::Null) => Default::default(),
        Some(Value::Object(labels)) => behaviour::labels::given(labels).map_err(Error::invalid)?,
        Some(_) => {
            return Err(Error::invalid(
                "`labels` must be a mapping from a label's name to its value, such as { \"experiment\": \"cart\" }",
            ));
        }
    };
    let mut params = body.get("params").and_then(Value::as_object).cloned().unwrap_or_default();
    let name = setup::given::named(name.to_string(), project.as_deref(), &mut params);
    if kernel::text::unversioned(&name) == deciding::setups::FLEET_SHIPS
        && let Some(id) = params.get("project").and_then(Value::as_str).or(project.as_deref())
    {
        setup::given::may_start(&app.studio, id, &who).await?;
    }
    let request = Apply {
        supervisor: None,
        behaviour: name,
        source: None,
        params,
        key: text(body, "key").map(str::to_string),
        parent: None,
        target: None,
        project,
        principal: who,
        force: body.get("force").and_then(Value::as_bool).unwrap_or(false),
        labels,
        // The empty name is the daemon's own none on purpose, and no request's.
        environment: text(body, "environment").filter(|name| !name.is_empty()).map(str::to_string),
    };
    let applied = app.engine.apply(request).await?;
    let mut answer = json!(applied);
    if let Ok(process) = app.engine.process(&applied.instance).await {
        // Which instance it is, as everything else that names one says it:
        // the behaviour it runs and its key. The id alone says nothing, and
        // whoever applied a text that was there already was told so of a
        // name they had not got (`null is already running this`).
        (answer["blueprint"], answer["key"]) = (json!(process.behaviour), json!(process.key));
        // What the project has not got that this cannot work without: a
        // fleet applied for a project with no board.
        let said =
            crate::usual::lacks(&app.engine, &app.studio, &process.behaviour, process.project.as_deref())
                .await;
        if !said.is_empty() {
            answer["said"] = json!(said);
        }
    }
    if body.get("wait").and_then(Value::as_bool).unwrap_or(false)
        && let Some(run) = &applied.run
    {
        answer["finished"] = handed::run(app, &asks, app.engine.wait_run(run).await?).await;
    }
    Ok(answer)
}

/// What a list is asked for beside `project`, which is read apart
/// ([`named`]): it may be said several times over.
#[derive(Deserialize)]
struct ProcessesQuery {
    live: Option<bool>,
    parent: Option<String>,
    roots: Option<bool>,
    /// Only those of this behaviour (what a project's pipeline ran as),
    /// and only those under this environment of their project's.
    #[serde(rename = "blueprint")]
    behaviour: Option<String>,
    environment: Option<String>,
    limit: Option<usize>,
    /// Only those this one looks after (a conductor, by its instance's id).
    supervisor: Option<String>,
    /// Only those with this label (`pipeline`, `conductor`).
    label: Option<String>,
    /// Only these of each, by name and a comma between (`project,blueprint`): what the client's side panel reads of
    /// every process alive to say what runs where, a twentieth of each whole (card 1296).
    fields: Option<String>,
}

/// The projects a query names: `project` said once, as it always was, or
/// once for each of several (`project=a&project=b`), each named once
/// however often it was said. None is every project and what is nobody's.
/// It is several projects and never something that gathers them: which
/// are asked for together is whoever asks's to say, each time.
fn named(said: Vec<(String, String)>) -> Vec<String> {
    let mut named: Vec<String> = Vec::new();
    for (_, project) in said.into_iter().filter(|(word, _)| word == "project") {
        if !named.contains(&project) {
            named.push(project);
        }
    }
    named
}

async fn processes(
    State(app): State<App>,
    Auth(who): Auth,
    Query(query): Query<ProcessesQuery>,
    Query(said): Query<Vec<(String, String)>>,
) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    // As many as are handed: what was asked for, or as many as a list of one project's hands out at most.
    let listed = match query.limit.unwrap_or(200) {
        0 => 500,
        limit => limit,
    };
    let of = |project: Option<String>| ProcessFilter {
        live_only: query.live.unwrap_or(false),
        project,
        parent: query.parent.clone(),
        nobodys: false,
        opened: match &who.opens {
            kernel::Opens::Every => None,
            kernel::Opens::Only { projects, .. } => Some(projects.clone()),
        },
        roots_only: query.roots.unwrap_or(false),
        behaviour: query.behaviour.clone(),
        environment: query.environment.clone(),
        supervisor: query.supervisor.clone(),
        // One more than is handed, so that whether there are more is said and not guessed.
        limit: listed + 1,
    };
    let mut named = named(said);
    if !named.is_empty() {
        named.retain(|id| who.opens(id));
        if named.is_empty() {
            return Ok(Json(json!({"instances":[],"more":false})));
        }
    }
    let found = match named.len() {
        0 | 1 => app.engine.processes(of(named.pop())).await?,
        // Several projects' are each one's put together as a list of
        // everything is: the newest first, and as many as were asked for.
        _ => {
            let mut all = Vec::new();
            for project in named {
                all.extend(app.engine.processes(of(Some(project))).await?);
            }
            all.sort_by_key(|one| std::cmp::Reverse(one.created));
            all
        }
    };
    // Of the projects whoever asks opens: one of no project is the factory's, and listed to whoever may read
    // processes (decision 0012, D8).
    let mut found = found;
    found.retain(|one| one.project.as_deref().is_none_or(|project| who.opens(project)));
    // A list cut at so many says so, or whoever reads it takes it for all
    // there is (`mw instances` said 200 and nothing more).
    let more = found.len() > listed;
    found.truncate(listed);
    // Each with the version its text says, and whether the text now there
    // for its behaviour is another: worked out now, from the texts; and its
    // labels, by which those with one are kept.
    let mut shown = app.engine.shown(found);
    if let Some(label) = &query.label {
        shown.retain(|one| one.labels.contains(label));
    }
    let Some(fields) = query.fields.as_deref() else {
        return Ok(Json(json!({ "instances": shown, "more": more })));
    };
    let fields: Vec<&str> = fields.split(',').map(str::trim).filter(|one| !one.is_empty()).collect();
    let only = |one: Value| match one {
        Value::Object(all) => {
            Value::Object(all.into_iter().filter(|(name, _)| fields.contains(&name.as_str())).collect())
        }
        other => other,
    };
    let shown: Vec<Value> = shown.iter().map(|one| only(json!(one))).collect();
    Ok(Json(json!({ "instances": shown, "more": more })))
}

/// One instance with what is needed to show it: its recent runs, its
/// children and what the behaviour it runs says of itself.
async fn process(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let info = app.engine.process_for(&id, &who).await?;
    who.require("blueprints:read")?;
    let mut children =
        app.engine.processes(ProcessFilter { parent: Some(id.clone()), ..ProcessFilter::default() }).await?;
    children.retain(|one| one.project.as_deref().is_none_or(|project| who.opens(project)));
    // An instance is shown by what its behaviour says of itself, what it hears filled from its own params as the
    // runner fills it (`runs::holes::hears_filled`): the event it hears, not what its behaviour writes for it.
    let behaviour =
        info.source.starts_with(behaviour::SOURCE).then(|| app.engine.behaviour_meta(&info.source));
    let params = Value::Object(info.params.clone());
    let shown = behaviour.flatten().as_ref().map(super::behaved::shown).map(|mut shown| {
        let filled = shown.get("hears").map(|hears| runs::holes::hears_filled(hears, &params));
        if let Some(filled) = filled {
            shown["hears"] = filled;
        }
        shown
    });
    Ok(Json(json!({
        "blueprint": shown,
        "source": info.source,
        "instance": app.engine.shown(vec![info]).pop(),
        "runs": handed::runs(&app, &who, app.engine.runs(&id, 20).await?).await,
        "children": app.engine.shown(children),
    })))
}

/// Every definition an instance has been given, the latest first: what
/// it was applied with each time, by whom, and whether it held.
async fn process_versions(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    app.engine.process_for(&id, &who).await?;
    who.require("blueprints:read")?;
    Ok(Json(json!({ "versions": app.engine.versions(&id, 100).await? })))
}

/// Applies an instance again as it is: the behaviour it runs, with the
/// params, the key and the place it has, for whoever asks; with `take`,
/// what its behaviour's name finds now for its project (a project's own
/// loaded since, or what ships once that is taken away). It is an apply
/// like any other, and the answer says how the instance came to it
/// (`took`): it was carried over, or its steps ran again. `params` says
/// settings changed, each over what it has.
async fn process_apply(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    body: Option<Json<Value>>,
) -> ApiResult<Json<Value>> {
    let process = app.engine.process_for(&id, &who).await?;
    let body = body.map(|Json(body)| body).unwrap_or_default();
    let flag = |name: &str| body.get(name).and_then(Value::as_bool).unwrap_or(false);
    // An agent's take of what somebody else applied is asked of them, and runs as them once approved (`told::taken`).
    if flag("take")
        && who.kind == kernel::PrincipalKind::Agent
        && process.principal.actor() != who.actor()
        && let (Some(project), Some((name, _))) =
            (process.project.as_deref(), behaviour::of_source(&process.source))
    {
        let asks = told::Asks::new(&app.journal, &app.studio).reading(&app.engine);
        return Ok(Json(asks.take(&who, (project, name), Some(&id), json!({})).await?));
    }
    let asks = who.clone();
    let changed = body.get("params").and_then(Value::as_object).cloned().unwrap_or_default();
    who.require_applying()?;
    if kernel::text::unversioned(&process.behaviour) == deciding::setups::FLEET_SHIPS {
        who.require_apply(&process.behaviour)?;
        // A changed parameter must not bypass the check on the original team.
        let original = process.params.get("project").and_then(Value::as_str).or(process.project.as_deref());
        if let Some(project) = original {
            setup::given::may_start(&app.studio, project, &who).await?;
        }
        if let Some(project) = changed.get("project").and_then(Value::as_str)
            && Some(project) != original
        {
            setup::given::may_start(&app.studio, project, &who).await?;
        }
    }
    let applied = app.engine.apply_again_by_caller(&id, who, (flag("force"), flag("take")), changed).await?;
    let mut answer = json!(applied);
    if flag("wait")
        && let Some(run) = &applied.run
    {
        answer["finished"] = handed::run(&app, &asks, app.engine.wait_run(run).await?).await;
    }
    Ok(Json(answer))
}

async fn process_stop(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    app.engine.process_for(&id, &who).await?;
    who.require("blueprints:run")?;
    app.engine.stop_by(&id, &who).await?;
    Ok(Json(json!({ "ok": true })))
}

/// Adds to the labels of a process and takes from them (`{ "add": [...],
/// "remove": [...] }`): its labels now. Its blueprint's labels are taken
/// from it for this one alone, and given back by adding them.
async fn process_labels(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    app.engine.process_for(&id, &who).await?;
    who.require("blueprints:run")?;
    let words = |key: &str| -> Vec<String> {
        let all = body.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
        all.iter().filter_map(|one| one.as_str().map(str::to_string)).collect()
    };
    let labels = app.engine.label(&id, &words("add"), &words("remove"), &who).await?;
    Ok(Json(json!({ "id": id, "labels": labels })))
}

/// `project` beside these is only the runs of what was applied for that
/// project, or for any of several ([`named`]).
#[derive(Deserialize)]
struct RunsQuery {
    instance: Option<String>,
    limit: Option<usize>,
}

async fn runs(
    State(app): State<App>,
    Auth(who): Auth,
    Query(query): Query<RunsQuery>,
    Query(said): Query<Vec<(String, String)>>,
) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    let limit = query.limit.unwrap_or(50).min(500);
    let mut named = named(said);
    if !named.is_empty() {
        named.retain(|id| who.opens(id));
        if named.is_empty() {
            return Ok(Json(json!({"runs":[]})));
        }
    }
    let runs = match (query.instance, named.len()) {
        (Some(ref process), _) if app.engine.process_for(process, &who).await.is_err() => Vec::new(),
        (None, 0) => app.engine.recent_runs_for(limit, &who).await?,
        (Some(process), _) => app.engine.runs(&process, limit).await?,
        (None, 1) => app.engine.recent_runs(limit, named.pop()).await?,
        // The most recent of several projects': each one's most recent
        // put together, the latest begun first, as those of everything are.
        (None, _) => {
            let mut all = Vec::new();
            for project in named {
                all.extend(app.engine.recent_runs(limit, Some(project)).await?);
            }
            all.sort_by_key(|one| std::cmp::Reverse(one.started));
            all.truncate(limit);
            all
        }
    };
    Ok(Json(json!({ "runs": handed::runs(&app, &who, runs).await })))
}

async fn run(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let run = app.engine.run_for(&id, &who).await?;
    who.require("blueprints:read")?;
    Ok(Json(handed::run(&app, &who, run).await))
}

/// `tail` is the last so many lines, for a page that draws a long output
/// from its end and asks for what came before it by `after` and `limit`.
#[derive(Deserialize)]
struct LogQuery {
    after: Option<u64>,
    limit: Option<usize>,
    tail: Option<usize>,
}

async fn step_log(
    State(app): State<App>,
    Auth(who): Auth,
    Path((run, step)): Path<(String, String)>,
    Query(query): Query<LogQuery>,
) -> ApiResult<Json<Value>> {
    // Only an unrestricted reader can read a log with no surviving run. One
    // whose run is there and cannot be read just now is nobody's to read.
    let of = match app.engine.run_for(&run, &who).await {
        Ok(one) => Some(one),
        Err(gone) if gone.kind == ErrorKind::NotFound && who.opens.every() => None,
        Err(err) => return Err(err.into()),
    };
    who.require("blueprints:read")?;
    // What a step printed is of what set its run off, as what it gave
    // is: kept from whoever may not be told that, in the words for a run
    // that is not there.
    if let Some(of) = &of
        && !app.tells_of(&who, of).await
    {
        return Err(app.keeps_logs(&who, of).await.into());
    }
    let (after, limit) = (query.after.unwrap_or(0), query.limit.unwrap_or(2000).min(10_000));
    let lines = match query.tail {
        // Read from the end of its file and not from its beginning: a step's log is the runner's, kept as `<run>.<step>`.
        Some(tail) => app.engine.logs().tail("runs", &format!("{run}.{step}"), tail.min(10_000)),
        None => app.engine.step_log(&run, &step, after, limit),
    };
    // Where it printed nothing that is kept, whether that was let go.
    let let_go = of.filter(|_| lines.is_empty()).and_then(|of| app.engine.let_go_said(of.finished));
    Ok(Json(json!({ "lines": lines, "let_go": let_go })))
}

/// A document as the page it would be published as: `{ "source": "<its
/// Markdown>", "name": "<what to call it if it has no heading>" }`. The text
/// is sent, not a path, so that what is previewed is what is in the editor,
/// saved or not. Nothing is written or published by this.
async fn page_preview(
    State(_app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    let source = body.get("source").and_then(Value::as_str).unwrap_or_default();
    let name = text(&body, "name").unwrap_or("Untitled");
    Ok(Json(json!({ "html": studio::pages::page(source, name), "title": studio::pages::title(source) })))
}
