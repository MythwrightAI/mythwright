//! A factory given its workspace: one named after the product (an existing
//! one of that name is used), the application project, its folder holding
//! every part as a file and a board for what waits on the person, and the
//! internal project, a library and a board with a page saying what the two
//! are for.
//!
//! Each step is kept as it is done, under `giving`: a start that finds the
//! factory so gives what is left, and nothing twice.

use kernel::{Principal, Result};
use serde_json::{Value, json};

use crate::{Shaped, Standing};

/// What the application project is set up with, of what a project may start with.
const APPLICATION: &[&str] = &["board", "docs"];
/// And the internal project.
const INTERNAL: &[&str] = &["board", "docs"];
/// Through which door the factory's own two projects are made: by the factory itself, as it begins (card 1462).
const THROUGH: &str = "the factory, as it began";

/// What the application project is called where it is made: the first that is free.
fn application_names() -> [String; 2] {
    [brand::DISPLAY.to_string(), format!("{} application", brand::DISPLAY)]
}

/// What the internal project is called where it is made, before a number.
fn internal_name() -> String {
    format!("{} internal", brand::DISPLAY)
}

/// Whether a project, by its id, is of the internal project's kind: called
/// as the internal project is, a number after it or not
/// (`<product>-internal`, `<product>-internal-2`). A factory from before
/// may have made one by hand, and is offered it as its internal project.
pub fn internal_kind(id: &str) -> bool {
    let usual = kernel::text::slug(&internal_name());
    id == usual
        || id
            .strip_prefix(&format!("{usual}-"))
            .is_some_and(|nth| !nth.is_empty() && nth.chars().all(|ch| ch.is_ascii_digit()))
}

/// What setting the workspace up would make, said before it is: the
/// names of the projects it would make (none of one it has), and the
/// projects of the internal project's kind there are already, by id,
/// any of which can be taken as the internal project in place of making
/// one (card 633).
pub async fn would_make(shaped: &Shaped) -> Value {
    let studio = shaped.studio();
    let (state, system) = (shaped.state(), Principal::system());
    // Where that cannot be told, nothing is said of what one would be called.
    let application = match shaped.application() {
        Some(_) => None,
        None => free(shaped, &application_names(), &system).await.ok(),
    };
    let internal = match state.internal.filter(|id| studio.projects.dir_of(id).is_some()) {
        Some(_) => None,
        None => free(shaped, &[internal_name()], &system).await.ok(),
    };
    let projects = studio.projects.list().await.unwrap_or_default();
    let like: Vec<&str> = projects
        .iter()
        .map(|project| project.id.as_str())
        .filter(|id| internal_kind(id) && Some(*id) != shaped.application().as_deref())
        .collect();
    json!({ "application": application, "internal": internal, "internal_like": like })
}

/// Gives the factory its workspace, for the account `account` (`by`),
/// taking up where an earlier start left off; says what it was given.
/// `internal` is a project of the factory's to be its internal project in
/// place of making one, where it is offered and somebody chose one.
pub async fn give(shaped: &Shaped, by: &Principal, account: &str, internal: Option<&str>) -> Result<Value> {
    let account = account.to_string();
    shaped.keep(|state| (state.workspace, state.by) = (Standing::Giving, Some(account)), None).await?;
    let studio = shaped.studio();
    // The workspace: one called after the product, made where there is none.
    let space = match shaped.state().space {
        Some(space) if studio.workspaces.get(&space).await.is_ok() => space,
        _ => {
            let space = match studio.workspaces.get(brand::DISPLAY).await {
                Ok(space) => space.id,
                Err(_) => studio.workspaces.create(brand::DISPLAY, by).await?.id,
            };
            let kept = space.clone();
            shaped.keep(move |state| state.space = Some(kept), None).await?;
            space
        }
    };
    // The application project, with every part.
    let application = match shaped.application() {
        Some(application) => application,
        None => {
            let name = free(shaped, &application_names(), by).await?;
            let mut files: Vec<(String, String)> =
                shaped.shipped().into_iter().map(|part| (part.path, part.text)).collect();
            files.push(("README.md".to_string(), readme(&name)));
            files.push(("docs/overview.md".to_string(), readme(&name)));
            let (project, _) = studio
                .projects
                .create_given(
                    &name,
                    None,
                    by,
                    true,
                    Some(&space),
                    projects::Given { files, owed: None, through: Some(THROUGH.to_string()) },
                )
                .await?;
            let id = project.id.clone();
            shaped.keep(move |state| state.application = Some(id), None).await?;
            set_up(shaped, &project, by, APPLICATION).await;
            project.id
        }
    };
    // What each part shipped as, beside it: written whole where any is missing.
    let parts = shaped.shipped();
    for part in &parts {
        if shaped.base(&part.path).is_none() {
            shaped.write_beside(&part.path, &part.text)?;
        }
    }
    // One of the factory's own taken as the internal project: put in the workspace, and nothing of it changed.
    if let Some(chosen) = internal.filter(|_| shaped.state().internal.is_none()) {
        studio.workspaces.place_project(chosen, Some(&space), by).await?;
        let kept = chosen.to_string();
        shaped.keep(move |state| state.internal = Some(kept), None).await?;
    }
    // The internal project, with the page that says what the two are for.
    let internal = match shaped.state().internal.filter(|id| studio.projects.dir_of(id).is_some()) {
        Some(internal) => internal,
        None => {
            let name = free(shaped, &[internal_name()], by).await?;
            let app_name = studio.projects.get(&application).await.map(|project| project.name)?;
            let files = vec![("docs/overview.md".to_string(), overview(&app_name, &name))];
            let (project, _) = studio
                .projects
                .create_given(
                    &name,
                    None,
                    by,
                    true,
                    Some(&space),
                    projects::Given { files, owed: None, through: Some(THROUGH.to_string()) },
                )
                .await?;
            let id = project.id.clone();
            shaped.keep(move |state| state.internal = Some(id), None).await?;
            set_up(shaped, &project, by, INTERNAL).await;
            project.id
        }
    };
    let said = json!({
        "workspace": space, "application": application, "internal": internal, "parts": parts.len(),
        "by": by.actor(),
    });
    shaped.keep(|state| state.workspace = Standing::Given, Some(("part.given", said.clone()))).await?;
    Ok(said)
}

/// The first of `names` a project can be made with by `by`, or the last
/// with the first number after it that one can: asked as making one asks
/// it, so that a name it would be refused, as one in the Trash is, is
/// passed over and not refused at every start.
async fn free(shaped: &Shaped, names: &[String], by: &Principal) -> Result<String> {
    let projects = &shaped.studio().projects;
    for name in names {
        if projects.is_free(name, by).await? {
            return Ok(name.clone());
        }
    }
    let last = names.last().cloned().unwrap_or_else(|| brand::DISPLAY.to_string());
    let mut nth = 2;
    loop {
        let name = format!("{last} {nth}");
        if projects.is_free(&name, by).await? {
            return Ok(name);
        }
        nth += 1;
    }
}

/// Gives `project` what is `named` of what a project may start with, as
/// `by`: what it is not given is no reason for the workspace not to be.
async fn set_up(shaped: &Shaped, project: &studio::Project, by: &Principal, named: &[&str]) {
    let engine = shaped.engine();
    if let Ok(Some(rows)) = setup::usual::asked(engine, &json!({ "set_up": named })).await {
        setup::usual::give(engine, project, by, &rows).await;
    }
}

/// What the application project's README says, and its library's first page.
pub fn readme(name: &str) -> String {
    let (product, cli) = (brand::DISPLAY, brand::CLI);
    format!(
        "# {name}\n\n\
         The parts this {product} factory runs, as files you can change, yourself or with an agent. A file \
         changed here is what the factory runs from then on, with no restart.\n\n\
         - `blueprints/`: the blueprints that ship written in JavaScript. A changed one is loaded as this \
         factory's own, for every project that has none of its own. What is under way goes on as it began, and \
         what stands goes on with the version it runs until it is taken (`{cli} blueprint take <name> --project \
         <project>`).\n\
         - `prompts/`: the words agents are asked in.\n\
         - `packages/`: the manifests of the packages that came with this installation. A changed one is what \
         came, and `{cli} package update <name>` installs it.\n\
         - `themes/`: the client's themes. A changed or new one is offered to everybody.\n\
         - `settings/`: what the blueprints that ship written in Rust are applied with where nothing else is \
         said.\n\
         - `start/screen.toml`: what every window shows where no tab is open: a header, buttons that run \
         commands, what was lately opened or pinned, and the Setup Guide.\n\
         - `start/booting.txt`: what the loading screen says while the client starts, a line at a time. Anybody \
         who opens the page reads it, signed in or not.\n\n\
         ## Upgrades\n\n\
         What each file was as {product} shipped it is kept beside this project. When {product} is upgraded, a \
         file you have not changed takes the new version quietly. A file you changed is never replaced without \
         your word: where its new version changed too, a card on this project's board shows what the new version \
         changes against what you changed, and the two put together. You take the merge, keep yours, keep yours \
         and be offered no more of that file, or have an agent resolve it (`{cli} help part`, or Settings in the \
         client).\n\n\
         A file put back as it shipped is as it ships again.\n"
    )
}

/// What the internal project's first page says.
pub fn overview(application: &str, internal: &str) -> String {
    let product = brand::DISPLAY;
    format!(
        "# {internal}\n\n\
         This project is yours: a library and a board for notes on how you shaped this factory, and ideas for \
         it.\n\n\
         The {product} workspace holds two projects:\n\n\
         - **{application}**: the parts this factory runs (its blueprints, the words its agents are told, its \
         packages, its themes and its settings) as files you can change, yourself or with an agent. A change is \
         used from then on, and an upgrade never replaces a file you changed without your word.\n\
         - **{internal}**: this one, for whatever you want to keep about the factory itself.\n"
    )
}
