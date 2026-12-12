//! Resource types people make (card 865, G4; design §7): kept by name, each change of meaning a new version; used in
//! a group through one door that declares the table as its type's (`type:<name>`) and applies its blueprint under
//! `type.<name>`; a typed table declared by its type alone, and always written by hand. Each case of the design's
//! table is played here.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A blueprint that stays, as what keeps a type's table: version `n` has `n` steps.
fn keeper(n: u32) -> String {
    let steps: String = (1..=n).map(|step| format!("  step{step}: {{ do: noop }}\n")).collect();
    format!(
        "blueprint: keeper\nsteps:\n{steps}on:\n  poke:\n    event: keeper.poke\n    steps:\n      one: {{ do: noop }}\n"
    )
}

/// The type `experiment` at `version`, of these fields, kept by `blueprint` where one is named.
fn experiment(version: i64, fields: Value, blueprint: Option<&str>) -> Value {
    let mut one = json!({
        "name": "experiment", "version": version, "says": "A thing tried, and what came of it.",
        "fields": fields,
        "views": { "all": { "kind": "table" } },
    });
    if let Some(blueprint) = blueprint {
        one["blueprint"] = json!(blueprint);
    }
    one
}

fn first_fields() -> Value {
    json!({ "title": { "type": "text", "required": true }, "result": { "type": "text" } })
}

async fn save(rig: &Rig, token: &str, one: Value) -> (StatusCode, Value) {
    let name = one["name"].as_str().unwrap_or_default().to_string();
    rig.call(Method::PUT, &format!("/api/types/{name}"), Some(token), Some(one)).await
}

async fn use_in(rig: &Rig, token: &str, name: &str, group: &str) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/types/{name}/use"), Some(token), Some(json!({ "group": group })))
        .await
}

async fn update(rig: &Rig, token: &str, name: &str, group: &str) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/types/{name}/update"), Some(token), Some(json!({ "group": group })))
        .await
}

fn said(refused: &Value) -> String {
    refused["error"]["message"].as_str().unwrap_or_default().to_string()
}

async fn key(rig: &Rig, scopes: &[&str]) -> (String, String) {
    let made = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": scopes })).await;
    (made["token"].as_str().unwrap().to_string(), made["id"].as_str().unwrap_or_default().to_string())
}

/// A table of the group as the daemon hands it out.
async fn table(rig: &Rig, group: &str, name: &str) -> Value {
    let tables = rig.read(&format!("/api/collections?project={group}")).await;
    let found = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned();
    found.unwrap_or_else(|| panic!("{group} has no {name}: {tables}"))
}

/// What runs under `type.<name>` at the top of `group`.
async fn process(rig: &Rig, group: &str, name: &str) -> Option<Value> {
    let live = rig.read(&format!("/api/processes?project={group}&live=true")).await;
    live["instances"].as_array().unwrap().iter().find(|one| one["key"] == format!("type.{name}")).cloned()
}

/// A factory with the group `research` and the type `experiment` kept by `keeper` version 1.
async fn research() -> (Rig, String) {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Research", "set_up": false })).await;
    let kept = rig.loaded(&keeper(1)).await;
    let (status, saved) = save(&rig, &rig.token, experiment(1, first_fields(), Some(&kept))).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    (rig, kept)
}

#[tokio::test]
async fn using_a_type_takes_making_a_table_and_running_its_blueprint_and_whoever_holds_neither_is_refused_first()
 {
    let (rig, _) = research().await;
    let (clerk, _) = key(&rig, &["projects:read", "records:write"]).await;
    let (status, refused) = use_in(&rig, &clerk, "experiment", "research").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert_eq!(
        said(&refused),
        "using the type `experiment` in `research` makes a table (which takes `projects:write`) and starts what keeps \
         it (which takes `run:keeper`, or `blueprints:run`); ask somebody who holds them"
    );
    let tables = rig.read("/api/collections?project=research").await;
    assert!(!tables.to_string().contains("\"experiment\""), "nothing was written: {tables}");
}

#[tokio::test]
async fn a_type_used_makes_its_table_its_own_written_by_hand_keeping_its_history_and_starts_its_blueprint_under_its_key()
 {
    let (rig, kept) = research().await;
    let mark = rig.mark();
    let (status, used) = use_in(&rig, &rig.token, "experiment", "research").await;
    assert_eq!(status, StatusCode::OK, "{used}");
    assert_eq!((&used["made"], &used["process"].is_string()), (&json!(true), &true), "{used}");
    let made = table(&rig, "research", "experiment").await;
    assert_eq!(
        (&made["owner"], &made["type"], &made["type_version"]),
        (&json!("type:experiment"), &json!("experiment"), &json!(1))
    );
    assert_ne!(made["by_hand"], json!(false), "{made}");
    // What is said of its declaration carries the type.
    let declared =
        rig.event("collection.ensured", |event| event.seq > mark && event.data["name"] == "experiment").await;
    assert_eq!((&declared.data["type"], &declared.data["type_version"]), (&json!("experiment"), &json!(1)));
    // Its rows keep what is said on them.
    let row = rig
        .send("/api/collections/research/experiment/records", json!({ "fields": { "title": "Salt" } }))
        .await;
    let id = row["id"].as_str().or(row["record"]["id"].as_str()).unwrap().to_string();
    rig.send(&format!("/api/records/{id}/comments"), json!({ "body": "Too much." })).await;
    // Its blueprint, at the top of the group under its key.
    let running = process(&rig, "research", "experiment").await.expect("the type's process");
    assert_eq!(running["blueprint"], kept.as_str(), "{running}");
}

#[tokio::test]
async fn update_declares_the_table_again_after_the_key_that_used_it_is_withdrawn_or_its_process_is_stopped() {
    let (rig, _) = research().await;
    let (user, id) = key(&rig, &["projects:read", "projects:write", "blueprints:run"]).await;
    let (status, used) = use_in(&rig, &user, "experiment", "research").await;
    assert_eq!(status, StatusCode::OK, "{used}");
    // The key that used it withdrawn: what it started stops, and the table stays the type's.
    rig.call(Method::DELETE, &format!("/api/credentials/{id}"), Some(&rig.token), None).await;
    let first = used["process"].as_str().unwrap().to_string();
    rig.event("instance.stopped", |event| event.source.instance.as_deref() == Some(first.as_str())).await;
    let (status, again) = update(&rig, &rig.token, "experiment", "research").await;
    assert_eq!(status, StatusCode::OK, "{again}");
    let second = again["process"].as_str().unwrap().to_string();
    assert_ne!(second, first, "a new process: {again}");
    assert_eq!(table(&rig, "research", "experiment").await["owner"], "type:experiment");

    // Stopped by hand: the same.
    rig.send(&format!("/api/processes/{second}/stop"), json!({})).await;
    let (status, third) = update(&rig, &rig.token, "experiment", "research").await;
    assert_eq!(status, StatusCode::OK, "{third}");
    assert!(process(&rig, "research", "experiment").await.is_some(), "applied anew: {third}");
}

#[tokio::test]
async fn nothing_but_its_type_declares_a_typed_table_with_anew_or_without_its_own_blueprint_and_rust_included()
 {
    let (rig, _) = research().await;
    use_in(&rig, &rig.token, "experiment", "research").await;
    let rule = "`experiment` is a table of the type `experiment`, and is changed by updating the type";
    for anew in [false, true] {
        let source = format!(
            "blueprint: takes-over\nsteps:\n  t:\n    do: collection.ensure\n    with:\n      name: experiment\n      \
             anew: {anew}\n      fields: {{ title: {{ type: text }} }}\n"
        );
        let ran =
            rig.send("/api/apply", json!({ "source": source, "project": "research", "wait": true })).await;
        assert!(ran.to_string().contains(rule), "anew {anew}: {ran}");
    }
    // The type's own blueprint declaring it is refused alike: it is a behaviour as any other.
    // A Rust caller naming no owner, as one that makes a table of a name, is refused too.
    let node = rig.node();
    let spec =
        studio::collections::Spec::read(&json!({ "title": { "type": "text" } }), &Value::Null, None).unwrap();
    let refused = node
        .app
        .studio
        .collections
        .ensure("research", "experiment", spec, None, &kernel::Principal::system())
        .await
        .unwrap_err();
    assert!(refused.message.contains(rule), "{}", refused.message);
    // And the table is the type's as it was.
    assert_eq!(table(&rig, "research", "experiment").await["owner"], "type:experiment");
}

#[tokio::test]
async fn a_table_of_the_name_made_by_hand_before_refuses_the_type_and_a_type_argument_stamps_nothing() {
    let (rig, _) = research().await;
    // `collection.ensure` given `type`: no argument of it says a type, and it is refused as any it does not have.
    let source = "blueprint: stamps\nsteps:\n  t:\n    do: collection.ensure\n    with:\n      name: experiment\n      \
                  type: experiment\n      fields: { title: { type: text } }\n";
    let ran = rig.send("/api/apply", json!({ "source": source, "project": "research", "wait": true })).await;
    assert!(
        ran["finished"]["error"].as_str().unwrap_or_default().contains("has no argument `type`"),
        "{ran}"
    );
    assert!(!rig.read("/api/collections?project=research").await.to_string().contains("\"experiment\""));
    // Made by hand of that name, the type is refused.
    let made = rig.send("/api/apply", json!({ "source": source.replace("      type: experiment\n", ""), "project": "research", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let (status, refused) = use_in(&rig, &rig.token, "experiment", "research").await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(said(&refused).contains("has a table called `experiment` already"), "{refused}");
}

#[tokio::test]
async fn update_hides_a_field_taken_away_and_keeps_what_people_added_and_saved() {
    let (rig, kept) = research().await;
    use_in(&rig, &rig.token, "experiment", "research").await;
    let at = "/api/collections/research/experiment";
    let (status, added) = rig
        .call(
            Method::POST,
            &format!("{at}/fields"),
            Some(&rig.token),
            Some(json!({ "label": "Notes", "kind": "text" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{added}");
    let (status, view) = rig.post(&format!("{at}/views"), json!({ "name": "mine", "kind": "list" })).await;
    assert_eq!(status, StatusCode::OK, "{view}");

    // Version 2 takes `result` away, adds `cost`, and moves to the keeper's next version.
    let next = rig.loaded(&keeper(2)).await;
    assert_ne!(next, kept);
    let fields = json!({ "title": { "type": "text", "required": true }, "cost": { "type": "number" } });
    let (status, saved) = save(&rig, &rig.token, experiment(2, fields, Some(&next))).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let plan = rig.read("/api/types/experiment/plan?group=research").await;
    assert_eq!(plan["fields"], json!({ "added": ["cost"], "hidden": ["result"] }), "{plan}");
    assert_eq!((&plan["blueprint"]["from"], &plan["blueprint"]["to"]), (&json!(kept), &json!(next)));
    let (status, again) = update(&rig, &rig.token, "experiment", "research").await;
    assert_eq!(status, StatusCode::OK, "{again}");

    let now = table(&rig, "research", "experiment").await;
    let field =
        |name: &str| now["fields"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned();
    let result = field("result").expect("kept, hidden");
    assert_eq!((&result["hidden"], &result["required"]), (&json!(true), &json!(false)), "{result}");
    assert!(field("cost").is_some() && field("notes").is_some_and(|notes| notes["added"] == true), "{now}");
    assert!(now["views"].as_array().unwrap().iter().any(|one| one["name"] == "mine"), "{now}");
    assert_eq!(now["type_version"], 2);
    // A new row is made without what was taken away.
    let (status, row) = rig
        .call(
            Method::POST,
            &format!("{at}/records"),
            Some(&rig.token),
            Some(json!({ "fields": { "title": "Sugar" } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{row}");
    assert_eq!(process(&rig, "research", "experiment").await.unwrap()["blueprint"], next.as_str());
}

#[tokio::test]
async fn a_stop_between_the_tables_write_and_its_blueprint_is_mended_by_update() {
    let (rig, kept) = research().await;
    // As a stop leaves it: the table written as its type's, and nothing applied.
    let fields = first_fields();
    let spec = studio::collections::Spec::read(&fields, &Value::Null, None).unwrap().typed("experiment", 1);
    rig.node()
        .app
        .studio
        .collections
        .ensure("research", "experiment", spec, Some("type:experiment"), &kernel::Principal::system())
        .await
        .unwrap();
    assert!(process(&rig, "research", "experiment").await.is_none());
    let (status, mended) = update(&rig, &rig.token, "experiment", "research").await;
    assert_eq!(status, StatusCode::OK, "{mended}");
    assert_eq!(process(&rig, "research", "experiment").await.unwrap()["blueprint"], kept.as_str());
}

#[tokio::test]
async fn a_typed_table_is_always_written_by_hand() {
    let (rig, _) = research().await;
    use_in(&rig, &rig.token, "experiment", "research").await;
    let (status, refused) = rig
        .call(
            Method::PUT,
            "/api/collections/research/experiment/by-hand",
            Some(&rig.token),
            Some(json!({ "by_hand": false })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(
        said(&refused),
        "`experiment` is a table of the type `experiment`, whose rows people and its blueprint write; it is always \
         written by hand"
    );
}

#[tokio::test]
async fn a_type_keeps_its_version_for_one_meaning_and_what_is_kept_is_said_in_its_write() {
    let rig = Rig::new().await;
    let mark = rig.mark();
    let (status, saved) = save(&rig, &rig.token, experiment(1, first_fields(), None)).await;
    assert_eq!((status, &saved["changed"]), (StatusCode::OK, &json!(true)), "{saved}");
    let told = rig.event("type.saved", |event| event.seq > mark).await;
    assert_eq!((&told.data["name"], &told.data["version"]), (&json!("experiment"), &json!(1)));
    // The same again changes nothing; a change at the same version is refused, with the version it needs.
    let (status, same) = save(&rig, &rig.token, experiment(1, first_fields(), None)).await;
    assert_eq!((status, &same["changed"]), (StatusCode::OK, &json!(false)), "{same}");
    let changed = json!({ "title": { "type": "text" } });
    let (status, refused) = save(&rig, &rig.token, experiment(1, changed.clone(), None)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(
        said(&refused),
        "the type `experiment` is at version 1 already, and this changes it: a change of a type is a new version \
         (`version = 2`)"
    );
    assert_eq!(save(&rig, &rig.token, experiment(2, changed, None)).await.0, StatusCode::OK);
    // Its address names it, and opens its page; once it is taken away, nothing is there.
    let resolved = rig.read("/api/resources/type:experiment").await;
    assert_eq!((&resolved["type"], &resolved["open"]), (&json!("type"), &json!("/resource/type:experiment")));
    // Taken away, it is said, and its tables would stay.
    let mark = rig.mark();
    let (status, _) = rig.call(Method::DELETE, "/api/types/experiment", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    rig.event("type.removed", |event| event.seq > mark && event.data["name"] == "experiment").await;
    let (status, _) = rig.get("/api/types/experiment").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(rig.get("/api/resources/type:experiment").await.0, StatusCode::NOT_FOUND);
    // A member who writes records writes no type.
    let (clerk, _) = key(&rig, &["projects:read", "records:write"]).await;
    let (status, refused) = save(&rig, &clerk, experiment(1, first_fields(), None)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}

#[tokio::test]
async fn a_type_takes_no_name_the_factory_uses_whichever_source_says_it() {
    let rig = Rig::new().await;
    // A shipped thing, an outline key, a shipped behaviour's table, a script's, a model's home, and one Rust declares.
    for name in ["page", "insights", "stages", "flags", "board", "command-wall", "page-visuals"] {
        let mut one = experiment(1, first_fields(), None);
        one["name"] = json!(name);
        let (status, refused) = save(&rig, &rig.token, one).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{name}: {refused}");
        assert!(
            said(&refused).starts_with(&format!("`{name}` is a name the factory itself uses")),
            "{refused}"
        );
    }
}

#[tokio::test]
async fn save_as_type_writes_a_type_from_a_tables_declaration_and_another_group_uses_it() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Research", "set_up": false })).await;
    rig.send("/api/projects", json!({ "name": "Lab", "set_up": false })).await;
    let source = "blueprint: table-of-mine\nsteps:\n  t:\n    do: collection.ensure\n    with:\n      name: trials\n      \
                  fields: { title: { type: text, required: true }, stage: { type: choice, of: [planned, done] }, \
                  open: { type: button } }\n      views: { all: { kind: table } }\n";
    let ran = rig.send("/api/apply", json!({ "source": source, "project": "research", "wait": true })).await;
    assert_eq!(ran["finished"]["status"], "ok", "{ran}");
    let body = json!({ "from": { "group": "research", "table": "trials" }, "says": "A trial." });
    let (status, saved) = rig.call(Method::PUT, "/api/types/trial", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let one = &saved["type"];
    assert_eq!(
        (&one["version"], &one["fields"]["stage"]["of"]),
        (&json!(1), &json!(["planned", "done"])),
        "{one}"
    );
    assert!(one["actions"]["open"].is_object() && one["fields"]["open"].is_null(), "{one}");
    let (status, used) = use_in(&rig, &rig.token, "trial", "lab").await;
    assert_eq!(status, StatusCode::OK, "{used}");
    let made = table(&rig, "lab", "trial").await;
    let kinds: Vec<(String, String)> = made["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["name"].as_str().unwrap().to_string(), one["kind"].as_str().unwrap().to_string()))
        .collect();
    for (name, kind) in [("title", "text"), ("stage", "choice"), ("open", "button")] {
        assert!(kinds.contains(&(name.into(), kind.into())), "{name}: {kinds:?}");
    }
    // A type with no blueprint starts nothing.
    assert!(process(&rig, "lab", "trial").await.is_none());
}

#[tokio::test]
async fn the_types_go_into_a_copy_of_the_factory() {
    let shared = crate::snapshots::Shared::new();
    let prod = shared.factory("prod").await;
    save(&prod, &prod.token, experiment(1, first_fields(), None)).await;
    let to = shared.snapshot("first");
    crate::snapshots::taken(&prod, &to).await;
    let copy = shared.copy("staging", &to).await;
    assert_eq!(
        copy.read("/api/types/experiment").await["type"],
        prod.read("/api/types/experiment").await["type"]
    );
}
