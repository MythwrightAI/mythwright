//! A council asked for a person, through an agent, under a grant they gave (decision 0029, `std/council` 5): the
//! message the agent says names the council alone, by the one rule both the message route and the council read a
//! name by, and is heard as that person's ask; what the council comes to is told to them. An agent that sits on the
//! council is never heard so, and with no grant an agent is heard as before, only where the council lists it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const APPROVES: &[&str] = &["read", "say", "Looks right.", "say", "DECISION: approve"];

/// A node whose agents' program approves, the project `shop` with its channel, the seat `ann`, the agent `helper`,
/// and the council `review` with `ann` its seat: the channel's id, and each agent's credential.
async fn shop() -> (Rig, String, String, String) {
    let rig = Rig::with("api-councilgranted", |config, _| {
        config.adapters.push(("approves".into(), crate::standin::argv(APPROVES)));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    let channel = rig.read("/api/channels/shop").await["id"].as_str().unwrap().to_string();
    for name in ["ann", "helper"] {
        let agent = json!({ "name": name, "adapter": "approves", "project": "shop", "channel": "shop",
            "scopes": ["channels", "projects:read"] });
        rig.send("/api/agents", agent).await;
    }
    let params = json!({ "channel": "shop", "name": "review", "seats": ["agent:ann"] });
    let applied =
        json!({ "blueprint": "std/council", "key": "council-shop-review", "params": params, "wait": true });
    let (status, applied) = rig.post("/api/apply", applied).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let token =
        |name: &str| std::fs::read_to_string(rig.dir.join(format!("data/slots/{name}/token"))).unwrap();
    let (ann, helper) = (token("ann").trim().to_string(), token("helper").trim().to_string());
    (rig, channel, ann, helper)
}

/// A grant Ada gives `agent` to address the council in `#shop`: its id.
async fn granted(rig: &Rig, agent: &str) -> String {
    let given = rig.send("/api/grants", json!({ "agent": agent, "channel": "shop", "to": "@review" })).await;
    given["id"].as_str().unwrap_or_else(|| panic!("{given}")).to_string()
}

/// What `token` is answered posting `body` in `#shop`, under `grant` where one is said.
async fn post(rig: &Rig, token: &str, grant: Option<&str>, body: &str) -> (StatusCode, Value) {
    let mut asked = rig.client.post(format!("{}/api/channels/shop/messages", rig.url)).bearer_auth(token);
    if let Some(grant) = grant {
        asked = asked.header("x-grant", grant);
    }
    let answer = asked.json(&json!({ "body": body })).send().await.unwrap();
    let status = answer.status();
    (status, answer.json().await.unwrap_or_default())
}

/// The council's session asked by message `id`, once it is begun: what it was started with.
async fn session(rig: &Rig, id: &str) -> Value {
    let key = format!("council-review-{id}");
    let begun = rig.event("instance.started", |event| event.data["key"] == key.as_str()).await;
    let instance = begun.source.instance.clone().unwrap();
    rig.read(&format!("/api/processes/{instance}")).await
}

/// Whether a session of the council was begun by message `id`, read once a later session is known to have begun:
/// what the council heard is heard in order.
async fn begun_by(rig: &Rig, id: &str) -> bool {
    let processes = rig.read("/api/processes?limit=200").await;
    let key = format!("council-review-{id}");
    processes["instances"].as_array().unwrap().iter().any(|one| one["key"] == key.as_str())
}

// §12, the third assumption, first: the council reads a name by the rule the message route holds a grant's message
// to (`talk::channels::mentions`, said on the event as `mentions`), so "exactly `naming`" means the same to both.
#[tokio::test]
async fn the_name_a_council_is_asked_by_is_read_by_the_rule_a_grants_message_is_held_to() {
    let (rig, _, _, helper) = shop().await;
    let grant = granted(&rig, "helper").await;
    // Named another way in its letters, it is the same name to both: let through, and heard.
    let body = "@Review, a look at shop-12?";
    let (status, said) = post(&rig, &helper, Some(&grant), body).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let id = said["id"].as_str().unwrap();
    let event = rig.event("channel.message", |event| event.data["id"] == id).await;
    assert_eq!(event.data["mentions"], json!(kernel::spoken::mentions(body)));
    assert_eq!(event.data["mentions"], json!(["review"]));
    assert_eq!(event.data["naming"], "review");
    session(&rig, id).await;
    // Another name, even one only shown as code, is another member to both: refused before any council hears it.
    let (status, refused) = post(&rig, &helper, Some(&grant), "@review see `@bob`").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, refused) = post(&rig, &helper, Some(&grant), "@review and @design, look").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}

#[tokio::test]
async fn an_agent_asks_a_council_for_a_person_under_a_grant_and_what_it_came_to_is_told_to_them() {
    let (rig, channel, _, helper) = shop().await;
    let grant = granted(&rig, "helper").await;
    let after = rig.mark();
    let (status, said) = post(&rig, &helper, Some(&grant), "@review look at shop-12").await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let id = said["id"].as_str().unwrap();
    let ada = format!("user:{}", rig.read("/api/me").await["account"]["id"].as_str().unwrap());
    let begun = session(&rig, id).await;
    let params = &begun["instance"]["params"];
    assert_eq!(
        (params["asker"].as_str(), params["asker_name"].as_str()),
        (Some(ada.as_str()), Some("Ada · through helper")),
        "{begun}"
    );
    // Asked by Ada, its row says; told to her, the line opening the thread.
    let done = rig
        .event("instance.finished", move |event| {
            event.seq > after
                && event.data["key"].as_str().is_some_and(|key| key.starts_with("council-review-"))
        })
        .await;
    assert_eq!(done.data["outputs"]["came"], "passed", "{:?}", done.data);
    let owner = ada.clone();
    let told = rig
        .event("inbox.told", move |event| {
            event.seq > after && event.data["kind"] == "told" && event.data["owner"] == owner.as_str()
        })
        .await;
    let (_, line) = rig.get(&format!("/api/inbox/{}", told.data["line"].as_str().unwrap_or_default())).await;
    assert!(line.to_string().contains("@review in #shop: Approved"), "{line}");
    let rows = rig.read("/api/collections/shop/council-sessions/records").await;
    let row = &rows["records"][0]["data"];
    assert_eq!(row["asked_by"].as_str(), Some(ada.as_str()), "{rows}");
    // The voucher was never part of whom anything is done as: no instance keeps it with what it acts as.
    let read = |connection: &mut rusqlite::Connection| {
        let mut statement = connection.prepare("SELECT coalesce(principal, '') FROM instance_versions")?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        rows.collect::<rusqlite::Result<Vec<String>>>()
    };
    let kept = rig.node().app.journal.db().call(read).await.unwrap();
    assert!(!kept.is_empty() && kept.iter().all(|one| !one.contains(&grant)), "{kept:?}");
    // Said in the thread, which the agent reads.
    let (status, thread) = rig
        .call(Method::GET, &format!("/api/channels/{channel}/messages?thread={id}"), Some(&helper), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{thread}");
    assert!(thread.to_string().contains("Approved"), "{thread}");
}

#[tokio::test]
async fn a_seat_asking_under_a_grant_is_not_heard_and_with_no_grant_an_agent_is_heard_as_before() {
    let (rig, _, ann, helper) = shop().await;
    // The seat, under a grant of its own: let through by the route, never heard by the council it sits on.
    let theirs = granted(&rig, "ann").await;
    let (status, seat) = post(&rig, &ann, Some(&theirs), "@review is my own work right?").await;
    assert_eq!(status, StatusCode::OK, "{seat}");
    // An agent it does not list, with no grant: not heard, as in version 4.
    let (status, plain) = post(&rig, &helper, None, "@review look at shop-12").await;
    assert_eq!(status, StatusCode::OK, "{plain}");
    // Ada asks after both; her session begun, neither of theirs was.
    let ada = rig.send("/api/channels/shop/messages", json!({ "body": "@review and now?" })).await;
    session(&rig, ada["id"].as_str().unwrap()).await;
    assert!(
        !begun_by(&rig, seat["id"].as_str().unwrap()).await,
        "a seat's own ask through a grant is not heard"
    );
    assert!(!begun_by(&rig, plain["id"].as_str().unwrap()).await, "an agent it does not list is not heard");
}
