//! A project's pipelines that fill a table (`settings::fills`, run by
//! `std/fills` and `std/fill`): a contract set through the door and refused
//! there in sentences, each round kept as a run with what it came to and
//! its diff, the steps the Pipelines page shows, paused, changed, taken
//! away and started again.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

pub(crate) const BUILDS: &str = r#"
name = "Builds"
fills = "builds"

[source]
kind = "event"
topic = "build.ran"

[sync]
when = "each"
key = "name"

[[fields]]
from = "name"
to = "name"
kind = "text"

[[fields]]
from = "secs"
to = "seconds"
kind = "number"

[[fields]]
from = "secs"
to = "took"
kind = "text"
change = "duration"

[[fields]]
from = "result"
to = "result"
kind = "choice"
of = ["passed", "failed"]
"#;

pub(crate) async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    rig
}

/// Sets a pipeline: answered once its process listens, so that what a test says next is heard (card 937).
pub(crate) async fn set(rig: &Rig, contract: &str) -> (StatusCode, Value) {
    rig.call(Method::PUT, "/api/fills/shop", Some(&rig.token), Some(json!({ "contract": contract }))).await
}

pub(crate) async fn key(rig: &Rig, topic: &str) -> String {
    let made =
        rig.send("/api/credentials", json!({ "name": "builder", "scopes": [format!("emit:{topic}")] })).await;
    made["token"].as_str().unwrap().to_string()
}

/// Says `topic` from `from`, and the run of the round it begins once it has ended.
pub(crate) async fn said(rig: &Rig, token: &str, topic: &str, from: &str, data: Value) -> Value {
    let mark = rig.mark();
    let mut ended = rig.follow("run.finished");
    let path = format!("/api/emit/{topic}?from={from}");
    let (status, answer) = rig.call(Method::POST, &path, Some(token), Some(data)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let waited = tokio::time::timeout(crate::PATIENCE, async {
        loop {
            let run = ended.next().await.unwrap();
            if run.seq > mark && run.data["flow"] == "on.heard" {
                return run.source.run.clone().unwrap();
            }
        }
    })
    .await;
    match waited {
        Ok(id) => rig.read(&format!("/api/runs/{id}")).await,
        Err(_) => panic!("no round of {topic} ended; lately:\n{}", rig.lately().await),
    }
}

async fn rows(rig: &Rig, table: &str) -> Vec<Value> {
    let read = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    read["records"].as_array().unwrap().iter().map(|row| row["data"].clone()).collect()
}

async fn listed(rig: &Rig) -> Vec<Value> {
    rig.read("/api/fills?project=shop").await["pipelines"].as_array().unwrap().clone()
}

/// A pipeline as it is shown at `at` once it is at `version` or past it. Its version is counted from the lines of its
/// row's history, which are written as the journal is read after the row is (`studio::history`): read at once after a
/// change, it was the version before (card 1448). Each line written is waited for, and none coming fails the test.
pub(crate) async fn at_version(rig: &Rig, at: &str, version: u64) -> Value {
    loop {
        let mark = rig.mark();
        let shown = rig.read(at).await;
        if shown["version"].as_u64().is_some_and(|now| now >= version) {
            return shown;
        }
        rig.event("collection.history", |event| event.seq > mark).await;
    }
}

#[tokio::test]
async fn a_contract_is_refused_at_the_door_a_sentence_for_each_thing_wrong() {
    let rig = shop().await;
    let (status, refused) =
        set(&rig, "name = \"x\"\nfills = \"t\"\n[source]\nkind = \"url\"\n[sync]\nwhen = \"every 1h\"").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let said = refused["error"]["message"].as_str().unwrap();
    for why in [
        "not yet: a pipeline fills a table from an event",
        "not yet: a pipeline is filled as each event comes",
        "at least one field",
    ] {
        assert!(said.contains(why), "{why}: {said}");
    }
    // A table there already is held to what the contract writes in it.
    let made = json!({ "blueprint": "std/table", "project": "shop", "key": "table-builds", "params": { "name": "builds", "layout": "table" }, "wait": true });
    assert_eq!(rig.send("/api/apply", made).await["finished"]["status"], "ok");
    rig.send("/api/collections/shop/builds/fields", json!({ "label": "Name", "kind": "number" })).await;
    let (status, refused) = set(&rig, BUILDS).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("`name` of `builds` is a number, and the contract says text"),
        "{refused}"
    );
    assert_eq!(listed(&rig).await, Vec::<Value>::new());
}

#[tokio::test]
async fn each_round_is_a_run_that_says_what_it_wrote_and_the_steps_say_where_the_rows_came_from() {
    let rig = shop().await;
    let (status, made) = set(&rig, BUILDS).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let token = key(&rig, "build.ran").await;
    let first = said(
        &rig,
        &token,
        "build.ran",
        "build.sh",
        json!({ "name": "cli", "secs": 201, "result": "passed" }),
    )
    .await;
    let said_of = &first["outputs"];
    assert_eq!((&said_of["added"], &said_of["changed"]), (&json!(1), &json!(0)), "{first}");
    let added = &said_of["diff"]["added"][0];
    assert_eq!(
        added["fields"],
        json!({ "name": "cli", "seconds": 201, "took": "3 min 21 s", "result": "passed" })
    );
    // The same build said again by its key changes its row, each field with what it was.
    let again =
        said(&rig, &token, "build.ran", "build.sh", json!({ "name": "cli", "secs": 60, "result": "lunch" }))
            .await;
    let said_of = &again["outputs"];
    assert_eq!((&said_of["added"], &said_of["changed"]), (&json!(0), &json!(1)), "{again}");
    assert_eq!(
        said_of["diff"]["changed"][0]["fields"],
        json!({ "seconds": { "was": 201, "now": 60 }, "took": { "was": "3 min 21 s", "now": "1 min" } })
    );
    assert_eq!(
        said_of["refused"],
        json!([{ "field": "result", "why": "`lunch` is none of passed, failed" }])
    );
    assert_eq!(rows(&rig, "builds").await.len(), 1);
    let table = rig.read("/api/collections?project=shop").await;
    let builds =
        table["collections"].as_array().unwrap().iter().find(|one| one["name"] == "builds").unwrap().clone();
    assert_eq!(builds["by_hand"], json!(false), "{builds}");

    let pipelines = listed(&rig).await;
    assert_eq!(pipelines.len(), 1, "{pipelines:?}");
    let one = &pipelines[0];
    assert_eq!(
        (&one["name"], &one["on"], &one["version"], &one["says"]),
        (&json!("Builds"), &json!(true), &json!(1), &json!(""))
    );
    let steps = &one["steps"];
    assert_eq!(steps["source"]["today"], json!(2));
    let from = &steps["source"]["from"];
    assert_eq!(
        (&from["from"], &from["who"]),
        (&json!("build.sh"), &json!("Ada (with the key builder)")),
        "{from}"
    );
    assert!(from["device"].as_str().is_some_and(|device| !device.is_empty()), "{from}");
    assert_eq!(
        (&steps["reads"]["refused"], &steps["writes"]["added"], &steps["writes"]["changed"]),
        (&json!(1), &json!(1), &json!(1))
    );
    assert_eq!(one["rounds"].as_array().unwrap().len(), 2);
}

/// What is said the moment a pipeline is set is filled: setting it answers once its process listens (card 937; a
/// hosted run said its first build in between, and the round never came).
#[tokio::test]
async fn an_event_said_the_moment_a_pipeline_is_set_is_filled() {
    let rig = shop().await;
    let token = key(&rig, "build.ran").await;
    let (status, made) = set(&rig, BUILDS).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let round = said(
        &rig,
        &token,
        "build.ran",
        "build.sh",
        json!({ "name": "cli", "secs": 201, "result": "passed" }),
    )
    .await;
    assert_eq!(round["outputs"]["added"], json!(1), "{round}");
    // And so it is where its contract is changed: the process started again with it hears at once.
    let changed = BUILDS.replace("build.ran", "build.done");
    let token = key(&rig, "build.done").await;
    let (status, made) = set(&rig, &changed).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let round =
        said(&rig, &token, "build.done", "build.sh", json!({ "name": "web", "secs": 9, "result": "passed" }))
            .await;
    assert_eq!(round["outputs"]["added"], json!(1), "{round}");
}

#[tokio::test]
async fn a_pipeline_changed_hears_what_its_contract_now_names() {
    // Paused and turned on again, it fills what was said meanwhile: `filledpaused.rs`.
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    let other = key(&rig, "build.done").await;
    said(&rig, &token, "build.ran", "x", json!({ "name": "b" })).await;
    let names: Vec<Value> = rows(&rig, "builds").await.into_iter().map(|row| row["name"].clone()).collect();
    assert_eq!(names, [json!("b")]);
    // Its next version names another topic: that is heard, and the one before is not.
    let (status, _) = set(&rig, &BUILDS.replace("topic = \"build.ran\"", "topic = \"build.done\"")).await;
    assert_eq!(status, StatusCode::OK);
    rig.call(Method::POST, "/api/emit/build.ran", Some(&token), Some(json!({ "name": "c" }))).await;
    said(&rig, &other, "build.done", "x", json!({ "name": "d" })).await;
    let names: Vec<Value> = rows(&rig, "builds").await.into_iter().map(|row| row["name"].clone()).collect();
    assert_eq!(names, [json!("b"), json!("d")]);
    let shown = at_version(&rig, "/api/fills/shop/Builds", 2).await;
    // Its rounds are all there, of before it changed and since.
    assert_eq!(shown["rounds"].as_array().unwrap().len(), 2, "{shown}");
    assert_eq!(shown["version"], json!(2), "{shown}");
    assert_eq!(shown["versions"].as_array().unwrap().len(), 2, "{shown}");
    assert!(shown["text"].as_str().unwrap().contains("build.done"), "{shown}");
}

#[tokio::test]
async fn a_pipeline_taken_away_is_in_the_trash_its_rows_stay_and_nothing_more_is_filled() {
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    said(&rig, &token, "build.ran", "x", json!({ "name": "a" })).await;
    let (status, gone) = rig.call(Method::DELETE, "/api/fills/shop/Builds", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert!(gone["trash"].is_string(), "{gone}");
    rig.call(Method::POST, "/api/emit/build.ran", Some(&token), Some(json!({ "name": "b" }))).await;
    assert_eq!(listed(&rig).await, Vec::<Value>::new());
    // Set again, it fills what is said from then.
    set(&rig, BUILDS).await;
    said(&rig, &token, "build.ran", "x", json!({ "name": "c" })).await;
    let names: Vec<Value> = rows(&rig, "builds").await.into_iter().map(|row| row["name"].clone()).collect();
    assert_eq!(names, [json!("a"), json!("c")]);
}

#[tokio::test]
async fn a_pipeline_goes_on_filling_once_the_daemon_has_started_again_and_its_file_says_it() {
    let mut rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    rig.restart().await;
    said(&rig, &token, "build.ran", "x", json!({ "name": "after" })).await;
    assert_eq!(rows(&rig, "builds").await.len(), 1);
    let file = rig.read("/api/projects/shop/settings/pipelines").await;
    let text = file["text"].as_str().unwrap_or_default();
    assert!(text.contains("[[fills]]\ntitle = \"Builds\""), "{file}");
    assert!(text.contains("contract = \"\"\"\n\nname = \"Builds\""), "{file}");
}

#[tokio::test]
async fn what_fills_hears_nothing_where_its_topic_comes_to_one_only_the_system_may_say_and_says_why() {
    let rig = shop().await;
    set(&rig, BUILDS).await;
    // Started by hand for that pipeline, as its keeper never starts one, with a topic of the runner's own.
    let params = json!({ "project": "shop", "pipeline": "Builds", "topic": "run.finished" });
    let mark = rig.mark();
    let asked = json!({ "blueprint": "std/fill", "project": "shop", "key": "by-hand", "params": params });
    let (status, applied) = rig.post("/api/apply", asked).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let failed = rig.event("handler.failed", |event| event.seq > mark).await;
    let why = failed.data["error"].as_str().unwrap();
    assert!(why.contains("hears nothing, since `${params.topic}` came to `run.finished`"), "{why}");
    assert!(why.contains("only the system may publish under"), "{why}");
}

/// `BUILDS` writing its name to the `title` a table made by hand has.
fn titled() -> String {
    BUILDS.replace("to = \"name\"", "to = \"title\"").replace("key = \"name\"", "key = \"title\"")
}

/// The project's `builds`, made before any contract, with the columns
/// [`titled`] writes and a choice `result` offering `offers`.
async fn builds_offering(rig: &Rig, offers: &[&str]) {
    let made = json!({ "blueprint": "std/table", "project": "shop", "key": "table-builds", "params": { "name": "builds", "layout": "table" }, "wait": true });
    assert_eq!(rig.send("/api/apply", made).await["finished"]["status"], "ok");
    for column in [
        json!({ "label": "Seconds", "kind": "number" }),
        json!({ "label": "Took", "kind": "text" }),
        json!({ "label": "Result", "kind": "choice", "of": offers }),
    ] {
        rig.send("/api/collections/shop/builds/fields", column).await;
    }
}

#[tokio::test]
async fn a_value_the_table_does_not_offer_is_left_out_said_as_refused_and_the_rest_of_the_row_is_written() {
    let rig = shop().await;
    builds_offering(&rig, &["passed", "failed"]).await;
    let (status, made) = set(&rig, &titled()).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    // The table stops offering what the contract may still say.
    let (status, changed) = rig
        .call(
            Method::PATCH,
            "/api/collections/shop/builds/fields/result",
            Some(&rig.token),
            Some(json!({ "of": ["passed"] })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let token = key(&rig, "build.ran").await;
    let round =
        said(&rig, &token, "build.ran", "ci", json!({ "name": "cli", "secs": 201, "result": "failed" }))
            .await;
    assert_eq!(round["status"], "ok", "{round}");
    let said_of = &round["outputs"];
    assert_eq!(said_of["added"], json!(1), "{round}");
    assert_eq!(
        said_of["refused"],
        json!([{ "field": "result", "why": "`failed` is not a `result` of `builds`; there are: passed" }])
    );
    assert_eq!(
        said_of["diff"]["added"][0]["fields"],
        json!({ "title": "cli", "seconds": 201, "took": "3 min 21 s" })
    );
    let kept = rows(&rig, "builds").await;
    assert_eq!(
        (kept.len(), &kept[0]["title"], &kept[0]["seconds"]),
        (1, &json!("cli"), &json!(201)),
        "{kept:?}"
    );
    let steps = &listed(&rig).await[0];
    assert_eq!(
        (&steps["steps"]["reads"]["refused"], &steps["steps"]["writes"]["added"], &steps["failed"]),
        (&json!(1), &json!(1), &json!({})),
        "{steps}"
    );
}

#[tokio::test]
async fn a_contract_whose_choice_may_be_what_the_table_does_not_offer_is_refused_naming_the_field_and_values()
{
    let rig = shop().await;
    builds_offering(&rig, &["passed"]).await;
    let (status, refused) = set(&rig, &titled()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let said = refused["error"]["message"].as_str().unwrap();
    assert!(
        said.contains(
            "the contract's `result` may be `failed`, which `result` of `builds` does not offer (it offers passed): \
             take it out of the contract, or add it to the table's column first"
        ),
        "{said}"
    );
    assert_eq!(listed(&rig).await, Vec::<Value>::new());
    // Nothing of the table was changed for it.
    let table = rig.read("/api/collections?project=shop").await;
    let builds =
        table["collections"].as_array().unwrap().iter().find(|one| one["name"] == "builds").unwrap().clone();
    let result =
        builds["fields"].as_array().unwrap().iter().find(|one| one["name"] == "result").unwrap().clone();
    assert_eq!(result["of"], json!(["passed"]), "{result}");
}

#[tokio::test]
async fn a_contract_whose_choice_is_some_of_what_the_table_offers_is_set() {
    let rig = shop().await;
    builds_offering(&rig, &["passed", "failed", "cancelled"]).await;
    let (status, made) = set(&rig, &titled()).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(listed(&rig).await.len(), 1);
}

#[tokio::test]
async fn a_contract_that_writes_nothing_to_a_column_the_table_needs_is_refused_naming_it() {
    let rig = shop().await;
    builds_offering(&rig, &["passed", "failed"]).await;
    rig.send("/api/collections/shop/builds/fields", json!({ "label": "Name", "kind": "text" })).await;
    // A table made by hand needs its `title`, and `BUILDS` writes its name to `name`.
    let (status, refused) = set(&rig, BUILDS).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let said = refused["error"]["message"].as_str().unwrap();
    assert!(
        said.contains(
            "`builds` needs `title`, and the contract writes nothing to it, so no row of it could be written: add a \
             field to the contract for it (its `to` the column's name), or make it not required in the table"
        ),
        "{said}"
    );
    assert_eq!(listed(&rig).await, Vec::<Value>::new());
    // Written to, it is set.
    let (status, made) = set(&rig, &titled()).await;
    assert_eq!(status, StatusCode::OK, "{made}");
}

/// A pipeline that marks a build of `builds` installed and makes none.
const INSTALLS: &str = r#"
name = "Installs"
fills = "builds"

[source]
kind = "event"
topic = "release.installed"

[sync]
when = "each"
key = "title"
makes = false

[[fields]]
from = "name"
to = "title"
kind = "text"

[[fields]]
from = "at"
to = "took"
kind = "text"
"#;

#[tokio::test]
async fn a_pipeline_that_makes_no_rows_is_set_over_a_table_it_cannot_fill_and_changes_only_the_rows_another_made()
 {
    let rig = shop().await;
    builds_offering(&rig, &["passed", "failed"]).await;
    rig.send("/api/collections/shop/builds/fields", json!({ "label": "Name", "kind": "text" })).await;
    let (status, made) = set(&rig, &titled()).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    // It writes nothing to `seconds` or `result`, and the table needs `title` alone: it is set all the same.
    let (status, made) = set(&rig, INSTALLS).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let builds = key(&rig, "build.ran").await;
    said(&rig, &builds, "build.ran", "build.sh", json!({ "name": "cli", "secs": 201, "result": "passed" }))
        .await;
    let installs = key(&rig, "release.installed").await;
    let marked =
        said(&rig, &installs, "release.installed", "install.sh", json!({ "name": "cli", "at": "today" }))
            .await;
    assert_eq!(
        (&marked["outputs"]["added"], &marked["outputs"]["changed"]),
        (&json!(0), &json!(1)),
        "{marked}"
    );
    // An install of a build no row is kept for writes nothing, and says why.
    let none =
        said(&rig, &installs, "release.installed", "install.sh", json!({ "name": "web", "at": "today" }))
            .await;
    assert_eq!(none["outputs"]["added"], json!(0), "{none}");
    assert_eq!(none["outputs"]["none"], json!("no row of title web is kept, and this pipeline makes none"));
    let kept = rows(&rig, "builds").await;
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!((&kept[0]["title"], &kept[0]["took"]), (&json!("cli"), &json!("today")));
}

#[tokio::test]
async fn a_contract_says_the_colour_each_option_is_drawn_in_its_table_is_declared_with_and_none_that_is_no_colour()
 {
    let rig = shop().await;
    let choice = "of = [\"passed\", \"failed\"]";
    let coloured =
        BUILDS.replace(choice, &format!("{choice}\ncolours = {{ passed = \"green\", failed = \"red\" }}"));
    let (status, made) = set(&rig, &coloured).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let token = key(&rig, "build.ran").await;
    said(&rig, &token, "build.ran", "build.sh", json!({ "name": "cli", "secs": 3, "result": "failed" }))
        .await;
    let tables = rig.read("/api/collections?project=shop").await;
    let builds =
        tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "builds").unwrap();
    let result = builds["fields"].as_array().unwrap().iter().find(|one| one["name"] == "result").unwrap();
    assert_eq!(result["colours"], json!({ "failed": "red", "passed": "green" }), "{result}");
    for (wrong, words) in [
        ("colours = { failed = \"teal\" }", "`teal` is no colour an option is drawn in"),
        (
            "colours = { cancelled = \"red\" }",
            "of `cancelled`, which is not one of what it offers: passed, failed",
        ),
        ("colours = \"red\"", "is a colour for each option"),
    ] {
        let (status, refused) = set(&rig, &BUILDS.replace(choice, &format!("{choice}\n{wrong}"))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong}: {refused}");
        assert!(refused["error"]["message"].as_str().unwrap().contains(words), "{words}: {refused}");
    }
}

#[tokio::test]
async fn a_pipeline_process_says_the_event_it_hears_as_its_settings_fill_it_and_never_the_hole() {
    let rig = shop().await;
    let (status, made) = set(&rig, BUILDS).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let token = key(&rig, "build.ran").await;
    let round = said(
        &rig,
        &token,
        "build.ran",
        "gate.sh",
        json!({ "name": "check", "secs": 12, "result": "passed" }),
    )
    .await;
    let instance = round["instance"].as_str().unwrap();
    let read = rig.read(&format!("/api/processes/{instance}")).await;
    let hears = &read["blueprint"]["hears"];
    // What it is given says the event (`std/fill` hears `${params.topic}`), as the runner fills it (card 928).
    assert!(hears.as_array().is_some_and(|all| all.iter().any(|one| one["on"] == "build.ran")), "{hears}");
    assert!(!hears.to_string().contains("${"), "no hole is shown: {hears}");
    assert!(hears.as_array().unwrap().iter().all(|one| one.get("unfilled").is_none()), "{hears}");
}

/// A pipeline hears as whoever set it, so one set by somebody who opens a project and not the factory hears what is
/// said of that project, and nothing said of none: whoever says that is told so.
#[tokio::test]
async fn a_pipeline_set_by_somebody_who_opens_one_project_hears_what_names_it_and_the_answer_says_where_none_is_named()
 {
    let rig = Rig::new().await;
    let grace = crate::following::grace(&rig).await;
    let body = json!({ "contract": BUILDS });
    let (status, made) = rig.call(Method::PUT, "/api/fills/a", Some(&grace.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let key = key(&rig, "build.ran").await;
    let build = async |name: &str, project: Option<&str>| {
        let mut data = json!({ "name": name, "secs": 20, "result": "passed" });
        if let Some(project) = project {
            data["project"] = json!(project);
        }
        let (status, answer) = rig.call(Method::POST, "/api/emit/build.ran", Some(&key), Some(data)).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        answer
    };
    let of_none = build("lost", None).await;
    assert!(of_none["unplaced"].as_str().unwrap().contains("it names no project"), "{of_none}");
    let mut ended = rig.follow("run.finished");
    assert!(build("kept", Some("a")).await.get("unplaced").is_none());
    let round = async { while ended.next().await.unwrap().data["flow"] != "on.heard" {} };
    if tokio::time::timeout(crate::PATIENCE, round).await.is_err() {
        panic!("no round ended; lately:\n{}", rig.lately().await);
    }
    let read = rig.read("/api/collections/a/builds/records").await;
    let names: Vec<&Value> =
        read["records"].as_array().unwrap().iter().map(|row| &row["data"]["name"]).collect();
    assert_eq!(names, ["kept"], "what named none was said first and is no row");
}
