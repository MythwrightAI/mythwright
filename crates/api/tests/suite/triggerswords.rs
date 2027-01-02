//! A project's triggers read plainly (card 1092; the owner, of a row of
//! them in its drawer: "im not sure i understand the on / with options
//! here"). `std/pipeline` 7 declares each field of `triggers` in words: a
//! heading (`label`), what it is for as its tip (`description`), and of
//! `on` each way a pipeline runs as words (`labels`); each field only one
//! way of running needs is shown only where `on` says that way
//! (`shown_if`); and `pipeline` offers the project's blueprints
//! (`offers`). The row keeps the words it always kept, so nothing that
//! reads rows changes, and an instance begun under 6 is answered still.

use serde_json::{Value, json};

use crate::Rig;

/// One field of the shop's triggers as the daemon hands it out.
async fn field(rig: &Rig, name: &str) -> Value {
    let tables = rig.read("/api/collections?project=shop").await;
    let found =
        tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "triggers").cloned();
    let table = found.unwrap_or_else(|| panic!("the shop has no triggers: {tables}"));
    table["fields"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned().unwrap()
}

#[tokio::test]
async fn a_projects_triggers_say_each_field_in_words_and_show_each_only_where_how_it_runs_needs_it() {
    let rig = &Rig::new().await;
    let before = rig.mark();
    crate::pipelines::shop(rig, None).await;
    rig.event("run.finished", |event| event.seq > before && event.data["blueprint"] == "std/pipeline@11")
        .await;

    let on = field(rig, "on").await;
    assert_eq!(on["label"], "Runs", "{on}");
    assert!(on["description"].as_str().is_some_and(|said| !said.is_empty()), "{on}");
    assert_eq!(
        on["labels"],
        json!({
            "hand": "By hand", "branch": "As a branch moves", "column": "As a card comes to a column",
            "every": "Every…", "at": "At a time of day",
        }),
        "{on}"
    );
    for option in ["hand", "branch", "column", "every", "at"] {
        assert!(on["descriptions"][option].as_str().is_some_and(|said| !said.is_empty()), "{option}: {on}");
    }
    // What one way of running needs is shown only where `on` says that way.
    for (name, label) in [("branch", "Branch"), ("column", "Column"), ("every", "Every"), ("at", "At")] {
        let one = field(rig, name).await;
        assert_eq!(one["label"], label, "{one}");
        assert_eq!(one["shown_if"], json!({ "on": [name] }), "{one}");
        assert!(one["description"].as_str().is_some_and(|said| !said.is_empty()), "{one}");
    }
    let at = field(rig, "at").await;
    assert!(at["description"].as_str().unwrap().contains("zone"), "{at}");
    let with = field(rig, "with").await;
    assert_eq!(with["label"], "Handed to it", "{with}");
    assert!(with["description"].as_str().unwrap().contains("name=value"), "{with}");
    assert_eq!(with.get("shown_if"), None, "{with}");
    let pipeline = field(rig, "pipeline").await;
    assert_eq!(pipeline["label"], "Pipeline", "{pipeline}");
    assert_eq!(pipeline["offers"], "blueprints", "{pipeline}");

    // The rows keep the words they kept: a row that runs on a branch runs as it did.
    let row = crate::pipelines::row(
        rig,
        json!({ "pipeline": "pipelines-gates", "on": "branch", "branch": "main" }),
    )
    .await;
    let read = rig.read(&format!("/api/records/{row}")).await;
    assert_eq!(read["data"]["on"], "branch", "{read}");
}

#[tokio::test]
async fn a_field_shown_only_where_another_says_a_value_is_said_so_or_refused_in_a_sentence() {
    let rig = &Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let table = |shown: Value| {
        format!(
            "blueprint: shown\npermissions: [projects, records]\nsteps:\n  t:\n    do: collection.ensure\n    with:\n      name: shown\n      fields:\n        how: {{ type: choice, of: [a, b] }}\n        only: {{ type: text, label: Only, shown_if: {shown} }}\n"
        )
    };
    let applied = rig
        .send(
            "/api/apply",
            json!({ "source": table(json!({ "how": ["b"] })), "project": "shop", "wait": true }),
        )
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let tables = rig.read("/api/collections?project=shop").await;
    let shown =
        tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "shown").cloned().unwrap();
    let only = shown["fields"].as_array().unwrap().iter().find(|one| one["name"] == "only").cloned().unwrap();
    assert_eq!(only["shown_if"], json!({ "how": ["b"] }), "{only}");
    assert_eq!(only["label"], "Only", "{only}");

    // Said as anything but a field and the words it may say, it is refused, saying what it is.
    let (_, wrong) = rig
        .post("/api/apply", json!({ "source": table(json!("how")), "project": "shop", "wait": true }))
        .await;
    let said = wrong.to_string();
    assert!(said.contains("shown_if") && said.contains("which field"), "{said}");
}
