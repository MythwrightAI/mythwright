//! A council in a channel (`std/council`): a member of its own kind that
//! several seats sit on. Somebody names it with something to look at, and
//! a session is held in the thread under that message: the council says
//! there who it asks, each seat answers in the thread of a ballot of its
//! own in the council's room (`#shop-review-room`, from `std/council` 6),
//! what they said is counted, and the council says what it came to in the
//! asking thread and tells whoever asked.
//!
//! The seats here are agents of the channel's project on programs of
//! their own, stand-ins that answer by what they are shown, and one reads
//! a branch of the project's repository where it works.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::lanes::git;

/// A node with an agent's program for each of `programs`, as the
/// stand-in is told to be it.
pub(crate) async fn rig(label: &str, programs: &[(&str, &[&str])]) -> Rig {
    let programs: Vec<(String, Vec<String>)> = programs
        .iter()
        .map(|(name, does)| (name.to_string(), does.iter().map(|one| one.to_string()).collect()))
        .collect();
    let rig = Rig::with(label, move |config, _| {
        for (name, does) in &programs {
            let does: Vec<&str> = does.iter().map(String::as_str).collect();
            config.adapters.push((name.clone(), crate::standin::argv(&does)));
        }
    })
    .await;
    Rig::owned(rig).await
}

/// The project `shop`, a repository with a branch `shop-12` that adds a
/// file, its channel, and an agent of it on each program of `agents`.
pub(crate) async fn shop(rig: &Rig, agents: &[&str]) -> (PathBuf, String) {
    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = PathBuf::from(project["path"].as_str().unwrap());
    git(&dir, &["init", "--quiet", "."]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "--quiet", "--allow-empty", "-m", "first"]);
    git(&dir, &["checkout", "--quiet", "-b", "shop-12"]);
    std::fs::write(dir.join("NOTES.md"), "the total counts the cart twice\n").unwrap();
    git(&dir, &["add", "NOTES.md"]);
    git(&dir, &["commit", "--quiet", "-m", "notes"]);
    git(&dir, &["checkout", "--quiet", "-"]);
    let (_, made) = rig.post("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    let (_, channels) = rig.get("/api/channels").await;
    let id = channels["channels"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|one| one["name"] == "shop")
        .map(|one| one["id"].as_str().unwrap().to_string())
        .unwrap_or_else(|| panic!("{made}"));
    for agent in agents {
        let agent = json!({ "name": agent, "adapter": agent, "project": "shop", "channel": "shop" });
        rig.send("/api/agents", agent).await;
    }
    (dir, id)
}

/// The council `review` in `#shop`, set as `params` say: what applying it answered.
pub(crate) async fn council(rig: &Rig, params: Value) -> Value {
    let mut params = params;
    params["channel"] = json!("shop");
    params["name"] = json!("review");
    let applied =
        json!({ "blueprint": "std/council", "key": "council-shop-review", "params": params, "wait": true });
    rig.post("/api/apply", applied).await.1
}

pub(crate) async fn say(rig: &Rig, channel: &str, body: &str) -> String {
    let said = rig.send(&format!("/api/channels/{channel}/messages"), json!({ "body": body })).await;
    said["id"].as_str().unwrap().to_string()
}

/// What was said under `root`, each as `<author>: <body>`, in order.
pub(crate) async fn thread(rig: &Rig, channel: &str, root: &str) -> Vec<String> {
    let (_, read) = rig.get(&format!("/api/channels/{channel}/messages?thread={root}")).await;
    let said = read["messages"].as_array().cloned().unwrap_or_default();
    said.iter()
        .map(|one| {
            format!("{}: {}", one["author"].as_str().unwrap_or(""), one["body"].as_str().unwrap_or(""))
        })
        .collect()
}

/// Waits for a session of the council to end: what its instance said as it ended.
pub(crate) async fn ended(rig: &Rig, after: u64) -> Value {
    let done = rig
        .event("instance.finished", move |event| {
            event.seq > after
                && event.data["key"].as_str().is_some_and(|key| key.starts_with("council-review-"))
        })
        .await;
    done.data.clone()
}

/// The rows of a table of the council's, oldest first: what each holds.
pub(crate) async fn rows_of(rig: &Rig, table: &str) -> Vec<Value> {
    let read = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    let mut rows = read["records"].as_array().cloned().unwrap_or_default();
    rows.sort_by_key(|row| row["number"].as_i64());
    rows.iter().map(|row| row["data"].clone()).collect()
}

/// The council's room: its id.
pub(crate) async fn room_of(rig: &Rig, name: &str) -> String {
    let (_, channels) = rig.get("/api/channels").await;
    let found = channels["channels"].as_array().into_iter().flatten().find(|one| one["name"] == name);
    found.and_then(|one| one["id"].as_str()).unwrap_or_else(|| panic!("no #{name} in {channels}")).to_string()
}

/// What was said in a council's room: each ballot, as `<author>: <body>`, with what was said in its thread under it.
pub(crate) async fn room_said(rig: &Rig, room: &str) -> Vec<(String, Vec<String>)> {
    let (_, read) = rig.get(&format!("/api/channels/{room}/messages")).await;
    let mut said = Vec::new();
    for one in read["messages"].as_array().cloned().unwrap_or_default() {
        let id = one["id"].as_str().unwrap_or_default().to_string();
        let ballot =
            format!("{}: {}", one["author"].as_str().unwrap_or(""), one["body"].as_str().unwrap_or(""));
        let under: Vec<String> =
            thread(rig, room, &id).await.into_iter().filter(|line| *line != ballot).collect();
        said.push((ballot, under));
    }
    said
}

/// The ballot of the room that is `seat`'s: its id.
pub(crate) async fn ballot_of(rig: &Rig, room: &str, seat: &str) -> String {
    let (_, read) = rig.get(&format!("/api/channels/{room}/messages")).await;
    let all = read["messages"].as_array().cloned().unwrap_or_default();
    let found = all
        .iter()
        .find(|one| one["body"].as_str().is_some_and(|body| body.contains(&format!(", for {seat}:"))));
    found
        .and_then(|one| one["id"].as_str())
        .unwrap_or_else(|| panic!("no ballot for {seat}: {read}"))
        .to_string()
}

pub(crate) async fn turns_of(rig: &Rig, slot: &str) -> usize {
    let (_, turns) = rig.get(&format!("/api/agents/{slot}/turns")).await;
    turns["turns"].as_array().map_or(0, Vec::len)
}

/// One seat reads the branch it is asked about where it works and quotes
/// it; the other sends it back.
pub(crate) const READS: &[&str] = &[
    "read",
    "where",
    "shop-12",
    "(",
    "run",
    "(",
    "git",
    "show",
    "shop-12:NOTES.md",
    ")",
    "say",
    "DECISION: approve",
    ")",
    "say",
    "I was not asked about a branch.",
];
pub(crate) const REJECTS: &[&str] = &["read", "say", "The total is wrong.", "say", "DECISION: reject"];

#[tokio::test]
async fn a_council_asked_in_its_channel_has_each_seat_answer_its_ballot_in_its_room_reading_the_branch_and_says_what_they_came_to_alone_in_the_asking_thread()
 {
    let rig = rig("api-sat-verdict", &[("ann", READS), ("bo", REJECTS)]).await;
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    let applied = council(&rig, json!({ "seats": ["agent:ann", "agent:bo"] })).await;
    assert!(applied["instance"].is_string(), "{applied}");

    // It is a member of the channel, of its own kind.
    let (_, read) = rig.get(&format!("/api/channels/{channel}")).await;
    let members = read["members"].as_array().cloned().unwrap_or_default();
    assert!(members.iter().any(|one| one["actor"] == "council:review"), "{read}");

    let after = rig.mark();
    let root = say(&rig, &channel, "@review review this change: the branch shop-12").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "failed", "{came}");
    assert_eq!(came["outputs"]["figures"]["approved"], 1, "{came}");
    assert_eq!(came["outputs"]["figures"]["against"], 1, "{came}");

    // The asking thread holds what was asked and the council's two lines, and nothing a seat said.
    let said = thread(&rig, &channel, &root).await;
    let not_asked: Vec<&String> =
        said.iter().filter(|one| !one.contains("@review review this change")).collect();
    assert_eq!(not_asked.len(), 2, "{said:?}");
    assert!(not_asked.iter().all(|one| one.starts_with("council:review: ")), "{said:?}");
    assert!(
        said.iter().any(|one| one.starts_with(
            "council:review: Asking 2 seats: ann and bo, each for itself, for a verdict. Each answers in #shop-review-room."
        )),
        "{said:?}"
    );
    // Each seat answered in the room, in the thread of a ballot of its own the bot handed it, as itself: one read
    // the branch where it works.
    let room = room_of(&rig, "shop-review-room").await;
    let ballots = room_said(&rig, &room).await;
    assert_eq!(ballots.len(), 2, "{ballots:?}");
    let ballot = |seat: &str| {
        ballots
            .iter()
            .find(|(said, _)| said.contains(&format!(", for {seat}: what review in #shop was asked by ")))
            .unwrap_or_else(|| panic!("{seat}'s ballot: {ballots:?}"))
    };
    let (ann, bo) = (ballot("ann"), ballot("bo"));
    // Handed by the channel's bot, which in a project's channel is its conductor.
    assert!(
        ann.0.starts_with("conductor:shop: ") && ann.0.contains("a verdict (approve or reject)"),
        "{ann:?}"
    );
    assert!(
        ann.0.contains("> @\u{200b}review review this change"),
        "what was asked names nobody there: {ann:?}"
    );
    assert!(
        ann.1.len() == 1
            && ann.1[0].starts_with("agent:ann:")
            && ann.1[0].contains("the total counts the cart twice"),
        "{ann:?}"
    );
    assert!(
        bo.1.len() == 1 && bo.1[0].starts_with("agent:bo:") && bo.1[0].contains("The total is wrong."),
        "{bo:?}"
    );
    let last = said.last().unwrap();
    assert!(
        last.starts_with("council:review: Not approved: 1 of 2 chose `approve`, 1 `reject` (2 needed)."),
        "{said:?}"
    );
    assert!(last.contains("- bo (reject): The total is wrong."), "{last}");
    // Nobody else took the message up: the agents were asked once, as seats.
    assert_eq!((turns_of(&rig, "ann").await, turns_of(&rig, "bo").await), (1, 1));

    // Whoever asked is told, the line opening the thread.
    let told = rig.event("inbox.told", move |event| event.seq > after && event.data["kind"] == "told").await;
    let (_, line) = rig.get(&format!("/api/inbox/{}", told.data["line"].as_str().unwrap_or_default())).await;
    assert!(line.to_string().contains("@review in #shop: Not approved"), "{line}");
}

#[tokio::test]
async fn a_council_that_scores_counts_each_seats_score_and_says_the_mean_and_the_spread_never_ranking_them() {
    let seven: &[&str] = &["read", "say", "Mostly right.", "say", "DECISION: 7"];
    let nine: &[&str] = &["read", "say", "Very good.", "say", "DECISION: 9"];
    let rig = rig("api-sat-score", &[("ann", seven), ("bo", nine)]).await;
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"], "outcome": "score" })).await;
    let after = rig.mark();
    let root = say(&rig, &channel, "@review how good is shop-12?").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "scored", "{came}");
    assert_eq!(came["outputs"]["figures"]["mean"], 8.0, "{came}");
    let said = thread(&rig, &channel, &root).await;
    assert!(said.last().unwrap().contains("Scored 8 of 10 on average by 2 of 2 (from 7 to 9)."), "{said:?}");
}

#[tokio::test]
async fn a_council_set_to_what_makes_no_sense_says_so_as_it_is_applied_and_takes_no_part() {
    let rig = rig("api-sat-refused", &[("ann", REJECTS)]).await;
    shop(&rig, &["ann"]).await;
    let applied = council(&rig, json!({ "seats": ["ann"] })).await;
    assert!(
        applied.to_string().contains("a seat is `agent:<name>`, `role:<word>` (any agent of that role)"),
        "{applied}"
    );
    let applied = council(&rig, json!({ "seats": ["agent:ann"], "mode": "discuss" })).await;
    assert!(applied.to_string().contains("two of its seats at least are agents"), "{applied}");
    // Who may ask it beside people is each an agent, and none that sits on it.
    let applied = council(&rig, json!({ "seats": ["agent:ann"], "askers": ["cleo"] })).await;
    assert!(applied.to_string().contains("each `agent:<name>`; `cleo` is not one"), "{applied}");
    let applied = council(&rig, json!({ "seats": ["agent:ann"], "askers": ["agent:ann"] })).await;
    assert!(
        applied.to_string().contains("`agent:ann` sits on the council, so it cannot also ask it"),
        "{applied}"
    );
}

/// Says `body` in `channel` as the agent `name`, with the credential its program asks the factory with: the message's id.
pub(crate) async fn say_as(rig: &Rig, name: &str, channel: &str, body: &str) -> String {
    let token = std::fs::read_to_string(rig.dir.join(format!("data/slots/{name}/token"))).unwrap();
    let path = format!("/api/channels/{channel}/messages");
    let (status, said) =
        rig.call(Method::POST, &path, Some(token.trim()), Some(json!({ "body": body }))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn an_agent_a_council_lists_among_its_askers_is_heard_as_a_person_is_and_one_it_does_not_list_is_not() {
    let approves: &[&str] = &["read", "say", "Fine.", "say", "DECISION: approve"];
    let rig = rig("api-sat-askers", &[("ann", approves)]).await;
    let (_, channel) = shop(&rig, &["ann"]).await;
    // Two agents of the project that may say things in its channel, neither on the council.
    for name in ["cleo", "dan"] {
        let agent = json!({ "name": name, "adapter": "builtin", "project": "shop", "channel": "shop", "scopes": ["channels"] });
        rig.send("/api/agents", agent).await;
    }
    let applied = council(&rig, json!({ "seats": ["agent:ann"], "askers": ["agent:cleo"] })).await;
    assert!(applied["instance"].is_string(), "{applied}");

    // Dan is not among its askers and is not heard; Cleo is, and a session is held in the thread of what she said.
    let after = rig.mark();
    say_as(&rig, "dan", &channel, "@review look at shop-12, Dan asks").await;
    let root = say_as(&rig, "cleo", &channel, "@review look at shop-12").await;
    let came = ended(&rig, after).await;
    assert_eq!(
        came["key"],
        json!(format!("council-review-{root}")),
        "the first session ended is Cleo's: {came}"
    );
    assert_eq!(came["outputs"]["came"], "passed", "{came}");
    let said = thread(&rig, &channel, &root).await;
    assert!(said.last().unwrap().starts_with("council:review: Approved: 1 of 1"), "{said:?}");

    // Its row names her as who asked, and it is the one row: Dan asked nothing.
    let sessions = rows_of(&rig, "council-sessions").await;
    assert_eq!(sessions.len(), 1, "{sessions:?}");
    assert_eq!(
        (sessions[0]["asked_by"].as_str(), sessions[0]["thread"].as_str()),
        (Some("agent:cleo"), Some(root.as_str()))
    );
    // Nobody took either message up but the council: its seat was asked once, and the askers not at all.
    assert_eq!(
        (turns_of(&rig, "ann").await, turns_of(&rig, "cleo").await, turns_of(&rig, "dan").await),
        (1, 0, 0)
    );
}

#[tokio::test]
async fn a_session_whose_seat_is_in_hand_as_the_daemon_stops_goes_on_after_it_and_asks_nobody_twice() {
    let mut at = None;
    let rig = Rig::with("api-sat-restart", |config, dir| {
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let (began, hold) = (file("began-bo"), file("hold-bo"));
        let waits = [
            "read",
            "tell",
            &began,
            "began",
            "held",
            &hold,
            "bo",
            "say",
            "Fine.",
            "say",
            "DECISION: approve",
        ];
        config.adapters.push(("bo".into(), crate::standin::argv(&waits)));
        config.adapters.push((
            "ann".into(),
            crate::standin::argv(&["read", "say", "Good.", "say", "DECISION: approve"]),
        ));
        at = Some(dir.to_path_buf());
    })
    .await;
    let mut rig = Rig::owned(rig).await;
    let at = at.unwrap();
    let hold = at.join("hold-bo");
    crate::hold(&hold);
    let mut began = crate::Listening::at(&at.join("began-bo"));
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"] })).await;
    let after = rig.mark();
    let root = say(&rig, &channel, "@review look at shop-12").await;
    crate::soon("bo to be asked", async { began.next_line().await.unwrap() }).await;
    // Ann has answered by the time bo is held, or answers as it goes on.
    rig.restart().await;
    crate::pass(&hold, 8);
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "passed", "{came}");
    assert_eq!((turns_of(&rig, "ann").await, turns_of(&rig, "bo").await), (1, 1));
    let said = thread(&rig, &channel, &root).await;
    let finals = said.iter().filter(|one| one.starts_with("council:review: Approved")).count();
    assert_eq!(finals, 1, "{said:?}");
    // Its row and each seat's are written once, across the stop.
    let sessions = rows_of(&rig, "council-sessions").await;
    assert_eq!(sessions.len(), 1, "{sessions:?}");
    assert_eq!(
        (sessions[0]["about"].as_str(), sessions[0]["round"].as_i64()),
        (Some("card shop-12"), Some(1))
    );
    assert_eq!(sessions[0]["outcome"], "passed", "{sessions:?}");
    let seats = rows_of(&rig, "council-ballots").await;
    let mut who: Vec<&str> = seats.iter().map(|row| row["title"].as_str().unwrap_or_default()).collect();
    who.sort();
    assert_eq!(who, ["ann", "bo"], "{seats:?}");
}

#[tokio::test]
async fn a_council_that_discusses_has_its_agents_talk_it_over_in_a_thread_of_its_room_until_they_agree_and_then_each_answers()
 {
    // Each says what it thinks while the council talks it over, agreeing,
    // and approves when it is asked for its own answer.
    let talks = |name: &'static str| -> Vec<&'static str> {
        vec![
            "read",
            "where",
            "talks it over",
            "(",
            "say",
            name,
            "say",
            "DECISION: agree",
            ")",
            "say",
            "Approved.",
            "say",
            "DECISION: approve",
        ]
    };
    let (ann, bo) = (talks("Ann thinks it is right."), talks("Bo thinks so too."));
    let rig = rig("api-sat-discuss", &[("ann", &ann), ("bo", &bo)]).await;
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"], "mode": "discuss", "turns": 4 })).await;
    let after = rig.mark();
    let root = say(&rig, &channel, "@review review shop-12").await;
    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "passed", "{came}");

    let asking = thread(&rig, &channel, &root).await;
    assert!(asking.iter().any(|one| one.contains("after talking it over")), "{asking:?}");
    assert!(asking.last().unwrap().starts_with("council:review: Approved: 2 of 2"), "{asking:?}");
    assert!(
        !asking.iter().any(|one| one.starts_with("agent:")),
        "no seat spoke in the asking thread: {asking:?}"
    );
    // They talked it over in a thread of the room the bot opened, and each answered there.
    let room = room_of(&rig, "shop-review-room").await;
    let talked = room_said(&rig, &room).await;
    assert_eq!(talked.len(), 1, "one thread, no ballots: {talked:?}");
    assert!(talked[0].0.contains("Talking over what review in #shop was asked by "), "{talked:?}");
    let said = &talked[0].1;
    let at = |what: &str| {
        said.iter().position(|one| one.starts_with(what)).unwrap_or_else(|| panic!("{what}: {said:?}"))
    };
    // Ann spoke first, then Bo, both agreeing; then each answered for itself.
    assert!(at("agent:ann: Ann thinks it is right.") < at("agent:bo: Bo thinks so too."), "{said:?}");
    let answers = said.iter().filter(|one| one.starts_with("agent:") && one.contains("Approved.")).count();
    assert_eq!(answers, 2, "{said:?}");
    assert_eq!((turns_of(&rig, "ann").await, turns_of(&rig, "bo").await), (2, 2));
}

#[tokio::test]
async fn a_person_seat_answers_in_their_ballots_thread_from_their_inbox_and_a_bot_seat_with_what_its_command_prints()
 {
    let approves: &[&str] = &["read", "say", "Fine.", "say", "DECISION: approve"];
    let rig = rig("api-sat-kinds", &[("ann", approves)]).await;
    let (_, channel) = shop(&rig, &["ann"]).await;
    // What was asked reaches the command in its environment.
    let check = crate::standin::line(&["say", "Checked %ASKED%.", "say", "DECISION: reject"]);
    let seats = json!(["agent:ann", "person:ada", format!("bot:{check}")]);
    let applied = council(&rig, json!({ "seats": seats })).await;
    assert!(applied["instance"].is_string(), "{applied}");
    let after = rig.mark();
    let root = say(&rig, &channel, "@review look at shop-12").await;

    // Ada is asked in her inbox, the line opening the thread, and answers there.
    let asked = rig.event("inbox.told", move |event| event.seq > after && event.data["kind"] == "told").await;
    let (_, line) = rig.get(&format!("/api/inbox/{}", asked.data["line"].as_str().unwrap_or_default())).await;
    assert!(line.to_string().contains("asks you as one of its seats"), "{line}");
    assert!(line.to_string().contains("beginning with `approve` or `reject`"), "{line}");
    assert!(line.to_string().contains("Your ballot is in #shop-review-room."), "{line}");
    // Her ballot is in the room, and she answers in its thread.
    let room = room_of(&rig, "shop-review-room").await;
    let hers = ballot_of(&rig, &room, "ada").await;
    rig.send(
        &format!("/api/channels/{room}/messages"),
        json!({ "body": "Approve, it reads well.", "thread": hers }),
    )
    .await;

    let came = ended(&rig, after).await;
    assert_eq!(came["outputs"]["came"], "passed", "{came}");
    assert_eq!(came["outputs"]["figures"]["approved"], 2, "{came}");
    let said = thread(&rig, &channel, &root).await;
    let last = said.last().unwrap();
    assert!(last.starts_with("council:review: Approved: 2 of 3 chose `approve` (2 needed)."), "{said:?}");
    assert!(last.contains("- @ada (approve): Approve, it reads well."), "{last}");
    assert!(last.contains("(reject): Checked @review look at shop-12."), "{last}");
    // What Ada said in her ballot's thread was her seat's answer, and no agent's to take up; a bot's seat has no
    // ballot.
    assert_eq!(turns_of(&rig, "ann").await, 1, "{said:?}");
    let ballots = room_said(&rig, &room).await;
    assert_eq!(ballots.len(), 2, "ann's and ada's: {ballots:?}");
}

#[tokio::test]
async fn a_councils_sessions_and_its_seats_ballots_are_rows_of_its_projects_private_tables_of_councils_each_round_saying_what_changed()
 {
    // Bo rejects the branch, and approves it once it is asked to take a second look.
    let bo: &[&str] = &[
        "read",
        "where",
        "second look",
        "(",
        "say",
        "Fixed now.",
        "say",
        "DECISION: approve",
        ")",
        "say",
        "The total is wrong.",
        "say",
        "DECISION: reject",
    ];
    let rig = rig("api-sat-rows", &[("ann", READS), ("bo", bo)]).await;
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"] })).await;

    // Its project's two tables of every council's are there as it is applied, written by nobody by hand and kept to
    // whoever holds `private:councils` (card 1076, P2), each with a view of its rows alone (card 962).
    let listed = rig.read("/api/collections?project=shop").await;
    for (table, title) in [("council-sessions", "Council sessions"), ("council-ballots", "Ballots")] {
        let read = listed["collections"].as_array().into_iter().flatten().find(|one| one["name"] == table);
        let read = read.unwrap_or_else(|| panic!("{table} among {listed}"));
        assert_eq!(
            (read["title"].as_str(), read["by_hand"].as_bool(), read["reads"].as_str()),
            (Some(title), Some(false), Some("private:councils")),
            "{read}"
        );
        let views: Vec<&str> =
            read["views"].as_array().into_iter().flatten().filter_map(|one| one["name"].as_str()).collect();
        assert!(views.contains(&"@review"), "{read}");
    }

    let after = rig.mark();
    let first = say(&rig, &channel, "@review review this change: the branch shop-12").await;
    assert_eq!(ended(&rig, after).await["outputs"]["came"], "failed");
    let after = rig.mark();
    say(&rig, &channel, "@review take a second look: the branch shop-12").await;
    assert_eq!(ended(&rig, after).await["outputs"]["came"], "passed");
    let after = rig.mark();
    say(&rig, &channel, "@review what do you make of commit 1a2b3c4d?").await;
    ended(&rig, after).await;

    let sessions = rows_of(&rig, "council-sessions").await;
    let said = |row: &Value, key: &str| row[key].as_str().unwrap_or_default().to_string();
    assert_eq!(sessions.len(), 3, "{sessions:?}");
    assert_eq!(said(&sessions[0], "title"), "@review review this change: the branch shop-12");
    assert!(said(&sessions[0], "asked_by").starts_with("user:"), "{:?}", sessions[0]);
    assert_eq!(said(&sessions[0], "thread"), first);
    assert!(sessions.iter().all(|row| row["council"] == "review"), "each says its council: {sessions:?}");
    let rounds: Vec<(String, i64, String)> = sessions
        .iter()
        .map(|row| (said(row, "about"), row["round"].as_i64().unwrap_or_default(), said(row, "outcome")))
        .collect();
    assert_eq!(
        rounds,
        [
            ("branch shop-12".to_string(), 1, "failed".to_string()),
            ("branch shop-12".to_string(), 2, "passed".to_string()),
            ("commit 1a2b3c4d".to_string(), 1, "failed".to_string()),
        ],
        "{sessions:?}"
    );
    assert!(said(&sessions[0], "came_to").starts_with("Not approved: 1 of 2"), "{:?}", sessions[0]);
    assert_eq!(said(&sessions[0], "since_last_round"), "", "the first round has none before it");
    assert_eq!(said(&sessions[1], "since_last_round"), "failed → passed; bo: reject → approve");
    assert_eq!(
        (sessions[1]["seats"].as_i64(), said(&sessions[1], "counted_as")),
        (Some(2), "verdict".to_string())
    );

    // Each seat's answer a row of the other, its word and its reason, and its word the round before.
    let seats = rows_of(&rig, "council-ballots").await;
    assert_eq!(seats.len(), 6, "{seats:?}");
    let bo_second =
        seats.iter().find(|row| row["title"] == "bo" && row["round"] == 2).expect("bo's second answer");
    assert_eq!(
        (
            said(bo_second, "word"),
            said(bo_second, "word_before"),
            said(bo_second, "kind"),
            said(bo_second, "about")
        ),
        ("approve".to_string(), "reject".to_string(), "agent".to_string(), "branch shop-12".to_string())
    );
    assert!(said(bo_second, "reason").contains("Fixed now."), "{bo_second}");
    assert_eq!(bo_second["status"], "answered");
    assert!(seats.iter().all(|row| row["council"] == "review"), "{seats:?}");
    let session = rig.read("/api/collections/shop/council-sessions/records").await;
    let second = session["records"].as_array().unwrap().iter().find(|row| row["data"]["round"] == 2).unwrap()
        ["id"]
        .clone();
    assert_eq!(bo_second["session"], second, "a seat's row names its session's");
}

/// What a session came to and where its seats said it, by a council's room or by none: the outcome, the figures,
/// how many seats answered in the asking thread, and how many seats' answers the room holds by then.
async fn as_it_came(rig: &Rig, channel: &str, root: &str, came: &Value) -> (Value, Value, usize, usize) {
    let said = thread(rig, channel, root).await;
    let in_thread = said.iter().filter(|one| one.starts_with("agent:")).count();
    let room = room_of(rig, "shop-review-room").await;
    let in_room = room_said(rig, &room)
        .await
        .iter()
        .map(|(_, under)| under.iter().filter(|one| one.starts_with("agent:")).count())
        .sum();
    (came["outputs"]["came"].clone(), came["outputs"]["figures"].clone(), in_thread, in_room)
}

#[tokio::test]
async fn a_session_handed_no_room_asks_in_the_asking_thread_as_three_did_and_comes_to_what_one_in_the_room_comes_to()
 {
    // The race of `std/council-session` 4 against 3 on the same work: a session begun under 3, or by a council of 5
    // or before not applied again since, is handed no room, and is answered by 4 as 3 decided; one of a council of 6
    // is handed its room. The same seats, answering the same, come to the same; only where they said it differs.
    let rig = rig(
        "api-sat-raced",
        &[("ann", REJECTS), ("bo", &["read", "say", "Fine.", "say", "DECISION: approve"])],
    )
    .await;
    let (_, channel) = shop(&rig, &["ann", "bo"]).await;
    council(&rig, json!({ "seats": ["agent:ann", "agent:bo"] })).await;

    let after = rig.mark();
    let root = say(&rig, &channel, "@review look again at the branch shop-12").await;
    let room = as_it_came(&rig, &channel, &root, &ended(&rig, after).await).await;
    let asker = rows_of(&rig, "council-sessions").await[0]["asked_by"].as_str().unwrap().to_string();

    // As 3 was started (what its council handed it, with no room), but keeping its ballots as 7 does.
    let after = rig.mark();
    let before = say(&rig, &channel, "the branch shop-12, as it was asked before").await;
    let seats = json!([{ "kind": "agent", "who": "ann" }, { "kind": "agent", "who": "bo" }]);
    let params = json!({
        "channel": channel, "channel_name": "shop", "root": before, "asked": "@review look again at the branch shop-12",
        "asker": asker, "asker_name": "Ada", "council": "review", "seats": seats,
        "project": "shop", "sessions": "council-sessions", "seats_table": "council-ballots", "ballots": true,
    });
    let started = json!({ "blueprint": "std/council-session", "key": format!("council-review-{before}"), "params": params });
    let (status, answer) = rig.post("/api/apply", started).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let three = as_it_came(&rig, &channel, &before, &ended(&rig, after).await).await;

    assert_eq!(
        (&room.0, &room.1),
        (&three.0, &three.1),
        "the same outcome and figures: {room:?} and {three:?}"
    );
    assert_eq!(room.0, "failed", "{room:?}");
    assert_eq!((room.2, room.3), (0, 2), "in the room, none in the asking thread: {room:?}");
    assert_eq!(
        (three.2, three.3),
        (2, 2),
        "as 3 did, in the asking thread, and nothing more in the room: {three:?}"
    );
    // Each its own row of the sessions, counted as two rounds of the same branch.
    let sessions = rows_of(&rig, "council-sessions").await;
    let rounds: Vec<i64> = sessions.iter().filter_map(|row| row["round"].as_i64()).collect();
    assert_eq!(rounds, [1, 2], "{sessions:?}");
}
