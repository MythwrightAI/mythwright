//! A new project's first steps, each one narrow action under `projects:begin`
//! (card 1422, spec @-topics-1377): a project from a brief, its interview
//! started, its team proposed as a draft and then applied, its workspace set
//! up, and its first cards made ready. A process such as an interview's gates
//! calls them as it goes; a person asks the same of the factory's bot in a
//! channel, of the command line or of the API, which all do it through the
//! runner (`Engine::act`), so each door and the process take one path.
//!
//! Each is done as whoever asked, and credited to them (decision 0024). What a
//! step does takes more than `projects:begin` (making a project, applying a
//! blueprint, writing records): the step is done by the actions that do those,
//! as whoever asked holding, for that step and in a project they open, what it
//! takes ([`HOLDS`]) and no more. So a key or the bot given `projects:begin`
//! alone begins projects without being given `projects:write`, which would let
//! whoever asks through it change any project's settings. What runs a command
//! (an environment's making, a pipeline) is never held for them: it takes what
//! it takes by hand.
//!
//! `std/conductor` is not changed: it stays a supervisor, and does none of it.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Error, Fields, Principal};
use runner::{ActionCx, ActionError, ActionResult, Registry};
use serde_json::{Map, Value, json};
use settings::file::{self, KINDS, Kind};
use studio::Studio;

use crate::usual;

/// What the first steps take, beside what each does.
pub const SCOPE: &str = kernel::principal::PROJECTS_BEGIN;

/// What each step is done holding, beside what whoever asked holds: what
/// the actions it is done by take, and nothing that runs a command.
pub const HOLDS: &[(&str, &[&str])] = &[
    ("project.brief", &["projects:write", "blueprints:run", "board", "records", "channels:write"]),
    (
        "interview.start",
        &[
            "run:std/guided",
            "run:std/guided-step",
            "projects:write",
            "records:read",
            "channels:read",
            "channels:write",
            "inbox:write",
            "projects:read",
        ],
    ),
    ("team.propose", &["projects:write", "records:read"]),
    (
        "team.apply",
        &[
            "projects:write",
            "blueprints:run",
            "records",
            "agents:read",
            "fleet:read",
            "channels:write",
            "board",
        ],
    ),
    ("workspace.set_up", &["records"]),
    ("build.start", &["board"]),
];

/// What the interview is where nothing names another: a guided process.
pub const INTERVIEW: &str = "std/guided";

/// What says each was done.
pub const STEPPED: &str = "project.begin.step";

pub fn register(registry: &mut Registry, studio: Studio) {
    let add = |registry: &mut Registry, spec: ActionSpec| {
        let studio = studio.clone();
        let name = spec.name.clone();
        registry.add_fn(spec.capability(SCOPE), move |cx, args| -> BoxFut<'static, ActionResult> {
            let (studio, name) = (studio.clone(), name.clone());
            Box::pin(async move { stepped(&cx, &studio, &name, &args).await })
        });
    };
    add(
        registry,
        ActionSpec::new(
            "project.brief",
            "Begin a project from a brief: its board, its channel and its library, with no fleet yet, and the brief its \
             first page.",
        )
        .making("a project", "name")
        .required("name", T::String, "what the project is called")
        .arg("brief", T::String, "what it is to be, in Markdown: its page, `Brief`; none where it says nothing")
        .arg("anew", T::Bool, crate::begun::ANEW)
        .output("id", "the project's id")
        .output("name", "what it is called")
        .output("channel", "its channel, by its id")
        .output("page", "the brief's page, by its id, where there is one")
        .output("set_up", "what it was given, and what it was not, with why"),
    );
    add(
        registry,
        ActionSpec::new(
            "interview.start",
            "Start a project's interview: the blueprint it is run by, for the project, asking in its channel; the one \
             begun already where it was.",
        )
        .required("project", T::String, "the project")
        .arg("blueprint", T::String, "what runs it: `std/guided` where nothing names another, as `argofab/interview`")
        .arg("agent", T::String, "the agent that works its steps: by its name, or `role:<role>`")
        .arg("channel", T::String, "where it asks; the project's own where none is named")
        .arg("title", T::String, "what it is called; `Interview` where nothing says")
        .arg("params", T::Object, "what else the blueprint is handed")
        .output("instance", "the interview, by its instance")
        .output("found", "whether it was begun already")
        .output("blueprint", "what runs it")
        .output("started", "whether it runs: not where the project's mode leaves its steps to its agent or to you")
        .output("mode", "the project's mode (`guided`, `autopilot`, `agent`, `direct`)"),
    );
    add(
        registry,
        ActionSpec::new(
            "team.propose",
            "Propose a project's team: a team settings file, written as a draft beside its settings and changing nothing \
             until `team.apply`.",
        )
        .required("project", T::String, "the project")
        .arg("team", T::String, "the team file's text, as `settings show <project> team` writes one")
        .arg("file", T::String, "or a file of the project's that says it, from the top of its folder")
        .output("draft", "where the draft is, from the top of the project's folder")
        .output("checked", "whether it was read as the project's team table would read it: a project with no fleet yet has it checked as it is applied")
        .output("agents", "how many rows of agents it says"),
    );
    add(
        registry,
        ActionSpec::new(
            "team.apply",
            "Apply a project's proposed team: its fleet given where it has none, and the draft applied as its team file, \
             all of it or, refused, none.",
        )
        .required("project", T::String, "the project")
        .output("version", "the version of its team file the draft became")
        .output("changed", "how many rows it added, changed and took away")
        .output("given", "what the project was given first, where it had no fleet"),
    );
    add(
        registry,
        ActionSpec::new(
            "workspace.set_up",
            "Set a project's workspace up from the list a person approved: its environments, its pipelines file, and \
             the pages of its knowledge base.",
        )
        .required("project", T::String, "the project")
        .arg("file", T::String, "a TOML file of the project's that says the list: `environments`, `pipelines` and `[[pages]]`")
        .arg("environments", T::List, "the environments it is to have, each a name such as `dev`")
        .arg("pipelines", T::String, "its pipelines file's text, applied as `settings apply` does")
        .arg("pages", T::List, "the pages of its knowledge base, each its `title` and `body`")
        .output("environments", "what came of its environments")
        .output("pipelines", "the version of its pipelines file, where one was said")
        .output("pages", "the pages made, by their ids"),
    );
    add(
        registry,
        ActionSpec::new(
            "build.start",
            "Start building: the cards of the project's first column that wait on nothing still open are moved to be \
             worked.",
        )
        .required("project", T::String, "the project")
        .arg("to", T::String, "the column they go to; `ready` where nothing says")
        .arg("release", T::String, "only the cards of this release of the board, by its row's id: what a milestone passed starts")
        .output("moved", "the cards moved, by their ids")
        .output("waiting", "the cards left, each waiting on a card not yet done")
        .output("refused", "the cards the board did not let come there, each with why"),
    );
}

/// Asked at the HTTP door for a permission response, and by the action
/// itself for every caller, before it borrows anything for the step.
pub fn may_step(who: &Principal, name: &str) -> kernel::Result<()> {
    who.require(SCOPE)?;
    if name == "team.apply" {
        who.require("agents:write")?;
    }
    Ok(())
}

/// Does the step `name` as whoever asked, and says it was done.
async fn stepped(cx: &ActionCx, studio: &Studio, name: &str, args: &Fields) -> ActionResult {
    // Starting to build moves cards and begins nothing by itself, and a milestone that ships does it.
    if name != "build.start" {
        crate::begun::not_lent(cx, name).await?;
    }
    let who = cx.principal().clone();
    may_step(&who, name)?;
    let project = said(args, "project");
    if let Some(project) = &project {
        studio.projects.get(project).await?;
        if !who.opens(project) {
            return Err(Error::denied(format!("{} does not open `{project}`", who.name)).into());
        }
    }
    let held = || holding(&who, name);
    let done = match name {
        "project.brief" => brief(cx, studio, &held(), args).await?,
        "interview.start" => interview(cx, studio, args).await?,
        "team.propose" => propose(cx, studio, &held(), args).await?,
        "team.apply" => apply(cx, studio, &held(), args).await?,
        "workspace.set_up" => workspace(cx, studio, &who, &held(), args).await?,
        _ => build(cx, &held(), args).await?,
    };
    let project = project.or_else(|| done["id"].as_str().map(str::to_string)).unwrap_or_default();
    let data = json!({ "action": name, "project": project, "by": who.actor() });
    cx.emit(STEPPED, data).await?;
    Ok(done)
}

/// `who`, holding beside what they hold what the step `name` is done with.
pub fn holding(who: &Principal, name: &str) -> Principal {
    let mut held = who.clone();
    let more = HOLDS.iter().find(|(step, _)| *step == name).map_or(&[][..], |(_, more)| *more);
    held.scopes.extend(more.iter().map(|scope| scope.to_string()));
    held.scopes.sort();
    held.scopes.dedup();
    held
}

fn said(args: &Fields, key: &str) -> Option<String> {
    args.get(key).and_then(Value::as_str).map(str::trim).filter(|said| !said.is_empty()).map(str::to_string)
}

fn fields(value: Value) -> Fields {
    match value {
        Value::Object(map) => map.into_iter().collect(),
        _ => Fields::new(),
    }
}

pub async fn may_brief(engine: &runner::Engine, who: &Principal, args: &Fields) -> kernel::Result<()> {
    let rows = usual::asked(engine, &json!({"set_up":["board","docs"]})).await?.unwrap_or_default();
    usual::check_loan(engine, &kernel::text::slug(&said(args, "name").unwrap_or_default()), who, &rows)
}

async fn brief(cx: &ActionCx, studio: &Studio, held: &Principal, args: &Fields) -> ActionResult {
    let name =
        said(args, "name").ok_or_else(|| ActionError::new("say what the project is called (`name`)"))?;
    let anew = args.get("anew").cloned().unwrap_or(json!(false));
    let asking = cx.asking(None, held.clone());
    // Its board and library, and no fleet: the team is proposed and applied later.
    let begun = crate::begun::begin(
        &asking,
        studio,
        &fields(json!({ "name": name, "set_up": ["board", "docs"], "anew": anew })),
        Some(cx.principal()),
    )
    .await?;
    let id = begun["id"].as_str().unwrap_or_default().to_string();
    // Its channel and its page are asked by somebody who opens it, as what set it up was.
    let here = cx.asking(Some(&id), usual::maker(cx.engine(), held, &id, false));
    let channel = here.call("channel.ensure", fields(json!({ "name": id, "project": id }))).await?;
    let page = match said(args, "brief") {
        Some(body) => {
            let made = here
                .call("page.make", fields(json!({ "title": "Brief", "body": body, "project": id })))
                .await?;
            made["id"].clone()
        }
        None => Value::Null,
    };
    Ok(json!({
        "id": id, "name": begun["name"], "channel": channel["id"], "page": page, "set_up": begun["set_up"],
    }))
}

/// Check the caller before lending anything, also at the HTTP door for a 403.
/// Only the shipped pair may borrow. A replacement runs as an ordinary apply.
pub async fn may_interview(
    engine: &runner::Engine,
    studio: &Studio,
    who: &Principal,
    args: &Fields,
) -> kernel::Result<behaviour::Labels> {
    let project = said(args, "project").unwrap_or_default();
    let blueprint = said(args, "blueprint").unwrap_or_else(|| INTERVIEW.to_string());
    if !who.opens(&project) {
        return Err(Error::denied(format!("{} does not open `{project}`", who.name)));
    }
    let require = |name: &str| {
        if who.may_apply(name) {
            return Ok(());
        }
        Err(Error::denied(format!(
            "{} may not start `{name}` (needs `{}` or `blueprints:run`)",
            who.name,
            kernel::principal::run_scope(name)
        )))
    };
    let guided = blueprint == INTERVIEW && engine.ships_for(INTERVIEW, Some(&project));
    let lend = guided && engine.ships_for("std/guided-step", Some(&project));
    if !lend {
        require(&blueprint)?;
        if guided {
            require("std/guided-step")?;
        }
    }
    if let Some(params) = args.get("params") {
        let other_table = params.get("table").is_some_and(|table| table != "steps");
        if other_table || params.get("defaults").is_some() {
            who.require("records:write")?;
        }
        // Declaring another table can change its fields and what its rows steer.
        if other_table {
            who.require("projects:write")?;
        }
    }
    if said(args, "channel").is_some_and(|channel| channel != project) {
        who.require("channels:write")?;
    }
    let mut labels = behaviour::Labels::new();
    if lend {
        labels.insert(runner::Engine::SHIPPED_ONLY.into(), "true".into());
        if !who.can("projects:write") {
            // A previous guided process may have used an older field set.
            // Authorize only that exact predecessor in the eventual write.
            let previous = match studio.collections.find(&project, "steps").await? {
                None => String::new(),
                Some(table) => {
                    let refuse = || {
                        Error::denied(format!(
                            "To use the existing `steps` table in `{project}`, start the interview as someone with `projects:write`."
                        ))
                    };
                    let owner = table.owner.ok_or_else(refuse)?;
                    let process = engine.process(&owner).await.map_err(|_| refuse())?;
                    if process.project.as_deref() != Some(project.as_str())
                        || !matches!(behaviour::of_source(&process.source), Some((INTERVIEW, _)))
                        || engine.loaded_source(&process.source)
                    {
                        return Err(refuse());
                    }
                    owner
                }
            };
            labels.insert(
                runner::Engine::SHIPPED_ONLY.into(),
                format!("{}{previous}", studio::collections::NEW_OR_MINE),
            );
        }
    }
    Ok(labels)
}

async fn interview(cx: &ActionCx, studio: &Studio, args: &Fields) -> ActionResult {
    let project = said(args, "project").unwrap_or_default();
    // Where its agent decides or a person directs the work, no guided process is begun (card 1426).
    let mode = studio.run_mode(&project).await?;
    if !typed::run_mode::guided(mode) {
        return Ok(json!({
            "instance": null, "found": false, "started": false, "mode": mode,
            "why": format!("`{project}` is run as `{mode}`: its agent or you decide its steps, and no interview is begun"),
        }));
    }
    let blueprint = said(args, "blueprint").unwrap_or_else(|| INTERVIEW.to_string());
    let labels = may_interview(cx.engine(), studio, cx.principal(), args).await?;
    // Asked again, the interview begun is found, whether it still runs or ended done, and not begun again: a guided
    // process ends with its last step (card 1488), and one asked between the two would be begun twice.
    let filter = runner::ProcessFilter {
        project: Some(project.clone()),
        roots_only: true,
        limit: 1000,
        ..runner::ProcessFilter::default()
    };
    let interviews: Vec<runner::ProcessInfo> =
        cx.engine().processes(filter).await?.into_iter().filter(|one| one.key == "interview").collect();
    let live = interviews.iter().find(|one| one.status.is_live());
    let done = interviews.iter().find(|one| one.status == runner::InstanceStatus::Done);
    if let Some(had) = live.or(done) {
        return Ok(
            json!({ "instance": had.id, "found": true, "started": true, "mode": mode, "blueprint": blueprint }),
        );
    }
    let mut params: Map<String, Value> =
        args.get("params").and_then(Value::as_object).cloned().unwrap_or_default();
    params.insert("project".into(), json!(project));
    params.insert("channel".into(), json!(said(args, "channel").unwrap_or_else(|| project.clone())));
    params.insert("title".into(), json!(said(args, "title").unwrap_or_else(|| "Interview".to_string())));
    if let Some(agent) = said(args, "agent") {
        params.insert("agent".into(), json!(agent));
    }
    let principal = if labels.contains_key(runner::Engine::SHIPPED_ONLY) {
        // collection.ensure needs projects:write even for an existing table.
        // Never let factory parameter defaults redirect that loan.
        params.entry("table").or_insert(json!("steps"));
        params.entry("defaults").or_insert(json!([]));
        holding(cx.principal(), "interview.start")
    } else {
        cx.principal().clone()
    };
    // It is applied as somebody would, who may open what this step's own project does not find.
    let named = (blueprint.as_str(), Some(project.as_str()));
    cx.engine().may_begin_for(cx.process(), named, &params, &principal).await?;
    let apply = runner::Apply {
        supervisor: None,
        behaviour: blueprint.clone(),
        source: None,
        params,
        // Keyed so that one begun as this asks is found by what asks next.
        key: Some("interview".into()),
        parent: None,
        target: None,
        project: Some(project),
        principal,
        force: false,
        labels,
        environment: Some(String::new()),
    };
    let applied = cx.engine().apply(apply).await?;
    Ok(
        json!({ "instance": applied.instance, "found": !applied.created, "started": true, "mode": mode, "blueprint": blueprint }),
    )
}

/// Where a project's draft of a settings file of `kind` is kept, from the top
/// of its folder: beside its settings, where nothing follows or applies it.
pub fn draft_of(kind: &Kind, project: &str) -> String {
    format!("{}/drafts/{}/{project}.toml", file::folder(), kind.folder)
}

fn team() -> &'static Kind {
    KINDS.iter().find(|kind| kind.name == "team").expect("a team kind")
}

async fn propose(_cx: &ActionCx, studio: &Studio, held: &Principal, args: &Fields) -> ActionResult {
    let project = said(args, "project").unwrap_or_default();
    let text = match (args.get("team").and_then(Value::as_str), said(args, "file")) {
        (Some(text), None) if !text.trim().is_empty() => text.to_string(),
        (None, Some(path)) => studio.projects.read(&project, &path).await.map_err(|_| {
            ActionError::new(format!(
                "`{project}` has no file `{path}`: write the team there first, or hand it as `team`"
            ))
        })?,
        _ => {
            return Err(ActionError::new(
                "say the team: its text (`team`), or a file of the project's that says it (`file`), one of them",
            ));
        }
    };
    let kind = team();
    // Read as the project's team table reads it, where it has one; a project with no fleet yet is checked as applied.
    let (checked, agents) = match studio.collections.find(&project, "agents").await? {
        Some(collection) => {
            let read = file::read(kind, &text, &[collection]).map_err(|wrong| {
                ActionError::new(format!("the team is not proposed: {}", wrong.join("; ")))
            })?;
            (true, read.rows.tables.iter().map(|table| table.rows.len()).sum::<usize>())
        }
        None => (false, text.lines().filter(|line| line.trim() == "[[agents]]").count()),
    };
    let draft = draft_of(kind, &project);
    studio.projects.write(&project, &draft, &text, held).await?;
    Ok(json!({ "draft": draft, "checked": checked, "agents": agents }))
}

/// Only a team without a table needs a new fleet. Check its requirements
/// before setup can write anything, including when called from a blueprint.
pub async fn needs_fleet(
    engine: &runner::Engine,
    studio: &Studio,
    project: &str,
    caller: &Principal,
) -> kernel::Result<bool> {
    if studio.collections.find(project, "agents").await?.is_some() {
        return Ok(false);
    }
    let rows = usual::asked_later(engine, &json!({"names":["fleet"]})).await?;
    usual::check_loan(engine, project, caller, &rows)?;
    let held = holding(caller, "team.apply");
    let missing = crate::given::fleet_lacks(engine, &held);
    if !missing.is_empty() {
        return Err(Error::denied(format!(
            "To start the fleet for `{project}`, {} also needs `{}`.",
            held.name,
            missing.join("`, `")
        )));
    }
    Ok(true)
}

async fn apply(cx: &ActionCx, studio: &Studio, held: &Principal, args: &Fields) -> ActionResult {
    let project = said(args, "project").unwrap_or_default();
    let kind = team();
    let draft = draft_of(kind, &project);
    let text = studio.projects.read(&project, &draft).await.map_err(|_| {
        ActionError::new(format!(
            "`{project}` has no team proposed: propose one first (`{} project team {project} propose <file>`)",
            brand::CLI
        ))
    })?;
    let given = if needs_fleet(cx.engine(), studio, &project, cx.principal()).await? {
        let rows = usual::asked_later(cx.engine(), &json!({ "names": ["fleet"] })).await?;
        let found = studio.projects.get(&project).await?;
        usual::first(cx.engine(), &found, held, cx.principal(), &rows, true).await?
    } else {
        Value::Null
    };
    let settings = settings::Settings::new(studio).naming(cx.engine());
    // Over whatever the rows were at: the draft is what was approved.
    let applied = settings.apply(&project, kind, Some(&text), held, true).await?;
    let changed = applied.added.len() + applied.changed.len() + applied.removed.len();
    Ok(json!({ "version": applied.version, "changed": changed, "given": given }))
}

async fn workspace(
    cx: &ActionCx,
    studio: &Studio,
    who: &Principal,
    held: &Principal,
    args: &Fields,
) -> ActionResult {
    let project = said(args, "project").unwrap_or_default();
    let mut list: Map<String, Value> = Map::new();
    if let Some(path) = said(args, "file") {
        let text = studio.projects.read(&project, &path).await.map_err(|_| {
            ActionError::new(format!("`{project}` has no file `{path}` to set its workspace up from"))
        })?;
        let read: toml::Value = toml::from_str(&text).map_err(|wrong| {
            ActionError::new(format!("`{path}` is not TOML as it is written: {}", wrong.message()))
        })?;
        list = serde_json::to_value(read).ok().and_then(|read| read.as_object().cloned()).unwrap_or_default();
    }
    for key in ["environments", "pipelines", "pages"] {
        if let Some(value) = args.get(key) {
            list.insert(key.into(), value.clone());
        }
    }
    let known = ["environments", "pipelines", "pages"];
    if let Some(other) = list.keys().find(|key| !known.contains(&key.as_str())) {
        return Err(ActionError::new(format!(
            "`{other}` is nothing a workspace is set up with: it says `environments`, `pipelines` and `pages`"
        )));
    }
    // Making an environment runs a command, so it takes what it takes by hand: of whoever asked, as they are.
    let environments = match list.get("environments") {
        Some(names) => {
            let asked = cx.asking(Some(&project), who.clone());
            asked.call("environment.ensure", fields(json!({ "names": names }))).await?
        }
        None => Value::Null,
    };
    // A pipeline runs what it names: applied as whoever asked, as `settings apply` is.
    let pipelines = match list.get("pipelines").and_then(Value::as_str) {
        Some(text) => {
            let kind = KINDS.iter().find(|kind| kind.name == "pipelines").expect("a pipelines kind");
            let settings = settings::Settings::new(studio).naming(cx.engine());
            json!(settings.apply(&project, kind, Some(text), who, true).await?.version)
        }
        None => Value::Null,
    };
    let mut pages = Vec::new();
    let here = cx.asking(Some(&project), held.clone());
    for page in list.get("pages").and_then(Value::as_array).into_iter().flatten() {
        let title = page["title"].as_str().filter(|title| !title.trim().is_empty()).ok_or_else(|| {
            ActionError::new(format!(
                "a page of the knowledge base is said with its `title`, and {page} has none"
            ))
        })?;
        let body = page["body"].as_str().unwrap_or_default();
        let made = here
            .call("page.make", fields(json!({ "title": title, "body": body, "project": project })))
            .await?;
        pages.push(made["id"].clone());
    }
    Ok(json!({ "environments": environments, "pipelines": pipelines, "pages": pages }))
}

async fn build(cx: &ActionCx, held: &Principal, args: &Fields) -> ActionResult {
    let project = said(args, "project").unwrap_or_default();
    let to = said(args, "to").unwrap_or_else(|| "ready".to_string());
    let here = cx.asking(Some(&project), held.clone());
    let board = here.call("board.list", fields(json!({ "project": project }))).await?;
    let (first, last) =
        (board["first"].as_str().unwrap_or_default(), board["last"].as_str().unwrap_or_default());
    let items = board["items"].as_array().cloned().unwrap_or_default();
    let done = |id: &str| items.iter().any(|item| item["id"] == id && item["status"] == last);
    let (mut moved, mut waiting, mut refused) = (Vec::new(), Vec::new(), Vec::new());
    let release = said(args, "release");
    let ours = |item: &&Value| {
        let of = item.get("release").filter(|one| !one.is_null()).or_else(|| item["more"].get("release"));
        release.as_deref().is_none_or(|release| of.and_then(Value::as_str) == Some(release))
    };
    for item in items.iter().filter(|item| item["status"] == first).filter(ours) {
        let after = item.get("after").or_else(|| item["more"].get("after")).and_then(Value::as_array);
        let open: Vec<&str> =
            after.into_iter().flatten().filter_map(Value::as_str).filter(|id| !done(id)).collect();
        let id = item["id"].as_str().unwrap_or_default();
        match open.is_empty() {
            true => {
                // One the board does not let come there, such as one whose column asks for details it has not got, is
                // said with why, and keeps none of the others back.
                match here.call("board.move", fields(json!({ "id": id, "to": to }))).await {
                    Ok(_) => moved.push(json!(id)),
                    Err(why) => refused.push(json!({ "id": id, "why": why.message })),
                }
            }
            false => waiting.push(json!({ "id": id, "waits_on": open })),
        }
    }
    Ok(json!({ "moved": moved, "waiting": waiting, "refused": refused }))
}
