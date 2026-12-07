//! What a blueprint reads of what happened to a board's cards
//! (`board.activity`, card 1049): the changes since a time, newest first,
//! each with its card, who did it and when, held to kinds, who and a window
//! at a time; read as the board's Analytics read them, and refused, with
//! nothing of the history, to whoever may not read the board or does not
//! open its project.

use kernel::Clock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::analysed::{on, shop};
use crate::kept::person;
use crate::opening::given_a;

const MINUTE: i64 = 60_000;

/// A blueprint called `name` that reads a board's changes as `with` asks, and ends saying what it was given.
fn reader(name: &str, with: &Value) -> String {
    format!(
        r#"
var meta = {{ name: "{name}", does: ["board.activity"], ends: ["read"] }};
function next(view) {{
  var done = (view.done || [])[0];
  if (!done || done.status === "in hand") return {{ do: [{{ key: "read", do: "board.activity", with: {with} }}] }};
  return {{ end: "read", said: done.output }};
}}
"#
    )
}

/// `name` loaded by the owner, then applied in `project` by whoever `token` is: what the run came to.
async fn read_as(rig: &Rig, token: &str, (name, project): (&str, &str), with: Value) -> Value {
    let script = json!({ "source": reader(name, &with), "file": format!("{name}.js") });
    let (status, loaded) = rig.call(Method::POST, "/api/blueprints", Some(&rig.token), Some(script)).await;
    assert_eq!(status, StatusCode::OK, "{loaded}");
    let apply =
        json!({ "blueprint": name, "project": project, "key": format!("{name}-of-{project}"), "wait": true });
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(token), Some(apply)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    applied["finished"].clone()
}

/// The card and kind of each change.
fn kinds(read: &Value) -> Vec<(String, String)> {
    let changes = read["changes"].as_array().unwrap_or_else(|| panic!("{read}"));
    changes
        .iter()
        .map(|change| (change["id"].as_str().unwrap().into(), change["kind"].as_str().unwrap().into()))
        .collect()
}

fn pair(id: &str, kind: &str) -> (String, String) {
    (id.into(), kind.into())
}

#[tokio::test]
async fn a_blueprint_reads_a_boards_changes_since_a_time_newest_first_with_who_did_each_and_when() {
    let (rig, clock) = shop("api-board-activity").await;
    let ann = person(&rig, "Ann").await;
    on(&clock, MINUTE);
    rig.send("/api/board/shop/items", json!({ "title": "Sell mugs" })).await;
    on(&clock, MINUTE);
    let since = clock.now_ms();
    on(&clock, MINUTE);
    rig.send("/api/board/shop/items", json!({ "title": "Sell tea" })).await;
    let made = clock.now_ms();
    for column in ["doing", "done"] {
        on(&clock, MINUTE);
        let (status, moved) = rig
            .call(
                Method::PATCH,
                "/api/board/items/shop-1",
                Some(&rig.token),
                Some(json!({ "status": column })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{moved}");
    }
    // What the board says of a card as it reaches its last column, said before the clock moves on.
    rig.event(studio::history::TOPIC, |event| event.data["topic"] == "card.finished").await;
    on(&clock, MINUTE);
    let given = json!({ "assignee": ann.actor });
    let (status, said) =
        rig.call(Method::PATCH, "/api/board/items/shop-2", Some(&rig.token), Some(given)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    on(&clock, MINUTE);
    let comment = json!({ "body": "Which tea?" });
    let (status, said) =
        rig.call(Method::POST, "/api/records/shop-2/comments", Some(&ann.token), Some(comment)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let commented = clock.now_ms();
    // What the keeper of histories has written by now is all of it.
    rig.event(studio::history::TOPIC, |event| {
        event.data["record"] == "shop-2" && event.data["topic"] == "record.commented"
    })
    .await;

    // The changes since a time, of the kinds a day's note tells of: a card made before it is not among them.
    let asked = json!({ "since": since, "kinds": ["made", "moved", "assigned", "commented"] });
    let finished = read_as(&rig, &rig.token, ("lately", "shop"), asked).await;
    assert_eq!(finished["status"], "ok", "{finished}");
    let read = &finished["outputs"];
    assert_eq!(
        kinds(read),
        [
            pair("shop-2", "commented"),
            pair("shop-2", "assigned"),
            pair("shop-1", "finished"),
            pair("shop-1", "moved"),
            pair("shop-2", "made"),
        ],
        "{read}"
    );
    let changes = read["changes"].as_array().unwrap();
    let (said, given, done, moved, added) = (&changes[0], &changes[1], &changes[2], &changes[3], &changes[4]);
    assert_eq!(
        (&said["title"], &said["who"], &said["actor"], &said["comment"], &said["at"]),
        (&json!("Sell tea"), &json!("Ann"), &json!(ann.actor), &json!("Which tea?"), &json!(commented)),
        "{said}"
    );
    assert_eq!((&given["assignee"], &given["who"]), (&json!(ann.actor), &json!("Ada")), "{given}");
    assert_eq!(
        (&done["from"], &done["to"], &done["title"]),
        (&json!("doing"), &json!("done"), &json!("Sell mugs"))
    );
    assert_eq!((&moved["from"], &moved["to"]), (&json!("draft"), &json!("doing")), "{moved}");
    assert_eq!((&added["to"], &added["at"]), (&json!("draft"), &json!(made)), "{added}");
    assert!(added["said"].as_str().is_some_and(|said| !said.is_empty()), "{added}");
    assert_eq!((&read["count"], &read["next"], &read["finished"]), (&json!(5), &Value::Null, &json!("done")));

    // A window at a time: every kind where none is said, the rest going on from where the first ended.
    let first = read_as(&rig, &rig.token, ("first", "shop"), json!({ "since": since, "limit": 2 })).await;
    let first = &first["outputs"];
    assert_eq!(kinds(first), [pair("shop-2", "commented"), pair("shop-2", "assigned")], "{first}");
    let rest = json!({ "since": since, "before": first["next"] });
    let rest = read_as(&rig, &rig.token, ("rest", "shop"), rest).await;
    assert_eq!(
        kinds(&rest["outputs"]),
        [
            pair("shop-1", "other"),
            pair("shop-1", "finished"),
            pair("shop-1", "moved"),
            pair("shop-2", "made")
        ],
        "{rest}"
    );
    // Held to who did it, by the name on their account.
    let by = read_as(&rig, &rig.token, ("by-ann", "shop"), json!({ "by": "Ann" })).await;
    assert_eq!(kinds(&by["outputs"]), [pair("shop-2", "commented")], "{by}");
    // A kind that is none is refused with a sentence that names the kinds.
    let wrong = read_as(&rig, &rig.token, ("wrong", "shop"), json!({ "kinds": ["best"] })).await;
    let error = wrong["steps"][0]["error"].as_str().unwrap_or_default().to_string();
    assert!(error.contains("`best` is no kind of change; the kinds are made, moved"), "{wrong}");
}

#[tokio::test]
async fn an_asker_without_board_read_or_who_does_not_open_the_project_is_refused_and_given_nothing() {
    let rig = Rig::new().await;
    let grace = given_a(&rig).await;
    rig.send("/api/board/a/items", json!({ "title": "Open plan" })).await;
    rig.send("/api/board/b/items", json!({ "title": "Secret plan" })).await;

    // Of the project she opens she is given its changes.
    let of_a = read_as(&rig, &grace, ("of-a", "a"), json!({})).await;
    assert_eq!(of_a["status"], "ok", "{of_a}");
    assert_eq!(of_a["outputs"]["changes"][0]["title"], "Open plan", "{of_a}");

    // Of one she does not, it is as a board that is not there, and nothing of it is said.
    let of_b = read_as(&rig, &grace, ("of-b", "a"), json!({ "project": "b" })).await;
    assert_eq!(of_b["steps"][0]["error"], "the project `b` has no collection called `board`", "{of_b}");
    assert!(!of_b.to_string().contains("Secret plan"), "{of_b}");

    // An agent that may run blueprints but not read a board is told what it lacks, and given nothing.
    rig.send("/api/channels", json!({ "name": "general" })).await;
    rig.send("/api/channels/general/agents", json!({ "name": "helper", "scopes": ["blueprints"] })).await;
    let token = std::fs::read_to_string(rig.dir.join("data/slots/helper/token")).unwrap();
    let unread = read_as(&rig, token.trim(), ("unread", "a"), json!({})).await;
    assert_eq!(unread["steps"][0]["error"], "helper may not use `board:read`", "{unread}");
    assert!(!unread.to_string().contains("Open plan"), "{unread}");
}
