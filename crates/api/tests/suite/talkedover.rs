//! A council's discussion (card 1076, P5 of `docs/design/councils.md`): `none`, each seat answers alone; `always`, its
//! agents talk it over in a thread of the room first, as `mode = discuss` did; `asked`, a first question, a verdict,
//! asks each seat whether to talk it over, and more than half saying so, they do. A blind council talks it over in the
//! room too, which anybody who reads channels reads, and each seat's vote after it is a ballot in its own channel that
//! carries the room's thread as it stood, since that thread remembers nothing of the room. A question of a procedure
//! of one's own says its own discussion.

#![cfg(unix)]

use serde_json::{Value, json};

use crate::Rig;
use crate::kept_agents::holder;
use crate::sat::{council, ended, room_of, room_said, rows_of, say, shop, thread};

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

/// A seat that, asked whether to talk it over, says `whether` (unless what was asked says `alone please`, when it
/// says `alone_please`); talking it over, says `talks` and agrees; and voting, approves.
fn seat(whether: &str, alone_please: &str, talks: &str) -> Vec<String> {
    program(&[
        "read",
        "where",
        "alone please",
        "(",
        "where",
        "whether to talk it over",
        "(",
        "say",
        "As I said.",
        "say",
        &format!("DECISION: {alone_please}"),
        ")",
        "say",
        "Approved, alone.",
        "say",
        "DECISION: approve",
        ")",
        "where",
        "whether to talk it over",
        "(",
        "say",
        "Worth a word first.",
        "say",
        &format!("DECISION: {whether}"),
        ")",
        "where",
        "This is turn",
        "(",
        "say",
        talks,
        "say",
        "DECISION: agree",
        ")",
        "say",
        "Approved, having heard them.",
        "say",
        "DECISION: approve",
    ])
}

#[tokio::test]
async fn a_council_that_asks_first_talks_it_over_where_more_than_half_choose_to_and_a_split_is_no_discussion()
{
    let (ann, bo) = (seat("talk", "talk", "Ann thinks it right."), seat("talk", "alone", "Bo agrees."));
    let rig = node("api-discussed-asked", false, vec![("ann", ann), ("bo", bo)]).await;
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    let applied = council(&rig, json!({ "seats": ["agent:ann", "agent:bo"], "discussion": "asked" })).await;
    assert!(applied["instance"].is_string(), "{applied}");

    // Both choose to talk: a thread of the room, then each votes there.
    let after = rig.mark();
    let root = say(&rig, &channel, "@review look at shop-12").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "passed", "{came}");
    let asking = thread(&rig, &channel, &root).await;
    assert!(asking.iter().any(|one| one.contains("after choosing whether to talk it over")), "{asking:?}");
    assert!(
        asking.last().unwrap().contains("Talk it over first: Approved: 2 of 2 chose `talk`"),
        "{asking:?}"
    );
    let room = room_of(&rig, "shop-review-room").await;
    let said = room_said(&rig, &room).await;
    let talked: Vec<&(String, Vec<String>)> =
        said.iter().filter(|(top, _)| top.contains("Talking over what")).collect();
    assert_eq!(talked.len(), 1, "{said:?}");
    let under = &talked[0].1;
    assert!(under.iter().any(|one| one.starts_with("agent:ann: Ann thinks it right.")), "{under:?}");
    assert!(
        under.iter().filter(|one| one.contains("Approved, having heard them.")).count() == 2,
        "{under:?}"
    );
    // The choice was a question like any, its ballots kept.
    let ballots = rows_of(&rig, "council-ballots").await;
    let whether = ballots.iter().filter(|one| one["format"] == "verdict: talk or alone").count();
    assert_eq!(whether, 2, "{ballots:?}");

    // One of two chooses to talk: more than half did not, and nobody talks it over.
    let after = rig.mark();
    let root = say(&rig, &channel, "@review look at shop-12, alone please").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "passed", "{came}");
    let asking = thread(&rig, &channel, &root).await;
    assert!(
        asking.last().unwrap().contains("Talk it over first: Not approved: 1 of 2 chose `talk`"),
        "{asking:?}"
    );
    let said = room_said(&rig, &room).await;
    let talked = said.iter().filter(|(top, _)| top.contains("Talking over what")).count();
    assert_eq!(talked, 1, "no second talk: {said:?}");
}

#[tokio::test]
async fn a_blind_council_talks_it_over_in_its_room_and_each_seats_vote_is_a_ballot_in_its_own_channel_carrying_that_thread()
 {
    let (ann, bo) =
        (seat("talk", "talk", "The quince ledger balances."), seat("talk", "talk", "The cart counts twice."));
    let rig = node("api-discussed-blind", true, vec![("ann", ann), ("bo", bo)]).await;
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    let params = json!({ "seats": ["agent:ann", "agent:bo"], "blind": "yes", "discussion": "always" });
    let applied = council(&rig, params).await;
    assert!(applied["instance"].is_string(), "blind and talking it over: {applied}");
    let after = rig.mark();
    say(&rig, &channel, "@review look at shop-12").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "passed", "{came}");
    // The talk, in the room.
    let room = room_of(&rig, "shop-review-room").await;
    let said = room_said(&rig, &room).await;
    let talk = said.iter().find(|(top, _)| top.contains("Talking over what")).expect("a talk in the room");
    assert!(talk.1.iter().any(|one| one.contains("The cart counts twice.")), "{talk:?}");
    assert!(
        !talk.1.iter().any(|one| one.contains("Approved, having heard them.")),
        "no vote in the room: {talk:?}"
    );
    // Each vote, in the seat's own channel: its ballot carries what the room said, and its answer is there.
    let (_, channels) = rig.get("/api/channels").await;
    let hers = channels["channels"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|one| one["title"] == "@review in #shop · ann")
        .and_then(|one| one["id"].as_str())
        .unwrap_or_else(|| panic!("{channels}"))
        .to_string();
    let top = rig.read(&format!("/api/channels/{hers}/messages")).await;
    let ballot: Value =
        top["messages"].as_array().cloned().unwrap_or_default().into_iter().next().unwrap_or_default();
    let body = ballot["body"].as_str().unwrap_or_default();
    assert!(
        body.contains("The cart counts twice.") && body.contains("The quince ledger balances."),
        "{ballot}"
    );
    let under = thread(&rig, &hers, ballot["id"].as_str().unwrap_or_default()).await;
    assert!(under.iter().any(|one| one.starts_with("agent:ann: Approved, having heard them.")), "{under:?}");
}

/// A procedure of one's own of two questions, the second talked over first.
const TALKED_SECOND: &str = r#"
var HANDED = ["channel", "channel_name", "root", "asked", "asker", "asker_name", "council", "seats", "mode", "outcome",
  "needed", "yes", "no", "scale", "turns", "within", "waits", "project", "sessions", "seats_table", "room", "room_name",
  "ballots", "blind", "memory", "pass", "least", "discussion"];
var KINDS = { seats: "list", needed: "number", scale: "number", turns: "number", ballots: "flag", blind: "flag", pass: "number", least: "number" };
var meta = {
  name: "talked-second",
  takes: HANDED.map(function (name) {
    var take = { name: name, kind: KINDS[name] || "text" };
    take["default"] = KINDS[name] === "list" ? [] : KINDS[name] === "number" ? 0 : KINDS[name] === "flag" ? false : "";
    return take;
  }),
  ends: ["done"],
  cases: [{ name: "calls the session", view: { about: { root: "m1" }, done: [] }, answer: { do: [{ key: "session", do: "call", with: { blueprint: "std/council-session", as: "q-m1",
    with: { root: "m1", questions: [{ words: "", outcome: "verdict", leads: { passed: 2 } }, { words: "Now say what you make of it.", outcome: "summary", discussion: "always" }] } } }] } }],
};
function next(view) {
  var about = view.about || {};
  var handed = {};
  HANDED.forEach(function (name) { if (about[name] !== undefined) handed[name] = about[name]; });
  handed.questions = [{ words: "", outcome: "verdict", leads: { passed: 2 } }, { words: "Now say what you make of it.", outcome: "summary", discussion: "always" }];
  var asked = { key: "session", do: "call", with: { blueprint: "std/council-session", as: "q-" + about.root, with: handed } };
  var done = (view.done || []).filter(function (one) { return one.key === "session"; })[0];
  if (!done || done.status === "in hand") return { do: [asked] };
  if (done.status === "failed") return { do: [asked, { key: "failed", do: "fail", with: { message: done.why || "" } }] };
  return { end: "done", said: done.output || {} };
}
"#;

#[tokio::test]
async fn a_question_of_a_procedure_says_its_own_discussion_and_its_talk_is_its_own() {
    let (ann, bo) = (seat("talk", "talk", "Ann on the second."), seat("talk", "talk", "Bo on the second."));
    let rig = node("api-discussed-question", false, vec![("ann", ann), ("bo", bo)]).await;
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    rig.send("/api/blueprints", json!({ "source": TALKED_SECOND, "file": "talked-second.js" })).await;
    let applied =
        council(&rig, json!({ "seats": ["agent:ann", "agent:bo"], "procedure": "talked-second" })).await;
    assert!(applied["instance"].is_string(), "{applied}");
    let after = rig.mark();
    let root = say(&rig, &channel, "@review look at shop-12").await;
    let came = ended(&rig, after).await;
    let asked: Vec<&str> = came["outputs"]["questions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|one| one["came"].as_str())
        .collect();
    assert_eq!(asked, ["passed", "answered"], "{came}");
    // The first answered alone; the second was talked over first, by turns asked by words of its own.
    let word = format!("{root}:q2-turn-1");
    rig.event("agent.turn.queued", move |event| event.data["asking"] == word.as_str()).await;
    let room = room_of(&rig, "shop-review-room").await;
    let said = room_said(&rig, &room).await;
    let talks: Vec<&(String, Vec<String>)> =
        said.iter().filter(|(top, _)| top.contains("Talking over what")).collect();
    assert_eq!(talks.len(), 1, "{said:?}");
    assert!(talks[0].1.iter().any(|one| one.contains("Bo on the second.")), "{talks:?}");
}

#[tokio::test]
async fn a_blind_seats_vote_carries_the_rooms_talk_as_it_stood_with_what_a_person_said_there() {
    // Card 1334: the thread a blind ballot carried was the talk turns' replies alone, so what a person said in the
    // room's talk never reached a seat voting in its own channel.
    let mut at = None;
    let rig = Rig::with("api-discussed-person", |config, dir| {
        config.walls = Some(api::Walls::Held(holder(dir)));
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let (began, hold) = (file("began-ann"), file("hold-ann"));
        let ann = program(&[
            "read",
            "where",
            "This is turn",
            "(",
            "tell",
            &began,
            "began",
            "held",
            &hold,
            "ann",
            "say",
            "The quince ledger balances.",
            "say",
            "DECISION: agree",
            ")",
            "say",
            "Approved, having heard them.",
            "say",
            "DECISION: approve",
        ]);
        let bo = seat("talk", "talk", "The cart counts twice.");
        for (name, does) in [("ann", ann), ("bo", bo)] {
            let does: Vec<&str> = does.iter().map(String::as_str).collect();
            config.adapters.push((name.to_string(), crate::standin::argv(&does)));
        }
        at = Some(dir.to_path_buf());
    })
    .await;
    let rig = Rig::owned(rig).await;
    let at = at.unwrap();
    let hold = at.join("hold-ann");
    crate::hold(&hold);
    let mut began = crate::Listening::at(&at.join("began-ann"));
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    let params = json!({ "seats": ["agent:ann", "agent:bo"], "blind": "yes", "discussion": "always" });
    let applied = council(&rig, params).await;
    assert!(applied["instance"].is_string(), "{applied}");
    let after = rig.mark();
    say(&rig, &channel, "@review look at shop-12").await;
    // While ann takes her turn in the room's talk, a person says something there.
    crate::soon("ann to be asked to talk", async { began.next_line().await.unwrap() }).await;
    let room = room_of(&rig, "shop-review-room").await;
    let (_, read) = rig.get(&format!("/api/channels/{room}/messages")).await;
    let talk = read["messages"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|one| one["body"].as_str().is_some_and(|body| body.contains("Talking over what")))
        .and_then(|one| one["id"].as_str())
        .unwrap_or_else(|| panic!("no talk in the room: {read}"))
        .to_string();
    let path = format!("/api/channels/{room}/messages");
    rig.send(&path, json!({ "body": "Mind the refunds as well.", "thread": talk })).await;
    crate::pass(&hold, 8);
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "passed", "{came}");
    // Each vote's ballot, in the seat's own channel, carries the talk as it stood: the person's words and the seats'.
    let (_, channels) = rig.get("/api/channels").await;
    for seat in ["ann", "bo"] {
        let title = format!("@review in #shop · {seat}");
        let id = channels["channels"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|one| one["title"] == title.as_str())
            .and_then(|one| one["id"].as_str())
            .unwrap_or_else(|| panic!("{channels}"))
            .to_string();
        let top = rig.read(&format!("/api/channels/{id}/messages")).await;
        let ballot = top["messages"].as_array().and_then(|all| all.first()).cloned().unwrap_or_default();
        let body = ballot["body"].as_str().unwrap_or_default();
        assert!(
            body.contains("Mind the refunds as well.")
                && body.contains("ann: The quince ledger balances.")
                && body.contains("bo: The cart counts twice."),
            "{seat}: {ballot}"
        );
    }
}
