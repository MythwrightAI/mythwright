//! The product's first-run story, end to end over HTTP: sign up, open a
//! channel, bring in an agent, have it set up a project and its fleet, open
//! the fleet blueprint as text and as a graph, start the fleet, and move a
//! card across the board.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{Rig, soon};

/// What an agent or a person said in a channel, as `author: body`.
async fn transcript(rig: &Rig, channel: &str) -> Vec<String> {
    let messages = rig.read(&format!("/api/channels/{channel}/messages")).await;
    messages["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| {
            format!("{}: {}", message["author_name"].as_str().unwrap(), message["body"].as_str().unwrap())
        })
        .collect()
}

#[tokio::test]
async fn a_channel_takes_people_agents_and_bots_and_a_bot_answers_when_it_is_named() {
    let rig = Rig::new().await;
    let channel = rig.send("/api/channels", json!({ "name": "general" })).await;
    let id = channel["id"].as_str().unwrap().to_string();
    let actors = |channel: &Value| -> Vec<String> {
        channel["members"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["actor"].as_str().unwrap().to_string())
            .collect()
    };
    let me = actors(&channel).remove(0);

    // People: those with an account here can be added; nobody else can.
    let people = rig.read("/api/people").await;
    assert_eq!(people["people"], json!([{ "actor": me, "name": "Ada" }]), "names, and no addresses");
    let again = rig.send(&format!("/api/channels/{id}/members"), json!({ "actor": me })).await;
    assert_eq!(actors(&again), std::slice::from_ref(&me), "adding someone who is there changes nothing");
    let stranger = rig
        .call(
            reqwest::Method::POST,
            &format!("/api/channels/{id}/members"),
            Some(&rig.token),
            Some(json!({ "actor": "user:nobody" })),
        )
        .await;
    assert_eq!(stranger.0, 404, "{}", stranger.1);

    // A bot is a blueprint applied to the channel. It joins under its name.
    // Its command names a program that reads what was said from where it is handed: two variables.
    let says = crate::standin::line(&["put", "heard ", "var", "MESSAGE", "put", " from ", "var", "AUTHOR"]);
    let params = json!({ "channel": "general", "name": "Parrot", "run": says });
    let applied = rig
        .send(
            "/api/apply",
            json!({ "blueprint": "std/bot", "key": "bot-parrot", "params": params, "wait": true }),
        )
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let with_bot = rig.read(&format!("/api/channels/{id}")).await;
    assert_eq!(actors(&with_bot), [me.clone(), "bot:parrot".to_string()]);

    // Said to nobody, it stays quiet; named, it answers as itself, to that message.
    rig.send(&format!("/api/channels/{id}/messages"), json!({ "body": "morning all" })).await;
    let asked =
        rig.send(&format!("/api/channels/{id}/messages"), json!({ "body": "@parrot; rm -rf $HOME" })).await;
    let answer = rig.event("channel.message", |event| event.data["author"] == "bot:parrot").await;
    assert_eq!(answer.data["author_name"], "Parrot");
    assert_eq!(
        answer.data["body"], "heard @parrot; rm -rf $HOME from Ada",
        "what was said is given, never run"
    );
    assert_eq!(answer.data["reply_to"], asked["id"]);
    let said = rig.read(&format!("/api/channels/{id}/messages")).await;
    assert_eq!(said["messages"].as_array().unwrap().len(), 3, "one answer, and none to itself: {said}");

    // Asked under a message, it answers under it; and a thread is read by itself.
    let under = rig
        .send(
            &format!("/api/channels/{id}/messages"),
            json!({ "body": "@parrot and here?", "thread": asked["id"] }),
        )
        .await;
    assert_eq!(under["thread"], asked["id"]);
    let answer = rig
        .event("channel.message", |event| {
            event.data["author"] == "bot:parrot" && event.data["reply_to"] == under["id"]
        })
        .await;
    assert_eq!(answer.data["thread"], asked["id"], "{}", answer.data);
    let thread =
        rig.read(&format!("/api/channels/{id}/messages?thread={}", under["id"].as_str().unwrap())).await;
    let bodies: Vec<&str> =
        thread["messages"].as_array().unwrap().iter().map(|m| m["body"].as_str().unwrap()).collect();
    assert_eq!(bodies, ["@parrot; rm -rf $HOME", "@parrot and here?", "heard @parrot and here? from Ada"]);
    let said = rig.read(&format!("/api/channels/{id}/messages")).await;
    let shown = said["messages"].as_array().unwrap();
    assert_eq!(shown.len(), 3, "the channel itself is as it was: {said}");
    assert_eq!(shown[1]["replies"], 2, "and says how much is under the message");

    // Stopped, it is no longer in the channel.
    let instance = applied["instance"].as_str().unwrap();
    rig.send(&format!("/api/instances/{instance}/stop"), json!({})).await;
    rig.event("channel.left", |event| event.data["member"] == "bot:parrot").await;
    assert_eq!(actors(&rig.read(&format!("/api/channels/{id}")).await), [me]);
}

#[tokio::test]
async fn a_bot_given_no_command_says_back_what_was_said_and_runs_nothing() {
    let rig = Rig::new().await;
    let channel = rig.send("/api/channels", json!({ "name": "general" })).await;
    let id = channel["id"].as_str().unwrap().to_string();
    let applied = rig
        .send(
            "/api/apply",
            json!({ "blueprint": "std/bot", "key": "bot-echo", "params": { "channel": "general", "name": "Echo" }, "wait": true }),
        )
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");

    rig.send(&format!("/api/channels/{id}/messages"), json!({ "body": "@echo is $HOME anywhere; `id`?" }))
        .await;
    let answer = rig.event("channel.message", |event| event.data["author"] == "bot:echo").await;
    assert_eq!(answer.data["body"], "You said: @echo is $HOME anywhere; `id`?", "as it was written");
    // The answer is the blueprint's own: no command was started for it.
    // (What the runner says of steps is passed on and not kept, and is
    // read here as what was said.)
    let started = journal::EventQuery { topics: "step.started".into(), limit: 1000, ..Default::default() };
    let started = rig.said(started).await;
    let steps: Vec<&str> = started.iter().filter_map(|event| event.source.step.as_deref()).collect();
    assert!(steps.contains(&"say") && !steps.contains(&"answer"), "{steps:?}");
}

#[tokio::test]
async fn the_event_stream_delivers_what_happens_and_resumes_where_it_left_off() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    let client = reqwest::Client::new();
    let open = |last: Option<String>| {
        let mut request =
            client.get(format!("{}/api/events?topics=board.**", rig.url)).bearer_auth(&rig.token);
        if let Some(last) = last {
            request = request.header("last-event-id", last);
        }
        request.send()
    };
    /// Reads the stream until it has `count` events; returns their ids and topics.
    async fn take(response: &mut reqwest::Response, count: usize) -> Vec<(String, String)> {
        let mut text = String::new();
        loop {
            let frames: Vec<(String, String)> = text
                .split("\n\n")
                .filter(|frame| frame.contains("data:"))
                .filter_map(|frame| {
                    let line = |prefix: &str| {
                        frame.lines().find_map(|line| line.strip_prefix(prefix)).map(str::trim)
                    };
                    let data: Value = serde_json::from_str(line("data:")?).ok()?;
                    Some((line("id:")?.to_string(), data["topic"].as_str()?.to_string()))
                })
                .collect();
            if frames.len() >= count && text.ends_with("\n\n") {
                return frames;
            }
            let chunk =
                soon("more of the event stream", response.chunk()).await.unwrap().expect("the stream ended");
            text.push_str(&String::from_utf8_lossy(&chunk));
        }
    }

    rig.board("shop").await;
    let mut stream = open(None).await.unwrap();
    assert_eq!(stream.headers()["content-type"], "text/event-stream");
    rig.send("/api/board/shop/items", json!({ "title": "First" })).await;
    rig.send("/api/channels", json!({ "name": "noise" })).await;
    rig.send("/api/board/shop/items", json!({ "title": "Second" })).await;
    let seen = take(&mut stream, 2).await;
    assert_eq!(
        seen.iter().map(|(_, topic)| topic.as_str()).collect::<Vec<_>>(),
        ["board.item.created", "board.item.created"]
    );
    drop(stream);

    // While nobody is listening...
    rig.send("/api/board/shop/items", json!({ "title": "Third" })).await;
    // ...and a client that reconnects with the last id it saw gets exactly what it missed.
    let mut stream = open(Some(seen[0].0.clone())).await.unwrap();
    let missed = take(&mut stream, 2).await;
    assert_eq!(missed[0].0, seen[1].0, "it resumes after the event it named");
    // And then what was said meanwhile, which is another place again. An
    // id is a place to hand back and no number: nothing is worked out of it.
    assert!(missed[1].0 != seen[0].0 && missed[1].0 != seen[1].0, "{missed:?}");
    assert!(seen.iter().chain(&missed).all(|(id, _)| id.parse::<f64>().is_err()), "{seen:?} {missed:?}");
}

#[tokio::test]
async fn a_card_that_cannot_be_done_is_reported_and_not_sent_round_again() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    // The fleet set up by hand is the one that ships, up once this answers.
    let applied = rig.send("/api/projects/shop/fleet", json!({})).await;
    assert!(applied["instance"].is_string(), "{applied}");

    // The fleet's worker is the built-in assistant, which cannot do real work.
    rig.board("shop").await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Add a cart" })).await;
    let id = card["id"].as_str().unwrap();
    rig.call(
        reqwest::Method::PATCH,
        &format!("/api/board/items/{id}"),
        Some(&rig.token),
        Some(json!({ "status": "ready" })),
    )
    .await;
    rig.event("channel.message", |event| {
        event.data["body"].as_str().is_some_and(|body| body.contains("failed"))
    })
    .await;

    let said = transcript(&rig, "shop").await;
    assert!(
        said[1].starts_with("conductor: Something in the fleet failed: shop-worker-1 could not do it"),
        "{said:?}"
    );
    assert!(
        said[1].contains(&format!("`{} record set shop-agents-2 adapter=<package>`", brand::CLI)),
        "and it says what to do about it, by the row that agent is of: {said:?}"
    );
    let board = rig.read("/api/board/shop").await;
    assert_eq!(board["items"].as_array().unwrap().len(), 1, "no stray cards");
    assert_eq!(board["items"][0]["status"], "doing", "left where it stopped, for a person to see");
    // The round that failed is what was reported. The stage that asked
    // for it then went on without failing in its turn, so nothing was said
    // twice, and nothing was asked for again.
    rig.event("run.finished", |event| {
        event.data["blueprint"] == "std/working@18" && event.data["flow"] == "on.go"
    })
    .await;
    let rounds = rig.read("/api/instances?project=shop").await;
    let round = |i: &&Value| i["blueprint"] == "std/lane-round@16";
    let round_count = rounds["instances"].as_array().unwrap().iter().filter(round).count();
    assert_eq!(round_count, 1, "one attempt, not a loop");
    let said = transcript(&rig, "shop").await;
    let reports = said.iter().filter(|line| line.contains("Something in the fleet failed")).count();
    assert_eq!(reports, 1, "{said:?}");
    let fleet = rig.read(&format!("/api/instances/{}", applied["instance"].as_str().unwrap())).await;
    assert_eq!(fleet["instance"]["status"], "active", "one lane failing does not take the fleet down");
}

#[tokio::test]
async fn a_projects_board_is_what_comes_of_applying_the_blueprint_that_ships_for_it() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;

    // A project has no board until a blueprint makes one, and says so.
    let (status, none) = rig.get("/api/board/shop").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(none["error"]["message"].as_str().unwrap().contains("apply `std/board`"), "{none}");
    assert_eq!(rig.read("/api/collections?project=shop").await["collections"], json!([]));
    let apply = |params: Value| {
        let body = json!({ "blueprint": "std/board", "project": "shop", "params": params, "wait": true });
        let rig = &rig;
        async move { rig.send("/api/apply", body).await }
    };

    // As it comes: the usual columns, and nothing on it.
    let applied = apply(json!({})).await;
    assert_eq!(applied["finished"]["status"], "ok", "{}", applied["finished"]);
    let board = rig.read("/api/board/shop").await;
    assert_eq!(board["columns"], json!(["backlog", "ready", "doing", "review", "done"]));
    assert_eq!(board["items"], json!([]));
    // The behaviour says where the cards may be kept, for whoever applies it to choose from.
    let listed = rig.read("/api/behaviours/std%2Fboard").await;
    let params = listed["versions"][0]["meta"]["takes"].clone();
    let names: Vec<&str> =
        params.as_array().unwrap().iter().map(|param| param["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["columns", "store", "database"]);
    assert_eq!(params[1]["choices"], json!(["local", "files", "service"]));
    let card = rig.send("/api/board/shop/items", json!({ "title": "Sell mugs" })).await;
    assert_eq!(card["status"], "backlog", "a card starts in the first column");

    // A card that is added is a row of the board's table, and nothing is
    // started for it. What the cards of a board can do beyond being moved
    // is one blueprint for all of them, which the board started; what it
    // says of a card is in the card's history with the rest.
    let id = card["id"].as_str().unwrap().to_string();
    rig.event("collection.history", |event| event.data["record"] == id.as_str()).await;
    let running = rig.read("/api/instances").await;
    let mut running: Vec<&str> = running["instances"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["blueprint"].as_str().unwrap())
        .collect();
    running.sort_unstable();
    assert_eq!(
        running,
        ["std/board@16", "std/cards@8"],
        "the board and what looks after its cards, and nothing for the card"
    );
    let said = |history: &Value| -> Vec<String> {
        history["history"]
            .as_array()
            .unwrap()
            .iter()
            .map(|line| line["said"].as_str().unwrap().to_string())
            .collect()
    };
    let history = rig.read(&format!("/api/records/{id}/history")).await;
    assert_eq!(said(&history), ["Ada added it to backlog"], "{history}");

    // Moved to where cards are finished, that is said of it; the history has both.
    let path = format!("/api/board/items/{id}");
    rig.call(reqwest::Method::PATCH, &path, Some(&rig.token), Some(json!({ "status": "done" }))).await;
    rig.event("card.finished", |event| event.data["card"] == id.as_str()).await;
    rig.event("collection.history", |event| {
        event.data["record"] == id.as_str() && event.data["topic"] == "card.finished"
    })
    .await;
    let history = rig.read(&format!("/api/records/{id}/history")).await;
    let lines = said(&history);
    assert!(lines.iter().any(|line| line.ends_with("moved it from backlog to done")), "{lines:?}");
    assert!(lines.contains(&"it reached done".to_string()), "{lines:?}");
    rig.call(reqwest::Method::PATCH, &path, Some(&rig.token), Some(json!({ "status": "backlog" }))).await;

    // It is a collection the blueprint declared, held by the instance that
    // came of applying it, and kept where the blueprint said.
    let declared = rig.read("/api/collections?project=shop").await;
    let made = &declared["collections"][0];
    assert_eq!(
        (&made["name"], &made["store"], &made["owner"]),
        (&json!("board"), &json!("local"), &applied["instance"])
    );
    let fields: Vec<&str> =
        made["fields"].as_array().unwrap().iter().map(|f| f["name"].as_str().unwrap()).collect();
    let declared = "after again asker assignee at body due fixes given labels moved part_of plan pressed \
                    priority question rounds rung sent status taken title waiting";
    assert_eq!(fields.join(" "), declared);
    // What is asked on a card is the board's own to keep, beyond a card's
    // six, and a change to it alone is no line of the card's history.
    let question = made["fields"].as_array().unwrap().iter().find(|f| f["name"] == "question").unwrap();
    assert_eq!(
        question,
        &json!({ "name": "question", "kind": "text", "of": [], "required": false, "quiet": true })
    );
    assert_eq!(
        made["views"],
        json!([
            { "name": "board", "kind": "board", "by": "status", "saved": false },
            { "name": "order", "kind": "order", "by": "after", "saved": false, "group": "part_of", "done": "status" },
        ]),
        "a board starts as a board, and as its cards by what comes first; the other ways of laying it out are saved by whoever looks at it"
    );
    // The blueprint also says what is kept of a card's journey: some events
    // in their own words, and the rest of what is said of a card as a group.
    let kept: Vec<(&str, bool)> = made["history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| (rule["topic"].as_str().unwrap(), rule["says"].is_string()))
        .collect();
    assert!(
        kept.contains(&("board.item.moved", true)) && kept.contains(&("board.item.*", false)),
        "{kept:?}"
    );
    assert!(kept.contains(&("card.finished", true)) && kept.contains(&("card.*", false)), "{kept:?}");
    // And what a lane says of the card it took: which agent worked on it,
    // and that its branch was sent; and what is said by whatever proposes
    // that branch for merging.
    assert!(kept.contains(&("card.worked", true)), "{kept:?}");
    assert!(kept.contains(&("card.pushed", true)) && kept.contains(&("card.proposed", true)), "{kept:?}");
    // And what is said on the card itself, as on any record; and that
    // something was asked on it, and answered.
    assert!(
        kept.contains(&("record.commented", true))
            && kept.contains(&("card.asked", true))
            && kept.contains(&("card.answered", true)),
        "{kept:?}"
    );
    // And that it had to wait its turn, and that its turn came.
    assert!(kept.contains(&("card.waiting", true)) && kept.contains(&("card.taken", true)), "{kept:?}");
    // And that the cards it waited on are done.
    assert!(kept.contains(&("card.freed", true)), "{kept:?}");
    // And what an agent that looked the work over said of it.
    assert!(kept.contains(&("card.approved", true)), "{kept:?}");
    // And that somebody said how it is to be done, where a fleet plans.
    assert!(kept.contains(&("card.planned", true)), "{kept:?}");
    // And that its agent went on with it after the daemon was stopped and started again.
    assert!(kept.contains(&("card.went_on", true)), "{kept:?}");
    // And that what was changed could not be committed.
    assert!(kept.contains(&("card.unkept", true)), "{kept:?}");
    // And that a card passed by hand had its branch merged for that, or had not.
    assert!(kept.contains(&("card.merged", true)) && kept.contains(&("card.unmerged", true)), "{kept:?}");
    // And that it was left for a person, and that it waits for one where nobody is there (`waited.rs`).
    assert!(kept.contains(&("card.left", true)) && kept.contains(&("card.waits", true)), "{kept:?}");
    // And that it was given back from the Trash, said as that and not as added; and what is attached, and taken away.
    let said =
        ["board.item.created.restored", "record.attached", "record.attached.restored", "record.detached"];
    assert!(said.iter().all(|topic| kept.contains(&(*topic, true))), "{kept:?}");
    // Pressed, run long, an A/B test, asked for and declined, a number come to a word, and a later card
    // that reverted it or says it fixes it (`pressed.rs`, `slowed.rs`, `contested.rs`, `asked.rs`,
    // `prioritised.rs`, `aftermath.rs`).
    assert_eq!(kept.len(), 37);
    let instance = rig.read(&format!("/api/instances/{}", applied["instance"].as_str().unwrap())).await;
    assert_eq!(instance["instance"]["holds"], json!(["collection:board"]));

    // The same again changes nothing, and the card is where it was.
    apply(json!({})).await;
    assert_eq!(rig.read("/api/board/shop").await["items"].as_array().unwrap().len(), 1);

    // Other columns, and the board follows the blueprint; but a column
    // with a card still in it is not taken away from under the card.
    let other = json!({ "columns": ["to do", "doing", "done"] });
    let refused = apply(other.clone()).await;
    assert_eq!(refused["finished"]["status"], "failed", "{}", refused["finished"]);
    assert!(
        refused["finished"]["error"]
            .as_str()
            .unwrap()
            .contains("`backlog` is still the `status` of 1 record(s)"),
        "{}",
        refused["finished"]
    );
    let id = card["id"].as_str().unwrap();
    rig.call(
        Method::PATCH,
        &format!("/api/board/items/{id}"),
        Some(&rig.token),
        Some(json!({ "status": "doing" })),
    )
    .await;
    let applied = apply(other).await;
    assert_eq!(applied["finished"]["status"], "ok", "{}", applied["finished"]);
    let board = rig.read("/api/board/shop").await;
    assert_eq!(board["columns"], json!(["to-do", "doing", "done"]));
    assert_eq!(board["items"][0]["status"], "doing", "the card is where it was put");

    // Where the cards are kept is one of the places the blueprint names.
    let nowhere =
        json!({ "blueprint": "std/board", "project": "shop", "params": { "store": "moon" }, "wait": true });
    let (status, refused) = rig.post("/api/apply", nowhere).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let why = refused["error"]["message"].as_str().unwrap();
    assert!(why.contains("store") && why.contains("local") && why.contains("files"), "{why}");

    // Every definition the instance was given is kept, the latest first:
    // what it was applied with, by whom, and whether it held. The same
    // again was no change and is not there; the one that was refused is,
    // and says it was undone.
    let id = applied["instance"].as_str().unwrap();
    let history = rig.read(&format!("/api/instances/{id}/versions")).await;
    let versions = history["versions"].as_array().unwrap();
    let told: Vec<(u64, &str, Value)> = versions
        .iter()
        .map(|one| {
            (
                one["version"].as_u64().unwrap(),
                one["outcome"].as_str().unwrap(),
                one["params"]["columns"].clone(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            (3, "applied", json!(["to do", "doing", "done"])),
            (2, "reverted", json!(["to do", "doing", "done"])),
            (1, "applied", json!(["backlog", "ready", "doing", "review", "done"])),
        ]
    );
    assert_eq!(
        (&versions[0]["by_name"], versions[0]["by"].as_str().unwrap().starts_with("user:")),
        (&json!("Ada"), true)
    );
    assert!(versions[0]["source"].as_str().unwrap().contains("std/board@16"), "{history}");
    assert!(versions[0]["applied"].as_i64().unwrap() >= versions[2]["applied"].as_i64().unwrap());
    let (status, _) = rig.get("/api/instances/in_nothing/versions").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Kept as files instead: one file a card, in the project.
    rig.send("/api/projects", json!({ "name": "Blog" })).await;
    let body =
        json!({ "blueprint": "std/board", "project": "blog", "params": { "store": "files" }, "wait": true });
    let applied = rig.send("/api/apply", body).await;
    assert_eq!(applied["finished"]["status"], "ok", "{}", applied["finished"]);
    rig.send("/api/board/blog/items", json!({ "title": "Write the first post" })).await;
    let card = rig.read("/api/projects/blog/file?path=board/1.md").await;
    assert!(card["content"].as_str().unwrap().ends_with("# Write the first post\n"), "{card}");
    assert_eq!(rig.read("/api/board/blog").await["items"][0]["title"], "Write the first post");
}

#[tokio::test]
async fn a_handler_under_the_fleet_that_fails_is_said_in_the_fleets_channel() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    // The fleet set up by hand is the one that ships, up once this answers.
    let applied = rig.send("/api/projects/shop/fleet", json!({})).await;
    assert!(applied["instance"].is_string(), "{applied}");
    // The fleet's handlers hear what happens under it.
    let fleet = rig.event("instance.active", |event| event.data["outputs"].is_object()).await;
    let all = rig.read("/api/instances?live=true&project=shop").await;
    let fleet = all["instances"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["blueprint"] == "std/fleet@34")
        .map(|one| one["id"].as_str().unwrap().to_string())
        .unwrap_or_else(|| panic!("no fleet under the project's own: {all}, after {fleet:?}"));
    let fleet = fleet.as_str();

    // A run of a handler somewhere under it fails. Its instance goes on
    // running and says nothing of it, so the fleet does: the reason, with
    // which handler of what it was kept on the message.
    let journal = &rig.node().app.journal;
    let failed = |flow: &str| json!({ "flow": flow, "blueprint": "std/working", "error": "step `claim` failed: no", "reason": "no" });
    let of = |flow: &'static str| {
        move |event: &kernel::Event| {
            event.data["said_by"]["detail"].as_str().is_some_and(|detail| detail.starts_with(flow))
        }
    };
    journal.emit("run.failed", kernel::Source::instance(fleet), failed("on.first")).await.unwrap();
    rig.event("channel.message", of("on.first")).await;
    // What fails as a whole is said as an instance failing, once, and not
    // here as well.
    journal.emit("run.failed", kernel::Source::instance(fleet), failed("main")).await.unwrap();
    journal.emit("run.failed", kernel::Source::instance(fleet), failed("on.back")).await.unwrap();
    rig.event("channel.message", of("on.back")).await;

    let said = rig.read("/api/channels/shop/messages").await;
    let handlers: Vec<(&str, &str)> = said["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|message| message["body"].as_str().unwrap().contains("failed"))
        .map(|message| (message["body"].as_str().unwrap(), message["said_by"]["detail"].as_str().unwrap()))
        .collect();
    assert_eq!(
        handlers,
        [
            ("Something in the fleet failed: no", "on.first of std/working: step `claim` failed: no"),
            ("Something in the fleet failed: no", "on.back of std/working: step `claim` failed: no"),
        ],
        "{said}"
    );
}
