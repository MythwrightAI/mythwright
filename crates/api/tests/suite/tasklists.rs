//! What somebody in a channel is doing just now: an agent's list of tasks
//! for its turn, as its program says it (`agent.planned`), and an agent
//! asked to keep one (`steps`); and a person writing there (`channel.typing`).
//!
//! The fleet that ships works a card with a worker whose program is the
//! stand-in, under a package that says how it tells its plan: the plan as
//! it begins, the plan again with the first task done and the next being
//! done, waiting at a hold between, and its answer. Each plan is said to
//! whoever follows the agents, whole, as it changes; the row's `steps`
//! is the worker's setting, which is asked of nothing else.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::fleets::{add, shop};
use crate::lanes::move_card;
use crate::{Rig, hold, let_go};

/// A package whose program is the stand-in doing `words`: a line of JSON
/// with a `plan` is its list of tasks, and one with a `text` its answer.
fn package(words: &[&str]) -> String {
    let args: Vec<String> = words.iter().map(|word| json!(word).to_string()).collect();
    format!(
        "extension: planner\ntitle: planner\ndescription: Not a real agent.\nagent:\n  models:\n    list:\n      - {{ id: quick, default: true }}\n  program: {program}\n  \
         args:\n    - [{args}]\n  input: ${{ turn.prompt }}\n  output:\n    - when: ${{ event.plan != null }}\n      \
         plan:\n        tasks: ${{ event.plan }}\n        words: ${{ task.what }}\n        state: ${{ task.state }}\n    \
         - when: ${{ event.text != null }}\n      reply: ${{ event.text }}\n",
        program = json!(crate::STANDIN),
        args = args.join(", "),
    )
}

fn plan(tasks: &[(&str, &str)]) -> String {
    let tasks: Vec<Value> =
        tasks.iter().map(|(what, state)| json!({ "what": what, "state": state })).collect();
    json!({ "plan": tasks }).to_string()
}

/// A plan as an event says it: each task's words and state.
fn told(event: &Value) -> Vec<String> {
    let tasks = event["tasks"].as_array().unwrap();
    tasks
        .iter()
        .map(|task| format!("{} {}", task["words"].as_str().unwrap(), task["state"].as_str().unwrap()))
        .collect()
}

#[tokio::test]
async fn a_workers_plan_is_said_whole_each_time_its_program_changes_it_and_its_row_says_whether_it_is_asked_for_one()
 {
    let rig = Rig::owned(Rig::with("api-planned", |_, _| {}).await).await;
    let first = rig.dir.join("hold-first");
    hold(&first);
    let begun =
        plan(&[("Read the card", "doing"), ("Change the file", "pending"), ("Run the tests", "pending")]);
    let on = plan(&[("Read the card", "done"), ("Change the file", "doing"), ("Run the tests", "pending")]);
    let answer = json!({ "text": "I changed a file." }).to_string();
    let first_at = first.to_string_lossy().into_owned();
    let words = [
        "swallow",
        "say",
        &begun,
        "say",
        &begun,
        "held",
        &first_at,
        "worker",
        "say",
        &on,
        "append",
        "CHANGES.md",
        "changed",
        "say",
        &answer,
    ];
    let looks = json!({ "text": "It does what the card asks.\nDECISION: approve" }).to_string();
    let looker = package(&["swallow", "say", &looks]).replace("planner", "looker");
    for source in [package(&words), looker] {
        rig.send("/api/packages", json!({ "source": source })).await;
    }
    let rows = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "planner", "steps": "on" },
        { "title": "reviewer", "role": "reviewer", "count": 1, "adapter": "looker", "permission": "read" },
    ]);
    shop(&rig, json!({ "agents": rows })).await;
    let agents = rig.read("/api/agents").await;
    let of = |name: &str| {
        agents["agents"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned().unwrap()
    };
    assert_eq!(of("shop-worker-1")["steps"], true, "the row's `steps` is its agent's: {agents:#}");
    assert_eq!(of("shop-reviewer-1")["steps"], false, "and one whose row says nothing is not asked");

    let mut seen = rig.follow("agent.planned");
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let said = crate::soon("the worker's plan", seen.next()).await.unwrap();
    assert_eq!(said.data["slot"], "shop-worker-1");
    assert_eq!(told(&said.data), ["Read the card doing", "Change the file pending", "Run the tests pending"]);
    assert!(said.data["turn"].as_str().is_some_and(|turn| !turn.is_empty()), "{said:?}");
    assert_eq!(said.data["project"], "shop", "said of its project, as all said of its agent is");

    assert_eq!(said.data["source"], "package");
    // A page opened now, while its turn runs, reads which card it is on, and the list its program said, whole.
    let agents = rig.read("/api/agents").await;
    let worker =
        agents["agents"].as_array().unwrap().iter().find(|one| one["name"] == "shop-worker-1").unwrap();
    assert_eq!(
        (&worker["working"]["turn"], &worker["working"]["card"]),
        (&said.data["turn"], &json!(id)),
        "{worker:#}"
    );
    let live = rig.read("/api/agents/shop-worker-1/working").await;
    let path = rig.read(&format!("/api/board/items/{id}/path")).await;
    for (place, lists) in [("its agent's", &live["working"]), ("its card's", &path["plans"])] {
        assert_eq!(lists.as_array().map(Vec::len), Some(1), "{place}: {lists:#}");
        assert_eq!(told(&lists[0]), told(&said.data), "{place}: {lists:#}");
        assert_eq!(
            (&lists[0]["turn"], &lists[0]["source"], &lists[0]["live"]),
            (&said.data["turn"], &json!("package"), &json!(true)),
            "{place}: {lists:#}"
        );
    }
    let token = std::fs::read_to_string(rig.dir.join("data/slots/shop-worker-1/token")).unwrap();
    let (status, manual) = rig
        .call(
            Method::POST,
            "/api/agent/working",
            Some(token.trim()),
            Some(json!({"action":"doing","line":3})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{manual}");
    assert_eq!(manual["plan"]["line"], "Run the tests, 3 of 3");
    let changed = crate::soon("the agent changing its package list", seen.next()).await.unwrap();
    assert_eq!(changed.data["source"], "agent");
    assert_eq!(changed.data["turn"], said.data["turn"]);
    let_go("the worker at its first task", &first).await;
    let again = crate::soon("the worker's plan changed", seen.next()).await.unwrap();
    assert_eq!(
        told(&again.data),
        ["Read the card done", "Change the file doing", "Run the tests pending"],
        "the same plan said twice is said once, and a change is said whole"
    );
    assert_eq!(again.data["source"], "package");
    assert_eq!(again.data["turn"], said.data["turn"]);
}

#[tokio::test]
async fn a_person_writing_in_a_channel_is_said_to_everybody_there_and_one_who_may_only_read_it_is_not() {
    let rig = Rig::new().await;
    let channel = rig.send("/api/channels", json!({ "name": "general" })).await;
    let id = channel["id"].as_str().unwrap().to_string();
    let mut heard = rig.follow("channel.typing");
    rig.send(&format!("/api/channels/{id}/typing"), json!({})).await;
    let said = crate::soon("somebody said to be typing", heard.next()).await.unwrap();
    assert_eq!(
        (said.data["channel"].as_str(), said.data["by_name"].as_str()),
        (Some(id.as_str()), Some("Ada")),
        "{said:?}"
    );
    assert!(said.data.get("thread").is_none(), "in the channel itself, no thread is named: {said:?}");
    rig.send(&format!("/api/channels/{id}/typing"), json!({ "thread": "m-1" })).await;
    let under = crate::soon("somebody said to be typing in a thread", heard.next()).await.unwrap();
    assert_eq!(under.data["thread"], "m-1");

    // Whoever may only read channels is not said to write in one.
    let reads = crate::held::key(&rig, &["channels:read"]).await;
    let path = format!("/api/channels/{id}/typing");
    let (status, refused) = rig.call(Method::POST, &path, Some(&reads), Some(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}
