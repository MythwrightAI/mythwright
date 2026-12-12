//! What a column and each option of a choice say of themselves beside
//! their word (`typed::described`, card 999): a lane's `c` that says it is
//! processors 16–23. Declared with the table (a blueprint's
//! `collection.ensure`, a pipeline's contract), chosen through the door by
//! whoever may change the table's columns, standing over the declaration
//! and kept when it is said again, read by a form, and refused in
//! sentences; the row keeps the word.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::said;

const RUNS: &str = r#"blueprint: lanes
permissions: [projects, records]
steps:
  runs:
    do: collection.ensure
    with:
      name: runs
      fields:
        title: { type: text, required: true }
        lane:
          type: choice
          of: [a, b, c, d]
          description: "Which processors the run was held to"
          descriptions: { a: "processors 0-7", C: "processors 16-23" }
          labels: { c: "Lane C" }
        notes: { type: text }
"#;

async fn applied(rig: &Rig, source: &str) -> Value {
    rig.send("/api/apply", json!({ "source": source, "project": "shop", "wait": true })).await
}

/// One field of a table as the daemon hands it out to the rig's owner.
async fn field(rig: &Rig, table: &str, name: &str) -> Value {
    let tables = rig.read("/api/collections?project=shop").await;
    let found = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == table).cloned();
    let table = found.unwrap_or_else(|| panic!("the shop has no {table}: {tables}"));
    table["fields"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned().unwrap()
}

const LANE: &str = "/api/collections/shop/runs/fields/lane";

async fn ask(rig: &Rig, token: &str, at: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::PATCH, at, Some(token), Some(body)).await
}

#[tokio::test]
async fn a_column_and_its_options_say_what_they_are_as_declared_and_chosen_and_what_is_chosen_stands() {
    let rig = &Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let made = applied(rig, RUNS).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    // As declared: each option by its word as the field keeps it.
    let lane = field(rig, "runs", "lane").await;
    assert_eq!(lane["description"], "Which processors the run was held to", "{lane}");
    assert_eq!(lane["descriptions"], json!({ "a": "processors 0-7", "c": "processors 16-23" }), "{lane}");
    assert_eq!(lane["labels"], json!({ "c": "Lane C" }), "{lane}");
    // A field that says none of it says nothing, as one kept before descriptions did.
    let notes = field(rig, "runs", "notes").await;
    for key in ["description", "descriptions", "labels", "description_chosen"] {
        assert_eq!(notes.get(key), None, "{notes}");
    }

    // Chosen: it stands beside what is declared, and is told.
    let owner = rig.token.clone();
    let body = json!({
        "description": "Where it ran",
        "descriptions": { "b": "processors 8-15", "a": "" },
        "labels": { "c": "The third lane" },
    });
    let (status, changed) = ask(rig, &owner, LANE, body).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let told = rig.event("collection.fields", |event| event.data["did"] == "described").await;
    assert_eq!(told.data, json!({ "project": "shop", "name": "runs", "field": "lane", "did": "described" }));
    let lane = field(rig, "runs", "lane").await;
    assert_eq!(lane["description_chosen"], "Where it ran", "{lane}");
    assert_eq!(lane["descriptions_chosen"], json!({ "a": "", "b": "processors 8-15" }), "{lane}");
    assert_eq!(lane["labels_chosen"], json!({ "c": "The third lane" }), "{lane}");
    assert_eq!(
        lane["description"], "Which processors the run was held to",
        "what is declared is kept beside it"
    );

    // Declared again with other words, what was chosen stands.
    let again = RUNS.replace("processors 16-23", "cores 16-23");
    assert_eq!(applied(rig, &again).await["finished"]["status"], "ok");
    let lane = field(rig, "runs", "lane").await;
    assert_eq!(lane["descriptions"]["c"], "cores 16-23", "{lane}");
    assert_eq!(lane["descriptions_chosen"], json!({ "a": "", "b": "processors 8-15" }), "{lane}");
    assert_eq!(lane["description_chosen"], "Where it ran", "{lane}");

    // One let go is as declared again.
    let (status, _) =
        ask(rig, &owner, LANE, json!({ "descriptions": { "a": null }, "description": null })).await;
    assert_eq!(status, StatusCode::OK);
    let lane = field(rig, "runs", "lane").await;
    assert_eq!(lane["descriptions_chosen"], json!({ "b": "processors 8-15" }), "{lane}");
    assert_eq!(lane.get("description_chosen"), None, "{lane}");

    // The row keeps the word.
    let row = rig
        .send("/api/collections/shop/runs/records", json!({ "fields": { "title": "check", "lane": "c" } }))
        .await;
    assert!(row.to_string().contains(r#""lane":"c""#), "{row}");
}

#[tokio::test]
async fn what_is_no_option_no_choice_or_too_long_is_refused_and_whoever_may_not_change_columns_is_refused() {
    let rig = &Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    assert_eq!(applied(rig, RUNS).await["finished"]["status"], "ok");
    let owner = rig.token.clone();
    let long = "x".repeat(501);
    for (at, body, words) in [
        (
            LANE.to_string(),
            json!({ "descriptions": { "e": "no lane" } }),
            "`e` is not something `lane` offers: a, b, c, d",
        ),
        (
            "/api/collections/shop/runs/fields/notes".to_string(),
            json!({ "labels": { "x": "X" } }),
            "`notes` holds a `text`, and only the options of a choice say `labels`",
        ),
        (LANE.to_string(), json!({ "descriptions": ["no"] }), "`descriptions` says words of each option"),
        (LANE.to_string(), json!({ "description": long }), "is 501 letters, and is 500 at most"),
        (
            LANE.to_string(),
            json!({ "labels": { "c": 3 } }),
            "is words, empty for none, or null for as declared",
        ),
    ] {
        let (status, refused) = ask(rig, &owner, &at, body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{at}: {refused}");
        assert!(said(&refused).contains(words), "{words}: {refused}");
    }
    // Of any column, a description is said: what a text column is for too.
    let notes = "/api/collections/shop/runs/fields/notes";
    let (status, changed) = ask(rig, &owner, notes, json!({ "description": "Anything else" })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    assert_eq!(field(rig, "runs", "notes").await["description_chosen"], "Anything else");

    // Whoever may save a view and not change the table's columns is refused, as for its colours.
    let clerk = crate::held::key(rig, &["projects:read", "records"]).await;
    let (status, refused) = ask(rig, &clerk, LANE, json!({ "description": "mine" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");

    // A declaration that says words of nothing it offers, or of a field that is no choice, is refused.
    for wrong in ["labels: { e: \"Lane E\" }", "labels: { c: [1] }"] {
        let applied = applied(rig, &RUNS.replace("labels: { c: \"Lane C\" }", wrong)).await;
        assert_ne!(applied["finished"]["status"], "ok", "{wrong}: {applied}");
        assert!(applied.to_string().contains("the field `lane` says `labels`"), "{wrong}: {applied}");
    }
    let wrong = RUNS.replace("notes: { type: text }", "notes: { type: text, descriptions: { a: \"x\" } }");
    let applied = applied(rig, &wrong).await;
    assert!(
        applied.to_string().contains("which is said of each option of a choice, and it is a `text`"),
        "{applied}"
    );
}

#[tokio::test]
async fn a_contract_says_what_its_fields_and_options_mean_and_its_table_is_declared_with_them() {
    let rig = crate::filled::shop().await;
    let choice = "of = [\"passed\", \"failed\"]";
    let described = crate::filled::BUILDS.replace(
        choice,
        &format!(
            "{choice}\ndescription = \"How the build ended\"\ndescriptions = {{ failed = \"a step returned non-zero\" }}\nlabels = {{ passed = \"Green\" }}"
        ),
    );
    let (status, made) = crate::filled::set(&rig, &described).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let token = crate::filled::key(&rig, "build.ran").await;
    let data = json!({ "name": "cli", "secs": 3, "result": "failed" });
    crate::filled::said(&rig, &token, "build.ran", "build.sh", data).await;
    let result = field(&rig, "builds", "result").await;
    assert_eq!(result["description"], "How the build ended", "{result}");
    assert_eq!(result["descriptions"], json!({ "failed": "a step returned non-zero" }), "{result}");
    assert_eq!(result["labels"], json!({ "passed": "Green" }), "{result}");
    // A contract that says none declares none, as before.
    let seconds = field(&rig, "builds", "seconds").await;
    assert_eq!(seconds.get("description"), None, "{seconds}");
    // Words of an option it does not offer are refused where the contract is set.
    let wrong =
        crate::filled::BUILDS.replace(choice, &format!("{choice}\ndescriptions = {{ cancelled = \"x\" }}"));
    let (status, refused) = crate::filled::set(&rig, &wrong).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        said(&refused).contains("of `cancelled`, which is not one of what it offers: passed, failed"),
        "{refused}"
    );
}

#[tokio::test]
async fn a_form_says_what_a_column_is_for_where_it_says_no_help_and_what_each_option_means() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    assert_eq!(applied(&rig, RUNS).await["finished"]["status"], "ok");
    let form = json!({ "title": "Runs", "questions": [ { "field": "lane" }, { "field": "title", "help": "What ran", "required": true } ] });
    rig.send("/api/collections/shop/runs/views", json!({ "name": "Ask", "kind": "form", "form": form }))
        .await;
    let shared = rig.send("/api/collections/shop/runs/views/Ask/share", json!({})).await;
    let view = shared["views"].as_array().unwrap().iter().find(|view| view["name"] == "Ask").unwrap().clone();
    let id = view["form"]["id"].as_str().unwrap().to_string();
    let read = rig.read(&format!("/api/forms/shop/runs/{id}")).await;
    let questions = &read["questions"];
    assert_eq!(questions[0]["help"], "Which processors the run was held to", "{read}");
    assert_eq!(questions[0]["labels"], json!({ "c": "Lane C" }), "{read}");
    assert_eq!(questions[0]["descriptions"]["c"], "processors 16-23", "{read}");
    assert_eq!(questions[1]["help"], "What ran", "the form's own help stands: {read}");
}
