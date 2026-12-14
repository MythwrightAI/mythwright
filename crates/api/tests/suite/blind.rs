//! A blind council (card 1076, P3 of `docs/design/councils.md`): each agent that sits is asked in a channel of its own,
//! kept to it and whoever applied the council (`@review in #shop · ann`), its ballot said there by the project's
//! conductor and answered in the ballot's thread; so a seat reads no other seat's words, turns or events by any door,
//! and a council whose seats cannot be kept apart (an agent with no wall, a person) is refused as blind in a sentence
//! that says what to do. `channel.bring`, the action that brings an agent into a channel to answer there, takes
//! `agents:write` of whoever applied it, as the route that brings one in does.
//!
//! Unix's alone: what holds the wall here is a file of a Unix shell, which starts the agent's program as it is.
#![cfg(unix)]

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;
use crate::kept::{person, reads_none};
use crate::kept_agents::holder;
use crate::sat::{READS, REJECTS, council, ended, rows_of, say, shop, thread};

/// A node whose agents work behind a wall nothing is kept behind, with an agent's program for each of `programs`.
async fn walled(label: &str, programs: &[(&str, Vec<String>)]) -> Rig {
    let programs: Vec<(String, Vec<String>)> =
        programs.iter().map(|(name, does)| (name.to_string(), does.clone())).collect();
    let rig = Rig::with(label, move |config, dir| {
        config.walls = Some(api::Walls::Held(holder(dir)));
        for (name, does) in &programs {
            let does: Vec<&str> = does.iter().map(String::as_str).collect();
            config.adapters.push((name.clone(), crate::standin::argv(&does)));
        }
    })
    .await;
    Rig::owned(rig).await
}

fn program(does: &[&str]) -> Vec<String> {
    does.iter().map(|one| one.to_string()).collect()
}

/// The credential an agent's program asks the factory with.
fn token(rig: &Rig, name: &str) -> String {
    std::fs::read_to_string(rig.dir.join(format!("data/slots/{name}/token"))).unwrap().trim().to_string()
}

/// The project `shop` and its channel, with an agent on each program of `agents` holding what an agent usually
/// holds (`AGENT_SCOPES`): it reads channels, turns and runs as a seat on a council of somebody's would.
async fn seats(rig: &Rig, agents: &[&str]) -> String {
    let (_, channel) = shop(rig, &[]).await;
    for agent in agents {
        let scopes = kernel::principal::AGENT_SCOPES;
        let agent = json!({ "name": agent, "adapter": agent, "project": "shop", "channel": "shop", "scopes": scopes });
        rig.send("/api/agents", agent).await;
    }
    channel
}

/// What `token` is answered for `path`, as text.
async fn read_as(rig: &Rig, token: &str, path: &str) -> (StatusCode, String) {
    let (status, answer) = rig.call(Method::GET, path, Some(token), None).await;
    (status, answer.to_string())
}

/// The channel the owner reads called `title`: its id.
async fn channel_called(rig: &Rig, title: &str) -> String {
    let (_, channels) = rig.get("/api/channels").await;
    let found = channels["channels"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|one| one["title"] == title || one["name"] == title);
    found.and_then(|one| one["id"].as_str()).unwrap_or_else(|| panic!("no {title} in {channels}")).to_string()
}

/// Every message of a channel, and of each of its threads, as `<author>: <body>`.
async fn all_said(rig: &Rig, channel: &str) -> Vec<String> {
    let (_, top) = rig.get(&format!("/api/channels/{channel}/messages")).await;
    let mut said = Vec::new();
    for one in top["messages"].as_array().cloned().unwrap_or_default() {
        let root = one["id"].as_str().unwrap_or_default().to_string();
        said.extend(thread(rig, channel, &root).await);
    }
    said
}

/// A blueprint of one's own that makes a channel kept to whoever applies it and brings an agent in to answer there.
const SEATING: &str = r#"
var meta = {
  name: "seating",
  takes: [{ name: "agent", kind: "text" }, { name: "called", kind: "text" }],
  does: ["channel.ensure", "channel.bring"],
  ends: ["done"],
  cases: [
    {
      name: "makes the channel kept first",
      view: { about: { agent: "ann", called: "@review in #shop · ann" }, done: [] },
      answer: { do: [{ key: "channel", do: "channel.ensure", with: { name: "@review in #shop · ann", project: "shop", kept: true } }] },
    },
  ],
};
function next(view) {
  var about = view.about || {};
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  var decided = [{ key: "channel", do: "channel.ensure", with: { name: about.called, project: "shop", kept: true } }];
  var made = done.channel;
  if (!made || made.status === "in hand") return { do: decided };
  if (made.status === "failed") return { do: decided.concat([{ key: "failed", do: "fail", with: { message: made.why || "" } }]) };
  decided.push({ key: "bring", do: "channel.bring", with: { channel: made.output.id, agent: about.agent } });
  var brought = done.bring;
  if (!brought || brought.status === "in hand") return { do: decided };
  if (brought.status === "failed") return { do: decided.concat([{ key: "failed", do: "fail", with: { message: brought.why || "" } }]) };
  return { end: "done", said: { channel: made.output.id } };
}
"#;

#[tokio::test]
async fn a_person_who_is_not_the_owner_makes_a_seat_channel_kept_to_them_and_brings_an_agent_in_to_answer_there_only()
 {
    // §12 of the design, the first assumption: an applier who is not the owner, holding `channels:write`,
    // `agents:write` and `private:councils`, makes a seat channel with themselves in it and brings an agent in.
    let rig = walled("api-blind-seating", &[("ann", program(REJECTS))]).await;
    seats(&rig, &["ann"]).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let mira = person(&rig, "Mira").await;
    let id = mira.actor.trim_start_matches("user:");
    let (status, given) = rig
        .call(Method::PUT, &format!("/api/accounts/{id}/given/private:councils"), Some(&rig.token), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{given}");
    let loaded = json!({ "source": SEATING, "file": "seating.js" });
    let (status, loaded) = rig.call(Method::POST, "/api/blueprints", Some(&mira.token), Some(loaded)).await;
    assert_eq!(status, StatusCode::OK, "{loaded}");
    let params = json!({ "agent": "ann", "called": "@review in #shop · ann" });
    let asked = json!({ "blueprint": "seating", "project": "shop", "key": "seat-ann", "params": params, "wait": true });
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(&mira.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let channel = applied["finished"]["outputs"]["channel"].as_str().unwrap_or_default().to_string();
    let (status, read) =
        rig.call(Method::GET, &format!("/api/channels/{channel}"), Some(&mira.token), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    assert_eq!(read["kept"], true, "{read}");
    let members = read["members"].as_array().cloned().unwrap_or_default();
    let mut who: Vec<&str> = members.iter().filter_map(|one| one["actor"].as_str()).collect();
    who.sort();
    let mut expected = vec!["agent:ann", mira.actor.as_str()];
    expected.sort();
    assert_eq!(who, expected, "{read}");
    // Brought in to answer there, not to listen: what is said there naming nobody asks it nothing.
    let ann = members.iter().find(|one| one["actor"] == "agent:ann").unwrap();
    assert_eq!(ann["listens"], false, "{read}");
    // Applied again, it finds the channel it made and brings nobody twice.
    let asked = json!({ "blueprint": "seating", "project": "shop", "key": "seat-ann-again", "params": params, "wait": true });
    let (_, again) = rig.call(Method::POST, "/api/apply", Some(&mira.token), Some(asked)).await;
    assert_eq!(again["finished"]["outputs"]["channel"], json!(channel), "{again}");
}

#[tokio::test]
async fn bringing_an_agent_into_a_channel_takes_agents_write_of_whoever_applied_it_as_the_route_that_brings_one_does()
 {
    let rig = walled("api-blind-bring-scope", &[("ann", program(REJECTS))]).await;
    seats(&rig, &["ann"]).await;
    rig.send("/api/blueprints", json!({ "source": SEATING, "file": "seating.js" })).await;
    // Whoever may apply blueprints and write channels, but may not change agents.
    let scopes = ["blueprints", "channels", "projects", "agents:read"];
    let made = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": scopes })).await;
    let narrow = made["token"].as_str().unwrap().to_string();
    let params = json!({ "agent": "ann", "called": "Ann's corner" });
    let asked = json!({ "blueprint": "seating", "project": "shop", "key": "seat-narrow", "params": params, "wait": true });
    let (_, applied) = rig.call(Method::POST, "/api/apply", Some(&narrow), Some(asked)).await;
    assert!(applied.to_string().contains("agents:write"), "{applied}");
    assert_ne!(applied["finished"]["status"], "ok", "{applied}");
    let (_, agent) = rig.get("/api/agents/ann").await;
    assert!(!agent.to_string().contains("Ann's corner"), "{agent}");
}

#[tokio::test]
async fn a_blind_councils_seat_reads_no_other_seats_words_turns_or_events_while_it_answers_and_the_council_says_what_they_came_to()
 {
    let mut at = None;
    let rig = Rig::with("api-blind-apart", |config, dir| {
        config.walls = Some(api::Walls::Held(holder(dir)));
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let (began, hold) = (file("began-ann"), file("hold-ann"));
        let held = [
            "read",
            "tell",
            &began,
            "began",
            "held",
            &hold,
            "ann",
            "say",
            "The quince ledger reads well.",
            "say",
            "DECISION: approve",
        ];
        config.adapters.push(("ann".into(), crate::standin::argv(&held)));
        config.adapters.push(("bo".into(), crate::standin::argv(REJECTS)));
        at = Some(dir.to_path_buf());
    })
    .await;
    let rig = Rig::owned(rig).await;
    let at = at.unwrap();
    let hold = at.join("hold-ann");
    crate::hold(&hold);
    let mut began = crate::Listening::at(&at.join("began-ann"));
    let channel = seats(&rig, &["ann", "bo"]).await;
    let applied = council(&rig, json!({ "seats": ["agent:ann", "agent:bo"], "blind": "yes" })).await;
    assert!(applied["instance"].is_string(), "{applied}");

    let after = rig.mark();
    let root = say(&rig, &channel, "@review review this change: the branch shop-12").await;
    crate::soon("ann to be asked", async { began.next_line().await.unwrap() }).await;
    rig.event("agent.turn.finished", move |event| event.seq > after && event.data["slot"] == "bo").await;

    // Each seat has a channel of its own, kept to it and whoever applied the council.
    let (hers, his) = (
        channel_called(&rig, "@review in #shop · ann").await,
        channel_called(&rig, "@review in #shop · bo").await,
    );
    for (id, seat) in [(&hers, "agent:ann"), (&his, "agent:bo")] {
        let (_, read) = rig.get(&format!("/api/channels/{id}")).await;
        assert_eq!(read["kept"], true, "{read}");
        let members: Vec<&str> = read["members"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|one| one["actor"].as_str())
            .collect();
        // Whoever applied the council, the seat's agent, and the project's conductor, which hands the ballots there:
        // no other agent, and nobody else.
        let mut members: Vec<&str> =
            members.into_iter().map(|one| if one.starts_with("user:") { "user:" } else { one }).collect();
        members.sort();
        assert_eq!(members, [seat, "conductor:shop", "user:"], "{read}");
    }
    // Bo has answered in his; ann is at work in hers, and her credential is open while she is.
    let bos = all_said(&rig, &his).await;
    assert!(
        bos.iter().any(|one| one.starts_with("agent:bo:") && one.contains("The total is wrong.")),
        "{bos:?}"
    );
    let ann = token(&rig, "ann");
    let (status, own) = read_as(&rig, &ann, &format!("/api/channels/{hers}/messages")).await;
    assert_eq!(status, StatusCode::OK, "{own}");
    assert!(own.contains("Ballot 1 of 2, for ann"), "{own}");

    // By no door does ann read bo's words, his channel, or what his turn said.
    let marked = ["The total is wrong.", his.as_str()];
    let (status, there) = read_as(&rig, &ann, &format!("/api/channels/{his}/messages")).await;
    let (_, nowhere) = read_as(&rig, &ann, "/api/channels/ch_nonesuch/messages").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{there}");
    assert_eq!(there.replace(&his, "<it>"), nowhere.replace("ch_nonesuch", "<it>"));
    let session = format!("council-review-{root}");
    let all = rig.read("/api/processes?limit=0").await;
    let instance = all["instances"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|one| one["key"] == session.as_str())
        .and_then(|one| one["id"].as_str())
        .unwrap_or_else(|| panic!("no {session} in {all}"))
        .to_string();
    let doors = [
        "/api/channels".to_string(),
        format!("/api/channels/{channel}/messages?thread={root}"),
        "/api/agents/bo/turns".into(),
        "/api/events/recent?limit=1000".into(),
        "/api/events/recent?limit=1000&topics=agent.*,channel.*,step.*,instance.*".into(),
        "/api/search?q=total".into(),
        format!("/api/runs?instance={instance}"),
        format!("/api/processes/{instance}"),
    ];
    for door in &doors {
        let (_, answer) = read_as(&rig, &ann, door).await;
        reads_none(&format!("by ann, in {door}"), &answer, &marked);
    }
    let (_, turns) = rig.call(Method::GET, "/api/agents/bo/turns", Some(&ann), None).await;
    assert_eq!(turns["turns"][0]["kept_from"], true, "{turns}");

    // Let go, she answers, and the council says what they came to in the asking thread, and nothing else is said there.
    crate::pass(&hold, 8);
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "failed", "{came}");
    let said = thread(&rig, &channel, &root).await;
    let council_said: Vec<&String> =
        said.iter().filter(|one| !one.contains("@review review this change")).collect();
    assert_eq!(council_said.len(), 2, "{said:?}");
    assert!(
        council_said[0].starts_with(
            "council:review: Asking 2 seats: ann and bo, each for itself, for a verdict. Each answers in a channel of its own."
        ),
        "{said:?}"
    );
    // Each ballot handed by the project's conductor in the seat's channel, and answered in its thread.
    let hers_said = all_said(&rig, &hers).await;
    assert!(
        hers_said.iter().any(|one| one.starts_with("conductor:shop: Ballot 1 of 2, for ann")),
        "{hers_said:?}"
    );
    assert!(
        hers_said.iter().any(|one| one.starts_with("agent:ann:") && one.contains("quince ledger")),
        "{hers_said:?}"
    );
    assert!(!hers_said.iter().any(|one| one.contains("The total is wrong.")), "{hers_said:?}");
    // The room holds nothing of a blind session.
    let (_, channels) = rig.get("/api/channels").await;
    if let Some(room) =
        channels["channels"].as_array().into_iter().flatten().find(|one| one["name"] == "shop-review-room")
    {
        let room = room["id"].as_str().unwrap_or_default();
        assert!(all_said(&rig, room).await.is_empty(), "the room");
    }
    // A seat channel is no conversation: nothing said in either raised a line in anybody's inbox.
    let (_, told) = rig.get("/api/events/recent?limit=1000&topics=inbox.*").await;
    let told = told.to_string();
    assert!(told.contains("inbox.told"), "whoever asked is told: {told}");
    assert!(!told.contains(&hers) && !told.contains(&his), "{told}");
    // The ballots are kept as before.
    let ballots = rows_of(&rig, "council-ballots").await;
    assert_eq!(ballots.len(), 2, "{ballots:?}");
    // Each seat's run of the session is kept from the other; the owner, in both channels, reads it whole.
    let (_, runs) = rig.call(Method::GET, &format!("/api/runs?instance={instance}"), Some(&ann), None).await;
    assert!(runs["runs"].as_array().into_iter().flatten().all(|run| run["kept_from"] == true), "{runs}");
    let whole = rig.read(&format!("/api/runs?instance={instance}")).await;
    assert!(
        whole["runs"].as_array().into_iter().flatten().all(|run| run.get("kept_from").is_none()),
        "{whole}"
    );
}

#[tokio::test]
async fn a_blind_council_whose_seats_cannot_be_kept_apart_is_refused_saying_what_to_do_and_its_usual_is_open_then()
 {
    let approves = program(&["read", "say", "Fine.", "say", "DECISION: approve"]);
    let rig = walled("api-blind-refused", &[("ann", approves.clone()), ("cleo", approves)]).await;
    let channel = seats(&rig, &["ann"]).await;
    let bare = json!({ "name": "cleo", "adapter": "cleo", "project": "shop", "wall": false });
    rig.send("/api/agents", bare).await;
    // An agent with no wall.
    let applied = council(&rig, json!({ "seats": ["agent:ann", "agent:cleo"], "blind": "yes" })).await;
    let said = applied.to_string();
    assert!(said.contains("`cleo` works with no wall"), "{applied}");
    assert!(said.contains("make the council open (`blind` = `no`)"), "{applied}");
    // A person does not sit blind yet; a council that talks it over first may (P5), so what refuses it then is the
    // wall alone.
    let applied = council(&rig, json!({ "seats": ["agent:ann", "person:ada"], "blind": "yes" })).await;
    assert!(applied.to_string().contains("a person cannot sit blind"), "{applied}");
    let applied =
        council(&rig, json!({ "seats": ["agent:ann", "agent:cleo"], "mode": "discuss", "blind": "yes" }))
            .await;
    assert!(applied.to_string().contains("`cleo` works with no wall"), "{applied}");
    // Left to its usual, a council with a seat that cannot sit blind is open, and asks in its room.
    let applied = council(&rig, json!({ "seats": ["agent:ann", "agent:cleo"] })).await;
    assert!(applied["instance"].is_string(), "{applied}");
    let after = rig.mark();
    let root = say(&rig, &channel, "@review look at shop-12").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "passed", "{came}");
    let said = thread(&rig, &channel, &root).await;
    assert!(said.iter().any(|one| one.contains("Each answers in #shop-review-room.")), "{said:?}");
}

#[tokio::test]
async fn a_blind_seat_asked_again_is_asked_in_its_own_channel_and_a_blind_session_comes_to_what_an_open_one_does()
 {
    let again = program(&[
        "read",
        "where",
        "did not end with",
        "(",
        "say",
        "Approve, on a second look.",
        "say",
        "DECISION: approve",
        ")",
        "say",
        "Looks fine to me.",
    ]);
    // Bo reads the branch he is asked about where he works: a blind seat works in its project's folder as any seat does.
    let rig = walled("api-blind-again", &[("ann", again), ("bo", program(READS))]).await;
    let channel = seats(&rig, &["ann", "bo"]).await;
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"], "blind": "yes" })).await;
    let after = rig.mark();
    say(&rig, &channel, "@review look at the branch shop-12").await;
    let blind = ended(&rig, after).await;
    let hers = channel_called(&rig, "@review in #shop · ann").await;
    // Both her turns are her channel's: another agent is shown neither's words.
    let cleo = json!({ "name": "cleo", "adapter": "builtin", "project": "shop", "scopes": kernel::principal::AGENT_SCOPES });
    rig.send("/api/agents", cleo).await;
    let (_, turns) = rig.call(Method::GET, "/api/agents/ann/turns", Some(&token(&rig, "cleo")), None).await;
    let listed = turns["turns"].as_array().cloned().unwrap_or_default();
    assert_eq!(listed.len(), 2, "{turns}");
    assert!(listed.iter().all(|one| one["kept_from"] == true), "{turns}");
    let his = channel_called(&rig, "@review in #shop · bo").await;
    let read = all_said(&rig, &his).await;
    assert!(
        read.iter()
            .any(|one| one.starts_with("agent:bo:") && one.contains("the total counts the cart twice")),
        "{read:?}"
    );
    let under = all_said(&rig, &hers).await;
    assert_eq!(under.iter().filter(|one| one.starts_with("agent:ann:")).count(), 2, "{under:?}");

    // The same seats asked the same as an open council come to the same.
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"], "blind": "no" })).await;
    let after = rig.mark();
    let root = say(&rig, &channel, "@review look at the branch shop-12 again").await;
    let open = ended(&rig, after).await;
    assert_eq!(
        (&blind["outputs"]["came"], &blind["outputs"]["figures"]),
        (&open["outputs"]["came"], &open["outputs"]["figures"]),
        "{blind} and {open}"
    );
    let said = thread(&rig, &channel, &root).await;
    assert!(said.iter().any(|one| one.contains("Each answers in #shop-review-room.")), "{said:?}");
}

#[tokio::test]
async fn an_open_councils_seat_reads_another_seats_answer_turn_and_events_while_it_answers_which_is_what_open_means()
 {
    // The spike P3 opened with, kept: what a seat reads today of another, which a blind council closes.
    let mut at = None;
    let rig = Rig::with("api-blind-open", |config, dir| {
        config.walls = Some(api::Walls::Held(holder(dir)));
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let (began, hold) = (file("began-ann"), file("hold-ann"));
        let held = [
            "read",
            "tell",
            &began,
            "began",
            "held",
            &hold,
            "ann",
            "say",
            "Fine.",
            "say",
            "DECISION: approve",
        ];
        config.adapters.push(("ann".into(), crate::standin::argv(&held)));
        config.adapters.push(("bo".into(), crate::standin::argv(REJECTS)));
        at = Some(dir.to_path_buf());
    })
    .await;
    let rig = Rig::owned(rig).await;
    let at = at.unwrap();
    let hold = at.join("hold-ann");
    crate::hold(&hold);
    let mut began = crate::Listening::at(&at.join("began-ann"));
    let channel = seats(&rig, &["ann", "bo"]).await;
    // Set open: walls held, its usual would be blind.
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"], "blind": "no" })).await;
    let after = rig.mark();
    say(&rig, &channel, "@review review this change: the branch shop-12").await;
    crate::soon("ann to be asked", async { began.next_line().await.unwrap() }).await;
    rig.event("agent.turn.finished", move |event| event.seq > after && event.data["slot"] == "bo").await;
    let room = crate::sat::room_of(&rig, "shop-review-room").await;
    let ann = token(&rig, "ann");
    let mut read = Vec::new();
    let (_, top) = rig.call(Method::GET, &format!("/api/channels/{room}/messages"), Some(&ann), None).await;
    let mut doors: Vec<String> = vec!["/api/agents/bo/turns".into(), "/api/events/recent?limit=1000".into()];
    for one in top["messages"].as_array().cloned().unwrap_or_default() {
        doors
            .push(format!("/api/channels/{room}/messages?thread={}", one["id"].as_str().unwrap_or_default()));
    }
    for door in doors {
        let (_, answer) = read_as(&rig, &ann, &door).await;
        read.push((door, answer.contains("The total is wrong.")));
    }
    crate::pass(&hold, 8);
    ended(&rig, after).await;
    let reads = |door: &str| read.iter().any(|(at, found)| at.starts_with(door) && *found);
    assert!(reads("/api/agents/bo/turns"), "his turn's words: {read:?}");
    assert!(reads("/api/events/recent"), "his turn's events: {read:?}");
    assert!(
        reads(&format!("/api/channels/{room}/messages?thread=")),
        "his ballot's thread in the room: {read:?}"
    );
}
