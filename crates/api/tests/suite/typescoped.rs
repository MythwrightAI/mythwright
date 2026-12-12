//! A type carries its permissions (card 907, K1; `docs/design/kinds.md` §3): what changing and reading a table's
//! records take come with the type, so a private table saved as a type is used private, and the door's one check
//! (`Collections::ensure`) refuses whoever does not hold a scope a type names or drops, as it is used or updated.
//! What its records steer a type keeps only with a blueprint. A table kept from whoever asks is not planned or
//! updated for them, in words that say nothing of it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A blueprint that stays, as what keeps a type's table.
const KEEPER: &str = "blueprint: keeper\nsteps:\n  one: { do: noop }\non:\n  poke:\n    event: keeper.poke\n    \
                      steps:\n      one: { do: noop }\n";

fn said(refused: &Value) -> String {
    refused["error"]["message"].as_str().unwrap_or_default().to_string()
}

async fn key(rig: &Rig, scopes: &[&str]) -> String {
    let made = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": scopes })).await;
    made["token"].as_str().unwrap().to_string()
}

async fn put(rig: &Rig, token: &str, name: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::PUT, &format!("/api/types/{name}"), Some(token), Some(body)).await
}

async fn door(rig: &Rig, token: &str, name: &str, doing: &str, group: &str) -> (StatusCode, Value) {
    rig.call(
        Method::POST,
        &format!("/api/types/{name}/{doing}"),
        Some(token),
        Some(json!({ "group": group })),
    )
    .await
}

async fn plan(rig: &Rig, token: &str, name: &str, group: &str) -> (StatusCode, Value) {
    rig.call(Method::GET, &format!("/api/types/{name}/plan?group={group}"), Some(token), None).await
}

/// A group's table as the owner is handed it.
async fn table(rig: &Rig, group: &str, name: &str) -> Value {
    let tables = rig.read(&format!("/api/collections?project={group}")).await;
    let found = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned();
    found.unwrap_or_else(|| panic!("{group} has no {name}: {tables}"))
}

/// A factory with the groups `research`, `lab` and `studio`.
async fn groups() -> Rig {
    let rig = Rig::new().await;
    for name in ["Research", "Lab", "Studio"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    rig
}

/// Declares tables in `group` by a blueprint of the owner's, each line of `with` one table's arguments.
async fn declared(rig: &Rig, group: &str, tables: &[&str]) {
    let steps: String = tables
        .iter()
        .enumerate()
        .map(|(nth, with)| format!("  t{nth}:\n    do: collection.ensure\n    with: {with}\n"))
        .collect();
    let source = format!("blueprint: tables-of-mine\nsteps:\n{steps}");
    let ran = rig.send("/api/apply", json!({ "source": source, "project": group, "wait": true })).await;
    assert_eq!(ran["finished"]["status"], "ok", "{ran}");
}

/// The type `account` at `version`, private to `admin` where `private` says.
fn account(version: i64, private: bool) -> Value {
    let mut one = json!({ "name": "account", "version": version, "fields": { "title": { "type": "text" } } });
    if private {
        one["reads"] = json!("admin");
    }
    one
}

#[tokio::test]
async fn a_private_table_saved_as_a_type_is_used_private_and_kept_from_whoever_may_not_read_it() {
    let rig = groups().await;
    declared(
        &rig,
        "research",
        &["{ name: ledger, reads: admin, takes: board:write, fields: { title: { type: text } } }"],
    )
    .await;
    let body = json!({ "from": { "group": "research", "table": "ledger" }, "says": "Money in and out." });
    let (status, saved) = put(&rig, &rig.token, "account", body).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!((&saved["type"]["reads"], &saved["type"]["takes"]), (&json!("admin"), &json!("board:write")));
    let (status, used) = door(&rig, &rig.token, "account", "use", "lab").await;
    assert_eq!(status, StatusCode::OK, "{used}");
    let made = table(&rig, "lab", "account").await;
    assert_eq!((&made["reads"], &made["takes"]), (&json!("admin"), &json!("board:write")), "{made}");

    // Whoever may not read it: not listed, not planned, not updated, in the words said of a group that has none.
    let clerk =
        key(&rig, &["projects:read", "projects:write", "records:read", "records:write", "board:write"]).await;
    let listed = rig.call(Method::GET, "/api/collections?project=lab", Some(&clerk), None).await.1;
    assert!(!listed.to_string().contains("\"account\""), "{listed}");
    let (status, refused) = plan(&rig, &clerk, "account", "lab").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    let (status, hidden) = door(&rig, &clerk, "account", "update", "lab").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{hidden}");
    let (_, none) = door(&rig, &clerk, "account", "update", "research").await;
    assert_eq!(
        said(&hidden),
        said(&none).replace("`research`", "`lab`"),
        "a kept table said apart from none"
    );
    assert_eq!(said(&refused), said(&hidden));
    assert!(!said(&hidden).contains("admin") && !said(&hidden).contains("private"), "{hidden}");

    // Nor used anew by them: its scope is held at the door's one check.
    let (status, refused) = door(&rig, &clerk, "account", "use", "studio").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let studio = rig.read("/api/collections?project=studio").await;
    assert!(!studio.to_string().contains("\"account\""), "nothing was written: {studio}");
}

#[tokio::test]
async fn a_type_that_takes_a_scope_is_refused_to_whoever_does_not_hold_it_and_writes_nothing() {
    let rig = groups().await;
    let one = json!({ "name": "payment", "version": 1, "takes": "board:write", "fields": { "title": { "type": "text" } } });
    let (status, saved) = put(&rig, &rig.token, "payment", one).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let clerk = key(&rig, &["projects:read", "projects:write", "records:read", "records:write"]).await;
    let (status, refused) = door(&rig, &clerk, "payment", "use", "lab").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("board:write"), "{refused}");
    let lab = rig.read("/api/collections?project=lab").await;
    assert!(!lab.to_string().contains("\"payment\""), "nothing was written: {lab}");
    let (status, used) = door(&rig, &rig.token, "payment", "use", "lab").await;
    assert_eq!(status, StatusCode::OK, "{used}");
    assert_eq!(table(&rig, "lab", "payment").await["takes"], "board:write");
}

#[tokio::test]
async fn an_update_that_adds_a_scope_or_drops_one_is_refused_to_whoever_does_not_hold_it_and_the_plan_says_both()
 {
    let rig = groups().await;
    let clerk = key(&rig, &["projects:read", "projects:write", "records:read", "records:write"]).await;

    // Adding: version 2 is kept private, and the clerk, who may update version 1's open table, may not do that.
    put(&rig, &rig.token, "account", account(1, false)).await;
    assert_eq!(door(&rig, &clerk, "account", "use", "research").await.0, StatusCode::OK);
    put(&rig, &rig.token, "account", account(2, true)).await;
    let (_, planned) = plan(&rig, &clerk, "account", "research").await;
    assert_eq!(planned["permissions"]["reads"], json!({ "from": null, "to": "admin" }), "{planned}");
    let (status, refused) = door(&rig, &clerk, "account", "update", "research").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert_eq!(table(&rig, "research", "account").await["type_version"], 1, "the table was left as it was");

    // Dropping: the owner's private table of version 2, and a version 3 that would open it.
    assert_eq!(door(&rig, &rig.token, "account", "update", "research").await.0, StatusCode::OK);
    assert_eq!(table(&rig, "research", "account").await["reads"], "admin");
    put(&rig, &rig.token, "account", account(3, false)).await;
    let (status, refused) = door(&rig, &clerk, "account", "update", "research").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert_eq!(table(&rig, "research", "account").await["type_version"], 2, "the table was left as it was");
    // Whoever holds the scope is told, before anything is written, that it goes open.
    let (_, planned) = plan(&rig, &rig.token, "account", "research").await;
    assert_eq!(planned["permissions"]["reads"], json!({ "from": "admin", "to": null }), "{planned}");
    assert_eq!(door(&rig, &rig.token, "account", "update", "research").await.0, StatusCode::OK);
    assert!(table(&rig, "research", "account").await["reads"].is_null());
}

#[tokio::test]
async fn what_a_tables_records_steer_is_kept_by_a_type_with_a_blueprint_and_dropped_with_a_word_by_one_without()
 {
    let rig = groups().await;
    let keeper = rig.loaded(KEEPER).await;
    declared(
        &rig,
        "research",
        &[
            "{ name: levels, fields: { title: { type: text } } }",
            "{ name: rules, steers: levels, fields: { title: { type: text } } }",
        ],
    )
    .await;
    declared(&rig, "lab", &["{ name: levels, fields: { title: { type: text } } }"]).await;

    // Saved with no blueprint: no `steers`, and the answer says so.
    let body = json!({ "from": { "group": "research", "table": "rules" } });
    let (status, saved) = put(&rig, &rig.token, "rule", body).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert!(saved["type"]["steers"].is_null(), "{saved}");
    let notices = saved["notices"].to_string();
    assert!(notices.contains("steer `levels`") || notices.contains("steer those of `levels`"), "{saved}");

    // A type file that says it with no blueprint is refused, not trimmed.
    let mut wrong = json!({ "name": "rule", "version": 2, "steers": "levels", "fields": { "title": { "type": "text" } } });
    let (status, refused) = put(&rig, &rig.token, "rule", wrong.clone()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("has no blueprint"), "{refused}");

    // With a blueprint it is kept, used, and kept again as its own table is saved.
    wrong["blueprint"] = json!(keeper);
    wrong["name"] = json!("guide");
    wrong["version"] = json!(1);
    let (status, saved) = put(&rig, &rig.token, "guide", wrong).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(door(&rig, &rig.token, "guide", "use", "lab").await.0, StatusCode::OK);
    assert_eq!(table(&rig, "lab", "guide").await["steers"], "levels");
    let body = json!({ "from": { "group": "lab", "table": "guide" } });
    let (_, again) = put(&rig, &rig.token, "guide", body).await;
    assert_eq!(
        (&again["type"]["version"], &again["type"]["steers"]),
        (&json!(2), &json!("levels")),
        "{again}"
    );
    assert_eq!(again["notices"], json!([]));

    // A version that stops it steering: the plan says that takes `admin` before anything is written.
    let mut third = again["type"].clone();
    third["version"] = json!(3);
    third.as_object_mut().unwrap().remove("steers");
    put(&rig, &rig.token, "guide", third).await;
    let (_, planned) = plan(&rig, &rig.token, "guide", "lab").await;
    assert_eq!(
        planned["permissions"]["steers"],
        json!({ "from": "levels", "to": null, "takes_admin": true }),
        "{planned}"
    );
    let clerk =
        key(&rig, &["projects:read", "projects:write", "records:read", "records:write", "blueprints:run"])
            .await;
    let (status, refused) = door(&rig, &clerk, "guide", "update", "lab").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("takes `admin`"), "{refused}");
}
