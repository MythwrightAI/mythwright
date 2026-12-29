//! `project.begin`: a project added and set up, as whoever applied the
//! text asking: what adding a project with `set_up` does (`POST
//! /api/projects`), for a blueprint of no project (`std/starter`, which the
//! factory's conductor offers). `project.set_up` sets up only the project
//! its own instance is of, and a project that is not there yet is nobody's.
//!
//! The project is called what was asked, and is refused where that is taken
//! and `anew` asks for a new one (card 1462), saying which project has it
//! to whoever opens that one: never made into another called that with a
//! number after it. Not `anew`, a project of the name that is there is
//! given what it was not yet, as one that is added is: only one that
//! whoever asks opens, or that this very asking made before it was stopped.
//! Any other is refused as a taken name, with `anew` and without, and
//! nothing more is said of it (`projects::created`): what the step is done
//! holding is scopes, and never opens more than whoever asked does.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Fields};
use runner::{ActionError, ActionResult, Registry};
use serde_json::{Value, json};
use studio::Studio;
use studio::projects::Project;

use crate::usual;

pub fn register(registry: &mut Registry, studio: Studio) {
    let spec = ActionSpec::new(
        "project.begin",
        "Add a project and set it up with what it is asked to start with, as whoever applied this: what adding a \
         project with `set_up` does.",
    )
    .making("a project", "name")
    .required("name", T::String, "what the project is called")
    .arg(
        "set_up",
        T::Any,
        "what it starts with: `true` for the usual's rows that are on, or a list of their names (`board`, \
         `docs`, `fleet`)",
    )
    .arg("anew", T::Bool, ANEW)
    .capability("projects:write")
    .output("id", "the project's id")
    .output("name", "what it is called")
    .output("set_up", "what it was given, and what it was not, with why");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let studio = studio.clone();
        Box::pin(async move { begin(&cx, &studio, &args, None).await })
    });
}

/// What `anew` says of itself, here and of a brief (`crate::started`).
pub(crate) const ANEW: &str = "a new project, or none: refused where the name is taken, saying which project has it \
                               only to whoever opens that one";

/// Refuses `action` to a step that runs on rights lent for what ships alone. What it begins is applied as whoever the
/// step runs as, whose lent rights are not told from their own, so it would keep them and lose the limit. Asked before
/// anything is read or written. Somebody at a door runs under no limit.
pub(crate) async fn not_lent(cx: &runner::ActionCx, action: &str) -> Result<(), ActionError> {
    if !cx.labels().contains_key(runner::Engine::SHIPPED_ONLY) {
        return Ok(());
    }
    Err(cx.engine().refuses_action(action, cx.process(), cx.project()).await.into())
}

pub(crate) async fn begin(
    cx: &runner::ActionCx,
    studio: &Studio,
    args: &Fields,
    caller: Option<&kernel::Principal>,
) -> ActionResult {
    not_lent(cx, "project.begin").await?;
    let who = cx.principal();
    let name = args.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let asked =
        usual::asked(cx.engine(), &json!({ "set_up": args.get("set_up").cloned().unwrap_or(json!(true)) }))
            .await
            .map_err(|err| ActionError::new(err.message))?;
    // Asked for a project of a name, one that is there is given what it was not yet, where it is one to go on in. Any
    // other is not found: making a new one is then refused, as `anew` refuses it, in the words of any taken name.
    let anew = args.get("anew").and_then(Value::as_bool).unwrap_or(false);
    let found = match anew {
        false => studio.projects.get(&kernel::text::slug(&name)).await.ok(),
        true => None,
    }
    .filter(|project| goes_on(cx, project, caller.unwrap_or(who)));
    let rows = asked.unwrap_or_default();
    if let Some(caller) = caller {
        usual::check_loan(cx.engine(), &kernel::text::slug(&name), caller, &rows)?;
    }
    let later = found.is_some();
    let project = match found {
        Some(project) => project,
        None => {
            let documents = usual::documents(Some(rows.as_slice()));
            // Nothing is marked owed: an action stopped before its end is asked again, and finds the project made.
            let given = projects::Given { through: Some(through(cx)), ..projects::Given::default() };
            let (project, _) = studio
                .projects
                .create_given(&name, None, who, documents, None, given)
                .await
                .map_err(|err| ActionError::new(err.message))?;
            project
        }
    };
    // Whoever asked is held as they were before this step made the project: from here they open it too.
    let (rows, unfound) = crate::given::may_begin(cx, &project.id, rows).await?;
    let opening = |who| usual::maker(cx.engine(), who, &project.id, false);
    let who = &opening(who);
    let given = match caller {
        Some(caller) => usual::first(cx.engine(), &project, who, &opening(caller), &rows, later).await?,
        None if later => usual::give_later(cx.engine(), &project, who, &rows).await?,
        None => usual::give(cx.engine(), &project, who, &rows).await,
    };
    let given = crate::given::leaving(given, unfound);
    Ok(json!({ "id": project.id, "name": project.name, "set_up": given }))
}

/// Whether what `who` asks to begin goes on in `project`, which is there already: only where they open it, or where
/// this very asking made it and was stopped before its end. They may then be held as they were before it was there, and
/// not open it by that. What they open now is not enough alone: a key held to one project would pass by its person's
/// others. So its row must say it was made by this very caller, a key by its id, and through this very door.
fn goes_on(cx: &runner::ActionCx, project: &Project, who: &kernel::Principal) -> bool {
    who.opens(&project.id)
        || (project.made_by == projects::made_by(who)
            && project.made_through == through(cx)
            && cx
                .engine()
                .journal()
                .opens_now(&who.actor())
                .is_some_and(|opens| opens.project_opened(&project.id)))
}

/// Through which door a project made by this action was asked for: the blueprint whose step it was, or, done by
/// the factory for whoever asked with no run around it (`Engine::act`), the factory's door.
pub fn through(cx: &runner::ActionCx) -> String {
    match cx.behaviour() {
        "" => "the factory, asked of a step".to_string(),
        blueprint => format!("blueprint {}", kernel::worded::bare(blueprint)),
    }
}
