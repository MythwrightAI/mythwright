//! A take an agent asks for (`told::taken`, `kernel::taking`): what
//! somebody else applied is not taken on the agent's authority, and not
//! refused outright either. It is asked of whoever applied it, kept across
//! a stop, and once they approve it the instance takes the version and
//! still runs as them, the take credited to the agent with the approver
//! named; declined, nothing moves and the agent is told why. A person's
//! own take is as it was.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A blueprint of `shop`'s that stands and hears `tally.add`, saying which
/// of its versions counted (`mark`).
pub(crate) fn tally(mark: &str) -> String {
    format!(
        r#"
var meta = {{
  name: "tally",
  takes: [{{ name: "step", kind: "int", default: 1, sentence: "What each addition adds." }}],
  hears: [{{ name: "added", on: "tally.add" }}],
  ends: ["done"],
}};
function found(view, key) {{
  return (view.done || []).filter(function (one) {{ return one.key === key; }})[0];
}}
function next(view) {{
  if (view.by === "added" && !found(view, "said")) {{
    return {{ do: [{{ key: "said", do: "emit", with: {{ topic: "tally.counted", mark: "{mark}", key: view.about.step }} }}] }};
  }}
  return {{ end: "done" }};
}}
"#
    )
}

/// Shop, with its own `tally` (`one`) applied by its owner under two keys:
/// the ids of those instances, and the version they run.
async fn shop(rig: &Rig) -> (Vec<String>, String) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let loaded = rig
        .send("/api/blueprints", json!({ "source": tally("one"), "file": "tally.js", "project": "shop" }))
        .await;
    let mut ids = Vec::new();
    for key in ["tally", "recount"] {
        let apply = json!({ "blueprint": "tally", "key": key, "project": "shop", "params": { "step": 1 }, "wait": true });
        let applied = rig.send("/api/apply", apply).await;
        ids.push(applied["instance"].as_str().unwrap().to_string());
    }
    (ids, loaded["version"].as_str().unwrap().to_string())
}

/// An agent of shop's that may load and apply blueprints: its token.
async fn helper(rig: &Rig) -> String {
    let scopes = ["blueprints:run", "blueprints:read", "projects", "emit", "inbox"];
    let invited =
        rig.send("/api/agent/invite", json!({ "name": "helper", "project": "shop", "scopes": scopes })).await;
    let invitation = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(invitation)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

async fn as_(rig: &Rig, token: &str, path: &str, body: Value) -> Value {
    let (status, answer) = rig.call(Method::POST, path, Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "POST {path}: {answer}");
    answer
}

pub(crate) const TAKE: &str = "/api/projects/shop/blueprints/tally/take";

/// What `id` runs now, and who applied each of its versions, the latest first.
async fn runs(rig: &Rig, id: &str) -> (String, Vec<String>) {
    let shown = rig.read(&format!("/api/processes/{id}")).await;
    let versions = rig.read(&format!("/api/processes/{id}/versions")).await;
    let by =
        versions["versions"].as_array().unwrap().iter().map(|one| one["by"].as_str().unwrap().to_string());
    (shown["instance"]["blueprint"].as_str().unwrap().to_string(), by.collect())
}

/// The agent's version loaded and its take asked: the version, and the ask.
async fn asked(rig: &Rig, token: &str) -> (String, Value) {
    let loaded = as_(
        rig,
        token,
        "/api/blueprints",
        json!({ "source": tally("two"), "file": "tally.js", "project": "shop" }),
    )
    .await;
    let asked = as_(rig, token, TAKE, json!({})).await;
    (loaded["version"].as_str().unwrap().to_string(), asked)
}

#[tokio::test]
async fn an_agents_take_of_what_a_person_applied_waits_for_them_and_once_approved_runs_as_them_still() {
    let mut rig = Rig::new().await;
    let (ids, one) = shop(&rig).await;
    let token = helper(&rig).await;
    let (_, before) = runs(&rig, &ids[0]).await;
    let ada = before[0].clone();
    assert!(ada.starts_with("user:"), "{before:?}");

    let (two, asked) = asked(&rig, &token).await;
    // Nothing is taken on the agent's say, and it is not refused either: Ada is asked.
    assert_eq!(asked["instances"], json!([]), "{asked}");
    assert_eq!(asked["left"], json!([]), "{asked}");
    assert_eq!(asked["asked"][0]["to"], json!([ada]), "{asked}");
    assert_eq!(asked["asked"][0]["instances"], json!(["recount", "tally"]), "{asked}");
    let ask = asked["asked"][0]["ask"].as_str().unwrap().to_string();
    for id in &ids {
        assert_eq!(runs(&rig, id).await.0, format!("tally@{one}"), "nothing moves before it is approved");
    }
    let said = rig.event("blueprint.take.asked", |event| event.data["ask"] == ask.as_str()).await;
    assert_eq!(said.data["applier"], json!(ada), "{:?}", said.data);
    // Asked again, it is the same ask.
    let again = as_(&rig, &token, TAKE, json!({})).await;
    assert_eq!(again["asked"][0]["ask"], json!(ask), "{again}");

    // Ada is told by a line whose part is the take, which she may decide and the agent may not.
    let inbox = rig.read("/api/inbox").await;
    let line = inbox["lines"].as_array().unwrap().iter().find(|line| line["why"] == format!("asked {ask}"));
    let line = line.unwrap_or_else(|| panic!("Ada was not told: {inbox}"));
    let parts = rig.read(&format!("/api/inbox/{}/parts", line["id"].as_str().unwrap())).await;
    let take = &parts["parts"][0]["take"];
    assert_eq!(
        (&take["ask"], &take["may"], &take["version"]),
        (&json!(ask), &json!(true), &json!(two)),
        "{parts}"
    );
    assert_eq!(take["applier"]["actor"], json!(ada), "{parts}");
    let approve = format!("/api/asked/{ask}/approve");
    let (status, refused) = rig.call(Method::POST, &approve, Some(&token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "the agent approves nothing: {refused}");

    // A stop between the ask and its approval loses nothing.
    rig.restart().await;
    let shown = rig.read(&format!("/api/asked/{ask}")).await;
    assert_eq!((&shown["status"], &shown["may"]), (&json!("waiting"), &json!(true)), "{shown}");

    let decided = rig.send(&approve, json!({})).await;
    assert_eq!(decided["status"], "approved", "{decided}");
    let taken = rig.event("blueprint.taken", |event| event.data["ask"] == ask.as_str()).await;
    assert_eq!(taken.data["asker"], "agent:helper", "{:?}", taken.data);
    assert_eq!(taken.data["approved_by"], json!(ada), "{:?}", taken.data);
    let decided = rig.event("blueprint.take.decided", |event| event.data["ask"] == ask.as_str()).await;
    assert_eq!((&decided.data["status"], &decided.data["by"]), (&json!("approved"), &json!(ada)));
    for id in &ids {
        let (now, by) = runs(&rig, id).await;
        assert_eq!(now, format!("tally@{two}"), "{id} takes the version asked for");
        assert_eq!(by[0], ada, "{id} still runs as whoever applied it, and never as the agent: {by:?}");
    }
    // What it does from here, it does on Ada's authority with the agent's text.
    rig.send("/api/emit/tally.add", json!({})).await;
    let counted = rig.event("tally.counted", |event| event.data["mark"] == "two").await;
    assert_eq!(counted.source.actor.as_deref(), Some(ada.as_str()), "{counted:?}");
    // The agent is told in its inbox.
    let (_, told) = rig.call(Method::GET, "/api/inbox", Some(&token), None).await;
    let back = told["lines"].as_array().unwrap().iter().any(|line| {
        line["says"]
            .as_str()
            .is_some_and(|says| says.contains("approved your take") && says.contains("run as"))
    });
    assert!(back, "the agent is told: {told}");
}

#[tokio::test]
async fn an_agents_take_declined_moves_nothing_and_the_agent_is_told_why() {
    let rig = Rig::new().await;
    let (ids, one) = shop(&rig).await;
    let token = helper(&rig).await;
    let (_, asked) = asked(&rig, &token).await;
    let ask = asked["asked"][0]["ask"].as_str().unwrap().to_string();
    let decline = format!("/api/asked/{ask}/decline");
    let decided = rig.send(&decline, json!({ "why": "not before the sale" })).await;
    assert_eq!(decided["status"], "declined", "{decided}");
    let said = rig.event("blueprint.take.decided", |event| event.data["ask"] == ask.as_str()).await;
    assert_eq!(
        (&said.data["status"], &said.data["why"]),
        (&json!("declined"), &json!("not before the sale"))
    );
    for id in &ids {
        let (now, by) = runs(&rig, id).await;
        assert_eq!(now, format!("tally@{one}"), "nothing moved");
        assert_eq!(by.len(), 1, "nothing was applied again: {by:?}");
    }
    let (_, told) = rig.call(Method::GET, "/api/inbox", Some(&token), None).await;
    let back = told["lines"].as_array().unwrap().iter().any(|line| {
        line["says"]
            .as_str()
            .is_some_and(|says| says.contains("declined your take") && says.contains("not before the sale"))
    });
    assert!(back, "the agent is told why: {told}");
    assert_eq!(rig.count_of("blueprint.taken").await, 0);
}

#[tokio::test]
async fn a_persons_own_take_is_made_at_once_as_them_and_an_agent_takes_what_it_applied_itself() {
    let rig = Rig::new().await;
    let (ids, _) = shop(&rig).await;
    let token = helper(&rig).await;
    let apply = json!({ "blueprint": "tally", "key": "its-own", "project": "shop", "params": { "step": 1 }, "wait": true });
    let own = as_(&rig, &token, "/api/apply", apply).await["instance"].as_str().unwrap().to_string();
    let (two, asked) = asked(&rig, &token).await;
    // What the agent applied itself it takes at once, as itself; Ada's is asked.
    assert_eq!(asked["instances"][0]["id"], json!(own), "{asked}");
    assert_eq!(runs(&rig, &own).await.1[0], "agent:helper");
    assert_eq!(asked["asked"][0]["instances"], json!(["recount", "tally"]), "{asked}");

    // One instance taken by the agent through its own door is asked of Ada too, and nothing moves.
    let one = as_(&rig, &token, &format!("/api/processes/{}/apply", ids[0]), json!({ "take": true })).await;
    assert_eq!(one["asked"][0]["instances"], json!(["tally"]), "{one}");
    assert_ne!(runs(&rig, &ids[0]).await.0, format!("tally@{two}"));

    // Ada takes it herself, as she always has: at once, as her, and nothing is asked.
    let took = rig.send(TAKE, json!({})).await;
    assert_eq!(took["instances"].as_array().unwrap().len(), 2, "{took}");
    assert!(took.get("asked").is_none(), "{took}");
    let ada = runs(&rig, &ids[0]).await.1[0].clone();
    for id in &ids {
        assert_eq!(runs(&rig, id).await, (format!("tally@{two}"), vec![ada.clone(), ada.clone()]));
    }
}

#[tokio::test]
async fn loading_another_version_ends_a_waiting_take() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let token = helper(&rig).await;
    let (_, asked) = asked(&rig, &token).await;
    let id = asked["asked"][0]["ask"].as_str().unwrap();
    rig.send("/api/blueprints", json!({"source":tally("three"),"file":"tally.js","project":"shop"})).await;
    let said = rig.event("blueprint.take.decided", |event| event.data["ask"] == id).await;
    assert_eq!(said.data["status"], "stale");
    assert_eq!(said.data["by"], "system");
}

/// Asked at the instance's own door by its id, which names no project: that door asks it first (card 1787).
#[tokio::test]
async fn an_agents_take_of_an_instance_of_a_project_it_does_not_open_answers_as_of_one_that_never_was() {
    let rig = Rig::new().await;
    let (ids, one) = shop(&rig).await;
    let two = json!({ "source": tally("two"), "file": "tally.js", "project": "shop" });
    rig.send("/api/blueprints", two).await;
    rig.send("/api/projects", json!({ "name": "Yard", "set_up": false })).await;
    let scopes = ["blueprints:run", "blueprints:read", "projects"];
    let scout = json!({ "name": "scout", "project": "yard", "scopes": scopes });
    let invited = rig.send("/api/agent/invite", scout).await;
    let invitation = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(invitation)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    let token = joined["token"].as_str().unwrap();
    let narrowed = rig.send("/api/agents/scout/narrow", json!({})).await;
    assert_eq!(narrowed["opens"]["only"]["projects"], json!(["yard"]), "{narrowed}");
    for id in ["ins_never", ids[0].as_str()] {
        let path = format!("/api/processes/{id}/apply");
        let answer = rig.call(Method::POST, &path, Some(token), Some(json!({ "take": true }))).await;
        let missing = format!("there is no instance `{id}`");
        let missing = json!({ "error": { "kind": "not_found", "message": missing } });
        assert_eq!(answer, (StatusCode::NOT_FOUND, missing));
    }
    assert_eq!(runs(&rig, &ids[0]).await.0, format!("tally@{one}"), "nothing moved");
    assert_eq!(rig.read("/api/asked").await["asked"], json!([]), "and nothing was asked");
}
