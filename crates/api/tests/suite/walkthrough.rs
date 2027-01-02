//! The product's first-run story, end to end over HTTP: sign up, open a
//! channel, bring in an agent, have it set up a project and its fleet, see
//! the fleet that ships running for it, and move a card across the board.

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
async fn from_signing_up_to_a_running_fleet() {
    let rig = Rig::new().await;

    // "User starts their first channel and brings in an agent."
    rig.send("/api/channels", json!({ "name": "general" })).await;
    // Given what starting a fleet takes, beside what an agent holds unless
    // somebody says otherwise: the fleet it starts runs as it.
    let mut scopes: Vec<&str> = kernel::principal::AGENT_SCOPES.to_vec();
    scopes.extend(["blueprints", "agents", "fleet", "shell", "emit", "inbox"]);
    let brought =
        rig.send("/api/channels/general/agents", json!({ "name": "helper", "scopes": scopes })).await;
    assert_eq!(
        (brought["agent"]["name"].as_str(), brought["agent"]["adapter"].as_str()),
        (Some("helper"), Some("builtin"))
    );
    assert_eq!(brought["channel"]["members"].as_array().unwrap().len(), 2);

    // "User asks the agent to set up a new project, Riverside Shop."
    rig.send(
        "/api/channels/general/messages",
        json!({ "body": "Please set up a new project Riverside Shop" }),
    )
    .await;
    rig.count("agent.turn.finished", 1).await;
    let projects = rig.read("/api/projects").await;
    assert_eq!(projects["projects"][0]["id"], "riverside-shop");

    // "The agent scaffolds the files in the resources tab."
    let paths = |tree: &Value| -> Vec<String> {
        tree["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["path"].as_str().unwrap().to_string())
            .collect()
    };
    let tree = rig.read("/api/projects/riverside-shop/tree").await;
    assert!(paths(&tree).contains(&"docs/overview.md".to_string()), "{:?}", paths(&tree));
    // "You can then ask the agent to set up your fleet": the fleet that
    // ships, given the project as `fleet init` gives it, and no file.
    rig.send("/api/channels/general/messages", json!({ "body": "Now set up your fleet for Riverside Shop" }))
        .await;
    rig.count("agent.turn.finished", 2).await;
    let said = transcript(&rig, "general").await;
    assert!(said[1].starts_with("helper: Created the project **Riverside Shop**"), "{said:?}");
    assert!(said[3].starts_with("helper: The fleet for `riverside-shop` is set up"), "{said:?}");
    let tree = rig.read("/api/projects/riverside-shop/tree").await;
    assert!(paths(&tree).iter().all(|path| !path.contains("fleet.")), "{:?}", paths(&tree));

    // It runs as the behaviour that ships, told the project and its channel.
    rig.event("instance.started", |event| event.data["blueprint"] == "std/fleet@40").await;
    let ran = rig.read("/api/projects/riverside-shop/blueprints").await;
    let fleet = ran["blueprints"].as_array().unwrap().iter().find(|one| one["name"] == "std/fleet").cloned();
    let fleet = fleet.unwrap_or_else(|| panic!("the fleet is not among what the project runs: {ran}"));
    assert_eq!((fleet["live"].as_u64(), fleet["written"].as_str()), (Some(1), Some("rust")), "{fleet}");
    let params = &fleet["instances"][0]["params"];
    assert_eq!(
        (params["project"].as_str(), params["channel"].as_str()),
        (Some("riverside-shop"), Some("riverside-shop"))
    );
    assert_eq!(ran["texts"], 0, "{ran}");
    // Asked again, it is the fleet that is there.
    rig.send("/api/channels/general/messages", json!({ "body": "Set up the fleet for Riverside Shop" }))
        .await;
    rig.count("agent.turn.finished", 3).await;
    let said = transcript(&rig, "general").await;
    assert!(said[5].starts_with("helper: The fleet for `riverside-shop` was set up already"), "{said:?}");

    rig.event("channel.message", |event| {
        event.data["body"]
            .as_str()
            .is_some_and(|body| body.starts_with("The fleet for riverside-shop is up."))
    })
    .await;
    let said = transcript(&rig, "riverside-shop").await;
    assert_eq!(
        said,
        [
            "Riverside Shop conductor: The fleet for riverside-shop is up. riverside-shop-architect-1 is here to talk a change \
             over with, and one agent works cards.\n\nSay what you want changed in this channel and \
             riverside-shop-architect-1 answers; asked for the plan of a change, it writes one whose tickets \
             become cards. Or add a card to the board yourself and move it to ready: it is worked when its \
             turn comes.\n\nWho is in the fleet and what they do with a card are two tables of the project, \
             `agents` and `stages`: change a row of either and the fleet follows.\n\nWrite `@conductor help` \
             here for what I take as a command."
        ]
    );
    // It names the architect and asks it nothing: nobody was given a turn by being told of.
    let asked = rig.read("/api/agents/riverside-shop-architect-1/turns").await;
    assert_eq!(asked["turns"].as_array().unwrap().len(), 0, "{asked}");
    let agents = rig.read("/api/agents").await;
    let names: Vec<&str> =
        agents["agents"].as_array().unwrap().iter().map(|agent| agent["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        ["helper", "riverside-shop-architect-1", "riverside-shop-worker-1"],
        "the fleet brought in its own agents"
    );

    // Give the fleet's worker something that can do work (in the tests, a
    // stand-in program; on a real device, an agent CLI).
    rig.send("/api/agents", json!({ "name": "riverside-shop-worker-1", "adapter": "worker" })).await;

    // A card that becomes ready is worked, and taken to review.
    rig.board("riverside-shop").await;
    let card = rig
        .send(
            "/api/board/riverside-shop/items",
            json!({ "title": "Add a cart", "body": "Customers need one." }),
        )
        .await;
    let id = card["id"].as_str().unwrap();
    let (status, moved) = rig
        .call(
            reqwest::Method::PATCH,
            &format!("/api/board/items/{id}"),
            Some(&rig.token),
            Some(json!({ "status": "ready" })),
        )
        .await;
    assert_eq!((status, moved["status"].as_str()), (StatusCode::OK, Some("ready")));
    rig.event("board.item.moved", |event| event.data["to"] == "review").await;
    rig.event("run.finished", |event| {
        event.data["blueprint"] == "std/working@27" && event.data["flow"] == "on.go"
    })
    .await;

    // The fleet is there, and with nobody to review, nothing is running
    // for the card: it is a row in review.
    let board = rig.read("/api/board/riverside-shop").await;
    assert_eq!(board["items"][0]["status"], "review");
    let lanes = rig.read("/api/processes?live=true&project=riverside-shop").await;
    let blueprints: Vec<&str> =
        lanes["instances"].as_array().unwrap().iter().map(|i| i["blueprint"].as_str().unwrap()).collect();
    assert!(blueprints.contains(&"std/fleet@40"), "{blueprints:?}");
    let for_the_card: Vec<&Value> = lanes["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["key"].as_str().is_some_and(|key| key.ends_with(id)))
        .collect();
    assert_eq!(for_the_card, [] as [&Value; 0], "nothing is kept running for a card nobody is working");
    // The agent said what it did on the card, in its own name, not the
    // lane's; the channel has it only where nobody answers there in time.
    let its = id.to_string();
    rig.event("collection.history", move |event| {
        event.data["topic"] == "record.commented" && event.data["record"] == its.as_str()
    })
    .await;
    let history = rig.read(&format!("/api/records/{id}/history")).await;
    let said: Vec<(&str, &str)> = history["history"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|line| line["topic"] == "record.commented")
        .map(|line| (line["data"]["by"].as_str().unwrap(), line["data"]["body"].as_str().unwrap()))
        .collect();
    assert_eq!(said, [("agent:riverside-shop-worker-1", "I did the work.")], "{history}");
    let said = transcript(&rig, "riverside-shop").await;
    assert_eq!(said.len(), 1, "nothing more in the channel yet: {said:?}");

    // Finished, the card says so, and the stage that worked it tidies
    // its place away.
    rig.call(
        reqwest::Method::PATCH,
        &format!("/api/board/items/{id}"),
        Some(&rig.token),
        Some(json!({ "status": "done" })),
    )
    .await;
    rig.event("card.finished", |event| event.data["stage"] == "done").await;
    rig.event("run.finished", |event| {
        event.data["blueprint"] == "std/working@27" && event.data["flow"] == "on.tidied"
    })
    .await;

    // All of it can be found, and all of it was measured.
    rig.node().app.studio.search.catch_up().await.unwrap();
    let found = rig.read("/api/search?q=cart").await;
    let kinds: Vec<&str> =
        found["hits"].as_array().unwrap().iter().map(|hit| hit["kind"].as_str().unwrap()).collect();
    assert!(kinds.contains(&"card"), "{kinds:?}");
    let found = rig.read("/api/search?q=works cards&kind=message").await;
    assert_eq!(found["hits"][0]["kind"], "message", "what was said in channels is searchable too: {found}");
    let steps = rig.read("/api/metrics?name=step&by=action").await;
    let actions: Vec<&str> =
        steps["series"].as_array().unwrap().iter().map(|s| s["labels"]["action"].as_str().unwrap()).collect();
    for expected in
        ["system.check", "channel.ensure", "agent.ensure", "agent.task", "board.move", "std/lane-round"]
    {
        assert!(actions.contains(&expected), "no measurement for `{expected}`: {actions:?}");
    }
    let http = rig.read("/api/metrics?name=http&by=route,caller").await;
    assert!(
        http["series"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["labels"]["route"] == "/api/apply" && s["labels"]["caller"] == "cli")
    );
    let turns = rig.read("/api/metrics?name=agent.turn&by=slot").await;
    assert_eq!(turns["series"].as_array().unwrap().len(), 2, "both agents' turns: {turns}");
    // All of that is told apart by what each measurement says of itself.
    // None of it is a label, which only a behaviour gives: a name that
    // turns up here is missing from the names labels may not have.
    assert_eq!(rig.read("/api/metrics/labels").await, json!({ "labels": {} }));

    // A project can be asked about by itself: what ran for it, and how it went.
    let count = |answer: &Value| answer["series"][0]["total"]["count"].as_u64().unwrap_or(0);
    let all = count(&rig.read("/api/metrics?name=run").await);
    let ours = count(&rig.read("/api/metrics?name=run&labels=project:riverside-shop").await);
    assert!(ours > 0 && ours <= all, "{ours} of {all} runs were for the project");
    assert_eq!(count(&rig.read("/api/metrics?name=run&labels=project:nonesuch").await), 0);
    let runs = rig.read("/api/runs?project=riverside-shop").await;
    let instances = rig.read("/api/processes?project=riverside-shop").await;
    let known: Vec<&str> =
        instances["instances"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap()).collect();
    let listed = runs["runs"].as_array().unwrap();
    assert!(!listed.is_empty(), "the project's runs are listed: {runs}");
    assert!(listed.iter().all(|run| known.contains(&run["instance"].as_str().unwrap())), "{runs}");
    assert_eq!(rig.read("/api/runs?project=nonesuch").await["runs"], json!([]));
}

#[tokio::test]
async fn the_assistant_asked_for_a_fleet_it_may_not_start_says_what_it_lacks_and_starts_nothing() {
    let rig = Rig::new().await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    rig.send("/api/channels/general/agents", json!({ "name": "helper" , "template": "helper" })).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels/general/messages", json!({ "body": "Set up the fleet for Shop" })).await;
    rig.count("agent.turn.finished", 1).await;
    let said = transcript(&rig, "general").await;
    assert!(said[1].starts_with(
        "helper: I could not set the fleet up: starting a fleet takes `blueprints:run`, `fleet`, `agents`, \
         `blueprints`, `shell`, `inbox`, `emit:fleet.arranged`"
    ), "{said:?}");
    assert!(said[1].contains("`emit:pool.asked`"), "{said:?}");
    assert!(said[1].ends_with(
        "which helper does not hold, and an agent holds only what somebody gives it. \
         Set it up yourself with `mw fleet init shop`, or give helper those and ask again. `shop` has no board \
         yet, and a fleet works one: give it its board first (`mw apply std/board --project shop`)."
    ), "{said:?}");
    let live = rig.read("/api/processes?live=true&project=shop").await;
    let fleets =
        live["instances"].as_array().unwrap().iter().filter(|one| one["blueprint"] == "std/fleet@40");
    assert_eq!(fleets.count(), 0, "{live}");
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

    // A bot is a behaviour applied to the channel. It joins under its name.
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
    rig.send(&format!("/api/processes/{instance}/stop"), json!({})).await;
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
    // The answer is the behaviour's own: no command was started for it.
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
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let client = crate::client();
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
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    // The fleet set up by hand is the one that ships, up once this answers.
    let applied = rig.send("/api/projects/shop/fleet", json!({})).await;
    assert!(applied["instance"].is_string(), "{applied}");

    // The fleet's worker is the built-in assistant, which cannot do real work.
    rig.board("shop").await;
    let card = rig
        .send("/api/board/shop/items", json!({ "title": "Add a cart", "body": "Customers need one." }))
        .await;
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
        said[1].starts_with("Shop conductor: Something in the fleet failed: shop-worker-1 could not do it"),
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
        event.data["blueprint"] == "std/working@27" && event.data["flow"] == "on.go"
    })
    .await;
    let rounds = rig.read("/api/processes?project=shop").await;
    let round = |i: &&Value| i["blueprint"] == "std/lane-round@18";
    let round_count = rounds["instances"].as_array().unwrap().iter().filter(round).count();
    assert_eq!(round_count, 1, "one attempt, not a loop");
    let said = transcript(&rig, "shop").await;
    let reports = said.iter().filter(|line| line.contains("Something in the fleet failed")).count();
    assert_eq!(reports, 1, "{said:?}");
    let fleet = rig.read(&format!("/api/processes/{}", applied["instance"].as_str().unwrap())).await;
    assert_eq!(fleet["instance"]["status"], "active", "one lane failing does not take the fleet down");
}

#[tokio::test]
async fn a_projects_board_is_what_comes_of_applying_the_blueprint_that_ships_for_it() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;

    // A project has no board until a behaviour makes one, and says so.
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
    let listed = rig.read("/api/blueprints/std%2Fboard").await;
    let params = listed["versions"][0]["meta"]["takes"].clone();
    let names: Vec<&str> =
        params.as_array().unwrap().iter().map(|param| param["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["columns", "store", "database", "kinds"]);
    assert_eq!(params[1]["choices"], json!(["local", "files", "service"]));
    let card =
        rig.send("/api/board/shop/items", json!({ "title": "Sell mugs", "body": "By the till." })).await;
    assert_eq!(card["status"], "backlog", "a card starts in the first column");

    // A card that is added is a row of the board's table, and nothing is
    // started for it. What the cards of a board can do beyond being moved
    // is one behaviour for all of them, which the board started; what it
    // says of a card is in the card's history with the rest.
    let id = card["id"].as_str().unwrap().to_string();
    rig.event("collection.history", |event| event.data["record"] == id.as_str()).await;
    let running = crate::but_conductors(&rig.read("/api/processes").await["instances"]);
    let mut running: Vec<&str> =
        running.as_array().unwrap().iter().map(|one| one["blueprint"].as_str().unwrap()).collect();
    running.sort_unstable();
    assert_eq!(
        running,
        ["std/board@29", "std/cards@10"],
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

    // It is a collection the behaviour declared, held by the instance that
    // came of applying it, and kept where the behaviour said.
    let declared = rig.read("/api/collections?project=shop").await;
    let made = &declared["collections"][0];
    assert_eq!(
        (&made["name"], &made["store"], &made["owner"]),
        (&json!("board"), &json!("local"), &applied["instance"])
    );
    let fields: Vec<&str> =
        made["fields"].as_array().unwrap().iter().map(|f| f["name"].as_str().unwrap()).collect();
    let declared = "after again asker asks_first asks_lead asks_then asks_wait assignee at blocking body closed_as \
                    decides due duplicate_of fixes given kind labels members moved needed part_of picks plan pressed priority put_back question release rounds \
                    rung seating seats sent skips status taken through title try waiting";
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
            { "name": "board", "kind": "board", "by": "status", "saved": false, "visibility": "shared" },
            { "name": "order", "kind": "order", "by": "after", "saved": false, "group": "part_of", "done": "status", "visibility": "shared" },
        ]),
        "a board starts as a board, and as its cards by what comes first; the other ways of laying it out are saved by whoever looks at it"
    );
    // The behaviour also says what is kept of a card's journey: some events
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
    // And what happened to its code (`coded.rs`).
    let coded = ["card.branched", "card.committed", "card.landed"];
    assert!(coded.iter().all(|topic| kept.contains(&(*topic, true))), "{kept:?}");
    // And that it was left for a person, and that it waits for one where nobody is there (`waited.rs`).
    assert!(kept.contains(&("card.left", true)) && kept.contains(&("card.waits", true)), "{kept:?}");
    // And that it was given back from the Trash, said as that and not as added; and what is attached, and taken away.
    let said =
        ["board.item.created.restored", "record.attached", "record.attached.restored", "record.detached"];
    assert!(said.iter().all(|topic| kept.contains(&(*topic, true))), "{kept:?}");
    // Pressed, run long, an A/B test, asked for and declined, a number come to a word, and a later card
    // that reverted it or says it fixes it (`pressed.rs`, `slowed.rs`, `contested.rs`, `asked.rs`,
    // `prioritised.rs`, `aftermath.rs`).
    // And what its council is under as it is taken in, and each mark of it (`carded.rs`).
    assert!(kept.contains(&("card.council", true)) && kept.contains(&("card.marked", true)), "{kept:?}");
    // And how a change of its due date, and of the cards it waits on, blocks and fixes, is said; and that it
    // was begun while it waited on cards not done (`dependencies.rs`).
    let fields = [
        "board.item.updated.due",
        "board.item.updated.after.added",
        "board.item.updated.after.taken",
        "board.item.updated.blocking.added",
        "board.item.updated.blocking.taken",
        "board.item.updated.fixes.added",
        "board.item.updated.fixes.taken",
        "board.item.updated.try",
        "board.item.blocked",
    ];
    assert!(fields.iter().all(|topic| kept.contains(&(*topic, true))), "{kept:?}");
    // And that a turn that met its sign-in file being written was tried again (`rewritten.rs`).
    assert!(kept.contains(&("agent.turn.again", true)), "{kept:?}");
    // And that a link was taken away where git writes in its repository (`through.rs`, the agents' suite).
    assert!(kept.contains(&("place.unlinked", true)), "{kept:?}");
    assert_eq!(kept.len(), 53);
    let instance = rig.read(&format!("/api/processes/{}", applied["instance"].as_str().unwrap())).await;
    assert_eq!(
        instance["instance"]["holds"],
        json!(["collection:kinds", "collection:releases", "collection:board"])
    );

    // The same again changes nothing, and the card is where it was.
    apply(json!({})).await;
    assert_eq!(rig.read("/api/board/shop").await["items"].as_array().unwrap().len(), 1);

    // Other columns, and the board follows the behaviour; but a column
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

    // Where the cards are kept is one of the places the behaviour names.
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
    let history = rig.read(&format!("/api/processes/{id}/versions")).await;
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
    assert!(versions[0]["source"].as_str().unwrap().contains("std/board@29"), "{history}");
    assert!(versions[0]["applied"].as_i64().unwrap() >= versions[2]["applied"].as_i64().unwrap());
    let (status, _) = rig.get("/api/processes/in_nothing/versions").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Kept as files instead: one file a card, in the project.
    rig.send("/api/projects", json!({ "name": "Blog", "set_up": false })).await;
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
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    // The fleet set up by hand is the one that ships, up once this answers.
    let applied = rig.send("/api/projects/shop/fleet", json!({})).await;
    assert!(applied["instance"].is_string(), "{applied}");
    // The fleet's handlers hear what happens under it.
    let fleet = rig.event("instance.active", |event| event.data["outputs"].is_object()).await;
    let all = rig.read("/api/processes?live=true&project=shop").await;
    let fleet = all["instances"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["blueprint"] == "std/fleet@40")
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
    journal.emit("run.failed", kernel::Source::process(fleet), failed("on.first")).await.unwrap();
    rig.event("channel.message", of("on.first")).await;
    // What fails as a whole is said as an instance failing, once, and not
    // here as well.
    journal.emit("run.failed", kernel::Source::process(fleet), failed("main")).await.unwrap();
    journal.emit("run.failed", kernel::Source::process(fleet), failed("on.back")).await.unwrap();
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
