//! The search made of parts, over the API: a blueprint putting things of
//! its own in, finding and taking them out; filters typed in the query;
//! a word typed wrong tried as the nearest and said so; and the settings,
//! read by whoever may search and changed by whoever manages the factory.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A blueprint that keeps recipes in the search: puts two in, finds one
/// by its words and a field, takes it out and finds again.
const RECIPES: &str = r#"
var meta = {
  name: "recipes",
  description: "Keeps a kitchen's recipes where the search finds them.",
  does: ["search.put", "search.find", "search.drop"],
  holds: ["projects:write", "projects:read", "search"],
  ends: ["done"],
};
function step(view, key) {
  var found = (view.done || []).filter(function (one) { return one.key === key; })[0];
  return found && found.status !== "in hand" ? found : null;
}
function next(view) {
  var put = [
    { key: "laksa", do: "search.put", with: { kind: "recipe", id: "laksa", title: "Laksa",
      body: "A curry noodle soup with coconut milk.", fields: { cuisine: "malaysian" }, labels: ["Soup"] } },
    { key: "pho", do: "search.put", with: { kind: "recipe", id: "pho", title: "Pho",
      body: "A clear noodle soup with herbs.", fields: { cuisine: "vietnamese" } } },
  ];
  if (!step(view, "laksa") || !step(view, "pho")) return { do: put };
  var find = { key: "find", do: "search.find", with: { q: "noodle kind:recipe cuisine:malaysian" } };
  if (!step(view, "find")) return { do: [find] };
  if (!step(view, "drop")) return { do: [{ key: "drop", do: "search.drop", with: { kind: "recipe", id: "laksa" } }] };
  var again = { key: "again", do: "search.find", with: { q: "noodle label:soup" } };
  var typo = { key: "typo", do: "search.find", with: { q: "nodle kind:recipe " } };
  if (!step(view, "again") || !step(view, "typo")) return { do: [again, typo] };
  var titles = function (key) { return step(view, key).output.hits.map(function (hit) { return hit.title; }); };
  return { end: "done", said: {
    found: titles("find"), reference: step(view, "laksa").output.reference, went: step(view, "drop").output.went,
    again: titles("again"), typo: titles("typo"), instead: step(view, "typo").output.instead,
  } };
}
"#;

async fn key(rig: &Rig, scopes: &[&str]) -> String {
    let made = rig.send("/api/credentials", json!({ "name": "helper", "scopes": scopes })).await;
    made["token"].as_str().unwrap().to_string()
}

fn titles(answer: &Value) -> Vec<String> {
    let hits = answer["hits"].as_array().unwrap();
    hits.iter().map(|hit| hit["title"].as_str().unwrap_or_default().to_string()).collect()
}

async fn searched(rig: &Rig, token: Option<&str>, query: &str) -> Value {
    rig.node().app.studio.search.catch_up().await.unwrap();
    let path = format!("/api/search?q={}", query.replace(' ', "%20").replace(':', "%3A").replace('"', "%22"));
    let (status, answer) = rig.call(Method::GET, &path, Some(token.unwrap_or(&rig.token)), None).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer
}

#[tokio::test]
async fn a_blueprint_puts_things_of_its_own_in_the_search_finds_them_and_takes_them_out() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Kitchen", "set_up": false })).await;
    rig.send("/api/blueprints", json!({ "source": RECIPES, "file": "recipes.js" })).await;
    let applied = rig
        .send(
            "/api/apply",
            json!({ "blueprint": "recipes", "key": "recipes", "project": "kitchen", "wait": true }),
        )
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let said = &applied["finished"]["outputs"];
    assert_eq!(said["found"], json!(["Laksa"]), "{applied}");
    assert_eq!(said["reference"], "own:kitchen/recipe/laksa");
    assert_eq!(said["went"], 1);
    assert_eq!(said["again"], json!([]), "only the laksa was labelled a soup, and it went");
    assert_eq!((&said["typo"], &said["instead"]), (&json!(["Pho"]), &json!("noodle")));
    let put = rig.event("search.put", |event| event.data["id"] == "pho").await;
    assert_eq!((&put.data["project"], &put.data["kind"]), (&json!("kitchen"), &json!("recipe")));
    rig.event("search.dropped", |event| event.data["id"] == "laksa").await;

    // Found by anybody who may read the project, as its files are.
    let answer = searched(&rig, None, "noodle").await;
    assert_eq!(titles(&answer), ["Pho"]);
    let pho = &answer["hits"][0];
    assert_eq!(
        (&pho["kind"], &pho["project"], &pho["link"]["id"]),
        (&json!("recipe"), &json!("kitchen"), &json!("pho"))
    );
    let reads = key(&rig, &["search", "projects:read"]).await;
    assert_eq!(titles(&searched(&rig, Some(&reads), "noodle").await), ["Pho"]);
    let not = key(&rig, &["search", "channels:read"]).await;
    assert!(titles(&searched(&rig, Some(&not), "noodle").await).is_empty());

    // Kept, and so found again whenever the index is made again.
    rig.node().app.studio.search.rebuild().await.unwrap();
    assert_eq!(titles(&searched(&rig, None, "noodle kind:recipe").await), ["Pho"]);
}

#[tokio::test]
async fn a_blueprint_is_refused_a_kind_the_factory_keeps_itself() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Kitchen", "set_up": false })).await;
    let source = RECIPES
        .replace("kind: \"recipe\", id: \"laksa\"", "kind: \"card\", id: \"laksa\"")
        .replace("name: \"recipes\"", "name: \"cards-of-mine\"");
    rig.send("/api/blueprints", json!({ "source": source, "file": "cards-of-mine.js" })).await;
    let applied = rig
        .send(
            "/api/apply",
            json!({ "blueprint": "cards-of-mine", "key": "mine", "project": "kitchen", "wait": true }),
        )
        .await;
    assert_eq!(applied["finished"]["status"], "failed", "{applied}");
    assert!(applied.to_string().contains("`card` is a kind the factory keeps itself"), "{applied}");
}

#[tokio::test]
async fn the_query_holds_a_search_to_its_filters_and_a_word_typed_wrong_is_tried_as_the_nearest() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/projects", json!({ "name": "Depot", "set_up": false })).await;
    let write = |project: &'static str, path: &'static str, content: &'static str| {
        let rig = &rig;
        async move {
            let body = json!({ "path": path, "content": content });
            let route = format!("/api/projects/{project}/file");
            let (status, written) = rig.call(Method::PUT, &route, Some(&rig.token), Some(body)).await;
            assert_eq!(status, StatusCode::OK, "{written}");
        }
    };
    write("shop", "notes/checkout.md", "The checkout reserves stock.").await;
    write("depot", "checkout.txt", "A checkout at the depot.").await;

    let answer = searched(&rig, None, "checkout project:depot").await;
    assert_eq!(titles(&answer), ["checkout.txt"]);
    assert_eq!(answer["instead"], Value::Null);
    assert_eq!(titles(&searched(&rig, None, "checkout -depot kind:file").await), ["notes/checkout.md"]);
    assert_eq!(titles(&searched(&rig, None, "\"reserves stock\"").await), ["notes/checkout.md"]);
    assert_eq!(titles(&searched(&rig, None, "checkout path:notes/*").await), ["notes/checkout.md"]);
    // The kind and project asked beside the words hold it too.
    rig.node().app.studio.search.catch_up().await.unwrap();
    assert_eq!(
        titles(&rig.read("/api/search?q=checkout&project=shop&kind=file").await),
        ["notes/checkout.md"]
    );
    // The project looked at first.
    let here = rig.read("/api/search?q=checkout&kind=file&here=depot").await;
    assert_eq!(titles(&here)[0], "checkout.txt");
    let here = rig.read("/api/search?q=checkout&kind=file&here=shop").await;
    assert_eq!(titles(&here)[0], "notes/checkout.md");

    // A word typed wrong is tried as the word nearest it, and the answer says so.
    let answer = searched(&rig, None, "chekout kind:file").await;
    assert_eq!(answer["instead"], "checkout", "{answer}");
    assert_eq!(titles(&answer).len(), 2);
    // A filter that says nothing is passed over, with why.
    let answer = searched(&rig, None, "checkout before:soon").await;
    assert!(answer["unread"][0].as_str().unwrap().contains("`before:soon` says no day"), "{answer}");
    // And a filter that names nothing written finds nothing by name either.
    assert!(titles(&searched(&rig, None, "shop by:nobody").await).is_empty());
}

#[tokio::test]
async fn the_settings_are_read_by_whoever_may_search_and_changed_by_whoever_manages_the_factory() {
    let rig = Rig::new().await;
    let shown = rig.read("/api/search/settings").await;
    assert_eq!(shown["index"], "fts5");
    let title = shown["settings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == "weight.title")
        .unwrap()
        .clone();
    assert_eq!(
        (&title["value"], &title["default"], &title["kind"]),
        (&json!(6.0), &json!(6.0), &json!("number"))
    );

    let (status, changed) = rig
        .call(
            Method::PUT,
            "/api/search/settings",
            Some(&rig.token),
            Some(json!({ "weight.title": 2, "typos": false })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let tuned = rig.event("search.tuned", |_| true).await;
    assert_eq!(tuned.data["changed"], json!({ "weight.title": 2, "typos": false }));
    let shown = rig.read("/api/search/settings").await;
    let typos =
        shown["settings"].as_array().unwrap().iter().find(|one| one["name"] == "typos").unwrap().clone();
    assert_eq!((&typos["value"], &typos["default"]), (&json!(false), &json!(true)));

    let (status, refused) = rig
        .call(Method::PUT, "/api/search/settings", Some(&rig.token), Some(json!({ "weight.title": "lots" })))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        refused["error"]["message"].as_str().unwrap().contains("`weight.title` is a number"),
        "{refused}"
    );
    let searcher = key(&rig, &["search"]).await;
    let (status, _) = rig.call(Method::GET, "/api/search/settings", Some(&searcher), None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, refused) =
        rig.call(Method::PUT, "/api/search/settings", Some(&searcher), Some(json!({ "typos": true }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}
