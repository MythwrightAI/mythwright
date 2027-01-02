//! What somebody hands a pipeline as they ask for it by hand (decision 0012, card 1917): a version of a blueprint it
//! names is asked of them, by what they open, before the run is due. One of a project they do not open is one nobody
//! has, in the same words, and nothing is begun. Asked by a step of a text somebody loaded, it is asked as that step
//! is, whoever it runs as. What the row says goes on: its writer was asked. And a run is due where what runs the
//! pipelines says so itself, never where a pipeline it runs does.
//!
//! The setup is `ownhidden`'s: Grace opens `yard` alone, and `shop` has `recipe@soup-1`, whose text says `Zanzibar`.

use std::sync::Arc;

use kernel::Event;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fenced::given_shell;
use crate::kept::reads_none;
use crate::ownhidden::{shop_and_yard, text};
use crate::replaced::load_for;

/// A text of somebody's own whose one step says the event it is told to.
const ASKER: &str = r#"var meta = {
  name: "asker", version: "own-1", ends: ["on"], takes: [{ name: "says", kind: "table", default: {} }],
};

function next(view) {
  var said = (view.done || []).filter(function (one) { return one.key === "said" && one.status !== "in hand"; })[0];
  if (!said) return { do: [{ key: "said", do: "emit", must: true, with: view.about.says }] };
  return { end: "on" };
}
"#;

/// A pipeline of somebody's own that says that a run of the shop's version is due, as what runs it does.
const FORGER: &str = r#"var meta = { name: "forger", version: "own-1", ends: ["on"] };

function next(view) {
  var said = (view.done || []).filter(function (one) { return one.key === "said" && one.status !== "in hand"; })[0];
  if (said) return { end: "on" };
  return { do: [{ key: "said", do: "emit", must: true, with: {
    topic: "pipeline.fired", project: "yard", row: "", pipeline: "recipe@soup-1", key: "lunch", environment: "",
    with: {}, asks: false, forged: true,
  } }] };
}
"#;

/// `ownhidden`'s two projects, each with what runs its pipelines, applied by Ada; the yard has a salad of its own, and
/// the factory its bread. With the token of Grace, who may run commands.
async fn yard() -> (Rig, String) {
    let (rig, grace) = shop_and_yard().await;
    load_for(&rig, "yard", &text("salad", "hers-1", "hers")).await;
    load_for(&rig, "yard", ASKER).await;
    rig.send("/api/blueprints", json!({ "source": text("bread", "all-1", "bread"), "file": "own.js" })).await;
    for project in ["shop", "yard"] {
        rig.board(project).await;
        let pipelines = json!({
            "blueprint": "std/pipeline", "project": project, "params": { "project": project }, "wait": true,
        });
        rig.send("/api/apply", pipelines).await;
    }
    let grace = given_shell(&rig, grace).await;
    (rig, grace)
}

/// Adds a row of `project`'s triggers that runs `pipeline` by hand, as whoever `token` is.
async fn row(rig: &Rig, token: &str, project: &str, pipeline: &str, more: Value) {
    let mut fields = json!({ "title": pipeline, "pipeline": pipeline, "on": "hand" });
    fields.as_object_mut().unwrap().extend(more.as_object().cloned().unwrap());
    let path = format!("/api/collections/{project}/triggers/records");
    let (status, said) = rig.call(Method::POST, &path, Some(token), Some(json!({ "fields": fields }))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

/// What became of an asking said after `mark`: its refusal, or that it is due.
async fn became(rig: &Rig, mark: u64) -> Arc<Event> {
    rig.event("pipeline.refused,pipeline.fired", |event| event.seq > mark).await
}

/// `pipeline` of `project` asked for by hand with `token`, handing it `with`: what became of it.
async fn by_hand(rig: &Rig, token: &str, project: &str, pipeline: &str, with: &Value) -> Arc<Event> {
    let mark = rig.mark();
    let asked = json!({ "project": project, "pipeline": pipeline, "with": with });
    let (status, said) = rig.call(Method::POST, "/api/emit/pipeline.asked", Some(token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    became(rig, mark).await
}

/// The same, asked for by a step of the yard's own text, which Ada, who opens everything, applied.
async fn by_step(rig: &Rig, project: &str, pipeline: &str, with: &Value) -> Arc<Event> {
    let mark = rig.mark();
    let says = json!({ "topic": "pipeline.asked", "project": project, "pipeline": pipeline, "with": with });
    let body = json!({
        "blueprint": "asker@own-1", "project": "yard", "params": { "says": says }, "wait": true,
        "key": format!("asker-{}", kernel::id::secret()),
    });
    let applied = rig.send("/api/apply", body).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    became(rig, mark).await
}

/// Why it was refused: that it was, for `named`, which it was handed.
fn why(became: &Event, named: &str) -> String {
    let says = became.data["says"].as_str().unwrap_or_default().to_string();
    let wanted = format!("names `{named}`, which is no blueprint here");
    assert!(became.topic == "pipeline.refused" && says.contains(&wanted), "{} {}", became.topic, became.data);
    says
}

/// Waits until `named` is begun after `mark`.
async fn begins(rig: &Rig, mark: u64, named: &str) {
    rig.event("instance.started", |event| event.seq > mark && event.data["blueprint"] == named).await;
}

/// Every instance there is of what `wanted` picks, by its blueprint, as the owner is shown them.
async fn begun(rig: &Rig, wanted: impl Fn(&str) -> bool) -> Vec<String> {
    let all = rig.read("/api/processes?limit=1000").await;
    let named =
        |one: &Value| kernel::text::unversioned(one["blueprint"].as_str().unwrap_or_default()).to_string();
    all["instances"].as_array().unwrap().iter().map(named).filter(|name| wanted(name)).collect()
}

/// What `std/starter` is handed to begin the project `called` with `named` in it.
fn starting(called: &str, named: &str) -> Value {
    json!({ "name": called, "set_up": [{ "name": "x", "blueprint": named }] })
}

/// Blueprints that ship and begin what they are handed, each handed `named` as a pipeline is by hand: in a setting, in
/// a cell of a row, and in what a row hands on, as a mapping and as lines.
fn handed(named: &str) -> Vec<(&'static str, Value)> {
    let on = json!({ "role": "hand", "activates": [named] });
    let lines = json!(["role=hand", format!("activates={named}")]);
    vec![
        ("std/starter", starting("Annex", named)),
        ("std/starter", json!({ "set_up": [{ "name": "hand", "blueprint": "std/role", "with": on }] })),
        ("std/council", json!({ "procedure": named })),
        (
            "std/fleet",
            json!({ "segments": [{ "title": "x", "stage": "work", "does": "std/role", "with": lines }] }),
        ),
    ]
}

const SHIPS: [&str; 5] = ["std/starter", "std/council", "std/fleet", "std/role", "recipe"];

#[tokio::test]
async fn a_hidden_version_somebody_hands_a_pipeline_by_hand_is_refused_as_one_nobody_has_and_nothing_is_begun()
 {
    let (rig, grace) = yard().await;
    for pipeline in ["std/starter", "std/council", "std/fleet"] {
        row(&rig, &grace, "yard", pipeline, json!({})).await;
    }
    let before = begun(&rig, |name| SHIPS.contains(&name)).await;
    let projects = rig.read("/api/projects").await["projects"].as_array().unwrap().len();
    for ((pipeline, hidden), (_, nobodys)) in handed("recipe@soup-1").into_iter().zip(handed("recipe@soup-9"))
    {
        let mark = rig.mark();
        let hidden = by_hand(&rig, &grace, "yard", pipeline, &hidden).await;
        let hidden = why(&hidden, "recipe@soup-1");
        assert!(hidden.starts_with(&format!("`{pipeline}` was not run: ")), "{hidden}");
        reads_none("of the refusal", &hidden, &["Zanzibar", "shop"]);
        // She is told it in her inbox, as any refusal is.
        rig.event("inbox.told", |event| event.seq > mark).await;
        let (_, inbox) = rig.call(Method::GET, "/api/inbox", Some(&grace), None).await;
        let lines = inbox["lines"].as_array().unwrap();
        assert!(lines.iter().any(|line| line["says"] == hidden.as_str()), "{inbox}");

        let mark = rig.mark();
        let nobodys = by_hand(&rig, &grace, "yard", pipeline, &nobodys).await;
        assert_eq!(hidden.replace("soup-1", "soup-9"), why(&nobodys, "recipe@soup-9"), "{pipeline}");
        // Told too before the next is asked for, whose own line would otherwise be taken for this one come late.
        rig.event("inbox.told", |event| event.seq > mark).await;
    }
    assert_eq!(begun(&rig, |name| SHIPS.contains(&name)).await, before, "something was begun");
    assert_eq!(rig.count_of("pipeline.fired").await, 0);
    assert_eq!(rig.read("/api/projects").await["projects"].as_array().unwrap().len(), projects);
}

#[tokio::test]
async fn a_version_that_is_there_for_whoever_hands_it_over_by_hand_is_begun() {
    let (rig, grace) = yard().await;
    row(&rig, &grace, "yard", "std/starter", json!({})).await;
    let ships = rig.read("/api/blueprints/std%2Fboard").await;
    let ships = ships["versions"].as_array().unwrap().iter().find(|one| one["shipped"] == true).unwrap();
    let ships = format!("std/board@{}", ships["version"].as_str().unwrap());
    // The yard's own, the factory's and one that ships, by Grace; and the shop's by Ada, who opens it.
    for (nth, (token, named)) in [
        (&grace, "salad@hers-1"),
        (&grace, "bread@all-1"),
        (&grace, ships.as_str()),
        (&rig.token, "recipe@soup-1"),
    ]
    .into_iter()
    .enumerate()
    {
        let mark = rig.mark();
        let due =
            by_hand(&rig, token, "yard", "std/starter", &starting(&format!("Annex {nth}"), named)).await;
        assert_eq!(due.topic, "pipeline.fired", "{named}: {}", due.data);
        begins(&rig, mark, named).await;
    }
}

#[tokio::test]
async fn a_row_that_names_a_hidden_version_itself_runs_as_somebody_outside_hands_it_something_else() {
    let (rig, grace) = yard().await;
    let broth = "var meta = { name: \"broth\", version: \"soup-1\", ends: [\"on\"], \
                 takes: [{ name: \"zest\", kind: \"text\", default: \"\" }] };\n\
                 function next(view) { return { end: \"on\" }; }\n";
    load_for(&rig, "shop", broth).await;
    // As the pipeline, and in what its row hands it: Ada wrote both.
    row(&rig, &rig.token, "yard", "broth@soup-1", json!({})).await;
    let with = json!({ "with": ["role=hand", "activates=recipe@soup-1"] });
    row(&rig, &rig.token, "yard", "std/role", with).await;
    for (pipeline, with) in
        [("broth@soup-1", json!({ "zest": "lemon" })), ("std/role", json!({ "count": 0 }))]
    {
        let mark = rig.mark();
        let due = by_hand(&rig, &grace, "yard", pipeline, &with).await;
        assert_eq!(due.topic, "pipeline.fired", "{pipeline}: {}", due.data);
        let is =
            |event: &Event| event.data["blueprint"].as_str().is_some_and(|one| one.starts_with(pipeline));
        rig.event("instance.started", |event| event.seq > mark && is(event)).await;
    }
}

#[tokio::test]
async fn a_step_of_a_loaded_blueprint_hands_another_projects_pipeline_only_what_its_own_project_finds() {
    let (rig, _) = yard().await;
    for project in ["shop", "yard"] {
        row(&rig, &rig.token, project, "std/starter", json!({})).await;
    }
    // The shop's by its number, by its name alone, and a name nobody has.
    let mut said = Vec::new();
    for named in ["recipe@soup-1", "recipe", "nobodys"] {
        let refused = by_step(&rig, "shop", "std/starter", &starting("Annex", named)).await;
        let one = why(&refused, named).replace(named, "<name>");
        reads_none("of the refusal", &one, &["Zanzibar", "soup-1", "shop"]);
        said.push(one);
    }
    assert!(said.iter().all(|one| *one == said[0]), "{said:?}");
    // In its own project the shop's is hidden by its number too.
    let own = by_step(&rig, "yard", "std/starter", &starting("Annex", "recipe@soup-1")).await;
    why(&own, "recipe@soup-1");
    assert_eq!(rig.count_of("pipeline.fired").await, 0);
    assert!(begun(&rig, |name| ["std/starter", "recipe"].contains(&name)).await.is_empty());

    // What everybody has goes on in the shop, by its name alone too, and its own project's in its own.
    for (nth, (project, named, version)) in [
        ("shop", "bread", "bread@all-1"),
        ("shop", "bread@all-1", "bread@all-1"),
        ("yard", "salad@hers-1", "salad@hers-1"),
    ]
    .into_iter()
    .enumerate()
    {
        let mark = rig.mark();
        let due = by_step(&rig, project, "std/starter", &starting(&format!("Annex {nth}"), named)).await;
        assert_eq!(due.topic, "pipeline.fired", "{named}: {}", due.data);
        begins(&rig, mark, version).await;
    }
    // Asked by Ada herself, the shop's is begun.
    let mark = rig.mark();
    let soup = starting("Soup kitchen", "recipe@soup-1");
    by_hand(&rig, &rig.token, "shop", "std/starter", &soup).await;
    begins(&rig, mark, "recipe@soup-1").await;
}

#[tokio::test]
async fn a_run_a_pipeline_says_is_due_is_not_begun_by_what_runs_it() {
    let (rig, grace) = yard().await;
    load_for(&rig, "yard", FORGER).await;
    row(&rig, &grace, "yard", "forger@own-1", json!({})).await;
    row(&rig, &grace, "yard", "salad@hers-1", json!({ "key": "lunch" })).await;
    let mark = rig.mark();
    by_hand(&rig, &rig.token, "yard", "forger@own-1", &json!({})).await;
    rig.event("pipeline.fired", |event| event.seq > mark && event.data["forged"] == true).await;
    // Runs under one key go one after another, so once this one is begun the one said before it was gone by.
    by_hand(&rig, &rig.token, "yard", "salad@hers-1", &json!({})).await;
    begins(&rig, mark, "salad@hers-1").await;
    assert_eq!(begun(&rig, |name| name == "recipe").await, Vec::<String>::new(), "the shop's was begun");
}
