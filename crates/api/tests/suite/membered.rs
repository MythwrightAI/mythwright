//! Everyone on a card and what each does there (`GET`/`POST
//! /api/board/items/{id}/members`, a card's Members): settings kept for
//! that one card, each falling back to the board's or the member's own
//! where unsaid, taken from the next thing they apply to, said in the
//! card's history as whoever set them, and set by whoever may change the
//! card. Played with stand-ins.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::person;

/// A factory whose agents run on the stand-ins `adapters` names, with a
/// project whose board is the one that ships.
async fn rig(label: &str, adapters: &[(&str, &[&str])]) -> Rig {
    let adapters: Vec<(String, Vec<String>)> =
        adapters.iter().map(|(name, does)| (name.to_string(), crate::standin::argv(does))).collect();
    let rig = Rig::with(label, move |config, _| config.adapters.extend(adapters)).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    rig
}

async fn card(rig: &Rig, title: &str) -> String {
    let made = rig.send("/api/board/shop/items", json!({ "title": title })).await;
    made["id"].as_str().unwrap().to_string()
}

async fn say(rig: &Rig, card: &str, words: &str) {
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": words })).await;
}

/// Sets what `who` does on `card`, as the owner: what the card's Members say then.
async fn set(rig: &Rig, card: &str, who: &str, settings: Value) -> Value {
    rig.send(&format!("/api/board/items/{card}/members"), json!({ "who": who, "set": settings })).await
}

/// Says `words` naming `helper` on `card`, and waits for what heard it to say it did not ask `helper` (`agent.named`).
async fn not_asked(rig: &Rig, card: &str, words: &str) {
    let mark = rig.mark();
    say(rig, card, words).await;
    let card = format!("{card}#");
    rig.event("agent.named", move |event| {
        event.seq > mark
            && event.data["slot"] == "helper"
            && event.data["asked"] == false
            && event.data["at"].as_str().is_some_and(|at| at.starts_with(card.as_str()))
    })
    .await;
}

async fn members(rig: &Rig, card: &str) -> Value {
    rig.read(&format!("/api/board/items/{card}/members")).await
}

/// The one of a card's Members that is `actor`.
fn of<'a>(listing: &'a Value, actor: &str) -> &'a Value {
    listing["members"].as_array().unwrap().iter().find(|one| one["actor"] == actor).unwrap_or(&Value::Null)
}

/// What was said on `card`, oldest first, once there are `count` comments.
async fn said(rig: &Rig, card: &str, count: usize) -> Vec<(String, String)> {
    loop {
        let mark = rig.mark();
        let lines = comments(rig, card).await;
        if lines.len() >= count {
            return lines;
        }
        rig.event("collection.history", |event| event.seq > mark).await;
    }
}

async fn comments(rig: &Rig, card: &str) -> Vec<(String, String)> {
    let history = rig.read(&format!("/api/records/{card}/history")).await;
    history["history"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|line| line["topic"] == "record.commented")
        .map(|line| {
            let text = |key: &str| line["data"][key].as_str().unwrap_or_default().to_string();
            (text("by"), text("body"))
        })
        .collect()
}

/// The lines of a card's history, once one says `wanted`.
async fn history_saying(rig: &Rig, card: &str, wanted: &str) -> Vec<String> {
    loop {
        let mark = rig.mark();
        let history = rig.read(&format!("/api/records/{card}/history")).await;
        let lines: Vec<String> = history["history"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|line| line["said"].as_str().unwrap_or_default().to_string())
            .collect();
        if lines.iter().any(|line| line.contains(wanted)) {
            return lines;
        }
        rig.event("collection.history", |event| event.seq > mark).await;
    }
}

/// How many turns `slot` has been given.
async fn turns_of(rig: &Rig, slot: &str) -> usize {
    let query = journal::EventQuery { topics: "agent.turn.queued".into(), limit: 1000, ..Default::default() };
    // Every journal once: kept one way, the factory's and the project's are one, and read as two each turn was
    // counted twice (card 629).
    rig.said(query).await.iter().filter(|event| event.data["slot"] == slot).count()
}

fn token_of(rig: &Rig, agent: &str) -> String {
    std::fs::read_to_string(rig.dir.join(format!("data/slots/{agent}/token"))).unwrap().trim().to_string()
}

#[tokio::test]
async fn what_a_card_says_of_somebody_on_it_is_that_cards_alone_falls_back_where_unsaid_and_is_said_in_its_history()
 {
    let rig = rig("api-membered-kept", &[("plain", &["swallow", "say", "Noted."])]).await;
    rig.send("/api/agents", json!({ "name": "helper", "adapter": "plain" })).await;
    let (one, other) = (card(&rig, "Sell mugs").await, card(&rig, "Sell cups").await);

    // Brought on with a role: kept for this card, and the rest falls back.
    let listing =
        set(&rig, &one, "helper", json!({ "role": "reviewer", "follows": "off", "turns": 4 })).await;
    let helper = of(&listing, "agent:helper");
    assert_eq!(helper["marks"], json!(["reviewer", "member"]), "{listing}");
    assert_eq!(helper["own"]["role"], "reviewer");
    assert_eq!(helper["applies"]["follows"], json!({ "value": false, "from": "card" }));
    assert_eq!(helper["applies"]["may"]["from"], "own", "{helper}");
    assert_eq!(helper["applies"]["spend"]["turns"], 4);
    assert!(of(&members(&rig, &other).await, "agent:helper").is_null(), "another card says nothing of it");
    // How many are on each, which a card's tabs say, is read alone.
    let count = |card: String| {
        let rig = &rig;
        async move { rig.read(&format!("/api/board/items/{card}/members?count=true")).await["count"].clone() }
    };
    // Whoever added each is on it.
    assert_eq!((count(one.clone()).await, count(other.clone()).await), (json!(2), json!(1)));

    // Unsaid again, it is the board's.
    let listing = set(&rig, &one, "helper", json!({ "follows": null })).await;
    assert_eq!(of(&listing, "agent:helper")["applies"]["follows"], json!({ "value": true, "from": "board" }));
    let listing = set(&rig, &one, "helper", json!({ "role": "watcher" })).await;
    assert_eq!(of(&listing, "agent:helper")["applies"]["follows"], json!({ "value": true, "from": "role" }));

    // Made its worker, it is given the card, and that is one line too.
    let listing = set(&rig, &one, "helper", json!({ "role": "worker" })).await;
    let helper = of(&listing, "agent:helper");
    assert_eq!(helper["applies"]["role"], json!({ "value": "worker", "from": "assignee" }));
    assert_eq!(crate::fleets::card(&rig, &one).await["assignee"], "agent:helper");

    // A person is told as the card says; taken off, they are on it no more.
    let mira = person(&rig, "Mira").await;
    let listing = set(&rig, &one, "mira", json!({ "notify": "all" })).await;
    assert_eq!(of(&listing, &mira.actor)["applies"]["notify"], json!({ "value": "all", "from": "card" }));
    let listing =
        rig.send(&format!("/api/board/items/{one}/members"), json!({ "who": "mira", "remove": true })).await;
    assert!(of(&listing, &mira.actor).is_null(), "{listing}");

    let lines = history_saying(&rig, &one, "took Mira off it").await;
    for line in [
        "Ada brought helper onto it, and made helper a reviewer here, set helper to answer here only when named \
         and limited helper to 4 turns here",
        "Ada left whether helper follows what is said here to the board",
        "Ada made helper a watcher here",
        "Ada made helper its worker here",
        "Ada brought Mira onto it, and set Mira to be told of every comment here",
        "Ada took Mira off it",
    ] {
        assert!(lines.iter().any(|said| said == line), "{line:?} in {lines:#?}");
    }

    // What is no setting, or no value of one, is refused in a sentence and changes nothing.
    for (settings, says) in [
        (json!({ "role": "boss" }), "is not a role on a card"),
        (json!({ "notify": "all" }), "an agent is not told"),
        (json!({ "colour": "red" }), "is not something said"),
    ] {
        let (status, refused) = rig
            .call(
                Method::POST,
                &format!("/api/board/items/{one}/members"),
                Some(&rig.token),
                Some(json!({ "who": "helper", "set": settings })),
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(refused["error"]["message"].as_str().unwrap_or_default().contains(says), "{refused}");
    }
}

#[tokio::test]
async fn an_agent_its_card_sets_to_answer_only_when_named_answers_there_only_where_it_is_named_and_words_stop_one_set_to_follow()
 {
    let rig = rig("api-membered-follows", &[("plain", &["swallow", "say", "Noted."])]).await;
    rig.send("/api/agents", json!({ "name": "helper", "adapter": "plain" , "template": "helper" })).await;
    rig.send("/api/agents", json!({ "name": "scout", "adapter": "plain" , "template": "helper" })).await;
    let id = card(&rig, "Sell mugs").await;
    // The board has agents follow; the card says this one does not.
    set(&rig, &id, "helper", json!({ "follows": "off" })).await;
    say(&rig, &id, "@helper hello").await;
    said(&rig, &id, 2).await;
    say(&rig, &id, "And the price?").await;
    say(&rig, &id, "@helper and the price?").await;
    let lines = said(&rig, &id, 5).await;
    assert_eq!(lines[4].0, "agent:helper", "{lines:?}");
    assert_eq!(turns_of(&rig, "helper").await, 2, "not asked where it was not named");

    // One set to follow answers without ever having been named.
    set(&rig, &id, "scout", json!({ "follows": "on" })).await;
    let talking = rig.read(&format!("/api/board/items/{id}/talking")).await;
    assert_eq!(talking["following"], json!(["scout"]), "{talking}");
    say(&rig, &id, "Anyone?").await;
    let lines = said(&rig, &id, 7).await;
    assert_eq!(lines[6], ("agent:scout".to_string(), "Noted.".to_string()), "{lines:?}");
    assert_eq!(turns_of(&rig, "helper").await, 2);

    // Told to stop by words, it stops all the same, and its Members say so.
    say(&rig, &id, "@scout stop").await;
    let lines = history_saying(&rig, &id, "set scout to answer here only when named").await;
    assert!(lines.iter().any(|line| line == "Ada set scout to answer here only when named"), "{lines:#?}");
    let listing = members(&rig, &id).await;
    assert_eq!(of(&listing, "agent:scout")["applies"]["follows"], json!({ "value": false, "from": "card" }));
    say(&rig, &id, "Anyone at all?").await;
    say(&rig, &id, "@helper last one").await;
    let lines = said(&rig, &id, 11).await;
    assert_eq!(lines[10].0, "agent:helper", "{lines:?}");
    assert_eq!(turns_of(&rig, "scout").await, 1, "stopped, it was not asked again");
}

#[tokio::test]
async fn an_agent_its_card_sets_only_to_read_and_comment_is_told_so_and_refused_changing_the_card() {
    // Says back what it was handed.
    let rig = rig("api-membered-reads", &[("echo", &["cat"])]).await;
    rig.send("/api/agents", json!({ "name": "helper", "adapter": "echo" , "template": "helper" })).await;
    let id = card(&rig, "Sell mugs").await;
    let token = token_of(&rig, "helper");
    // As it holds by itself, it may move the card.
    let (status, moved) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{id}"),
            Some(&token),
            Some(json!({ "status": "ready" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{moved}");

    let listing = set(&rig, &id, "helper", json!({ "may": "read" })).await;
    assert_eq!(of(&listing, "agent:helper")["applies"]["may"]["value"], "read");
    say(&rig, &id, "@helper move it on, please").await;
    let lines = said(&rig, &id, 2).await;
    assert!(lines[1].1.contains("its Members set you to read and comment only here"), "{lines:?}");
    assert!(!lines[1].1.contains("board move"), "it is not offered what it may not do: {}", lines[1].1);

    // Moving it, setting it and taking it away are refused it, saying why.
    for (method, change) in [
        (Method::PATCH, Some(json!({ "status": "doing" }))),
        (Method::PATCH, Some(json!({ "title": "Mugs" }))),
    ] {
        let (status, refused) =
            rig.call(method, &format!("/api/board/items/{id}"), Some(&token), change).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
        assert!(
            refused["error"]["message"].as_str().unwrap().contains("may only read and comment on"),
            "{refused}"
        );
    }
    let (status, _) = rig.call(Method::DELETE, &format!("/api/board/items/{id}"), Some(&token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    // And it sets nothing of itself on the card.
    let (status, refused) = rig
        .call(
            Method::POST,
            &format!("/api/board/items/{id}/members"),
            Some(&token),
            Some(json!({ "who": "helper", "set": { "may": "change" } })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let card = crate::fleets::card(&rig, &id).await;
    assert_eq!((card["status"].as_str(), card["title"].as_str()), (Some("ready"), Some("Sell mugs")));
    // Its comments are its own still.
    let (status, _) = rig
        .call(
            Method::POST,
            &format!("/api/records/{id}/comments"),
            Some(&token),
            Some(json!({ "body": "Seen." })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn a_model_set_for_an_agent_on_a_card_is_what_its_next_turn_there_runs_on_and_nowhere_else() {
    let rig = rig("api-membered-model", &[("modelled", &["swallow", "say", "Answered on {model}."])]).await;
    rig.send(
        "/api/agents",
        json!({ "name": "helper", "adapter": "modelled", "model": "quick" , "template": "helper" }),
    )
    .await;
    let (one, other) = (card(&rig, "Sell mugs").await, card(&rig, "Sell cups").await);
    let listing = set(&rig, &one, "helper", json!({ "model": "deep" })).await;
    assert_eq!(of(&listing, "agent:helper")["applies"]["model"], json!({ "value": "deep", "from": "card" }));
    say(&rig, &one, "@helper which?").await;
    say(&rig, &other, "@helper which?").await;
    assert_eq!(said(&rig, &one, 2).await[1].1, "Answered on deep.");
    assert_eq!(said(&rig, &other, 2).await[1].1, "Answered on quick.");
    // Unsaid, it is its own again from the next turn.
    set(&rig, &one, "helper", json!({ "model": null })).await;
    say(&rig, &one, "@helper and now?").await;
    assert_eq!(said(&rig, &one, 4).await[3].1, "Answered on quick.");
}

#[tokio::test]
async fn an_agent_past_its_spend_limit_on_a_card_stops_there_and_the_card_says_so_once() {
    let rig = rig("api-membered-spent", &[("plain", &["swallow", "say", "Noted."])]).await;
    rig.send("/api/agents", json!({ "name": "helper", "adapter": "plain" , "template": "helper" })).await;
    let id = card(&rig, "Sell mugs").await;
    set(&rig, &id, "helper", json!({ "turns": 1 })).await;
    say(&rig, &id, "@helper hello").await;
    said(&rig, &id, 2).await;
    say(&rig, &id, "@helper again?").await;
    let lines = said(&rig, &id, 4).await;
    assert_eq!(lines[3].0, "system", "{lines:?}");
    assert!(
        lines[3].1.starts_with("helper has had 1 turn on this card, as many as its Members allow"),
        "{lines:?}"
    );
    // Asked once more, nothing more is said. Its limit is raised only once the listener has come past this ask
    // (card 1491): raised before, the ask is read against the raised limit and answered, a second turn.
    not_asked(&rig, &id, "@helper and again?").await;
    say(&rig, &id, "Thanks.").await;
    let lines = said(&rig, &id, 6).await;
    assert_eq!(lines.iter().filter(|(by, _)| by == "system").count(), 1, "{lines:?}");
    assert_eq!(turns_of(&rig, "helper").await, 1);
    let listing = members(&rig, &id).await;
    let spend = &of(&listing, "agent:helper")["applies"]["spend"];
    assert_eq!((&spend["had"], spend["stopped"].is_string()), (&json!(1), true), "{spend}");

    // Raised, it answers again.
    set(&rig, &id, "helper", json!({ "turns": 2 })).await;
    say(&rig, &id, "@helper now?").await;
    let lines = said(&rig, &id, 8).await;
    assert_eq!(lines[7], ("agent:helper".to_string(), "Noted.".to_string()), "{lines:?}");
}

#[tokio::test]
async fn a_person_is_told_of_a_card_as_its_members_say_every_comment_and_reply_only_when_named_or_nothing() {
    let rig = rig("api-membered-told", &[]).await;
    let (mira, nell, otto) =
        (person(&rig, "Mira").await, person(&rig, "Nell").await, person(&rig, "Otto").await);
    let id = card(&rig, "Sell mugs").await;
    set(&rig, &id, "mira", json!({ "notify": "all" })).await;
    set(&rig, &id, "nell", json!({ "notify": "none" })).await;
    set(&rig, &id, "otto", json!({})).await;
    say(&rig, &id, "Blue ones sell best.").await;
    // A reply in its thread is something said on the card as any comment is.
    let history = loop {
        let mark = rig.mark();
        let history = rig.read(&format!("/api/records/{id}/history")).await;
        if history["history"].as_array().unwrap().iter().any(|line| line["topic"] == "record.commented") {
            break history;
        }
        rig.event("collection.history", |event| event.seq > mark).await;
    };
    let first = history["history"]
        .as_array()
        .unwrap()
        .iter()
        .find(|line| line["topic"] == "record.commented")
        .unwrap()["seq"]
        .as_u64()
        .unwrap();
    let reply = json!({ "body": "@nell @otto what do you think?", "parent": rig.number(first) });
    rig.send(&format!("/api/records/{id}/comments"), reply).await;
    // Told by the keeper of histories as it writes the comments' lines, in
    // their order: Otto's line is of the second, told once the first was.
    let otto_actor = otto.actor.clone();
    rig.event("inbox.told", move |event| event.data["owner"] == otto_actor.as_str()).await;
    let lines = |token: String| {
        let rig = &rig;
        async move {
            let (status, inbox) = rig.call(Method::GET, "/api/inbox", Some(&token), None).await;
            assert_eq!(status, StatusCode::OK, "{inbox}");
            let all = inbox["lines"].as_array().cloned().unwrap_or_default();
            all.into_iter().filter(|line| line["kind"] == "commented").count()
        }
    };
    // Every comment; only where named; nothing, named or not.
    assert_eq!(lines(mira.token.clone()).await, 2);
    assert_eq!(lines(otto.token.clone()).await, 1);
    assert_eq!(lines(nell.token.clone()).await, 0);
}

#[tokio::test]
async fn whoever_may_change_a_card_may_change_who_is_on_it_and_nobody_else() {
    let rig = rig("api-membered-who", &[("plain", &["swallow", "say", "Noted."])]).await;
    rig.send("/api/agents", json!({ "name": "helper", "adapter": "plain" })).await;
    let id = card(&rig, "Sell mugs").await;
    let reads = crate::kept::key(&rig, &rig.token, &["board:read"]).await;
    let (status, listing) =
        rig.call(Method::GET, &format!("/api/board/items/{id}/members"), Some(&reads), None).await;
    assert_eq!((status, &listing["may_change"]), (StatusCode::OK, &json!(false)), "{listing}");
    let (status, refused) = rig
        .call(
            Method::POST,
            &format!("/api/board/items/{id}/members"),
            Some(&reads),
            Some(json!({ "who": "helper", "set": { "role": "watcher" } })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(of(&members(&rig, &id).await, "agent:helper").is_null());
    // Nobody who is not here is brought onto it.
    let (status, refused) = rig
        .call(
            Method::POST,
            &format!("/api/board/items/{id}/members"),
            Some(&rig.token),
            Some(json!({ "who": "nobody" })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}

/// Which agent took the first turn of `card`'s review begun after `after`.
async fn seated_in(rig: &Rig, card: &str, after: u64) -> String {
    let thread = format!("review:{card}");
    let started = rig
        .event("agent.turn.started", move |event| {
            event.seq > after && event.data["thread"].as_str().is_some_and(|one| one.starts_with(&thread))
        })
        .await;
    started.data["slot"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn the_reviewers_a_card_names_are_seated_in_its_review_in_place_of_whoever_its_stage_picks() {
    let (rig, _) = crate::fleets::rig().await;
    // Two of the role, the first of them picked where nothing else is said.
    crate::fleets::shop(&rig, json!({ "reviewers": 2, "seats": 1 })).await;
    let id = crate::fleets::add(&rig, "Add a cart", &[]).await;
    let listing = set(&rig, &id, "shop-reviewer-2", json!({ "role": "reviewer" })).await;
    assert_eq!(of(&listing, "agent:shop-reviewer-2")["marks"], json!(["reviewer", "member"]));
    let review = rig.read(&format!("/api/board/items/{id}/review")).await;
    let cells = review["cells"].as_array().unwrap();
    assert!(
        cells.iter().any(|cell| cell["name"] == "reviewers" && cell["value"] == json!(["shop-reviewer-2"])),
        "{review}"
    );
    crate::lanes::move_card(&rig, &id, "ready", None).await;
    crate::lanes::moved(&rig, &id, "review", 0).await;
    assert_eq!(seated_in(&rig, &id, 0).await, "shop-reviewer-2");
    let passed = rig.event("review.passed", |event| event.data["card"] == "shop-1").await;
    assert_eq!(passed.data["by"], "shop-reviewer-2", "{:?}", passed.data);
    let lines = history_saying(&rig, &id, "who sits: shop-reviewer-2 (this card's)").await;
    assert!(
        lines
            .iter()
            .any(|line| line
                .contains("brought shop-reviewer-2 onto it, and made shop-reviewer-2 a reviewer here")),
        "{lines:#?}"
    );
}

#[tokio::test]
async fn a_card_waiting_for_a_person_to_review_it_is_reviewed_as_soon_as_it_names_a_reviewer() {
    let (rig, _) = crate::fleets::rig().await;
    // Nobody of the role: a card in review waits for a person.
    crate::fleets::shop(&rig, json!({ "reviewers": 0 })).await;
    let id = crate::fleets::add(&rig, "Add a cart", &[]).await;
    crate::lanes::move_card(&rig, &id, "ready", None).await;
    crate::lanes::moved(&rig, &id, "review", 0).await;
    let card = id.clone();
    rig.event("card.waits", move |event| event.data["card"] == card.as_str()).await;
    let mark = rig.mark();
    // Named while it waits, the worker looks at it: one the card names sits, of whatever role.
    set(&rig, &id, "shop-worker-1", json!({ "role": "reviewer" })).await;
    assert_eq!(seated_in(&rig, &id, mark).await, "shop-worker-1");
}

#[tokio::test]
async fn whoever_added_a_card_and_everybody_who_did_anything_with_it_is_on_it_with_nothing_given_to_them() {
    let rig = rig("api-membered-parts", &[("plain", &["swallow", "say", "Noted."])]).await;
    rig.send("/api/agents", json!({ "name": "helper", "adapter": "plain", "scopes": ["board"] })).await;
    let id = card(&rig, "Sell mugs").await;
    let marks = |listing: &Value| -> Vec<(String, Value)> {
        let all = listing["members"].as_array().unwrap().iter();
        all.map(|one| (one["name"].as_str().unwrap().to_string(), one["marks"].clone())).collect()
    };
    // Whoever wrote it, alone, and nothing is kept on the card for it.
    let listing = members(&rig, &id).await;
    let owner = listing["members"][0]["actor"].as_str().unwrap().to_string();
    assert_eq!(marks(&listing), [("Ada".to_string(), json!(["author"]))], "{listing}");
    assert!(listing["members"][0]["applies"]["role"]["value"].is_null(), "{listing}");
    assert_eq!(rig.read(&format!("/api/records/{id}")).await["data"]["members"], json!([]));

    // Given to its author, both are said; an agent that only changed it has a part in it.
    let (path, given) = (format!("/api/board/items/{id}"), json!({ "assignee": owner }));
    let (status, said) = rig.call(Method::PATCH, &path, Some(&rig.token), Some(given)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let token = token_of(&rig, "helper");
    let changed = json!({ "labels": ["kitchen"] });
    let (status, said) = rig.call(Method::PATCH, &path, Some(&token), Some(changed)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    history_saying(&rig, &id, "kitchen").await;
    let listing = members(&rig, &id).await;
    let all = [("Ada".to_string(), json!(["author", "assignee"])), ("helper".to_string(), json!(["part"]))];
    assert_eq!(marks(&listing), all, "{listing}");
    assert_eq!(of(&listing, "agent:helper")["known"], true);

    // Gone, it is there by its name still.
    let (status, said) = rig.call(Method::DELETE, "/api/agents/helper", Some(&rig.token), None).await;
    assert!(status.is_success(), "{said}");
    let listing = members(&rig, &id).await;
    assert_eq!(marks(&listing), all, "{listing}");
    assert_eq!(of(&listing, "agent:helper")["known"], false, "{listing}");
}
