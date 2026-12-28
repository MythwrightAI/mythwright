//! A project's own blueprints, begun by somebody who does not open it (decision 0012, card 1865): a version loaded for
//! the shop alone is one nobody has at every door where a name with its version begins something or is written down to
//! be begun, in the same words, and nothing is begun. What was written or runs already goes on. The setup is
//! `ownhidden`'s: Grace opens `yard` alone, and `shop` has `recipe@soup-1`, whose text says `Zanzibar`.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::filled::BUILDS;
use crate::kept::{Person, asked, reads_none};
use crate::ownhidden::{SHIPS, shop_and_yard, text};

/// What no answer to Grace says of the shop's.
const WORDS: &[&str] = &["shop", "Zanzibar", "soup-1", "own-1", "own-2"];

/// A door: how it is called, and what it asks.
type Door = (Method, String, Value);

/// Every door that takes a name, for `named`, a name with its version.
fn doors(named: &str) -> Vec<Door> {
    let post = |path: &str, body: Value| (Method::POST, path.to_string(), body);
    let add = |table: &str, fields: Value| {
        post(&format!("/api/collections/yard/{table}/records"), json!({ "fields": fields }))
    };
    let (name, version) = named.rsplit_once('@').unwrap();
    let ways = |way: Value| json!({ "name": "tried", "project": "yard", "of": "std/review", "ways": [way] });
    let shaped = format!("{BUILDS}\n[shape]\nblueprint = \"{named}\"\n");
    let board =
        format!("kind = \"board\"\nname = \"yard\"\n\n[[stages]]\ntitle = \"x\"\nmerges = \"{named}\"\n");
    vec![
        // Begun at once.
        post("/api/apply", json!({ "blueprint": named, "project": "yard", "wait": true })),
        post("/api/apply", json!({ "blueprint": named })),
        post("/api/begin/interview.start", json!({ "project": "yard", "blueprint": named })),
        post("/api/projects/yard/starts", json!({ "names": [{ "name": "extra", "blueprint": named }] })),
        // Begun once something else is.
        post(
            "/api/comparisons",
            json!({ "name": "tried", "project": "yard", "of": named, "ways": [{ "name": "a" }] }),
        ),
        post("/api/comparisons", ways(json!({ "name": "a", "blueprint": named }))),
        post("/api/comparisons", ways(json!({ "name": "a", "blueprint": name, "version": version }))),
        post(
            "/api/projects/yard/flags/fast/compare",
            json!({ "environment": "dev", "blueprint": named, "per": "order", "param": "flag" }),
        ),
        (Method::PUT, "/api/projects/yard/environments/dev/deploy".into(), json!({ "blueprint": named })),
        post(
            "/api/agents",
            json!({ "name": "helper", "project": "yard", "params": { "activates": [named] } }),
        ),
        // Written in a row, which is begun when its time comes.
        add("triggers", json!({ "pipeline": named, "on": "hand" })),
        add("stages", json!({ "title": "x", "merges": named })),
        add("stages", json!({ "title": "x", "review": named })),
        add("segments", json!({ "title": "x", "does": named })),
        add("segments", json!({ "title": "x", "ready": named })),
        (Method::PUT, "/api/fills/yard".into(), json!({ "contract": shaped })),
        post("/api/projects/yard/settings/board/apply", json!({ "text": board, "over": true })),
    ]
}

/// The yard with what the doors ask of it: its environments and a flag, what runs its pipelines, and the two tables
/// a fleet's work goes by, as plain as they can be. Grace may change an environment, which takes `shell`.
async fn yard() -> (Rig, Person) {
    let (rig, grace) = shop_and_yard().await;
    rig.board("yard").await;
    let given = rig.send("/api/projects/yard/starts", json!({ "names": ["environments", "flags"] })).await;
    assert!(given["left"].is_null(), "{given}");
    let flag = json!({ "fields": { "name": "fast", "kind": "percentage" } });
    rig.send("/api/collections/yard/flags/records", flag).await;
    let set = json!({ "value": "30%" });
    let (status, said) =
        rig.call(Method::PUT, "/api/projects/yard/flags/fast/dev", Some(&rig.token), Some(set)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let pipelines = json!({ "blueprint": "std/pipeline", "project": "yard", "params": { "project": "yard" }, "wait": true });
    rig.send("/api/apply", pipelines).await;
    let tables = "blueprint: tables-of-mine\nsteps:\n  \
        stages:\n    do: collection.ensure\n    with: { name: stages, fields: { title: { type: text }, \
        merges: { type: text }, review: { type: text } } }\n  \
        segments:\n    do: collection.ensure\n    with: { name: segments, fields: { title: { type: text }, \
        does: { type: text }, ready: { type: text } } }\n";
    let made = rig.send("/api/apply", json!({ "source": tables, "project": "yard", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let id = grace.actor.trim_start_matches("user:");
    let (status, said) =
        rig.call(Method::PUT, &format!("/api/accounts/{id}/given/shell"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    (rig, grace)
}

/// What each door answers Grace of `version` of `name`, with the version written the same whichever it was.
async fn answers(rig: &Rig, grace: &Person, name: &str, version: &str) -> Vec<(String, StatusCode, String)> {
    let mut all = Vec::new();
    for (method, path, body) in doors(&format!("{name}@{version}")) {
        let door = format!("{method} {path} {body}").replace(version, "<version>");
        let (status, said) = asked(rig, &grace.token, method, &path, Some(body)).await;
        all.push((door, status, said.replace(version, "<version>")));
    }
    all
}

/// Every instance there is, by its blueprint, as Ada is shown them.
async fn begun(rig: &Rig) -> Vec<String> {
    let all = rig.read("/api/processes?limit=1000").await;
    let named = |one: &Value| one["blueprint"].as_str().unwrap_or_default().to_string();
    all["instances"].as_array().unwrap().iter().map(named).collect()
}

/// The rows of `table` in the yard, as Ada is shown them.
async fn rows(rig: &Rig, table: &str) -> Value {
    rig.read(&format!("/api/collections/yard/{table}/records")).await["records"].clone()
}

#[tokio::test]
async fn a_version_of_a_project_somebody_does_not_open_is_begun_by_no_door_and_answered_as_one_nobody_has() {
    let (rig, grace) = yard().await;
    let mut wrong = Vec::new();
    // A name only the shop has, and one that ships which it has versions of.
    for (name, theirs, nobodys) in [("recipe", "soup-1", "soup-9"), (SHIPS, "own-1", "own-9")] {
        let hidden = answers(&rig, &grace, name, theirs).await;
        let none = answers(&rig, &grace, name, nobodys).await;
        for ((door, status, said), (_, other, nobody)) in hidden.into_iter().zip(none) {
            if (status, &said) != (other, &nobody) {
                wrong.push(format!("{door}:\n  hidden: {status} {said}\n  nobody's: {other} {nobody}"));
            }
            if let Some(word) = WORDS.iter().find(|word| said.contains(*word)) {
                wrong.push(format!("{door}: says `{word}`: {said}"));
            }
            // Setting up answers what was left out, and every other door refuses.
            if status.is_success() && !door.contains("/starts") {
                wrong.push(format!("{door}: was taken: {said}"));
            }
        }
    }
    // Together, so that one run says every door that answers otherwise.
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let begun = begun(&rig).await;
    let theirs = |one: &&String| one.starts_with("recipe") || one.contains("@own-");
    assert_eq!(begun.iter().find(theirs), None, "{begun:?}");
    for table in ["triggers", "stages", "segments"] {
        assert_eq!(rows(&rig, table).await, json!([]), "nothing was written in `{table}`");
    }
    let compared = rig.read("/api/comparisons").await;
    assert_eq!(compared["comparisons"], json!([]), "nothing is compared");
}

#[tokio::test]
async fn a_version_nobody_has_of_a_name_another_project_keeps_is_refused_naming_none_of_that_projects() {
    let (rig, grace) = yard().await;
    for (name, version) in [("recipe", "9"), (SHIPS, "own-9")] {
        for (door, _, said) in answers(&rig, &grace, name, version).await {
            reads_none(&format!("by {door}"), &said, WORDS);
        }
    }
}

#[tokio::test]
async fn ones_own_version_one_that_ships_and_one_the_factory_keeps_are_begun_by_their_exact_names() {
    let (rig, grace) = yard().await;
    // Hers, loaded for the yard, and the factory's, loaded for everybody.
    let hers = json!({ "source": text("salad", "hers-1", "hers"), "file": "own.js", "project": "yard" });
    let (status, said) = rig.call(Method::POST, "/api/blueprints", Some(&grace.token), Some(hers)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    rig.send("/api/blueprints", json!({ "source": text("bread", "all-1", "bread"), "file": "own.js" })).await;
    for (blueprint, word) in [("salad@hers-1", "hers"), ("bread@all-1", "bread")] {
        let body = json!({ "blueprint": blueprint, "project": "yard", "wait": true });
        let (status, applied) = rig.call(Method::POST, "/api/apply", Some(&grace.token), Some(body)).await;
        assert_eq!((status, &applied["finished"]["status"]), (StatusCode::OK, &json!("ok")), "{applied}");
        assert_eq!(applied["finished"]["outputs"]["word"], word, "{applied}");
        // And written in a row of hers.
        for (table, cell) in [("triggers", "pipeline"), ("stages", "merges"), ("segments", "does")] {
            let mut fields = json!({ "title": blueprint, cell: blueprint });
            if table == "triggers" {
                fields["on"] = json!("hand");
            }
            let path = format!("/api/collections/yard/{table}/records");
            let body = json!({ "fields": fields });
            let (status, added) = rig.call(Method::POST, &path, Some(&grace.token), Some(body)).await;
            assert_eq!((status, &added["data"][cell]), (StatusCode::OK, &json!(blueprint)), "{added}");
        }
    }
    let ships = rig.read("/api/blueprints/std%2Freview").await;
    let ships = ships["versions"].as_array().unwrap().iter().find(|one| one["shipped"] == true).unwrap();
    let ships = format!("std/review@{}", ships["version"].as_str().unwrap());
    let ways = json!({ "name": "ships", "project": "yard", "of": ships, "ways": [{ "name": "a", "blueprint": ships }] });
    let (status, started) = rig.call(Method::POST, "/api/comparisons", Some(&grace.token), Some(ways)).await;
    assert_eq!((status, &started["of"]), (StatusCode::OK, &json!(ships)), "{started}");

    // Ada opens every project, and begins the shop's there and elsewhere.
    for project in ["shop", "yard"] {
        let body = json!({ "blueprint": "recipe@soup-1", "project": project, "wait": true });
        let applied = rig.send("/api/apply", body).await;
        assert_eq!(applied["finished"]["outputs"]["word"], "Zanzibar", "{applied}");
    }
}

#[tokio::test]
async fn a_row_that_names_a_version_already_keeps_it_as_somebody_outside_changes_the_rest_of_it() {
    let (rig, grace) = yard().await;
    // Written by Ada, who opens the shop.
    let fields = json!({ "title": "Soup", "pipeline": "recipe@soup-1", "on": "hand" });
    let row = rig.send("/api/collections/yard/triggers/records", json!({ "fields": fields })).await;
    let path = format!("/api/records/{}", row["id"].as_str().unwrap());
    let change =
        |fields: Value| rig.call(Method::PATCH, &path, Some(&grace.token), Some(json!({ "fields": fields })));
    let (status, said) = change(json!({ "title": "Lunch" })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let (status, said) = change(json!({ "title": "Dinner", "pipeline": "recipe@soup-1" })).await;
    assert_eq!(status, StatusCode::OK, "said again as it stands: {said}");
    assert_eq!(rig.read(&path).await["data"]["pipeline"], "recipe@soup-1");
    // And it runs, asked for by hand.
    let mark = rig.mark();
    rig.send("/api/emit/pipeline.asked", json!({ "project": "yard", "pipeline": "recipe@soup-1" })).await;
    rig.event("instance.started", |event| {
        event.seq > mark && event.data["blueprint"].as_str() == Some("recipe@soup-1")
    })
    .await;
}

#[tokio::test]
async fn a_type_or_a_setup_that_names_a_hidden_version_begins_nothing_and_shows_nothing_of_it() {
    let (rig, grace) = yard().await;
    // One that takes something, which a setup's settings would show.
    let takes = "var meta = { name: \"broth\", version: \"soup-1\", ends: [\"on\"], takes: [{ name: \"zest\", \
                 kind: \"text\", default: \"\", sentence: \"Zanzibar.\" }] };\n\
                 function next(view) { return { end: \"on\" }; }\n";
    rig.send("/api/blueprints", json!({ "source": takes, "file": "own.js", "project": "shop" })).await;
    let mut said = Vec::new();
    for (version, pot) in [("soup-1", "deep"), ("soup-9", "flat")] {
        let named = format!("broth@{version}");
        let written = |said: String| said.replace(version, "<version>").replace(pot, "<type>");
        // Kept by Ada for everybody, and used by Grace in her own project.
        let fields = json!({ "title": { "type": "text" } });
        let one = json!({ "name": pot, "version": 1, "blueprint": named, "fields": fields });
        let path = format!("/api/types/{pot}");
        let (status, kept) = rig.call(Method::PUT, &path, Some(&rig.token), Some(one)).await;
        assert_eq!(status, StatusCode::OK, "{kept}");
        let (path, used) = (format!("{path}/use"), json!({ "group": "yard" }));
        let (status, used) = asked(&rig, &grace.token, Method::POST, &path, Some(used)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{used}");
        // A setup Grace keeps herself, whose settings she then reads.
        let rows = json!({ "rows": [{ "name": "extra", "blueprint": named }] });
        let (status, kept) = rig.call(Method::PUT, "/api/setups/hers", Some(&grace.token), Some(rows)).await;
        assert_eq!(status, StatusCode::OK, "{kept}");
        let (status, shown) = asked(&rig, &grace.token, Method::GET, "/api/starts?setup=hers", None).await;
        assert_eq!(status, StatusCode::OK, "{shown}");
        reads_none("of a setup's settings", &written(shown.clone()), &["zest", "Zanzibar", "shop"]);
        said.push((written(used), written(shown)));
    }
    assert_eq!(said[0], said[1], "one is answered otherwise than one nobody has");
    // Ada, who opens the shop, is shown what it takes.
    let rows = json!({ "rows": [{ "name": "extra", "blueprint": "broth@soup-1" }] });
    rig.call(Method::PUT, "/api/setups/hers", Some(&rig.token), Some(rows)).await;
    let shown = rig.read("/api/starts?setup=hers").await;
    assert_eq!(shown["starts"][0]["params"][0]["name"], "zest", "{shown}");
}

/// A blueprint that stands, and says so each time it is stirred.
const STEW: &str = r#"var meta = {
  name: "stew",
  version: "soup-1",
  hears: [{ name: "stirred", on: "test.stirred", where: { project: "shop" } }],
  ends: ["on"],
};

function next(view) {
  if ((view.by || "main") === "main") return { end: "on" };
  var said = (view.done || []).filter(function (one) { return one.key === "said"; })[0];
  if (said && said.status !== "in hand") return { end: "on" };
  return { do: [{ key: "said", do: "emit", with: { topic: "test.tasted", version: "soup-1" } }] };
}
"#;

#[tokio::test]
async fn an_instance_of_a_projects_own_version_goes_on_after_a_restart() {
    let (mut rig, _) = shop_and_yard().await;
    rig.send("/api/blueprints", json!({ "source": STEW, "file": "own.js", "project": "shop" })).await;
    let applied = rig
        .send(
            "/api/apply",
            json!({ "blueprint": "stew@soup-1", "project": "shop", "key": "stew", "wait": true }),
        )
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let path = format!("/api/processes/{}", applied["instance"].as_str().unwrap());
    rig.restart().await;
    let stands = rig.read(&path).await;
    assert_eq!(stands["instance"]["blueprint"], "stew@soup-1", "{stands}");
    let mark = rig.mark();
    let journal = rig.node().app.studio.collections.journal_of("shop");
    let stirred = json!({ "project": "shop" });
    journal.emit("test.stirred", kernel::Source::default(), stirred).await.unwrap();
    let tasted = rig.event("test.tasted", |event| event.seq > mark).await;
    assert_eq!(tasted.data["version"], "soup-1");
    // Applied again as it is, it is the same.
    let again = rig.send(&format!("{path}/apply"), json!({ "force": true, "wait": true })).await;
    assert_eq!((&again["created"], &again["finished"]["status"]), (&json!(false), &json!("ok")), "{again}");
}
