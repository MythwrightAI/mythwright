//! What the blueprint a designer works through (`std/design`) asks of a
//! project's design library, beside the words it asks the designer in:
//!
//! - `design.brief`: what the designer is shown of the library, the files
//!   the request is about and the nodes selected ([`crate::asked`]);
//! - `design.check`: whether the files the designer answered with may be
//!   written, each by the checks the file route holds every write to
//!   ([`Library::check_all`]), and each with what is there now, which is
//!   what is merged from when they land;
//! - `design.land`: the files accepted, each merged by node id over what a
//!   person did to it meanwhile ([`crate::merged`]), checked again as they
//!   would then be, and written as whoever accepted them.
//!
//! A refusal is no failure of the step: it is said in its output
//! (`ok: false`, the file and the sentence), for the blueprint to tell the
//! designer and ask again.
//!
//! What is big (the designer's answer, the files it made, the files shown
//! to it again) goes from one of these to the next as text the blueprint
//! passes on by naming it (`behaviour::passed`), never through the
//! blueprint itself: `check` reads the answer whole (`reply`) and says the
//! files as the card holds them (`held`), which `land` and `brief` take as
//! that text (`held`, `earlier`).

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::BoxFut;
use projects::Projects;
use runner::{ActionError, Registry};
use serde_json::{Map, Value, json};

use crate::answered;
use crate::asked::{self, Picked};
use crate::library::{Library, order};
use crate::merged;

pub const BRIEF: &str = "design.brief";
pub const CHECK: &str = "design.check";
pub const LAND: &str = "design.land";

fn project_of(cx: &runner::ActionCx, args: &Map<String, Value>) -> Result<String, ActionError> {
    match args.get("project").and_then(Value::as_str).filter(|said| !said.is_empty()) {
        Some(project) => Ok(project.to_string()),
        None => cx.project().map(str::to_string).ok_or_else(|| {
            ActionError::new("which project? give `project`, or apply this blueprint within one")
        }),
    }
}

fn words(args: &Map<String, Value>, key: &str) -> Vec<String> {
    args.get(key)
        .and_then(Value::as_array)
        .map(|all| all.iter().map(kernel::text::display).collect())
        .unwrap_or_default()
}

/// The files of `args[key]`, each a mapping, with `field` read as text.
fn files(args: &Map<String, Value>, key: &str) -> Vec<Map<String, Value>> {
    args.get(key)
        .and_then(Value::as_array)
        .map(|all| all.iter().filter_map(Value::as_object).cloned().collect())
        .unwrap_or_default()
}

fn said<'a>(file: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    file.get(key).and_then(Value::as_str)
}

/// Adds `design.brief`, `design.check` and `design.land`.
pub fn register(registry: &mut Registry, projects: Projects) {
    let read = projects.clone();
    registry.add_fn(
        ActionSpec::new(
            BRIEF,
            "What a designer is shown of a project's design library: its components with their props, variants and \
             slots, its screens, the files a request is about whole, and the nodes selected.",
        )
        .arg("project", T::String, "which project (default: this instance's)")
        .arg("files", T::List, "the files the request is about, each from the top of the project")
        .arg("selection", T::List, "the nodes selected, each `<file>#<path>` (`design/screens/sign-in.json#submit`)")
        .arg("earlier", T::String, "the files a designer made before, as its card holds them (JSON), for changes to them: each is among those the request is about, and is shown again (`again`)")
        .capability("projects:read")
        .output("again", "the files of `earlier` as the designer made them, each in a block of code marked `json` and its path")
        .output("components", "each component, a line each")
        .output("screens", "each screen by its name, title and device, a line each")
        .output("tokens", "the tokens file as it is")
        .output("canvas", "the canvas file as it is, or nothing")
        .output("files", "the files the request is about, each whole under its path")
        .output("selection", "each node selected, whole, under where it is")
        .output("involved", "the files the request is about, those of the nodes selected among them")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, runner::ActionResult> {
            let projects = read.clone();
            Box::pin(async move {
                let project = project_of(&cx, &args)?;
                let mut picks: Vec<Picked> = Vec::new();
                for one in words(&args, "selection") {
                    picks.push(asked::picked(&one).map_err(ActionError::new)?);
                }
                let earlier = args.get("earlier").and_then(Value::as_str).map(answered::held_in).unwrap_or_default();
                let mut involved = words(&args, "files");
                for file in &earlier {
                    if !involved.contains(&file.path) {
                        involved.push(file.path.clone());
                    }
                }
                for pick in &picks {
                    if !involved.contains(&pick.file) {
                        involved.push(pick.file.clone());
                    }
                }
                let library = Library::of(&projects, &project).await;
                let mut screens = Vec::new();
                for name in &library.screens {
                    let text = projects.read(&project, &crate::screen_path(name)).await.unwrap_or_default();
                    screens.push((name.clone(), text));
                }
                let mut shown = Vec::new();
                for path in &involved {
                    match projects.read(&project, path).await {
                        Ok(text) => shown.push(format!("`{path}`:\n```json {path}\n{}\n```", text.trim_end())),
                        Err(_) => shown.push(format!("`{path}` is not there yet.")),
                    }
                }
                let mut selection = Vec::new();
                for pick in &picks {
                    let text = projects.read(&project, &pick.file).await.ok();
                    selection.push(asked::selected(pick, text.as_deref()));
                }
                let canvas = projects.read(&project, crate::CANVAS).await.unwrap_or_default();
                Ok(json!({
                    "again": answered::shown_again(&earlier),
                    "components": asked::components(&library.components),
                    "screens": asked::screens(&screens),
                    "tokens": library.tokens.unwrap_or_default(),
                    "canvas": canvas,
                    "files": shown.join("\n\n"),
                    "selection": selection.join("\n"),
                    "involved": involved,
                }))
            })
        },
    );

    let checking = projects.clone();
    registry.add_fn(
        ActionSpec::new(
            CHECK,
            "Whether the files a designer answered with may be written: each checked as the file route checks a \
             write, with all of them laid over the project's library; and what each is now.",
        )
        .arg("project", T::String, "which project (default: this instance's)")
        .arg("reply", T::String, "the designer's answer whole, its files read from it (each a block of code marked `json` and its path)")
        .arg("files", T::List, "or the files, each a mapping of its `path` and its `text`")
        .arg("earlier", T::String, "the files a designer made before, as its card holds them (JSON), where changes to them were asked for: what each of those was when the designer was first asked is its `before` in `held`")
        .capability("projects:read")
        .output("ok", "whether every one may be written")
        .output("said", "what the answer said beside its files, at most 2,000 characters")
        .output("path", "the first that may not, where one may not")
        .output("why", "why not, in the sentence the file route says")
        .output("paths", "each file, in the order they would be written")
        .output("held", "with `reply`: the files as a card holds them until they land (JSON): each its `path`, what it was when the designer was asked (`before`, nothing where it is new) and what it would be (`after`)")
        .output("files", "with `files`: each, in the order they would be written: its `path`, what it is now (`before`, nothing where it is new) and what it would be (`after`)")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, runner::ActionResult> {
            let projects = checking.clone();
            Box::pin(async move {
                let project = project_of(&cx, &args)?;
                let reply = args.get("reply").and_then(Value::as_str);
                let words = reply.map(answered::words_of).unwrap_or_default();
                let given: Vec<(String, String)> = match reply {
                    Some(reply) => answered::files_in(reply),
                    None => files(&args, "files")
                        .iter()
                        .filter_map(|file| Some((said(file, "path")?.to_string(), said(file, "text")?.to_string())))
                        .collect(),
                };
                // Answered with `reply`, what is big is said once, as the card holds it, and not again as a list.
                let shown = |mut said: Value, listed: Vec<Value>, held: &[answered::Held]| {
                    match reply {
                        Some(_) => said["held"] = json!(answered::held_text(held)),
                        None => said["files"] = Value::Array(listed),
                    }
                    said
                };
                if given.is_empty() {
                    let why = "The answer held no file of the design: answer with the tokens, each screen, component, \
                               the canvas or the site in a block of code marked `json` and its path.";
                    let said = json!({ "ok": false, "path": "", "why": why, "said": words, "paths": [] });
                    return Ok(shown(said, Vec::new(), &[]));
                }
                let library = Library::of(&projects, &project).await;
                let mut sorted = given.clone();
                sorted.sort_by_key(|(path, _)| order(path));
                let mut listed = Vec::new();
                let mut checked = Vec::new();
                for (path, text) in &sorted {
                    let before = projects.read(&project, path).await.ok();
                    listed.push(json!({ "path": path, "before": before, "after": text }));
                    checked.push(answered::Held { path: path.clone(), before, after: text.clone() });
                }
                let earlier = args.get("earlier").and_then(Value::as_str).map(answered::held_in).unwrap_or_default();
                let held = answered::held_over(checked, &earlier);
                let paths: Vec<&str> = sorted.iter().map(|(path, _)| path.as_str()).collect();
                let said = match library.check_all(&given) {
                    Ok(()) => json!({ "ok": true, "path": "", "why": "", "said": words, "paths": paths }),
                    Err((path, why)) => json!({ "ok": false, "path": path, "why": why, "said": words, "paths": paths }),
                };
                Ok(shown(said, listed, &held))
            })
        },
    );

    registry.add_fn(
        ActionSpec::new(
            LAND,
            "Land a designer's files: each merged by node id over what a person did to it since the designer was \
             asked, the person's change kept where both changed the same node, then all checked together as the file \
             route checks a write, and written.",
        )
        .arg("project", T::String, "which project (default: this instance's)")
        .arg("files", T::List, "the files, each a mapping of its `path`, what it was when the designer was asked (`before`, nothing for a new one) and what the designer made of it (`after`)")
        .arg("held", T::String, "or the files as a card holds them (JSON), each so")
        .capability("projects:write")
        .output("ok", "whether they were written")
        .output("path", "the first that could not be, where one could not")
        .output("why", "why not, in the sentence the file route says")
        .output("written", "the files written, each from the top of the project")
        .output("kept", "where both changed the same thing and the person's change was kept: each its `path` and what (`what`: a node's id, or a field's name)")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, runner::ActionResult> {
            let projects = projects.clone();
            Box::pin(async move {
                let project = project_of(&cx, &args)?;
                let library = Library::of(&projects, &project).await;
                let mut landing: Vec<(String, String)> = Vec::new();
                let mut kept = Vec::new();
                let mut given: Vec<answered::Held> = files(&args, "files")
                    .iter()
                    .filter_map(|file| {
                        Some(answered::Held {
                            path: said(file, "path")?.to_string(),
                            before: said(file, "before").map(str::to_string),
                            after: said(file, "after")?.to_string(),
                        })
                    })
                    .collect();
                match args.get("held").and_then(Value::as_str) {
                    Some(held) => given.extend(answered::held_in(held)),
                    None if !args.contains_key("files") => {
                        return Err(ActionError::new("which files? give `files`, or `held` as a card holds them"));
                    }
                    None => {}
                }
                for file in &given {
                    let (path, after) = (file.path.as_str(), file.after.as_str());
                    let mine = projects.read(&project, path).await.ok();
                    let came = merged::merge(path, file.before.as_deref(), mine.as_deref(), after);
                    kept.extend(came.kept.iter().map(|what| json!({ "path": path, "what": what })));
                    if let Some(text) = came.text.filter(|text| Some(text) != mine.as_ref()) {
                        landing.push((path.to_string(), text));
                    }
                }
                if let Err((path, why)) = library.check_all(&landing) {
                    return Ok(json!({ "ok": false, "path": path, "why": why, "written": [], "kept": kept }));
                }
                landing.sort_by_key(|(path, _)| order(path));
                let mut written = Vec::new();
                // Kept in the design's history as the work of whoever accepted it, through the designer's blueprint.
                let source = kernel::Source {
                    actor: Some(cx.principal().actor()),
                    instance: Some(cx.process().to_string()),
                    ..kernel::Source::default()
                };
                for (path, text) in &landing {
                    projects.write(&project, path, text, cx.principal()).await.map_err(ActionError::from)?;
                    crate::history::keep(projects.journal(), &project, path, Some(text), &source)
                        .await
                        .map_err(ActionError::from)?;
                    written.push(path.clone());
                }
                Ok(json!({ "ok": true, "path": "", "why": "", "written": written, "kept": kept }))
            })
        },
    );
}
