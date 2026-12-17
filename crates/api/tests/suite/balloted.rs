//! A council's ballots (card 1076, P2 of `docs/design/councils.md`): applied, `std/council` 7 keeps its sessions and
//! its seats' ballots in two tables of its project kept to whoever holds `private:councils`, Council sessions and
//! Ballots, and `std/council-session` 5 writes each seat's ballot as a row before the seat is asked, asks an agent
//! whose answer fits no word of its format once more in the same thread, and ends saying what the seats came to and
//! nothing of their words. A run whose steps asked in a channel kept to its members, or wrote or read a table kept
//! private, is handed whole only to whoever reads each (`api::handed`), whatever blueprint it is of.
//!
//! The seats here are agents of the project on stand-ins, and what each reads is read with its own credential: an
//! agent with the usual scopes, which do not hold `private:councils`.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::sat::{
    READS, REJECTS, ballot_of, council, ended, rig, room_of, room_said, rows_of, say, shop, turns_of,
};

/// What `path` answers `name`, an agent of the shop that holds what an agent holds unless its slot says otherwise
/// (`AGENT_SCOPES`, among which `private:councils` is not) and sits on no council, asked with the credential its
/// program asks with; made as it is first asked for.
async fn as_agent(rig: &Rig, name: &str, path: &str) -> (StatusCode, Value) {
    let at = rig.dir.join(format!("data/slots/{name}/token"));
    if !at.exists() {
        let scopes = kernel::principal::AGENT_SCOPES;
        let agent = json!({ "name": name, "adapter": "builtin", "project": "shop", "scopes": scopes });
        rig.send("/api/agents", agent).await;
    }
    let token = std::fs::read_to_string(at).unwrap();
    rig.call(Method::GET, path, Some(token.trim()), None).await
}

/// The rows of a table of the shop, each its id and what it holds, in the order of their numbers.
async fn rows_with_ids(rig: &Rig, table: &str) -> Vec<(String, Value)> {
    let read = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    let mut rows = read["records"].as_array().cloned().unwrap_or_default();
    rows.sort_by_key(|row| row["number"].as_i64());
    rows.iter().map(|row| (row["id"].as_str().unwrap_or_default().to_string(), row["data"].clone())).collect()
}

/// The instance of the session held in the thread of `root`: its id.
async fn session_of(rig: &Rig, root: &str) -> String {
    let all = rig.read("/api/processes?limit=0").await;
    let key = format!("council-review-{root}");
    let found = all["instances"].as_array().into_iter().flatten().find(|one| one["key"] == key.as_str());
    found.and_then(|one| one["id"].as_str()).unwrap_or_else(|| panic!("no {key} in {all}")).to_string()
}

#[tokio::test]
async fn a_councils_ballots_are_rows_kept_private_each_written_before_its_seat_is_asked_and_its_session_ends_without_their_words()
 {
    let rig = rig("api-balloted-private", &[("ann", READS), ("bo", REJECTS)]).await;
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    let applied = council(&rig, json!({ "seats": ["agent:ann", "agent:bo"] })).await;
    assert!(applied["instance"].is_string(), "{applied}");
    let after = rig.mark();
    let root = say(&rig, &channel, "@review review this change: the branch shop-12").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "failed", "{came}");
    assert_eq!(came["outputs"]["figures"]["against"], 1, "{came}");
    assert!(came["outputs"].get("seats").is_none(), "it ends without the seats' words: {came}");
    assert!(!came.to_string().contains("The total is wrong."), "{came}");

    // A ballot a seat: what it was handed and what it said, and what it ran on.
    let sessions = rows_with_ids(&rig, "council-sessions").await;
    assert_eq!(sessions.len(), 1, "{sessions:?}");
    let ballots = rows_with_ids(&rig, "council-ballots").await;
    assert_eq!(ballots.len(), 2, "{ballots:?}");
    for (_, ballot) in &ballots {
        let who = ballot["title"].as_str().unwrap_or_default();
        assert_eq!(
            (
                ballot["status"].as_str(),
                ballot["format"].as_str(),
                ballot["program"].as_str(),
                ballot["council"].as_str(),
                ballot["session"].as_str(),
                ballot["asked_again"].as_bool(),
            ),
            (
                Some("answered"),
                Some("verdict: approve or reject"),
                Some(who),
                Some("review"),
                Some(sessions[0].0.as_str()),
                Some(false)
            ),
            "{ballot}"
        );
        assert!(
            ballot["handed"].as_str().is_some_and(|handed| handed.starts_with("@review review this change")),
            "{ballot}"
        );
    }
    let bo = ballots.iter().find(|(_, one)| one["title"] == "bo").expect("bo's ballot");
    assert_eq!(bo.1["word"], "reject", "{bo:?}");
    assert!(bo.1["reason"].as_str().is_some_and(|reason| reason.contains("The total is wrong.")), "{bo:?}");

    // Each was written before its seat was asked.
    for (id, ballot) in &ballots {
        let (id, slot) = (id.clone(), ballot["title"].as_str().unwrap_or_default().to_string());
        let written = rig.event("record.created", move |event| event.data["id"] == id.as_str()).await;
        let asked = rig
            .event("agent.turn.queued", move |event| event.seq > after && event.data["slot"] == slot.as_str())
            .await;
        assert!(written.seq < asked.seq, "{ballot}: written {}, asked {}", written.seq, asked.seq);
    }

    // An agent with the usual scopes reads neither table, finds no ballot by search and is told of none of their rows.
    for table in ["council-sessions", "council-ballots"] {
        let (status, read) = as_agent(&rig, "cleo", &format!("/api/collections/shop/{table}/records")).await;
        assert_ne!(status, StatusCode::OK, "{table}: {read}");
    }
    // Once the index has taken in what has happened: it is brought up to date a moment after, and further after where
    // every project's events are in the factory's one journal (card 1545).
    rig.node().app.studio.search.catch_up().await.unwrap();
    let (_, found) = rig.get("/api/search?q=wrong").await;
    assert!(found.to_string().contains("council-ballots"), "the owner finds bo's ballot: {found}");
    let (_, found) = as_agent(&rig, "cleo", "/api/search?q=wrong").await;
    assert!(!found.to_string().contains("council-ballots"), "{found}");
    let recent = "/api/events/recent?limit=500&topics=record.created";
    let (_, told) = rig.get(recent).await;
    assert!(told.to_string().contains("council-ballots"), "the owner is told: {told}");
    let (status, told) = as_agent(&rig, "cleo", recent).await;
    assert_eq!(status, StatusCode::OK, "{told}");
    assert!(!told.to_string().contains("council-ballots"), "{told}");
    assert!(!told.to_string().contains("council-sessions"), "{told}");

    // It reads the session's run without what its steps gave, and its instance with no answer; the owner reads all.
    let session = session_of(&rig, &root).await;
    let (_, runs) = as_agent(&rig, "cleo", &format!("/api/runs?instance={session}")).await;
    let runs = runs["runs"].as_array().cloned().unwrap_or_default();
    assert!(!runs.is_empty());
    for run in &runs {
        assert_eq!(run["kept_from"], true, "{run}");
        assert!(!run.to_string().contains("The total is wrong."), "{run}");
    }
    let (_, one) = as_agent(&rig, "cleo", &format!("/api/runs/{}", runs[0]["id"].as_str().unwrap())).await;
    assert_eq!(one["kept_from"], true, "{one}");
    let (status, instance) = as_agent(&rig, "cleo", &format!("/api/processes/{session}")).await;
    assert_eq!(status, StatusCode::OK, "{instance}");
    assert!(!instance.to_string().contains("The total is wrong."), "{instance}");
    let whole = rig.read(&format!("/api/runs?instance={session}")).await;
    let whole = whole["runs"].as_array().cloned().unwrap_or_default();
    assert!(whole.iter().all(|run| run.get("kept_from").is_none()), "{whole:?}");
    let one = rig.read(&format!("/api/runs/{}", whole[0]["id"].as_str().unwrap())).await;
    assert!(one.get("kept_from").is_none() && one.to_string().contains("The total is wrong."), "{one}");
}

#[tokio::test]
async fn an_agents_answer_that_fits_no_word_of_its_ballot_is_asked_once_more_in_its_thread_and_twice_so_is_no_answer()
 {
    let again: &[&str] = &[
        "read",
        "where",
        "did not end with",
        "(",
        "say",
        "Approve, now that I look again.",
        "say",
        "DECISION: approve",
        ")",
        "say",
        "Looks fine to me.",
    ];
    let never: &[&str] = &["read", "say", "Hard to say."];
    let rig = rig("api-balloted-again", &[("ann", again), ("bo", never)]).await;
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"] })).await;
    let after = rig.mark();
    let root = say(&rig, &channel, "@review look at shop-12").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["figures"]["approved"], 1, "{came}");
    assert_eq!(came["outputs"]["came"], "undecided", "{came}");
    // Each asked twice, the second time by a word of its own.
    assert_eq!((turns_of(&rig, "ann").await, turns_of(&rig, "bo").await), (2, 2));
    let again = format!("{root}:seat-1:again");
    rig.event("agent.turn.queued", move |event| event.data["asking"] == again.as_str()).await;

    let ballots = rows_of(&rig, "council-ballots").await;
    let of = |who: &str| ballots.iter().find(|one| one["title"] == who).cloned().unwrap_or_default();
    let (ann, bo) = (of("ann"), of("bo"));
    assert_eq!(
        (ann["status"].as_str(), ann["word"].as_str(), ann["asked_again"].as_bool()),
        (Some("answered"), Some("approve"), Some(true)),
        "{ann}"
    );
    assert_eq!(
        (bo["status"].as_str(), bo["asked_again"].as_bool()),
        (Some("unanswered"), Some(true)),
        "{bo}"
    );
    assert!(
        bo["reason"]
            .as_str()
            .is_some_and(|why| why.contains("twice it did not end with `approve` or `reject`")),
        "{bo}"
    );
    // Asked again in the same thread: its ballot's, in the room.
    let room = room_of(&rig, "shop-review-room").await;
    let hers = ballot_of(&rig, &room, "ann").await;
    let under = room_said(&rig, &room).await;
    let answers = under
        .iter()
        .find(|(said, _)| said.contains(", for ann:"))
        .map(|(_, under)| under.iter().filter(|one| one.starts_with("agent:ann:")).count());
    assert_eq!(answers, Some(2), "both of ann's answers are in her ballot's thread ({hers}): {under:?}");
}

/// A blueprint of one's own that keeps a note: in a table it declares (kept under `private:notes` where `private`),
/// and says so in `channel`.
const NOTING: &str = r#"
var meta = {
  name: "noting",
  takes: [{ name: "channel", kind: "text", default: "" }, { name: "private", kind: "flag", default: false }],
  does: ["collection.ensure", "record.add", "channel.post"],
  ends: ["done"],
  cases: [
    {
      name: "declares its table",
      view: { about: { channel: "c1", private: false }, done: [] },
      answer: { do: [{ key: "table", do: "collection.ensure", with: { name: "noted", fields: { title: { type: "text", required: true } } } }] },
    },
  ],
};
function next(view) {
  var about = view.about || {};
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  var table = { name: about.private ? "noted-kept" : "noted", fields: { title: { type: "text", required: true } } };
  if (about.private) table.reads = "private:notes";
  var steps = [
    { key: "table", do: "collection.ensure", with: table },
    { key: "row", do: "record.add", with: { collection: table.name, fields: { title: "the cupboard, not the stairs" } } },
    { key: "said", do: "channel.post", with: { channel: about.channel, body: "Noted where the key is." } },
  ];
  var decided = [];
  for (var i = 0; i < steps.length; i++) {
    decided.push(steps[i]);
    var one = done[steps[i].key];
    if (!one || one.status === "in hand") return { do: decided };
    if (one.status === "failed") return { do: decided.concat([{ key: "failed", do: "fail", with: { message: one.why || "" } }]) };
  }
  return { end: "done", said: { noted: true } };
}
"#;

#[tokio::test]
async fn a_run_whose_steps_said_something_in_a_kept_channel_or_wrote_a_private_table_is_whole_only_to_whoever_reads_each()
 {
    let rig = rig("api-balloted-withheld", &[("ann", READS)]).await;
    let (_, open) = shop(&rig, &["ann"]).await;
    let kept = rig.send("/api/channels", json!({ "name": "Few", "kept": true })).await;
    let kept = kept["id"].as_str().unwrap().to_string();
    let loaded = rig.send("/api/blueprints", json!({ "source": NOTING, "file": "noting.js" })).await;
    assert_eq!(loaded["name"], "noting", "{loaded}");
    // What each of three runs did: open throughout; wrote a private table; said something in a kept channel.
    let ways = [
        ("open", json!({ "channel": open })),
        ("private", json!({ "channel": open, "private": true })),
        ("kept", json!({ "channel": kept })),
    ];
    let mut handed = Vec::new();
    for (key, params) in ways {
        let body =
            json!({ "blueprint": "noting", "project": "shop", "key": key, "params": params, "wait": true });
        let finished = rig.send("/api/apply", body).await["finished"].clone();
        assert_eq!(finished["status"], "ok", "{finished}");
        let run = finished["id"].as_str().unwrap().to_string();
        let (status, read) = as_agent(&rig, "cleo", &format!("/api/runs/{run}")).await;
        assert_eq!(status, StatusCode::OK, "{read}");
        // The owner reads every one whole.
        assert!(rig.read(&format!("/api/runs/{run}")).await.get("kept_from").is_none(), "{key}");
        handed.push((key, read.get("kept_from").cloned().unwrap_or(json!(false))));
    }
    assert_eq!(handed, [("open", json!(false)), ("private", json!(true)), ("kept", json!(true))]);
}

#[tokio::test]
async fn applying_a_council_takes_holding_private_councils_and_one_refused_so_goes_on_as_it_was() {
    let approves: &[&str] = &["read", "say", "Fine.", "say", "DECISION: approve"];
    let rig = rig("api-balloted-refused", &[("ann", approves)]).await;
    let (_, channel) = shop(&rig, &["ann"]).await;
    // Whoever may apply blueprints and make channels and tables, but does not hold `private:councils`.
    let scopes = ["blueprints:run", "blueprints:read", "channels", "projects", "records", "agents:read"];
    let made = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": scopes })).await;
    let token = made["token"].as_str().unwrap().to_string();
    let apply = |seats: Value| {
        let params = json!({ "channel": "shop", "name": "review", "seats": seats });
        json!({ "blueprint": "std/council", "key": "council-shop-review", "params": params, "wait": true })
    };
    let refused = "kept to whoever holds `private:councils` (Council sessions and Ballots), which whoever applies it must hold";
    let (_, answer) =
        rig.call(Method::POST, "/api/apply", Some(&token), Some(apply(json!(["agent:ann"])))).await;
    assert!(answer.to_string().contains(refused), "{answer}");

    // Applied by the owner, then again by them: refused, it goes on as it was, its seats and tables as they were.
    rig.post("/api/apply", json!({ "blueprint": "std/council", "key": "council-shop-review", "params": { "channel": "shop", "name": "review", "seats": ["agent:ann"] }, "wait": true })).await;
    let seats = json!(["agent:ann", "person:ada"]);
    let (_, answer) = rig.call(Method::POST, "/api/apply", Some(&token), Some(apply(seats))).await;
    assert!(answer.to_string().contains(refused), "{answer}");
    let after = rig.mark();
    say(&rig, &channel, "@review look at shop-12").await;
    let came = ended(&rig, after).await;
    assert_eq!(
        (came["outputs"]["came"].as_str(), &came["outputs"]["figures"]["seats"]),
        (Some("passed"), &json!(1)),
        "{came}"
    );
    assert_eq!(rows_of(&rig, "council-ballots").await.len(), 1);
}

#[tokio::test]
async fn a_session_that_keeps_ballots_comes_to_what_one_of_four_comes_to_and_ends_without_the_seats_words() {
    // The race of `std/council-session` 5 against 4 on the same work: a session of a council of 7 keeps its
    // ballots; one as a council of 6 handed its sessions (its room, no ballots) does as 4 did. The same seats,
    // answering the same, come to the same; only what is kept and what the session ends saying differ.
    let approves: &[&str] = &["read", "say", "Fine.", "say", "DECISION: approve"];
    let rig = rig("api-balloted-raced", &[("ann", REJECTS), ("bo", approves)]).await;
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"] })).await;
    let after = rig.mark();
    say(&rig, &channel, "@review look at the branch shop-12").await;
    let five = ended(&rig, after).await;

    let room = room_of(&rig, "shop-review-room").await;
    let asker = rows_of(&rig, "council-sessions").await[0]["asked_by"].as_str().unwrap().to_string();
    let after = rig.mark();
    let root = say(&rig, &channel, "the branch shop-12, asked as before").await;
    let seats = json!([{ "kind": "agent", "who": "ann" }, { "kind": "agent", "who": "bo" }]);
    let params = json!({
        "channel": channel, "channel_name": "shop", "root": root, "asked": "@review look at the branch shop-12",
        "asker": asker, "asker_name": "Ada", "council": "review", "seats": seats,
        "room": room, "room_name": "shop-review-room",
    });
    let started = json!({ "blueprint": "std/council-session", "key": format!("council-review-{root}"), "params": params });
    let (status, answer) = rig.post("/api/apply", started).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let four = ended(&rig, after).await;

    assert_eq!(
        (&five["outputs"]["came"], &five["outputs"]["figures"]),
        (&four["outputs"]["came"], &four["outputs"]["figures"]),
        "the same outcome and figures: {five} and {four}"
    );
    assert_eq!(five["outputs"]["came"], "failed", "{five}");
    assert!(five["outputs"].get("seats").is_none(), "{five}");
    assert_eq!(
        four["outputs"]["seats"].as_array().map(Vec::len),
        Some(2),
        "4 ends with each seat's words: {four}"
    );
    // Each seat was asked once by each, and only 5 kept its ballots.
    assert_eq!((turns_of(&rig, "ann").await, turns_of(&rig, "bo").await), (2, 2));
    assert_eq!(rows_of(&rig, "council-ballots").await.len(), 2);
}
