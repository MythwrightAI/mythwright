//! A role asked for more agents than a row of the team may bring up:
//! refused where it is written, from every door, in a sentence that says
//! the most and what to do, with the fleet left working as it was; and an
//! arrangement that fails anyway, twice running as two changes come
//! together, fails those changes and leaves the fleet working as it was.
//! Card 504's rate asked for 1,202 workers just after it asked for its
//! reviewers, and the fleet stopped whole, its architect and pools with it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add_row, rig, row, shop};
use crate::lanes::{move_card, moved};

/// The project's instances that are alive, by id with their state.
async fn live(rig: &Rig) -> Vec<String> {
    let all = rig.read("/api/processes?live=true&project=shop&limit=500").await;
    let mut ids: Vec<String> = all["instances"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| format!("{} {}", one["id"].as_str().unwrap(), one["status"].as_str().unwrap_or_default()))
        .collect();
    ids.sort();
    ids
}

/// Each agent, by name, with whether it takes work.
async fn agents(rig: &Rig) -> Vec<String> {
    let all = rig.read("/api/agents").await;
    let mut named: Vec<String> = all["agents"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| format!("{} {}", one["name"].as_str().unwrap(), one["active"]))
        .collect();
    named.sort();
    named
}

/// A card goes from ready to review: the fleet works.
async fn works(rig: &Rig, title: &str) {
    let card = rig.send("/api/board/shop/items", json!({ "title": title })).await;
    let id = card["id"].as_str().unwrap().to_string();
    move_card(rig, &id, "ready", None).await;
    moved(rig, &id, "review", 0).await;
}

/// Changes a row of the team as the client does: how it went.
async fn change(rig: &Rig, title: &str, fields: Value) -> (StatusCode, Value) {
    let id = row(rig, "agents", title).await;
    let body = Some(json!({ "fields": fields }));
    rig.call(Method::PATCH, &format!("/api/records/{id}"), Some(&rig.token), body).await
}

fn why(refused: &Value) -> String {
    refused["error"]["message"].as_str().unwrap_or_default().to_string()
}

/// A shop whose team has an architect beside its worker and reviewer,
/// each up: what is alive, and who.
async fn staffed(rig: &Rig) -> (Vec<String>, Vec<String>) {
    shop(rig, json!({})).await;
    let architect =
        json!({ "title": "architect", "role": "architect", "adapter": "writer", "listens": true });
    add_row(rig, "agents", architect).await;
    // What is alive is read once none of it is still starting: one said active after the read would differ from it
    // later (the hosted gate, on four processors, 2026-12-04).
    let alive = loop {
        let mark = rig.mark();
        let alive = live(rig).await;
        if !alive.iter().any(|one| one.ends_with(" starting")) {
            break alive;
        }
        let mut active = rig.follow_after(mark, "instance.active");
        let _ = crate::soon("a process of the shop still starting to be active", active.next()).await;
    };
    let who = agents(rig).await;
    assert_eq!(who, ["shop-architect-1 true", "shop-reviewer-1 true", "shop-worker-1 true"]);
    (alive, who)
}

#[tokio::test]
async fn a_row_asked_for_more_agents_than_a_row_brings_up_is_refused_where_it_is_written_and_the_fleet_works_on()
 {
    let (rig, _at) = rig().await;
    let (alive, who) = staffed(&rig).await;
    let most = "`count` is from 0 to 1000, and 1202 was given: a row brings up 1000 agents at most: for more, add \
                another row of the same role, whose agents work with these as one";
    // Changed in the client, or with `mw record set`.
    let (status, refused) = change(&rig, "worker", json!({ "count": 1202 })).await;
    assert_eq!((status, why(&refused)), (StatusCode::BAD_REQUEST, most.to_string()));
    let (status, refused) = change(&rig, "worker", json!({ "count": -1 })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(why(&refused), "`count` is from 0 to 1000, and -1 was given");
    // A row added so.
    let crowd = json!({ "fields": { "title": "crowd", "role": "worker", "count": 5000 } });
    let (status, refused) =
        rig.call(Method::POST, "/api/collections/shop/agents/records", Some(&rig.token), Some(crowd)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(why(&refused).starts_with("`count` is from 0 to 1000, and 5000 was given: a row brings up"));
    // The team's settings file applied so.
    let exported = rig.send("/api/projects/shop/settings/team/export", json!({})).await;
    let text = exported["text"].as_str().unwrap().to_string();
    let said = "title = \"worker\"\nadapter = \"writer\"\ncount = 1\n";
    assert!(text.contains(said), "{text}");
    let body =
        json!({ "text": text.replacen(said, "title = \"worker\"\nadapter = \"writer\"\ncount = 1202\n", 1) });
    let (status, refused) =
        rig.call(Method::POST, "/api/projects/shop/settings/team/apply", Some(&rig.token), Some(body)).await;
    assert_ne!(status, StatusCode::OK, "{refused}");
    assert!(why(&refused).contains(most), "{refused}");
    // Nothing of it was taken, and everything is as it was.
    let worker = rig.read(&format!("/api/records/{}", row(&rig, "agents", "worker").await)).await;
    assert_eq!(worker["data"]["count"], 1, "{worker}");
    assert_eq!(
        rig.read("/api/collections/shop/agents/records").await["records"].as_array().unwrap().len(),
        3
    );
    assert_eq!((live(&rig).await, agents(&rig).await), (alive, who));
    works(&rig, "Add a cart").await;
}

/// The message where the fleet says it did not take a change, said after `after`.
async fn not_taken(rig: &Rig, after: u64) -> (u64, String) {
    let said = rig
        .event("channel.message", move |event| {
            event.seq > after && event.data["body"].as_str().unwrap_or_default().contains("did not take")
        })
        .await;
    (said.seq, said.data["body"].as_str().unwrap_or_default().to_string())
}

#[tokio::test]
async fn an_arrangement_that_fails_twice_running_fails_those_changes_and_the_fleet_works_on_as_it_was() {
    let (rig, _at) = rig().await;
    let (alive, who) = staffed(&rig).await;
    let before = rig.mark();
    // A row the fleet cannot take (`spoken.rs`), and a second change made
    // before it is put right, as the rate's reviewers were asked for
    // beside its workers: the fleet is arranged twice, and fails twice.
    old_reads(&rig, r#"["~/elsewhere/tools"]"#).await;
    let (status, _) = change(&rig, "worker", json!({ "count": 2 })).await;
    assert_eq!(status, StatusCode::OK);
    let (first, body) = not_taken(&rig, before).await;
    let worker = rig.read(&format!("/api/records/{}", row(&rig, "agents", "worker").await)).await;
    assert_eq!(worker["data"]["count"], 2);
    assert_eq!(worker["data"]["reads"], json!([r#"["~/elsewhere/tools"]"#]));
    assert!(body.contains("cannot be among what an agent may read") && body.contains("as it was"), "{body}");
    let (status, _) = change(&rig, "reviewer", json!({ "count": 2 })).await;
    assert_eq!(status, StatusCode::OK);
    let (_, body) = not_taken(&rig, first).await;
    assert!(body.contains("cannot be among what an agent may read") && body.contains("as it was"), "{body}");
    // Whatever was alive is, and whoever was up is: nothing failed or was
    // stopped for either.
    assert_eq!((live(&rig).await, agents(&rig).await), (alive, who));
    let query = journal::EventQuery {
        topics: "instance.failed,instance.stopped".into(),
        limit: 10_000,
        ..Default::default()
    };
    let ended: Vec<String> = rig
        .said(query)
        .await
        .iter()
        .filter(|event| event.seq > before)
        .map(|event| event.data.to_string())
        .collect();
    assert!(ended.is_empty(), "{ended:#?}");
    works(&rig, "Add a cart").await;
    // Put right, the fleet takes both.
    crate::fleets::change(&rig, "agents", "worker", json!({ "reads": ["~/elsewhere/tools"] })).await;
    let up = agents(&rig).await;
    assert_eq!(
        up,
        [
            "shop-architect-1 true",
            "shop-reviewer-1 true",
            "shop-reviewer-2 true",
            "shop-worker-1 true",
            "shop-worker-2 true"
        ]
    );
}

/// Leave a row as a daemon from before folder checks could have written it.
pub(crate) async fn old_reads(rig: &Rig, path: &'static str) {
    let id = row(rig, "agents", "worker").await;
    let db = rig.node().app.journal.records_of(Some("shop")).db().clone();
    let changed = db
        .call(move |connection| {
            connection.execute(
                "UPDATE records SET data = json_set(data, '$.reads', json_array(?2)) WHERE id = ?1",
                [id.as_str(), path],
            )
        })
        .await
        .unwrap();
    assert_eq!(changed, 1);
}

#[tokio::test]
async fn a_bad_fleet_folder_is_refused_on_add_change_batch_and_team_apply() {
    let (rig, _at) = rig().await;
    shop(&rig, json!({})).await;
    let rows = "/api/collections/shop/agents/records";
    let worker = row(&rig, "agents", "worker").await;
    let reviewer = row(&rig, "agents", "reviewer").await;
    let export = "/api/projects/shop/settings/team/export";
    let before = rig.send(export, json!({})).await["text"].as_str().unwrap().to_owned();
    let title = "title = \"worker\"";
    assert!(before.contains(title), "{before}");
    for field in ["reads", "changes"] {
        let fields = json!({field: ["~/ok", "../tools"], "count": 2});
        let mut added = fields.clone();
        added["title"] = json!("tester");
        added["role"] = json!("tester");
        let text = before.replacen(title, &format!("{title}\n{field} = [\"../tools\"]"), 1);
        for (method, path, body) in [
            (Method::POST, rows.to_string(), json!({"fields":added})),
            (Method::PATCH, format!("/api/records/{worker}"), json!({"fields":fields})),
            (Method::POST, format!("{rows}/batch"), json!({"ids":[worker, reviewer], "fields":fields})),
            (Method::POST, "/api/projects/shop/settings/team/apply".into(), json!({"text":text})),
        ] {
            let (status, refused) = rig.call(method, &path, Some(&rig.token), Some(body)).await;
            assert!(status.is_client_error(), "{path} {refused}");
            for word in [field, "../tools", "/opt/tools", "~/.cargo"] {
                assert!(why(&refused).contains(word), "{path} {refused}");
            }
            assert_eq!(rig.send(export, json!({})).await["text"], before, "{path}");
        }
    }
}
