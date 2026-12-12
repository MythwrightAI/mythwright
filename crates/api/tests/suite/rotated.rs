//! Seats that rotate (card 1076, P7 of `docs/design/councils.md`): a seat is a named agent, `role:<word>` (any agent
//! of that role) or `among:<name> <name> …` (one of a list), and who sits in each is drawn once a session, before any
//! question, by `agent.draw` (`pick`: `random`, its usual, or `first`, `turn`, `least`, `rank`). Never the same agent
//! twice in a session; too few agents leave a seat unanswered at once, never waiting; the captain is never drawn; a
//! blind council never draws an agent that cannot sit blind; named seats that repeat an agent are refused. Two
//! sessions at once hand an agent its ballots in one seat channel (card 1334).

#![cfg(unix)]

use serde_json::{Value, json};

use crate::Rig;
use crate::kept_agents::holder;
use crate::sat::{council, ended, rows_of, say, shop, thread};

const APPROVES: &[&str] = &["read", "say", "Fine.", "say", "DECISION: approve"];

/// A node whose agents answer as `APPROVES`, each on a program of its name, behind walls where `walled`.
async fn node(label: &str, walled: bool, names: &[&'static str]) -> Rig {
    let names: Vec<&'static str> = names.to_vec();
    let rig = Rig::with(label, move |config, dir| {
        if walled {
            config.walls = Some(api::Walls::Held(holder(dir)));
        }
        for name in &names {
            config.adapters.push((name.to_string(), crate::standin::argv(APPROVES)));
        }
    })
    .await;
    Rig::owned(rig).await
}

/// An agent of the shop of `role`, on the program of its name, with or without a wall.
async fn agent(rig: &Rig, name: &str, role: &str, wall: bool) {
    let made = json!({ "name": name, "adapter": name, "project": "shop", "role": role, "wall": wall });
    rig.send("/api/agents", made).await;
}

/// Who sat each seat of each session, by the session's row: its ballots' titles in seat order.
async fn sat(rig: &Rig) -> Vec<Vec<String>> {
    let sessions = rows_of(rig, "council-sessions").await;
    let ballots = rows_of(rig, "council-ballots").await;
    let read = rig.read("/api/collections/shop/council-sessions/records").await;
    let mut ids: Vec<(i64, String)> = read["records"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| {
            (one["number"].as_i64().unwrap_or_default(), one["id"].as_str().unwrap_or_default().to_string())
        })
        .collect();
    ids.sort();
    assert_eq!(ids.len(), sessions.len());
    ids.iter()
        .map(|(_, id)| {
            let mut of: Vec<(i64, String)> = ballots
                .iter()
                .filter(|one| one["session"] == id.as_str())
                .map(|one| {
                    (
                        one["seat"].as_i64().unwrap_or_default(),
                        one["title"].as_str().unwrap_or_default().to_string(),
                    )
                })
                .collect();
            of.sort();
            of.into_iter().map(|(_, who)| who).collect()
        })
        .collect()
}

#[tokio::test]
async fn seats_of_a_role_are_drawn_once_a_session_never_the_same_agent_twice_and_never_the_captain() {
    let rig = node("api-rotated-role", false, &["r1", "r2", "r3", "cleo"]).await;
    let (_, channel) = shop(&rig, &[]).await;
    for name in ["r1", "r2", "r3", "cleo"] {
        agent(&rig, name, "reviewer", true).await;
    }
    let seats = json!(["role:reviewer", "role:reviewer", "among:r1 r2 r3"]);
    let applied = council(&rig, json!({ "seats": seats, "reporter": "agent:cleo", "blind": "no" })).await;
    assert!(applied["instance"].is_string(), "{applied}");
    for nth in 0..4 {
        let after = rig.mark();
        say(&rig, &channel, &format!("@review look at shop-12, round {nth}")).await;
        let came = ended(&rig, after).await;
        assert_eq!(came["outputs"]["came"], "passed", "{came}");
    }
    let all = sat(&rig).await;
    assert_eq!(all.len(), 4, "{all:?}");
    for (nth, seated) in all.iter().enumerate() {
        let mut once = seated.clone();
        once.sort();
        once.dedup();
        assert_eq!((seated.len(), once.len()), (3, 3), "session {nth}: {seated:?}");
        assert!(!seated.contains(&"cleo".to_string()), "the captain is never drawn: {seated:?}");
    }
}

#[tokio::test]
async fn too_few_agents_leave_a_seat_unanswered_at_once_and_named_seats_that_repeat_an_agent_are_refused() {
    let rig = node("api-rotated-few", false, &["r1", "r2"]).await;
    let (_, channel) = shop(&rig, &[]).await;
    for name in ["r1", "r2"] {
        agent(&rig, name, "reviewer", true).await;
    }
    let applied = council(&rig, json!({ "seats": ["agent:r1", "agent:r1"], "blind": "no" })).await;
    assert!(applied.to_string().contains("`agent:r1` sits on the council twice"), "{applied}");
    let seats = json!(["role:reviewer", "role:reviewer", "role:reviewer"]);
    council(&rig, json!({ "seats": seats, "blind": "no", "pick": "first" })).await;
    let after = rig.mark();
    let root = say(&rig, &channel, "@review look at shop-12").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["figures"]["seats"], 3, "{came}");
    assert_eq!(came["outputs"]["figures"]["approved"], 2, "{came}");
    let said = thread(&rig, &channel, &root).await;
    assert!(
        said.last().unwrap().contains("could not answer: no agent of `reviewer` apart from the other seats"),
        "{said:?}"
    );
    let seated = sat(&rig).await;
    assert_eq!(seated, vec![vec!["r1".to_string(), "r2".to_string()]], "{seated:?}");
}

#[tokio::test]
async fn a_blind_council_never_draws_an_agent_that_cannot_sit_blind_and_two_sessions_at_once_both_proceed() {
    let rig = node("api-rotated-blind", true, &["r1", "r2", "r3"]).await;
    let (_, channel) = shop(&rig, &[]).await;
    agent(&rig, "r1", "reviewer", true).await;
    agent(&rig, "r2", "reviewer", false).await;
    agent(&rig, "r3", "reviewer", true).await;
    let applied = council(&rig, json!({ "seats": ["role:reviewer", "role:reviewer"], "blind": "yes" })).await;
    assert!(applied["instance"].is_string(), "{applied}");
    let after = rig.mark();
    say(&rig, &channel, "@review look at shop-12, one").await;
    say(&rig, &channel, "@review look at shop-12, two").await;
    let mut ended_keys: Vec<Value> = Vec::new();
    for _ in 0..2 {
        let seen = ended_keys.clone();
        let done = rig
            .event("instance.finished", move |event| {
                event.seq > after
                    && event.data["key"].as_str().is_some_and(|key| key.starts_with("council-review-"))
                    && !seen.contains(&event.data["key"])
            })
            .await;
        ended_keys.push(done.data["key"].clone());
    }
    for seated in sat(&rig).await {
        let mut seated = seated.clone();
        seated.sort();
        assert_eq!(seated, ["r1", "r3"], "never r2, which has no wall: {seated:?}");
    }
    // Both sessions handed r1 and r3 their ballots at once, and each agent has one seat channel (card 1334).
    let (_, listed) = rig.get("/api/channels").await;
    let titled = |title: &str| {
        listed["channels"].as_array().into_iter().flatten().filter(|one| one["title"] == title).count()
    };
    assert_eq!((titled("@review in #shop · r1"), titled("@review in #shop · r3")), (1, 1), "{listed}");
}
