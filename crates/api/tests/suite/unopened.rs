//! What waits for a person's word, what is followed and what is told of a project, asked by somebody who does not open
//! it (decision 0012, card 1843): each answers as for one that never was, whatever scopes they hold, and what waits
//! there goes on waiting. Grace is given `a` alone (`opening::given_a`); Nell opens every project of `home`, `b` too.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::following::{grace, membership};
use crate::kept::{Person, key, person};

/// A text that waits for somebody to let it go on, saying `word`, and then ships.
fn ship(word: &str) -> String {
    format!(
        "\
blueprint: ship
steps:
  approve:
    do: approval.ask
    with: {{ says: Ship the {word} build? }}
  shipped:
    needs: [approve]
    do: emit
    with: {{ topic: shop.shipped }}
"
    )
}

/// A blueprint that stands and hears `tally.add`, saying which of its versions counted (`mark`).
fn tally(mark: &str) -> String {
    format!(
        r#"
var meta = {{
  name: "tally",
  hears: [{{ name: "added", on: "tally.add" }}],
  ends: ["done"],
}};
function found(view, key) {{
  return (view.done || []).filter(function (one) {{ return one.key === key; }})[0];
}}
function next(view) {{
  if (view.by === "added" && !found(view, "said")) {{
    return {{ do: [{{ key: "said", do: "emit", with: {{ topic: "tally.counted", mark: "{mark}" }} }}] }};
  }}
  return {{ end: "done" }};
}}
"#
    )
}

/// A run of the owner's in `b` that waits to be let go on, its words saying `word`: the run, and its ask.
pub(crate) async fn waits_in_b(rig: &Rig, word: &str) -> (String, String) {
    let applied = rig.send("/api/apply", json!({ "source": ship(word), "project": "b" })).await;
    let run = applied["run"].as_str().unwrap().to_string();
    let asked = rig.event("project.approval.asked", |event| event.data["run"] == json!(run)).await;
    (run, asked.data["ask"].as_str().unwrap().to_string())
}

/// What `who` applied in `b` while they opened it, asked by an agent of `b` to be taken onto another version: the ask.
pub(crate) async fn take_in_b(rig: &Rig, who: &Person) -> String {
    rig.send("/api/blueprints", json!({ "source": tally("one"), "file": "tally.js", "project": "b" })).await;
    let apply = json!({ "blueprint": "tally", "key": "tally", "project": "b", "wait": true });
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(&who.token), Some(apply)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let scopes = ["blueprints:run", "blueprints:read", "projects", "emit", "inbox"];
    let invited =
        rig.send("/api/agent/invite", json!({ "name": "helper", "project": "b", "scopes": scopes })).await;
    let invitation = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(invitation)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    // Held to `b`, as every agent of `given_a` is: one that opened more would keep `who` from being let in again.
    rig.send("/api/agents/helper/narrow", json!({})).await;
    let helper = joined["token"].as_str().unwrap();
    let loads = json!({ "source": tally("two"), "file": "tally.js", "project": "b" });
    let (status, loaded) = rig.call(Method::POST, "/api/blueprints", Some(helper), Some(loads)).await;
    assert_eq!(status, StatusCode::OK, "{loaded}");
    let take = "/api/projects/b/blueprints/tally/take";
    let (status, asked) = rig.call(Method::POST, take, Some(helper), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{asked}");
    assert_eq!(asked["asked"][0]["to"], json!([who.actor]), "{asked}");
    asked["asked"][0]["ask"].as_str().unwrap().to_string()
}

/// The line of `who`'s box that tells of `ask`, once it is told.
async fn line_of(rig: &Rig, who: &Person, ask: &str) -> Value {
    rig.event("inbox.told", |event| event.data["owner"] == who.actor && event.data["kind"] == "told").await;
    let (status, box_) = rig.call(Method::GET, "/api/inbox", Some(&who.token), None).await;
    assert_eq!(status, StatusCode::OK, "{box_}");
    let why = json!(format!("asked {ask}"));
    let lines = box_["lines"].as_array().unwrap();
    lines.iter().find(|one| one["why"] == why).cloned().unwrap_or_else(|| panic!("no line: {box_}"))
}

/// Every door of the ask `ask`, asked by `who`, answers as of an ask that never was, and it waits still.
async fn is_not_there(rig: &Rig, who: &Person, ask: &str) {
    for (method, path) in [
        (Method::GET, "/api/asked/{}"),
        (Method::POST, "/api/asked/{}/approve"),
        (Method::POST, "/api/asked/{}/decline"),
        (Method::POST, "/api/asked/{}/withdraw"),
    ] {
        for one in ["ask_never", ask] {
            let path = path.replace("{}", one);
            let body = (method == Method::POST).then(|| json!({}));
            let (status, said) = rig.call(method.clone(), &path, Some(&who.token), body).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{method} {path}: {said}");
            assert_eq!(
                said,
                json!({"error":{"kind":"not_found","message":format!("there is no ask `{one}`")}}),
                "{method} {path}"
            );
        }
        let waits = rig.read(&format!("/api/asked/{ask}")).await;
        assert_eq!(waits["status"], "waiting", "after {method} {path}: {waits}");
    }
    let (status, listed) = rig.call(Method::GET, "/api/asked", Some(&who.token), None).await;
    assert_eq!((status, &listed["asked"]), (StatusCode::OK, &json!([])), "{listed}");
    let (status, box_) = rig.call(Method::GET, "/api/inbox", Some(&who.token), None).await;
    assert_eq!(status, StatusCode::OK, "{box_}");
    assert_eq!((&box_["lines"], &box_["unread"]), (&json!([]), &json!(0)), "{box_}");
}

#[tokio::test]
async fn a_run_waiting_in_a_project_somebody_does_not_open_is_not_there_for_them_by_any_route() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let nell = person(&rig, "Nell").await;
    let (run, ask) = waits_in_b(&rig, "Zanzibar").await;
    line_of(&rig, &nell, &ask).await;
    is_not_there(&rig, &grace, &ask).await;
    let of_run = |run: String| {
        let (rig, token) = (&rig, &grace.token);
        async move {
            let (status, mut said) =
                rig.call(Method::GET, &format!("/api/asked?run={run}"), Some(token), None).await;
            said["run"] = json!("its own");
            (status, said)
        }
    };
    assert_eq!(of_run(run.clone()).await, of_run("run_never".into()).await);

    // Given `b` she reads it as anybody who opens it does; taken off again, it is not there again.
    membership(&rig, &grace, "b", Method::PUT).await;
    let (status, shown) = rig.call(Method::GET, &format!("/api/asked/{ask}"), Some(&grace.token), None).await;
    assert_eq!((status, &shown["may"]), (StatusCode::OK, &json!(true)), "{shown}");
    membership(&rig, &grace, "b", Method::DELETE).await;
    is_not_there(&rig, &grace, &ask).await;

    // Whoever opens it lets it go on, as before.
    let approve = format!("/api/asked/{ask}/approve");
    let (status, said) = rig.call(Method::POST, &approve, Some(&nell.token), Some(json!({}))).await;
    assert_eq!((status, &said["status"]), (StatusCode::OK, &json!("approved")), "{said}");
    rig.event("run.finished", |event| event.source.run.as_deref() == Some(run.as_str())).await;
}

#[tokio::test]
async fn a_take_waiting_in_a_project_somebody_left_is_not_there_for_them_and_is_again_once_they_are_back() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    membership(&rig, &grace, "b", Method::PUT).await;
    let ask = take_in_b(&rig, &grace).await;
    let line = line_of(&rig, &grace, &ask).await;
    membership(&rig, &grace, "b", Method::DELETE).await;
    is_not_there(&rig, &grace, &ask).await;
    let at = format!("/api/inbox/{}", line["id"].as_str().unwrap());
    let (status, said) = rig.call(Method::GET, &at, Some(&grace.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");

    membership(&rig, &grace, "b", Method::PUT).await;
    assert_eq!(line_of(&rig, &grace, &ask).await, line, "as it was, and unread");
    let approve = format!("/api/asked/{ask}/approve");
    let (status, said) = rig.call(Method::POST, &approve, Some(&grace.token), Some(json!({}))).await;
    assert_eq!((status, &said["status"]), (StatusCode::OK, &json!("approved")), "{said}");
}

/// A page of `b`: its id.
async fn page_of_b(rig: &Rig) -> String {
    let page = json!({ "title": "Zanzibar", "body": "Cloves.", "project": "b" });
    rig.send("/api/pages", page).await["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn asking_about_a_page_of_an_unopened_project_answers_as_a_number_nobody_has_and_changes_nothing() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let page = page_of_b(&rig).await;
    let nobodys = format!("{}-999", page.rsplit_once('-').unwrap().0);
    let before = rig.read(&format!("/api/records/{page}")).await;
    let reads = key(&rig, &grace.token, &["records:read"]).await;
    let neither = key(&rig, &grace.token, &["inbox:read"]).await;
    for (held, token) in [("all", &grace.token), ("reading", &reads), ("neither", &neither)] {
        for set in [
            json!({ "title": "Zanzibar" }),
            json!({ "title": "Mine" }),
            json!({ "colour": "red" }),
            json!({ "colour": null }),
        ] {
            for id in [&nobodys, &page] {
                let ask = json!({ "record": id, "set": set });
                let (status, said) = rig.call(Method::POST, "/api/asked", Some(token), Some(ask)).await;
                let missing = format!("there is no record `{id}`");
                assert_eq!(
                    (status, said),
                    (StatusCode::NOT_FOUND, json!({ "error": { "kind": "not_found", "message": missing } })),
                    "holding {held}, {set}"
                );
            }
        }
    }
    assert_eq!(rig.read(&format!("/api/records/{page}")).await, before);
    assert_eq!(rig.read("/api/asked").await["asked"], json!([]), "nothing is kept");
}

#[tokio::test]
async fn a_change_asked_of_a_page_of_an_unopened_project_is_not_there_by_any_route() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let nell = person(&rig, "Nell").await;
    let page = page_of_b(&rig).await;
    let reads = key(&rig, &nell.token, &["records:read"]).await;
    let ask = json!({ "record": page, "set": { "title": "Ours" } });
    let (status, asked) = rig.call(Method::POST, "/api/asked", Some(&reads), Some(ask)).await;
    assert_eq!((status, &asked["came"]), (StatusCode::OK, &json!("asked")), "{asked}");
    let to = asked["to"].as_array().unwrap();
    assert!(to.len() == 1 && !to.contains(&json!(grace.actor)), "the owner alone: {asked}");
    let ask = asked["ask"]["ask"].as_str().unwrap();
    is_not_there(&rig, &grace, ask).await;
    let approve = format!("/api/asked/{ask}/approve");
    let approved = rig.send(&approve, json!({})).await;
    assert_eq!(approved["status"], "approved", "{approved}");
    assert_eq!(rig.read(&format!("/api/records/{page}")).await["data"]["title"], "Ours");
}

#[tokio::test]
async fn following_a_board_or_a_table_of_an_unopened_project_answers_as_of_a_missing_one_whatever_is_held() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    // With neither scope a table is read by, and with every one she holds.
    let narrow = key(&rig, &grace.token, &["inbox:read", "inbox:write"]).await;
    for (held, token) in [("inbox alone", &narrow), ("all a member holds", &grace.token)] {
        for (kind, thing, table) in [("board", "{}", "board"), ("table", "{}/board", "board")] {
            let mut answers = Vec::new();
            for project in ["nowhere", "b"] {
                let body = json!({ "kind": kind, "thing": thing.replace("{}", project) });
                let (status, said) = rig.call(Method::POST, "/api/following", Some(token), Some(body)).await;
                let words = format!("the project `{project}` has no collection called `{table}`");
                assert_eq!(said["error"]["message"], json!(words), "{held}, {kind}: {said}");
                answers.push((status, said["error"]["kind"].clone()));
            }
            assert_eq!(answers[0], answers[1], "{held}, {kind}");
            assert_eq!(answers[0].0, StatusCode::NOT_FOUND, "{held}, {kind}");
        }
    }
    // Of what she opens, she still hears which scope is wanting.
    let body = json!({ "kind": "board", "thing": "a" });
    let (status, said) = rig.call(Method::POST, "/api/following", Some(&narrow), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
}

#[tokio::test]
async fn the_notice_kinds_of_an_unopened_project_answer_as_of_a_missing_one_and_no_choice_is_kept() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    for project in ["nowhere", "b"] {
        let missing =
            json!({"error":{"kind":"not_found","message":format!("there is no project `{project}`")}});
        let path = format!("/api/inbox/kinds?project={project}");
        let answer = rig.call(Method::GET, &path, Some(&grace.token), None).await;
        assert_eq!(answer, (StatusCode::NOT_FOUND, missing.clone()));
        for whole in [false, true] {
            let choice = json!({ "told": true, "project": project, "whole": whole });
            let path = "/api/inbox/chosen/card.added";
            let answer = rig.call(Method::PUT, path, Some(&grace.token), Some(choice)).await;
            assert_eq!(answer, (StatusCode::NOT_FOUND, missing.clone()), "whole: {whole}");
        }
    }
    // Given `b`, she finds nothing chosen there.
    membership(&rig, &grace, "b", Method::PUT).await;
    let (status, kinds) = rig.call(Method::GET, "/api/inbox/kinds?project=b", Some(&grace.token), None).await;
    assert_eq!(status, StatusCode::OK, "{kinds}");
    let added = kinds["kinds"].as_array().unwrap().iter().find(|kind| kind["kind"] == "card.added").unwrap();
    assert_eq!((&added["mine"], &added["project"]), (&json!(null), &json!(null)), "{added}");
}
