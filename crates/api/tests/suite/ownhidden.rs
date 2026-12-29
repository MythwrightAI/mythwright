//! A project's own blueprints, asked by somebody who does not open it (decision 0012, card 1853): each request
//! that says a project in a query or a body answers as for a project nobody has, and changes nothing there; and
//! a version loaded for it is one nobody has, wherever a version is asked. Grace is given `yard` alone; `shop` has two
//! versions of its own under a name that ships, and one under a name of its own, whose texts say `Zanzibar`.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Person, asked, person, reads_none};
use crate::replaced::finds;

/// The name that ships that the shop has its own of.
pub(crate) const SHIPS: &str = "std/lane-round";
/// What is said as a blueprint is loaded, switched or taken away.
const CHANGED: &str = "blueprint.loaded,blueprint.current,blueprint.removed";

/// A text under `name` at `version` that ends at once, saying `word`.
pub(crate) fn text(name: &str, version: &str, word: &str) -> String {
    format!(
        "var meta = {{ name: \"{name}\", version: \"{version}\", ends: [\"on\"] }};\n\
         function next(view) {{ return {{ end: \"on\", said: {{ word: \"{word}\" }} }}; }}\n"
    )
}

fn path(name: &str, rest: &str) -> String {
    format!("/api/blueprints/{}{rest}", name.replace('/', "%2F"))
}

/// The factory with `shop` and `yard`, the shop's own loaded by its owner, and Grace, who opens `yard`.
pub(crate) async fn shop_and_yard() -> (Rig, Person) {
    let rig = Rig::new().await;
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    for name in ["Shop", "Yard"] {
        rig.send("/api/projects", json!({ "name": name, "workspace": home, "set_up": false })).await;
    }
    let grace = person(&rig, "Grace").await;
    for (path, body) in [
        (format!("/api/workspaces/{home}/members/{}", grace.actor), Some(json!({ "reach": "named" }))),
        (format!("/api/projects/yard/members/{}", grace.actor), None),
    ] {
        let (status, said) = rig.call(Method::PUT, &path, Some(&rig.token), body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
    }
    for (name, version) in [(SHIPS, "own-1"), (SHIPS, "own-2"), ("recipe", "soup-1")] {
        let source = text(name, version, "Zanzibar");
        rig.send("/api/blueprints", json!({ "source": source, "file": "own.js", "project": "shop" })).await;
    }
    (rig, grace)
}

/// Every request that is for a project, for `project`: how each is called, and what it asks.
fn of_project(project: &str) -> Vec<(Method, String, Option<Value>)> {
    let query = format!("?project={project}");
    let mut all = vec![(Method::GET, format!("/api/blueprints{query}"), None)];
    for (name, version) in [(SHIPS, "own-1"), ("recipe", "soup-1")] {
        let load =
            |source: &str, file: &str| Some(json!({ "source": source, "file": file, "project": project }));
        let good = text(name, "hers-1", "hers");
        all.extend([
            (Method::GET, path(name, &query), None),
            (Method::GET, path(name, &format!("/source{query}")), None),
            (Method::POST, path(name, "/try"), Some(json!({ "project": project, "view": {} }))),
            (Method::POST, path(name, "/try"), Some(json!({ "project": project, "view": "no view" }))),
            (
                Method::POST,
                path(name, "/try"),
                Some(json!({ "project": project, "version": version, "view": {} })),
            ),
            (Method::POST, "/api/blueprints".into(), load(&good, "own.js")),
            // One that would not compile, and one that does not say what it is written as.
            (Method::POST, "/api/blueprints".into(), load("function next(", "own.js")),
            (Method::POST, "/api/blueprints".into(), load(&good, "own.py")),
            (Method::PUT, path(name, "/current"), Some(json!({ "project": project, "version": version }))),
            (Method::DELETE, path(name, &query), None),
        ]);
    }
    all
}

#[tokio::test]
async fn a_blueprint_asked_of_a_project_somebody_does_not_open_answers_as_of_one_nobody_has_and_changes_nothing()
 {
    let (rig, grace) = shop_and_yard().await;
    let before = rig.count_of(CHANGED).await;
    let mut answered = Vec::new();
    for project in ["nowhere", "shop"] {
        let said = format!("there is no project `{project}`");
        let missing = json!({ "error": { "kind": "not_found", "message": said } });
        for (method, path, body) in of_project(project) {
            let (status, answer) = rig.call(method.clone(), &path, Some(&grace.token), body).await;
            if (status, &answer) != (StatusCode::NOT_FOUND, &missing) {
                answered.push(format!("{method} {path}: {status} {answer}"));
            }
        }
    }
    // Together, so that one run says every one that answers otherwise.
    assert!(answered.is_empty(), "answered otherwise than of a project nobody has:\n{}", answered.join("\n"));
    assert_eq!(rig.count_of(CHANGED).await, before, "a blueprint was loaded, switched or taken away");
    assert_eq!(finds(&rig, "shop", SHIPS).await, ("own-2".into(), "project".into()));
    assert_eq!(finds(&rig, "shop", "recipe").await, ("soup-1".into(), "project".into()));
}

/// Asks for `version` of `name` by every way there is to one, as Grace: what each answered, with the version and the
/// name written the same whichever they were.
async fn of_version(rig: &Rig, grace: &Person, name: &str, version: &str) -> Vec<(StatusCode, String)> {
    let mut all = Vec::new();
    for (method, path, body) in [
        (Method::GET, path(name, ""), None),
        (Method::GET, path(name, "/source"), None),
        (Method::POST, path(name, "/try"), Some(json!({ "version": version, "view": {} }))),
        (
            Method::POST,
            path(name, "/try"),
            Some(json!({ "version": version, "view": {}, "project": "yard" })),
        ),
        (Method::PUT, path(name, "/current"), Some(json!({ "version": version }))),
        (Method::PUT, path(name, "/current"), Some(json!({ "version": version, "project": "yard" }))),
    ] {
        let (status, said) = asked(rig, &grace.token, method, &path, body).await;
        all.push((status, said.replace(version, "<version>").replace(name, "<name>")));
    }
    all
}

#[tokio::test]
async fn a_version_loaded_for_a_project_somebody_does_not_open_is_one_nobody_has_wherever_it_is_asked() {
    let (rig, grace) = shop_and_yard().await;
    let words = ["shop", "Zanzibar", "own-1", "own-2", "soup-1"];
    let before = rig.count_of(CHANGED).await;
    let listed = asked(&rig, &grace.token, Method::GET, "/api/blueprints", None).await;
    assert_eq!(listed.0, StatusCode::OK);
    reads_none("in the factory's list", &listed.1, &words);
    // Under a name of the shop's own, and one that nobody has.
    let hidden = of_version(&rig, &grace, "recipe", "soup-1").await;
    assert_eq!(hidden, of_version(&rig, &grace, "nobodys", "soup-9").await);
    // Under the name that ships: before she has any of her own there, and with one.
    for hers in [None, Some("hers-1")] {
        if let Some(version) = hers {
            let source = text(SHIPS, version, "hers");
            let body = json!({ "source": source, "file": "own.js", "project": "yard" });
            let (status, loaded) =
                rig.call(Method::POST, "/api/blueprints", Some(&grace.token), Some(body)).await;
            assert_eq!((status, &loaded["new"]), (StatusCode::OK, &json!(true)), "{loaded}");
        }
        let hidden = of_version(&rig, &grace, SHIPS, "own-1").await;
        assert_eq!(hidden, of_version(&rig, &grace, SHIPS, "own-9").await, "with {hers:?}");
        for (at, (status, said)) in hidden.iter().enumerate() {
            reads_none(&format!("by way {at}, with {hers:?}"), said, &words);
            // The first two show the name that ships; every way that says the version finds none.
            assert_eq!(*status, if at < 2 { StatusCode::OK } else { StatusCode::NOT_FOUND }, "{at}: {said}");
        }
    }
    // Her own is counted as the only one there is.
    let own = asked(&rig, &grace.token, Method::GET, "/api/blueprints?project=yard", None).await;
    let own: Value = serde_json::from_str(&own.1).unwrap();
    assert_eq!(
        (&own["own"][0]["current"], &own["own"][0]["versions"]),
        (&json!("hers-1"), &json!(1)),
        "{own}"
    );
    assert_eq!(rig.count_of(CHANGED).await, before + 2, "loaded, and current: hers alone");
    assert_eq!(finds(&rig, "shop", SHIPS).await, ("own-2".into(), "project".into()));

    // Ada, who opens everything, is shown them all, each with the project whose own it is.
    let all = rig.read(&path(SHIPS, "")).await;
    let all: Vec<(&str, &Value)> = all["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["version"].as_str().unwrap(), &one["projects"]))
        .collect();
    let (none, shop, yard) = (json!([]), json!(["shop"]), json!(["yard"]));
    assert_eq!(all[..3], [("own-1", &none), ("own-2", &shop), ("hers-1", &yard)]);
    let tried = rig.send(&path(SHIPS, "/try"), json!({ "version": "own-1", "view": {} })).await;
    assert_eq!(tried["answer"]["said"]["word"], "Zanzibar", "{tried}");
}

#[tokio::test]
async fn a_member_loads_reads_asks_switches_and_takes_away_a_blueprint_of_a_project_they_open() {
    let (rig, grace) = shop_and_yard().await;
    let call = |method: Method, path: String, body: Option<Value>| {
        let (rig, token) = (&rig, &grace.token);
        async move {
            let (status, said) = rig.call(method.clone(), &path, Some(token), body).await;
            assert_eq!(status, StatusCode::OK, "{method} {path}: {said}");
            said
        }
    };
    // The first is the text the shop has already, word for word: one version, hers as much as the shop's.
    for (version, word) in [("own-1", "Zanzibar"), ("hers-2", "second")] {
        let body = json!({ "source": text(SHIPS, version, word), "file": "own.js", "project": "yard" });
        let loaded = call(Method::POST, "/api/blueprints".into(), Some(body)).await;
        let what = (&loaded["project"], &loaded["version"], &loaded["new"]);
        assert_eq!(what, (&json!("yard"), &json!(version), &json!(true)), "{loaded}");
    }
    let own = call(Method::GET, "/api/blueprints?project=yard".into(), None).await;
    assert_eq!(
        (&own["own"][0]["current"], &own["own"][0]["versions"]),
        (&json!("hers-2"), &json!(2)),
        "{own}"
    );
    // Switched back to the first, which her project ran and the shop loaded first.
    let switched = json!({ "version": "own-1", "project": "yard" });
    call(Method::PUT, path(SHIPS, "/current"), Some(switched)).await;
    let shown = call(Method::GET, path(SHIPS, "?project=yard"), None).await;
    assert_eq!(shown["finds"], json!({ "version": "own-1", "from": "project" }), "{shown}");
    assert_eq!(shown["versions"][0]["projects"], json!(["yard"]), "{shown}");
    reads_none("of her own", &shown.to_string(), &["shop", "own-2"]);
    let source = call(Method::GET, path(SHIPS, "/source?project=yard"), None).await;
    assert_eq!(source["source"], text(SHIPS, "own-1", "Zanzibar"));
    let tried = json!({ "project": "yard", "view": {} });
    let tried = call(Method::POST, path(SHIPS, "/try"), Some(tried)).await;
    assert_eq!(tried["version"], "own-1", "{tried}");
    let removed = call(Method::DELETE, path(SHIPS, "?project=yard"), None).await;
    assert_eq!(
        (&removed["was"], &removed["finds"]["from"]),
        (&json!("own-1"), &json!("program")),
        "{removed}"
    );
    assert_eq!(finds(&rig, "shop", SHIPS).await, ("own-2".into(), "project".into()));
}
