//! A council's captain (card 1076, P6 of `docs/design/councils.md`; the owner: "a council captain to manage the
//! coordinating (not voting), with pushback welcome"). `reporter = agent:<name>` has that agent asked once the last
//! question has closed, handed every ballot of the session (by seat name, or by number where `captain_sees =
//! numbered`), in a thread of the room or, blind, in a channel kept to it; what it writes is said by the council under
//! the count, marked as the captain's, and changes nothing of the count. A captain that fails leaves the bot's report,
//! with one line saying why. `report = count` leaves the seats' reasons out of what the asking thread is told. What
//! the captain wrote, or why it wrote nothing, is kept on its session's row of Council sessions (card 1334).

#![cfg(unix)]

use reqwest::Method;
use serde_json::{Value, json};

use crate::Rig;
use crate::kept_agents::holder;
use crate::sat::{REJECTS, council, ended, room_of, room_said, rows_of, say, shop, thread};

fn program(does: &[&str]) -> Vec<String> {
    does.iter().map(|one| one.to_string()).collect()
}

/// A node with an agent's program for each of `programs`, its agents behind a wall where `walled`.
async fn node(label: &str, walled: bool, programs: Vec<(&'static str, Vec<String>)>) -> Rig {
    let rig = Rig::with(label, move |config, dir| {
        if walled {
            config.walls = Some(api::Walls::Held(holder(dir)));
        }
        for (name, does) in &programs {
            let does: Vec<&str> = does.iter().map(String::as_str).collect();
            config.adapters.push((name.to_string(), crate::standin::argv(&does)));
        }
    })
    .await;
    Rig::owned(rig).await
}

const APPROVES: &[&str] = &["read", "say", "The cart adds up.", "say", "DECISION: approve"];
/// A captain that pushes back on the seats, in its own words.
const PUSHES_BACK: &[&str] =
    &["read", "say", "Bo misread the total: I would have approved it. The count stands."];

/// What each of an agent's turns was asked, oldest first, as the owner is shown them.
async fn prompts(rig: &Rig, slot: &str) -> Vec<String> {
    let (_, turns) = rig.get(&format!("/api/agents/{slot}/turns")).await;
    let mut all: Vec<Value> = turns["turns"].as_array().cloned().unwrap_or_default();
    all.sort_by_key(|one| one["created"].as_i64());
    all.iter().map(|one| one["prompt"].as_str().unwrap_or_default().to_string()).collect()
}

#[tokio::test]
async fn a_captain_is_handed_every_ballot_and_its_words_are_said_under_the_count_which_they_do_not_change() {
    let programs = vec![("ann", program(APPROVES)), ("bo", program(REJECTS)), ("cleo", program(PUSHES_BACK))];
    let rig = node("api-captained-words", false, programs).await;
    let (_, channel) = shop(&rig, &["ann", "bo", "cleo"]).await;
    let params = json!({ "seats": ["agent:ann", "agent:bo"], "reporter": "agent:cleo", "blind": "no" });
    let applied = council(&rig, params).await;
    assert!(applied["instance"].is_string(), "{applied}");
    let after = rig.mark();
    let root = say(&rig, &channel, "@review look at shop-12").await;
    let came = ended(&rig, after).await;
    // The count is the seats', whatever the captain thinks of it.
    assert_eq!(came["outputs"]["came"], "failed", "{came}");
    let said = thread(&rig, &channel, &root).await;
    let last = said.last().unwrap();
    let count = last.find("Not approved: 1 of 2 chose `approve`").unwrap_or_else(|| panic!("{last}"));
    let captain = last.find("From the captain, cleo").unwrap_or_else(|| panic!("{last}"));
    let words = last.find("Bo misread the total").unwrap_or_else(|| panic!("{last}"));
    assert!(count < captain && captain < words, "the count above the captain's words: {last}");
    assert!(last.contains("- bo (reject): The total is wrong."), "{last}");
    // It was asked in a thread of the room, handed every ballot by seat name, and answered there.
    let room = room_of(&rig, "shop-review-room").await;
    let room_said = room_said(&rig, &room).await;
    let asked = room_said
        .iter()
        .find(|(top, _)| top.contains("For the captain, cleo"))
        .expect("the captain's ballot");
    assert!(asked.1.iter().any(|one| one.starts_with("agent:cleo: Bo misread the total")), "{asked:?}");
    let handed = prompts(&rig, "cleo").await;
    assert!(
        handed[0].contains("ann (approve): The cart adds up.")
            && handed[0].contains("bo (reject): The total is wrong."),
        "{handed:?}"
    );
    assert!(handed[0].contains("you do not vote"), "{handed:?}");

    // Numbered, it is handed each seat by its number alone; the count stands as before.
    let params = json!({ "seats": ["agent:ann", "agent:bo"], "reporter": "agent:cleo", "captain_sees": "numbered", "blind": "no" });
    council(&rig, params).await;
    let after = rig.mark();
    say(&rig, &channel, "@review look at shop-12 again").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "failed", "{came}");
    let handed = prompts(&rig, "cleo").await;
    assert!(handed[1].contains("Seat 2 (reject): The total is wrong."), "{handed:?}");
    assert!(!handed[1].contains("- ann (") && !handed[1].contains("- bo ("), "{handed:?}");
}

#[tokio::test]
async fn a_captain_that_fails_leaves_the_bots_report_with_a_line_saying_why_and_count_leaves_reasons_out() {
    let fails = program(&["read", "err", "it fell over", "exit", "3"]);
    let programs = vec![("ann", program(APPROVES)), ("bo", program(REJECTS)), ("cleo", fails)];
    let rig = node("api-captained-failed", false, programs).await;
    let (_, channel) = shop(&rig, &["ann", "bo", "cleo"]).await;
    let params = json!({ "seats": ["agent:ann", "agent:bo"], "reporter": "agent:cleo", "report": "count", "blind": "no" });
    let applied = council(&rig, params).await;
    assert!(applied["instance"].is_string(), "{applied}");
    let after = rig.mark();
    let root = say(&rig, &channel, "@review look at shop-12").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "failed", "{came}");
    let said = thread(&rig, &channel, &root).await;
    let last = said.last().unwrap();
    assert!(last.starts_with("council:review: Not approved: 1 of 2 chose `approve`"), "{last}");
    assert!(last.contains("The captain, cleo, wrote nothing:"), "{last}");
    // The count and each seat's word, its reasons left in the ballots.
    assert!(last.contains("- bo (reject)") && !last.contains("The total is wrong."), "{last}");
}

#[tokio::test]
async fn a_blind_councils_captain_is_asked_in_a_channel_kept_to_it() {
    let programs = vec![("ann", program(APPROVES)), ("bo", program(REJECTS)), ("cleo", program(PUSHES_BACK))];
    let rig = node("api-captained-blind", true, programs).await;
    let (_, channel) = shop(&rig, &["ann", "bo", "cleo"]).await;
    let params = json!({ "seats": ["agent:ann", "agent:bo"], "reporter": "agent:cleo", "blind": "yes" });
    let applied = council(&rig, params).await;
    assert!(applied["instance"].is_string(), "{applied}");
    let after = rig.mark();
    let root = say(&rig, &channel, "@review look at shop-12").await;
    ended(&rig, after).await;
    let said = thread(&rig, &channel, &root).await;
    assert!(said.last().unwrap().contains("From the captain, cleo"), "{said:?}");
    // Its channel is kept to it and whoever applied the council, and its turn's words are that channel's.
    let (_, channels) = rig.get("/api/channels").await;
    let hers = channels["channels"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|one| one["title"] == "@review in #shop · cleo")
        .cloned()
        .unwrap_or_else(|| panic!("{channels}"));
    assert_eq!(hers["kept"], true, "{hers}");
    let id = hers["id"].as_str().unwrap_or_default();
    let top = rig.read(&format!("/api/channels/{id}/messages")).await;
    assert!(top.to_string().contains("For the captain, cleo"), "{top}");
    // An agent with the usual scopes, on no council, is shown its turns without their words.
    let dan = json!({ "name": "dan", "adapter": "builtin", "project": "shop", "scopes": kernel::principal::AGENT_SCOPES });
    rig.send("/api/agents", dan).await;
    let dan = std::fs::read_to_string(rig.dir.join("data/slots/dan/token")).unwrap();
    let (_, turns) = rig.call(Method::GET, "/api/agents/cleo/turns", Some(dan.trim()), None).await;
    assert_eq!(turns["turns"][0]["kept_from"], true, "{turns}");
    assert!(!turns.to_string().contains("Bo misread the total"), "{turns}");
    // Nothing of the room is its.
    let room = room_of(&rig, "shop-review-room").await;
    assert!(room_said(&rig, &room).await.iter().all(|(top, _)| !top.contains("For the captain")));
}

#[tokio::test]
async fn what_a_captain_writes_or_why_it_wrote_nothing_is_kept_on_its_sessions_row_read_as_the_rest_of_it_is()
{
    // Card 1334: the captain's words were said in the asking thread and kept in no table.
    let fails = program(&[
        "read",
        "where",
        "second look",
        "(",
        "err",
        "it fell over",
        "exit",
        "3",
        ")",
        "say",
        PUSHES_BACK[2],
    ]);
    let programs = vec![("ann", program(APPROVES)), ("bo", program(REJECTS)), ("cleo", fails)];
    let rig = node("api-captained-kept", false, programs).await;
    let (_, channel) = shop(&rig, &["ann", "bo", "cleo"]).await;
    let params = json!({ "seats": ["agent:ann", "agent:bo"], "reporter": "agent:cleo", "blind": "no" });
    let applied = council(&rig, params).await;
    assert!(applied["instance"].is_string(), "{applied}");
    for asked in ["@review look at shop-12", "@review a second look at shop-12"] {
        let after = rig.mark();
        say(&rig, &channel, asked).await;
        ended(&rig, after).await;
    }
    let sessions = rows_of(&rig, "council-sessions").await;
    assert_eq!(sessions.len(), 2, "{sessions:?}");
    assert_eq!(sessions[0]["captain"], "cleo", "{sessions:?}");
    assert!(
        sessions[0]["captain_said"].as_str().is_some_and(|said| said.starts_with("Bo misread the total")),
        "{sessions:?}"
    );
    assert!(
        sessions[1]["captain_said"].as_str().is_some_and(|said| said.starts_with("wrote nothing: ")),
        "{sessions:?}"
    );
    // Kept as the rest of the table is: an agent that does not hold private:councils reads none of it.
    let dan = json!({ "name": "dan", "adapter": "builtin", "project": "shop", "scopes": kernel::principal::AGENT_SCOPES });
    rig.send("/api/agents", dan).await;
    let dan = std::fs::read_to_string(rig.dir.join("data/slots/dan/token")).unwrap();
    let path = "/api/collections/shop/council-sessions/records";
    let (_, read) = rig.call(Method::GET, path, Some(dan.trim()), None).await;
    assert!(!read.to_string().contains("Bo misread the total"), "{read}");
}
