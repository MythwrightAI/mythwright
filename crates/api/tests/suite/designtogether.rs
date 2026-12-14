//! A project's design worked on by several at once (D8): who is on its
//! canvas and where their pointers are, said through the room of the
//! design to everyone in it; two saves of one screen made at once merged by
//! node and property; a comment pinned to a node and found on it after the
//! node moves; and the design named a version, listed, compared with now
//! and restored, with nothing lost.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const SCREEN: &str = "design/screens/sign-in.json";

/// A factory whose project `shop` has the library that ships, and the token of Grace, a member who is not its owner.
async fn shop() -> (Rig, String) {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let library = rig
        .send("/api/apply", json!({ "blueprint": "std/design-library", "project": "shop", "wait": true }))
        .await;
    assert_eq!(library["finished"]["status"], "ok", "{library}");
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let code = rig.send("/api/invites", json!({})).await["code"].as_str().unwrap().to_string();
    let grace =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    let (status, grace) = rig.call(Method::POST, "/api/auth/register", None, Some(grace)).await;
    assert_eq!(status, StatusCode::OK, "{grace}");
    let token = grace["token"].as_str().unwrap().to_string();
    (rig, token)
}

async fn as_(rig: &Rig, token: &str, method: Method, path: &str, body: Option<Value>) -> Value {
    let (status, answer) = rig.call(method, path, Some(token), body).await;
    assert_eq!(status, StatusCode::OK, "{path}: {answer}");
    answer
}

/// Writes a file of the shop as its owner.
async fn put(rig: &Rig, body: Value) -> Value {
    as_(rig, &rig.token, Method::PUT, "/api/projects/shop/file", Some(body)).await
}

async fn screen(rig: &Rig) -> Value {
    let read = rig.read(&format!("/api/projects/shop/file?path={SCREEN}")).await;
    serde_json::from_str(read["content"].as_str().unwrap()).unwrap()
}

fn text(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap() + "\n"
}

/// The node `id` of a tree, to be changed.
fn node<'a>(at: &'a mut Value, id: &str) -> Option<&'a mut Value> {
    if at["id"] == id {
        return Some(at);
    }
    at.get_mut("children")?.as_array_mut()?.iter_mut().find_map(|child| node(child, id))
}

#[tokio::test]
async fn two_members_on_one_canvas_hear_each_others_pointers_and_selection_through_its_room() {
    let (rig, grace) = shop().await;
    let here = "/api/projects/shop/design/live/here";
    let ada = json!({ "page": "page-1", "pointer": { "x": 120, "y": 340, "frame": "sign-in" }, "view": { "x": 200, "y": 300, "zoom": 0.5 } });
    let first =
        as_(&rig, &rig.token, Method::POST, here, Some(json!({ "client": "c-ada", "canvas": ada }))).await;
    assert_eq!(first["here"].as_array().unwrap().len(), 1, "{first}");

    let mark = rig.mark();
    let hers = json!({ "page": "page-1", "pointer": { "x": 40, "y": 60, "frame": "sign-in" }, "selection": { "screen": "sign-in", "nodes": ["submit"] } });
    let answer =
        as_(&rig, &grace, Method::POST, here, Some(json!({ "client": "c-grace", "canvas": hers }))).await;
    // Both are in the room, each with where they are; Grace's page hears Ada's pointer from what it is handed back.
    let present = answer["here"].as_array().unwrap();
    assert_eq!(present.len(), 2, "{answer}");
    let of = |client: &str| present.iter().find(|one| one["client"] == client).unwrap().clone();
    assert_eq!(of("c-ada")["canvas"]["pointer"], json!({ "x": 120, "y": 340, "frame": "sign-in" }));
    assert_eq!(of("c-grace")["name"], "Grace");
    // And Ada's hears Grace's as it is said, with her selection, passed on and never kept.
    let said =
        rig.event("design.live.here", |event| event.seq > mark && event.data["client"] == "c-grace").await;
    assert_eq!(said.data["project"], "shop");
    assert_eq!(said.data["canvas"]["selection"]["nodes"], json!(["submit"]));
    assert_eq!(said.data["canvas"]["pointer"]["x"], 40);
    assert!(
        rig.order().said_passing().iter().any(|one| one.topic == "design.live.here"),
        "passed on, never kept"
    );

    // A page says where it is and nothing more.
    let (status, refused) = rig
        .call(
            Method::POST,
            here,
            Some(&grace),
            Some(json!({ "client": "c-grace", "canvas": { "screen": "all of it" } })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    // Gone as the page goes.
    let left =
        as_(&rig, &grace, Method::POST, here, Some(json!({ "client": "c-grace", "gone": true }))).await;
    assert!(left["here"].as_array().unwrap().iter().all(|one| one["client"] != "c-grace"), "{left}");
}

#[tokio::test]
async fn two_saves_of_one_screen_made_at_once_keep_both_and_each_is_in_its_history() {
    let (rig, grace) = shop().await;
    let base = screen(&rig).await;
    let mut adas = base.clone();
    node(&mut adas["root"], "heading").unwrap()["props"]["text"] = json!("Welcome back");
    let mut graces = base.clone();
    let heading = node(&mut graces["root"], "heading").unwrap();
    heading["style"]["color"] = json!("{color.danger}");
    let put = |content: &Value| json!({ "path": SCREEN, "content": text(content), "base": text(&base) });
    as_(&rig, &rig.token, Method::PUT, "/api/projects/shop/file", Some(put(&adas))).await;
    // Grace saved from the screen as it was before Ada's save: hers is merged with Ada's, and both are there.
    let answer = as_(&rig, &grace, Method::PUT, "/api/projects/shop/file", Some(put(&graces))).await;
    assert!(answer["merged"].is_string(), "{answer}");
    let mut now = screen(&rig).await;
    let heading = node(&mut now["root"], "heading").unwrap();
    assert_eq!(
        (heading["props"]["text"].as_str(), heading["style"]["color"].as_str()),
        (Some("Welcome back"), Some("{color.danger}"))
    );

    let history = rig.read(&format!("/api/projects/shop/design/history?path={SCREEN}")).await;
    let who: Vec<&str> =
        history["changes"].as_array().unwrap().iter().filter_map(|one| one["who"].as_str()).collect();
    assert_eq!(who[..2], ["Grace", "Ada"], "the newest first, each by name: {history}");
    let newest = history["changes"][0]["nth"].as_i64().unwrap();
    let held = rig.read(&format!("/api/projects/shop/design/history/{newest}")).await;
    assert_eq!(serde_json::from_str::<Value>(held["text"].as_str().unwrap()).unwrap(), screen(&rig).await);
}

#[tokio::test]
async fn a_comment_pinned_to_a_node_is_kept_by_the_node_and_found_on_it_after_the_node_moves() {
    let (rig, grace) = shop().await;
    let pinned = as_(
        &rig,
        &grace,
        Method::POST,
        "/api/projects/shop/design/pins",
        Some(json!({ "frame": "sign-in", "node": "heading", "x": 12, "y": 6, "px": 36, "py": 70, "body": "Are these the words we want, @Ada?" })),
    )
    .await;
    let id = pinned["id"].as_str().unwrap().to_string();
    let record = rig.read(&format!("/api/records/{id}")).await;
    assert_eq!(
        (record["data"]["node"].as_str(), record["data"]["x"].as_f64()),
        (Some("heading"), Some(12.0)),
        "{record}"
    );
    // What was said is the record's first comment, answered as any is: kept by the keeper of histories as it reads
    // the journal, after the pin is answered, so its line is waited for.
    rig.event("collection.history", |event| {
        event.data["record"] == id.as_str()
            && event.data["said"].as_str().is_some_and(|said| said.contains("Are these the words"))
    })
    .await;
    let history = rig.read(&format!("/api/records/{id}/history")).await;
    let said = history.to_string();
    assert!(said.contains("Are these the words we want"), "{said}");

    // The heading moved out of the intro to the end of the screen: the pin is still on it, wherever it is now.
    let mut moved = screen(&rig).await;
    let intro = node(&mut moved["root"], "intro").unwrap()["children"].as_array_mut().unwrap();
    let at = intro.iter().position(|one| one["id"] == "heading").expect("the heading is in the intro");
    let heading = intro.remove(at);
    moved["root"]["children"].as_array_mut().unwrap().push(heading);
    put(&rig, json!({ "path": SCREEN, "content": text(&moved) })).await;
    let now = screen(&rig).await;
    assert_eq!(now["root"]["children"].as_array().unwrap().last().unwrap()["id"], "heading");
    let record = rig.read(&format!("/api/records/{id}")).await;
    match design::pinned::pinned(&now["root"], record["data"]["node"].as_str()) {
        design::pinned::Pinned::Node { within } => assert_eq!(within, ["root", "heading"]),
        other => panic!("the pin's node is there: {other:?}"),
    }
    // Taken away, the node leaves the pin where it last was, saying so.
    let mut gone = now.clone();
    gone["root"]["children"].as_array_mut().unwrap().retain(|one| one["id"] != "heading");
    put(&rig, json!({ "path": SCREEN, "content": text(&gone) })).await;
    assert_eq!(
        design::pinned::pinned(&screen(&rig).await["root"], Some("heading")),
        design::pinned::Pinned::Gone
    );
    let record = rig.read(&format!("/api/records/{id}")).await;
    assert_eq!((record["data"]["px"].as_f64(), record["data"]["py"].as_f64()), (Some(36.0), Some(70.0)));

    // Its table is written by its page's own door alone: resolved, and seen elsewhere, there; refused at the record's.
    let (status, refused) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{id}"),
            Some(&grace),
            Some(json!({ "fields": { "resolved": true } })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let pins = "/api/projects/shop/design/pins";
    as_(&rig, &grace, Method::POST, pins, Some(json!({ "pin": id, "resolved": true, "px": 40, "py": 72 })))
        .await;
    let record = rig.read(&format!("/api/records/{id}")).await;
    assert_eq!(
        (&record["data"]["resolved"], record["data"]["px"].as_f64(), record["data"]["title"].as_str()),
        (&json!(true), Some(40.0), Some("Are these the words we want, @Ada?")),
        "{record}"
    );
}

#[tokio::test]
async fn a_version_is_named_listed_compared_and_restored_and_nothing_is_lost() {
    let (rig, _) = shop().await;
    let before = screen(&rig).await;
    let named =
        rig.send("/api/projects/shop/design/versions", json!({ "name": "Before checkout redesign" })).await;
    assert_eq!(named["name"], "Before checkout redesign", "{named}");
    let (status, again) = rig
        .call(
            Method::POST,
            "/api/projects/shop/design/versions",
            Some(&rig.token),
            Some(json!({ "name": "Before checkout redesign" })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "one name once: {again}");

    // Changed since: the heading's words, and a screen added.
    let mut changed = before.clone();
    node(&mut changed["root"], "heading").unwrap()["props"]["text"] = json!("Check out");
    put(&rig, json!({ "path": SCREEN, "content": text(&changed) })).await;
    let extra = json!({ "name": "cart", "device": "phone", "root": { "id": "root", "kind": "frame" } });
    put(&rig, json!({ "path": "design/screens/cart.json", "content": text(&extra) })).await;

    let versions = rig.read("/api/projects/shop/design/versions").await;
    assert_eq!(versions["versions"][0]["name"], "Before checkout redesign", "{versions}");
    // Compared with now: the version has the heading as it was, and no cart.
    let version = rig.read("/api/projects/shop/design/versions/Before%20checkout%20redesign").await;
    let kept: Value = serde_json::from_str(version["files"][SCREEN].as_str().unwrap()).unwrap();
    assert_eq!(kept, before);
    assert!(version["files"]["design/screens/cart.json"].is_null());

    let restored =
        rig.send("/api/projects/shop/design/versions/Before%20checkout%20redesign/restore", json!({})).await;
    assert_eq!(restored["removed"], json!(["design/screens/cart.json"]), "{restored}");
    assert_eq!(screen(&rig).await, before, "the screen is as the version had it");
    // Nothing is lost: what it was before restoring is a version too, with the cart and the words changed.
    let saved_as = restored["before"].as_str().unwrap().to_string();
    assert_eq!(saved_as, "Before restoring “Before checkout redesign”");
    let kept =
        rig.read(&format!("/api/projects/shop/design/versions/{}", saved_as.replace(' ', "%20"))).await;
    assert!(kept["files"]["design/screens/cart.json"].is_string(), "{kept}");
    let names: Vec<String> = rig.read("/api/projects/shop/design/versions").await["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["name"].as_str().unwrap().to_string())
        .collect();
    assert!(names.contains(&"“Before checkout redesign” restored".to_string()), "{names:?}");
    let event = rig.event("design.restored", |event| event.data["project"] == "shop").await;
    assert_eq!(event.data["name"], "Before checkout redesign");
}
