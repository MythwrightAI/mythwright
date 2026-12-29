//! A version of a project's own named by a step of a blueprint somebody loaded (decision 0012, card 1892): the step
//! finds what the project it runs in finds, whoever it runs as, and another project's version is one nobody has, in
//! the same words, by whatever begins it: somebody at a door, a stage or a segment of a fleet the owner applied, a
//! pipeline. So is one handed to a blueprint that ships, one named in a settings file that is followed, and one an
//! agent set up by a project's own text is told. What a row names of its own project's goes on as it did. Begun in
//! another project, a name with no version is asked there of what it finds.
//!
//! The setup is `ownhidden`'s: Grace opens `yard` alone, and `shop` has `recipe@soup-1`, whose text says `Zanzibar`.
//! In a fleet's play it is the other way about: the fleet is the shop's, and the yard keeps the recipe.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fenced::given_shell;
use crate::fleets::{add, add_row, card, change, shop, shop_with};
use crate::kept::{Person, reads_none};
use crate::lanes::{move_card, moved};
use crate::ownhidden::{shop_and_yard, text};
use crate::replaced::{REVIEW, load_for, written_from};

/// A text of somebody's own that begins what it is told to by the way it is told, says what that came to, and ends;
/// told to be `strict`, it fails where that does. Told nothing, it calls the hidden version.
const COOK: &str = r#"var meta = {
  name: "cook", version: "own-1", takes_more: true, does: ["instance.start"], ends: ["on"],
  takes: [
    { name: "how", kind: "text", default: "call" },
    { name: "named", kind: "text", default: "recipe@soup-1" },
    { name: "handing", kind: "table", default: {} },
    { name: "loops", kind: "flag", default: false },
    { name: "strict", kind: "flag", default: false },
  ],
};

function found(view, key) {
  var one = (view.done || []).filter(function (one) { return one.key === key; })[0];
  return one && one.status !== "in hand" ? one : null;
}

function next(view) {
  var about = view.about;
  var begun = found(view, "begun");
  if (!begun) {
    var step = { key: "begun", do: about.how, must: about.strict };
    if (about.loops) {
      step.each = [{ blueprint: about.named }];
      step.with = {};
    } else if (about.how === "instance.start") {
      step.with = { blueprint: about.named, params: about.handing };
    } else {
      step.with = { blueprint: about.named, as: "kid", with: about.handing };
    }
    return { do: [step] };
  }
  var out = begun.output || {};
  var said = { why: begun.why || out.why || "", word: out.word || "" };
  var tells = { topic: "test.cooked", named: about.named, why: said.why, word: said.word };
  if (!found(view, "told")) return { do: [{ key: "told", do: "emit", with: tells }] };
  return { end: "on", said: said };
}
"#;

/// The same, which fails where what it begins does, told nothing.
fn strict() -> String {
    COOK.replace("\"strict\", kind: \"flag\", default: false", "\"strict\", kind: \"flag\", default: true")
}

const WAYS: [&str; 3] = ["call", "start", "instance.start"];

/// What the refusal of a version nobody has says, for the hidden one.
const NONE: &str = "there is no blueprint called `recipe@soup-1`";

/// `ownhidden`'s two projects, where the yard has its own cook, a salad of its own and the factory's bread.
async fn yard() -> (Rig, Person) {
    let (rig, grace) = shop_and_yard().await;
    load_for(&rig, "yard", COOK).await;
    load_for(&rig, "yard", &text("salad", "hers-1", "hers")).await;
    rig.send("/api/blueprints", json!({ "source": text("bread", "all-1", "bread"), "file": "own.js" })).await;
    (rig, grace)
}

/// `cook@own-1` applied in `project` with `token`, told `about`: the whole answer, its run over and well.
async fn cooked(rig: &Rig, token: &str, project: &str, about: Value) -> Value {
    let body = json!({
        "blueprint": "cook@own-1", "project": project, "params": about, "wait": true,
        "key": format!("cook-{}", kernel::id::secret()),
    });
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(token), Some(body)).await;
    assert_eq!((status, &applied["finished"]["status"]), (StatusCode::OK, &json!("ok")), "{applied}");
    applied
}

/// Why what it was to begin was not.
fn why(applied: &Value) -> String {
    applied["finished"]["outputs"]["why"].as_str().unwrap_or_default().to_string()
}

/// What each step of its run came to, with why it failed where it did.
fn steps(applied: &Value) -> Vec<(Value, Value)> {
    let steps = applied["finished"]["steps"].as_array().cloned().unwrap_or_default();
    steps.iter().map(|step| (step["status"].clone(), step["error"].clone())).collect()
}

/// Every instance there is of what `wanted` picks, by its blueprint, as the owner is shown them.
async fn begun(rig: &Rig, wanted: impl Fn(&str) -> bool) -> Vec<String> {
    let all = rig.read("/api/processes?limit=1000").await;
    let named = |one: &Value| one["blueprint"].as_str().unwrap_or_default().to_string();
    all["instances"].as_array().unwrap().iter().map(named).filter(|name| wanted(name)).collect()
}

/// How many instances of the hidden recipe there are.
async fn recipes(rig: &Rig) -> usize {
    begun(rig, |name| name.starts_with("recipe")).await.len()
}

#[tokio::test]
async fn a_step_of_a_loaded_blueprint_begins_no_version_of_another_project_and_is_told_what_it_is_of_one_nobody_has()
 {
    let (rig, grace) = yard().await;
    // Grace, who does not open the shop, and Ada, who opens everything.
    for token in [&grace.token, &rig.token] {
        for how in WAYS {
            for loops in [false, true] {
                if loops && how != "instance.start" {
                    continue;
                }
                let about = |version: &str| json!({ "how": how, "named": format!("recipe@{version}"), "loops": loops });
                let hidden = cooked(&rig, token, "yard", about("soup-1")).await;
                let nobodys = cooked(&rig, token, "yard", about("soup-9")).await;
                assert!(why(&hidden).contains(NONE), "{how}: {hidden}");
                assert_eq!(why(&hidden).replace("soup-1", "soup-9"), why(&nobodys), "{how}");
                // Nor does its run tell more than the other's does.
                let written = |all: Vec<(Value, Value)>| json!(all).to_string().replace("soup-1", "soup-9");
                assert_eq!(written(steps(&hidden)), written(steps(&nobodys)), "{how}");
                let kept = rig
                    .read(&format!("/api/processes/{}", hidden["instance"].as_str().unwrap()))
                    .await
                    .to_string();
                reads_none("of its process", &kept, &["Zanzibar", "\"shop\""]);
            }
            // Through a second text, which calls the first.
            let within = json!({ "how": how, "named": "recipe@soup-1" });
            let twice =
                cooked(&rig, token, "yard", json!({ "named": "cook@own-1", "handing": within })).await;
            assert!(why(&twice).contains(NONE), "{how}: {twice}");
        }
    }
    assert_eq!(recipes(&rig).await, 0, "the shop's was begun");
}

#[tokio::test]
async fn a_step_of_a_loaded_blueprint_still_begins_its_own_projects_version_the_factorys_and_one_that_ships()
{
    let (rig, grace) = yard().await;
    // In the shop the same text finds the shop's.
    load_for(&rig, "shop", COOK).await;
    let ships = rig.read("/api/blueprints/std%2Freview").await;
    let ships = ships["versions"].as_array().unwrap().iter().find(|one| one["shipped"] == true).unwrap();
    let ships = format!("std/review@{}", ships["version"].as_str().unwrap());
    for how in WAYS {
        for token in [&grace.token, &rig.token] {
            for (named, word) in [("salad@hers-1", "hers"), ("bread@all-1", "bread")] {
                let came = cooked(&rig, token, "yard", json!({ "how": how, "named": named })).await;
                assert_eq!(why(&came), "", "{named} by {how}: {came}");
                if how == "call" {
                    assert_eq!(came["finished"]["outputs"]["word"], word, "{came}");
                }
            }
            // It is found, and says what it takes: nothing was handed to it.
            let came = cooked(&rig, token, "yard", json!({ "how": how, "named": ships })).await;
            assert!(!why(&came).contains("no blueprint"), "{ships} by {how}: {came}");
        }
        let soup = cooked(&rig, &rig.token, "shop", json!({ "how": how })).await;
        assert_eq!(why(&soup), "", "the shop's own by {how}: {soup}");
    }
}

/// A text of somebody's own whose one step asks the action it is told to with what it is told, and says what came.
const GUEST: &str = r#"var meta = {
  name: "guest", version: "own-1", does: ["interview.start", "project.begin"], ends: ["on"],
  takes: [{ name: "asks", kind: "text" }, { name: "handing", kind: "table", default: {} }],
};

function next(view) {
  var asked = (view.done || []).filter(function (one) { return one.key === "asked"; })[0];
  if (!asked || asked.status === "in hand") {
    return { do: [{ key: "asked", do: view.about.asks, with: view.about.handing }] };
  }
  return { end: "on", said: { why: asked.why || "", out: asked.output || {} } };
}
"#;

/// What `guest@own-1`, applied in the yard by Ada, came to as it asked `asks` with `handing`.
async fn visited(rig: &Rig, asks: &str, handing: Value) -> Value {
    let body = json!({
        "blueprint": "guest@own-1", "project": "yard", "params": { "asks": asks, "handing": handing }, "wait": true,
        "key": format!("guest-{}", kernel::id::secret()),
    });
    let applied = rig.send("/api/apply", body).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    applied["finished"]["outputs"].clone()
}

#[tokio::test]
async fn a_step_of_a_loaded_blueprint_begins_in_another_project_none_of_its_own_by_its_name_alone() {
    let (rig, _) = yard().await;
    load_for(&rig, "yard", GUEST).await;
    // The shop's own of what the factory has too.
    load_for(&rig, "shop", &text("bread", "soup-2", "Zanzibar")).await;
    let row = |blueprint: &str, with: Value| json!({ "name": "Shop", "set_up": [{ "name": "x", "blueprint": blueprint, "with": with }] });
    // As what is to be begun, in a marked setting, in a row's cell, and in what a row hands on.
    let ways = |named: &str| {
        let hand = json!({ "role": "hand", "activates": [named] });
        let rows = json!({ "rows": [{ "name": "hand", "blueprint": "std/role", "with": hand }] });
        [
            ("interview.start", json!({ "project": "shop", "blueprint": named })),
            ("project.begin", row(named, json!({}))),
            ("project.begin", row("std/role", hand)),
            ("project.begin", row("std/fleet", json!({ "stages": [{ "title": "x", "does": named }] }))),
            ("project.begin", row("std/project", rows)),
        ]
    };
    let there = |name: &str| {
        ["recipe", "bread", "std/role", "std/fleet", "std/project"].contains(&kernel::text::unversioned(name))
    };
    let before = begun(&rig, there).await;
    for hidden in ["recipe", "bread"] {
        for ((asks, handing), (_, nobodys)) in ways(hidden).into_iter().zip(ways("broth")) {
            let came = visited(&rig, asks, handing.clone()).await.to_string();
            let says =
                [format!("there is no blueprint called `{hidden}`"), format!("names `{hidden}`, which is")];
            assert!(says.iter().any(|says| came.contains(says)), "{asks} {handing}: {came}");
            reads_none("of what came", &came, &["Zanzibar", "soup-1", "soup-2"]);
            assert_eq!(came, visited(&rig, asks, nobodys).await.to_string().replace("broth", hidden));
        }
    }
    assert_eq!(begun(&rig, there).await, before, "something was begun");

    // In its own project a name alone is what it was, and so is what everybody has in another and in a new one.
    let salad = json!({ "name": "Yard", "set_up": [{ "name": "x", "blueprint": "salad" }] });
    let came = visited(&rig, "project.begin", salad).await;
    assert!(came["out"]["set_up"]["x"].is_string(), "{came}");
    let ships = row("std/role", json!({ "role": "hand", "count": 0, "activates": ["usual"] }));
    let came = visited(&rig, "project.begin", ships).await;
    assert!(came["out"]["set_up"]["x"].is_string(), "{came}");
    let annex = json!({ "name": "Annex", "set_up": ["board", "docs", "fleet"] });
    let came = visited(&rig, "project.begin", annex).await;
    let given = &came["out"]["set_up"];
    for name in ["board", "docs", "fleet"] {
        assert!(given[name].is_string(), "{name}: {came}");
    }
    assert_eq!(given["left"], Value::Null, "{came}");
}

/// Blueprints that ship and begin what they are handed, each handed `named` where it takes a name.
fn handed(named: &str) -> Vec<(&'static str, Value)> {
    let activates = format!("activates={named}");
    vec![
        ("std/council", json!({ "channel": "yard", "seats": ["agent:helper"], "procedure": named })),
        ("std/project", json!({ "rows": [{ "name": "soup", "blueprint": named }] })),
        (
            "std/project",
            json!({ "rows": [
                { "name": "hand", "blueprint": "std/role", "with": { "role": "hand", "activates": [named] } },
            ] }),
        ),
        ("std/starter", json!({ "name": "Annex", "set_up": [{ "name": "soup", "blueprint": named }] })),
        ("std/fleet", json!({ "project": "yard", "review": named })),
        ("std/fleet", json!({ "project": "yard", "proposal": named })),
        (
            "std/fleet",
            json!({ "project": "yard", "stages": [{ "title": "x", "column": "ready", "does": named }] }),
        ),
        (
            "std/fleet",
            json!({ "project": "yard", "agents": [{ "title": "x", "role": "x", "activates": [named] }] }),
        ),
        (
            "std/fleet",
            json!({ "project": "yard", "segments": [{ "title": "x", "stage": "work", "does": named }] }),
        ),
        (
            "std/fleet",
            json!({ "project": "yard", "segments": [
                { "title": "x", "stage": "work", "does": "std/role", "with": ["role=hand", activates] },
            ] }),
        ),
    ]
}

#[tokio::test]
async fn a_hidden_version_handed_to_a_blueprint_that_ships_is_refused_as_it_is_applied_and_nothing_is_begun()
{
    let (rig, grace) = yard().await;
    // `std/fleet` takes `shell` of whoever applies it: without it she is refused for that, and no name is looked at.
    let grace = given_shell(&rig, grace).await;
    let brought = ["std/council", "std/project", "std/starter", "std/fleet", "std/role", "recipe"];
    let others = |name: &str| brought.contains(&kernel::text::unversioned(name));
    let before = begun(&rig, others).await;
    let projects = rig.read("/api/projects").await["projects"].as_array().unwrap().len();
    let mut wrong = Vec::new();
    for ((blueprint, hidden), (_, nobodys)) in
        handed("recipe@soup-1").into_iter().zip(handed("recipe@soup-9"))
    {
        let mut said = Vec::new();
        for params in [&hidden, &nobodys] {
            // By Grace herself, and by a step of a text, which runs as Ada.
            let body =
                json!({ "blueprint": blueprint, "project": "yard", "params": params, "key": "handed" });
            let (status, refused) = rig.call(Method::POST, "/api/apply", Some(&grace), Some(body)).await;
            let by_hand = refused["error"]["message"].as_str().unwrap_or_default().to_string();
            if status != StatusCode::BAD_REQUEST || !by_hand.contains("which is no blueprint here") {
                wrong.push(format!("{blueprint} {params} by hand: {status} {refused}"));
            }
            said.push(by_hand);
            for how in WAYS {
                let about = json!({ "how": how, "named": blueprint, "handing": params });
                let by_step = why(&cooked(&rig, &rig.token, "yard", about).await);
                if !by_step.contains("which is no blueprint here") {
                    wrong.push(format!("{blueprint} {params} by {how}: {by_step}"));
                }
                said.push(by_step);
            }
        }
        let (hidden, nobodys) = said.split_at(said.len() / 2);
        for (hidden, nobodys) in hidden.iter().zip(nobodys) {
            if hidden.replace("soup-1", "soup-9") != *nobodys {
                wrong.push(format!("{blueprint}:\n  hidden: {hidden}\n  nobody's: {nobodys}"));
            }
        }
    }
    // Together, so that one run says every one that answers otherwise.
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(begun(&rig, others).await, before, "something was begun");
    assert_eq!(rig.read("/api/projects").await["projects"].as_array().unwrap().len(), projects);
}

/// The yard beside a fleet's shop, keeping `recipe@soup-1`, which the shop's own cook calls.
async fn beside(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Yard", "set_up": false })).await;
    load_for(rig, "yard", &text("recipe", "soup-1", "Zanzibar")).await;
    load_for(rig, "shop", &strict()).await;
}

/// A shop whose fleet, which Ada applied, is one agent and one stage that does what the shop's own `cook` does.
async fn cooking() -> Rig {
    let (rig, _at) = crate::fleets::rig().await;
    let agents = json!([{ "title": "worker", "role": "worker", "count": 1, "adapter": "writer" }]);
    let stages = json!([{ "title": "cook", "column": "ready", "does": "cook", "role": "worker" }]);
    let columns = ["draft", "ready", "doing", "review", "done"];
    shop_with(&rig, &columns, json!({ "agents": agents, "stages": stages })).await;
    rig
}

#[tokio::test]
async fn a_projects_own_text_a_stage_does_begins_its_own_projects_version() {
    let rig = cooking().await;
    load_for(&rig, "shop", &strict()).await;
    load_for(&rig, "shop", &text("recipe", "soup-1", "hers")).await;
    let id = add(&rig, "Make soup", &[]).await;
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    let came = rig.event("test.cooked", |event| event.seq > before).await;
    assert_eq!((&came.data["why"], &came.data["word"]), (&json!(""), &json!("hers")), "{}", came.data);
}

#[tokio::test]
async fn a_projects_own_text_a_stage_does_begins_no_other_projects_version_as_the_owner_who_applied_the_fleet()
 {
    let rig = cooking().await;
    beside(&rig).await;
    let id = add(&rig, "Make soup", &[]).await;
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    // What the stage started for the card has failed, and the fleet says why where it reports.
    let told = rig
        .event("channel.message", |event| {
            event.seq > before && event.data["body"].as_str().is_some_and(|body| body.contains(NONE))
        })
        .await;
    reads_none("of the fleet's report", &told.data.to_string(), &["Zanzibar", "yard"]);
    assert_eq!(card(&rig, &id).await["status"], "ready");
    assert_eq!(recipes(&rig).await, 0);
}

#[tokio::test]
async fn a_projects_own_text_a_segment_does_begins_no_other_projects_version_and_the_card_says_why_it_stopped()
 {
    let (rig, _at) = crate::fleets::rig().await;
    shop(&rig, json!({})).await;
    beside(&rig).await;
    add_row(
        &rig,
        "segments",
        json!({ "title": "Soup", "stage": "review", "order": 5, "does": "cook@own-1" }),
    )
    .await;
    let id = add(&rig, "Make soup", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let its = id.clone();
    let left = rig.event("card.left", move |event| event.data["card"] == its.as_str()).await;
    assert!(left.data["why"].as_str().unwrap_or_default().contains(NONE), "{}", left.data);
    // And it is in the card's own history, for whoever opens it.
    let mut written = rig.follow("collection.history");
    crate::soon("the card's history to say why it was left", async {
        loop {
            let history = rig.read(&format!("/api/records/{id}/history")).await.to_string();
            if history.contains(NONE) {
                reads_none("of the card's history", &history, &["Zanzibar", "yard"]);
                return;
            }
            written.next().await.unwrap();
        }
    })
    .await;
    assert_eq!(card(&rig, &id).await["status"], "review");
    assert_eq!(recipes(&rig).await, 0);
}

#[tokio::test]
async fn a_fleets_rows_still_begin_the_versions_of_their_own_project_by_their_numbers() {
    let (rig, _at) = crate::fleets::rig().await;
    shop(&rig, json!({})).await;
    // One that takes what a segment hands what it begins: the card, and more beside it.
    let salad = r#"var meta = { name: "salad", version: "own-1", takes_more: true, ends: ["on"] };
function next(view) { return { end: "on" }; }
"#;
    load_for(&rig, "shop", salad).await;
    let own = written_from(&rig, "std/review", REVIEW).await;
    let review = load_for(&rig, "shop", &own).await["version"].as_str().unwrap().to_string();
    let review = format!("std/review@{review}");
    change(&rig, "stages", "review", json!({ "review": review })).await;
    for (title, stage, order) in [("Before work", "work", 5), ("Before review", "review", 5)] {
        let row = json!({ "title": title, "stage": stage, "order": order, "does": "salad@own-1" });
        add_row(&rig, "segments", row).await;
    }
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "done", 0).await;
    assert_eq!(begun(&rig, |name| name == "salad@own-1").await.len(), 2);
    assert_eq!(begun(&rig, |name| name == review).await.len(), 1);
}

#[tokio::test]
async fn a_projects_own_text_its_pipelines_run_begins_no_other_projects_version() {
    let (rig, _) = yard().await;
    rig.board("yard").await;
    let pipelines = json!({
        "blueprint": "std/pipeline", "project": "yard", "params": { "project": "yard" }, "wait": true,
    });
    rig.send("/api/apply", pipelines).await;
    let fields = json!({ "title": "Cook", "pipeline": "cook@own-1", "on": "hand" });
    rig.send("/api/collections/yard/triggers/records", json!({ "fields": fields })).await;
    let mut whys = Vec::new();
    for named in ["recipe@soup-1", "recipe@soup-9", "salad@hers-1"] {
        let mark = rig.mark();
        let asked = json!({ "project": "yard", "pipeline": "cook@own-1", "with": { "named": named } });
        rig.send("/api/emit/pipeline.asked", asked).await;
        let came = rig.event("test.cooked", |event| event.seq > mark).await;
        assert_eq!(came.data["named"], named, "{}", came.data);
        whys.push(came.data["why"].as_str().unwrap_or_default().to_string());
    }
    assert!(whys[0].contains(NONE), "{whys:?}");
    assert_eq!((whys[0].replace("soup-1", "soup-9"), whys[2].as_str()), (whys[1].clone(), ""));
    assert_eq!(recipes(&rig).await, 0);
}

/// A project's own text for its agents, which brings each in as the one that ships does.
const AGENT: &str = r#"function next(view) {
  var a = view.about;
  var made = (view.done || []).filter(function (one) { return one.key === "agent"; })[0];
  if (made && made.status !== "in hand") return { end: "on", said: { name: a.name } };
  return { do: [{ key: "agent", do: "agent.ensure", must: true, with: {
    name: a.name, role: a.role, rank: a.rank, instructions: a.instructions, adapter: a.adapter, model: a.model,
    permission_mode: a.permission, scopes: a.holds, usual: a.usual, wall: a.wall, reads: a.reads, changes: a.changes,
    git: a.git, secrets: a.secrets, signins: a.signins, outlives: a.outlives, web: a.web, commands: a.commands,
    steps: a.steps, on_stop: a.on_stop, order: a.order, works: a.works, channel: a.joins, reports: a.reports,
    environment: a.environment, activates: a.activates,
  } }] };
}"#;

/// Loads `AGENT` for the yard with one more setting that names a blueprint, `minds`.
async fn own_agents(rig: &Rig) {
    let source = written_from(rig, "std/agent", AGENT).await;
    let minds = r#""takes": [ { "name": "minds", "kind": "text", "default": "", "offers": "blueprints" },"#;
    assert!(source.contains("\"takes\": ["), "{source}");
    load_for(rig, "yard", &source.replacen("\"takes\": [", minds, 1)).await;
}

/// The agent `name` as the owner is shown it, or nothing.
async fn agent(rig: &Rig, name: &str) -> Value {
    let all = rig.read("/api/agents").await;
    let found = all["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == name);
    found.cloned().unwrap_or(Value::Null)
}

/// What the text of the agent `name` is told, by the setting `setting`.
async fn told(rig: &Rig, name: &str, setting: &str) -> Value {
    let all = rig.read("/api/processes?project=yard&live=true&limit=1000").await;
    let found = all["instances"].as_array().unwrap().iter().find(|one| one["key"] == name);
    found.unwrap_or_else(|| panic!("nothing brings {name} in: {all}"))["params"][setting].clone()
}

#[tokio::test]
async fn an_agent_of_a_projects_own_text_is_told_no_hidden_version_by_somebody_outside_and_keeps_one_it_has()
{
    let (rig, grace) = yard().await;
    own_agents(&rig).await;
    let add = async |token: &str, more: Value| {
        let mut body = json!({ "name": "helper", "project": "yard", "adapter": "builtin" });
        body.as_object_mut().unwrap().extend(more.as_object().cloned().unwrap());
        rig.call(Method::POST, "/api/agents", Some(token), Some(body)).await
    };
    let minds = |named: &str| json!({ "params": { "minds": named } });
    let (status, hidden) = add(&grace.token, minds("recipe@soup-1")).await;
    let (nobodys, none) = add(&grace.token, minds("recipe@soup-9")).await;
    assert_eq!((status, nobodys), (StatusCode::BAD_REQUEST, StatusCode::BAD_REQUEST), "{hidden} {none}");
    assert!(hidden.to_string().contains("which is no blueprint here"), "{hidden}");
    assert_eq!(hidden.to_string().replace("soup-1", "soup-9"), none.to_string());
    assert_eq!(agent(&rig, "helper").await, Value::Null, "nothing was made");

    // Given it by Ada, it keeps it as Grace changes the rest, and what is new is asked of her still.
    let (status, made) = add(&rig.token, minds("recipe@soup-1")).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let (status, changed) = add(&grace.token, json!({ "instructions": "Look twice." })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    assert_eq!(told(&rig, "helper", "minds").await, "recipe@soup-1");
    let (status, refused) = add(&grace.token, minds("recipe@soup-9")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let (status, taken) = add(&grace.token, minds("salad@hers-1")).await;
    assert_eq!(status, StatusCode::OK, "{taken}");
}

#[tokio::test]
async fn an_agent_of_a_projects_own_text_that_activates_a_version_from_before_comes_up_again_after_a_restart()
{
    let (mut rig, _) = yard().await;
    own_agents(&rig).await;
    let minder = "var meta = { name: \"minder\", version: \"soup-1\", ends: [\"on\"], \
                  takes: [{ name: \"slot\", kind: \"text\" }], hears: [{ name: \"begun\", \
                  on: \"agent.turn.started\", scope: \"fleet\", where: { slot: \"${params.slot}\" } }] };\n\
                  function next(view) { return { end: \"on\" }; }\n";
    load_for(&rig, "shop", minder).await;
    let made = json!({
        "name": "keeper", "project": "yard", "adapter": "builtin", "params": { "activates": ["minder@soup-1"] },
    });
    rig.send("/api/agents", made).await;
    let running = |agent: Value| agent["activates"]["running"][0]["blueprint"].clone();
    assert_eq!(running(agent(&rig, "keeper").await), "minder@soup-1");
    rig.restart().await;
    assert_eq!(running(agent(&rig, "keeper").await), "minder@soup-1");
    // Said again, it is brought up anew with what it has.
    let told = json!({ "name": "keeper", "project": "yard", "instructions": "Look twice." });
    rig.send("/api/agents", told).await;
    assert_eq!(running(agent(&rig, "keeper").await), "minder@soup-1");
}

/// The yard with a plain table of stages, whose files Ada has followed, and where its board's file is.
async fn followed() -> (Rig, PathBuf) {
    let (rig, _) = yard().await;
    rig.board("yard").await;
    let tables = "blueprint: tables-of-mine\nsteps:\n  stages:\n    do: collection.ensure\n    \
                  with: { name: stages, fields: { title: { type: text }, merges: { type: text }, \
                  does: { type: text } } }\n";
    let made = rig.send("/api/apply", json!({ "source": tables, "project": "yard", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let project = rig.read("/api/projects/yard").await;
    let folder = settings::file::kind("board").unwrap().folder;
    let at = PathBuf::from(project["path"].as_str().unwrap()).join(brand::ID).join(folder).join("yard.toml");
    board(&rig).await;
    // Where a refusal is said: a project with no fleet has a channel only where one of its name was made.
    rig.send("/api/channels", json!({ "name": "yard", "project": "yard" })).await;
    let before = rig.mark();
    let on = Some(json!({ "on": true }));
    let (status, said) =
        rig.call(Method::PUT, "/api/projects/yard/settings/following", Some(&rig.token), on).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    rig.event("settings.followed", |event| event.seq > before).await;
    (rig, at)
}

/// The yard's board's file, written from its rows as they are.
async fn board(rig: &Rig) -> String {
    let written = rig.send("/api/projects/yard/settings/board/export", json!({})).await;
    written["text"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_followed_file_names_no_other_projects_version_though_the_owner_follows_it_and_applied_by_hand_it_does()
 {
    let (rig, at) = followed().await;
    let text = board(&rig).await;
    for cell in ["merges", "does"] {
        let mut whys = Vec::new();
        for version in ["soup-1", "soup-9"] {
            let before = rig.mark();
            let says = format!("{text}\n[[stages]]\ntitle = \"cook\"\n{cell} = \"recipe@{version}\"\n");
            std::fs::write(&at, says).unwrap();
            let refused = rig
                .event("settings.refused", |event| event.seq > before && event.data["kind"] == "board")
                .await;
            let why = refused.data["why"].as_str().unwrap().to_string();
            let named = format!("recipe@{version}");
            assert!(why.contains(&named), "{cell}: {why}");
            // Said in the project's channel too.
            let said = |event: &kernel::Event| {
                event.seq > before && event.data["body"].as_str().is_some_and(|body| body.contains(&named))
            };
            let message = rig.event("channel.message", said).await;
            reads_none("of the message", &message.data.to_string(), &["Zanzibar", "\"shop\""]);
            whys.push(why.replace(version, "<version>"));
        }
        assert_eq!(whys[0], whys[1], "{cell}: one is refused otherwise than one nobody has");
    }
    let rows = async || rig.read("/api/collections/yard/stages/records").await["records"].clone();
    assert_eq!(rows().await, json!([]));

    // The project's own version is taken.
    let before = rig.mark();
    std::fs::write(&at, format!("{text}\n[[stages]]\ntitle = \"cook\"\ndoes = \"salad@hers-1\"\n")).unwrap();
    rig.event("settings.applied", |event| event.seq > before && event.data["kind"] == "board").await;
    assert_eq!(rows().await[0]["data"]["does"], "salad@hers-1");

    // Applied by Ada herself, both are.
    let text = board(&rig).await;
    let both = format!("{text}\n[[stages]]\ntitle = \"soup\"\ndoes = \"recipe@soup-1\"\n");
    let applied = json!({ "text": both, "over": true });
    rig.send("/api/projects/yard/settings/board/apply", applied).await;
    assert_eq!(rows().await.as_array().unwrap().len(), 2);

    // And what the row says already goes on as the file changes something else.
    let text = board(&rig).await;
    let before = rig.mark();
    std::fs::write(&at, format!("{text}\n[[stages]]\ntitle = \"plain\"\ndoes = \"bread@all-1\"\n")).unwrap();
    rig.event("settings.applied", |event| event.seq > before && event.data["kind"] == "board").await;
    let kept = rows().await.to_string();
    assert!(kept.contains("recipe@soup-1") && kept.contains("bread@all-1"), "{kept}");
}

#[tokio::test]
async fn a_stage_whose_row_names_the_projects_own_text_by_its_number_begins_it_and_what_it_calls_of_the_projects()
 {
    let (rig, _at) = crate::fleets::rig().await;
    let agents = json!([{ "title": "worker", "role": "worker", "count": 1, "adapter": "writer" }]);
    let columns = ["draft", "ready", "doing", "review", "done"];
    shop_with(&rig, &columns, json!({ "agents": agents })).await;
    // Once the text is there, a row names the shop's own by its number.
    load_for(&rig, "shop", &strict()).await;
    load_for(&rig, "shop", &text("recipe", "soup-1", "hers")).await;
    crate::fleets::remove_row(&rig, "stages", "work").await;
    let cook = json!({ "title": "cook", "column": "ready", "does": "cook@own-1", "role": "worker" });
    add_row(&rig, "stages", cook).await;
    let id = add(&rig, "Make soup", &[]).await;
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    let came = rig.event("test.cooked", |event| event.seq > before).await;
    assert_eq!((&came.data["why"], &came.data["word"]), (&json!(""), &json!("hers")), "{}", came.data);
    assert!(!begun(&rig, |name| name == "cook@own-1").await.is_empty());
}
