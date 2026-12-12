//! A card given to an external agent is told in its box (`agents::given`; card 1152, E0 of
//! `docs/design/external-agents.md`): one line a card, saying who gave it, or in the card's history words where a
//! board's rule gave it; nothing where it gives itself one, or where a card is given to an agent the factory starts;
//! the same line raised when it is given the card again; told once across a stop; and shown only while the agent may
//! read the board. (`given.rs` is the stages' choosing.)

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A `shop` project with a board.
async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
}

/// `name`, invited by the owner, listed with `shop`, holding `scopes` (what an external agent holds unless said,
/// its own inbox alone, where nothing is), and joined: its token.
async fn joined(rig: &Rig, name: &str, scopes: Option<&[&str]>) -> String {
    let mut asked = json!({ "name": name, "project": "shop" });
    if let Some(scopes) = scopes {
        asked["scopes"] = json!(scopes);
    }
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let handed = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(handed)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

/// What an external agent that reads the board holds.
const READS: &[&str] = &["inbox", "board:read"];

/// A card of `shop`'s board, added by the owner: its id.
async fn card(rig: &Rig, title: &str) -> String {
    rig.send("/api/board/shop/items", json!({ "title": title })).await["id"].as_str().unwrap().to_string()
}

/// Gives `id` to `to` as whoever holds `token`.
async fn give(rig: &Rig, token: &str, id: &str, to: &str) {
    let path = format!("/api/board/items/{id}");
    let (status, given) = rig.call(Method::PATCH, &path, Some(token), Some(json!({ "assignee": to }))).await;
    assert_eq!(status, StatusCode::OK, "{given}");
}

/// Waits for `owner`'s box to be told of `card` after `mark`: the event.
async fn told(rig: &Rig, mark: u64, owner: &str, card: &str) -> std::sync::Arc<kernel::Event> {
    let (owner, card) = (owner.to_string(), card.to_string());
    let mut follow = rig.follow_after(mark, "inbox.told");
    crate::soon(&format!("{owner} to be told of {card}"), async {
        loop {
            let event = follow.next().await.unwrap();
            if event.data["owner"] == owner.as_str() && event.data["about"] == card.as_str() {
                return event;
            }
        }
    })
    .await
}

/// The lines of the box of whoever holds `token`, and how many wait unread.
async fn boxed(rig: &Rig, token: &str) -> (Vec<Value>, u64) {
    let (status, found) = rig.call(Method::GET, "/api/inbox", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    (found["lines"].as_array().unwrap().clone(), found["unread"].as_u64().unwrap())
}

/// Every `inbox.told` there has been, whoever's box it told.
async fn every_told(rig: &Rig) -> Vec<kernel::Event> {
    rig.said(journal::EventQuery { topics: "inbox.told".into(), limit: 10_000, ..Default::default() }).await
}

/// The owner's actor.
async fn owner(rig: &Rig) -> String {
    rig.read("/api/me").await["actor"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_card_given_to_an_external_agent_puts_one_line_in_its_box_saying_who_gave_it() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let walls = joined(&rig, "walls", Some(READS)).await;
    let id = card(&rig, "Hang the gate").await;
    let mark = rig.mark();
    give(&rig, &rig.token, &id, "agent:walls").await;
    told(&rig, mark, "agent:walls", &id).await;

    let (lines, unread) = boxed(&rig, &walls).await;
    assert_eq!((lines.len(), unread), (1, 1), "{lines:?}");
    let line = &lines[0];
    assert_eq!(
        (&line["kind"], &line["about"], &line["place"], &line["why"], &line["count"]),
        (&json!("given"), &json!(id), &json!(id), &json!("given"), &json!(1)),
        "{line}"
    );
    assert_eq!(line["says"], format!("Ada gave you {id}"), "{line}");
    assert_eq!(line["from"], owner(&rig).await, "{line}");

    // Made the card's worker is given the card, and is told it as whoever made it so.
    let other = card(&rig, "Oil the latch").await;
    let mark = rig.mark();
    let members = format!("/api/board/items/{other}/members");
    rig.send(&members, json!({ "who": "walls", "set": { "role": "worker" } })).await;
    told(&rig, mark, "agent:walls", &other).await;
    let (lines, unread) = boxed(&rig, &walls).await;
    assert_eq!((lines.len(), unread), (2, 2), "{lines:?}");
    assert_eq!(lines[0]["says"], format!("Ada gave you {other}"), "{}", lines[0]);
    // Nobody else was told anything of either.
    let told = every_told(&rig).await;
    assert!(told.iter().all(|event| event.data["owner"] == "agent:walls"), "{told:?}");
}

#[tokio::test]
async fn a_card_an_external_agent_gives_itself_tells_it_nothing() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let walls = joined(&rig, "walls", Some(&["inbox", "board"])).await;
    let own = card(&rig, "Hang the gate").await;
    give(&rig, &walls, &own, "agent:walls").await;
    // Heard in the order it was said: once a card given after it is told, the one it gave itself was heard.
    let given = card(&rig, "Oil the latch").await;
    let mark = rig.mark();
    give(&rig, &rig.token, &given, "agent:walls").await;
    told(&rig, mark, "agent:walls", &given).await;

    let (lines, _) = boxed(&rig, &walls).await;
    let about: Vec<&Value> = lines.iter().map(|line| &line["about"]).collect();
    assert_eq!(about, [&json!(given)], "{lines:?}");
    assert_eq!(every_told(&rig).await.len(), 1);
}

#[tokio::test]
async fn a_card_given_to_it_again_raises_its_line_and_one_given_to_an_agent_the_factory_starts_tells_nobody()
{
    let rig = Rig::new().await;
    shop(&rig).await;
    let walls = joined(&rig, "walls", Some(READS)).await;
    let added = rig.send("/api/agents", json!({ "name": "checker", "project": "shop" })).await;
    assert_eq!(added["name"], "checker", "{added}");
    let id = card(&rig, "Hang the gate").await;
    let mark = rig.mark();
    give(&rig, &rig.token, &id, "agent:walls").await;
    told(&rig, mark, "agent:walls", &id).await;
    let (lines, _) = boxed(&rig, &walls).await;
    let line = lines[0]["id"].as_str().unwrap().to_string();
    let (status, read) =
        rig.call(Method::POST, &format!("/api/inbox/{line}/read"), Some(&walls), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    assert_eq!(boxed(&rig, &walls).await.1, 0);

    // Given to an agent the factory starts, then to walls again.
    give(&rig, &rig.token, &id, "agent:checker").await;
    let mark = rig.mark();
    give(&rig, &rig.token, &id, "agent:walls").await;
    told(&rig, mark, "agent:walls", &id).await;

    let (lines, unread) = boxed(&rig, &walls).await;
    assert_eq!((lines.len(), unread), (1, 1), "the same line, unread again: {lines:?}");
    assert_eq!((&lines[0]["id"], &lines[0]["count"]), (&json!(line), &json!(2)), "{}", lines[0]);
    // The agent the factory starts was told nothing: it is told by a turn on the card, and has no line of it.
    let told = every_told(&rig).await;
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(told.iter().all(|event| event.data["owner"] == "agent:walls"), "{told:?}");
}

#[tokio::test]
async fn a_given_line_is_passed_over_while_its_agent_may_not_read_the_board_and_listed_once_it_may() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let walls = joined(&rig, "walls", Some(READS)).await;
    let id = card(&rig, "Hang the gate").await;
    let mark = rig.mark();
    give(&rig, &rig.token, &id, "agent:walls").await;
    told(&rig, mark, "agent:walls", &id).await;
    assert_eq!(boxed(&rig, &walls).await.0.len(), 1);

    // What it holds is changed under it: from its next request the line is not listed nor counted, nor read alone.
    let scopes = |scopes: &[&str]| Some(json!({ "scopes": scopes }));
    let (status, less) =
        rig.call(Method::PATCH, "/api/agents/walls", Some(&rig.token), scopes(&["inbox"])).await;
    assert_eq!(status, StatusCode::OK, "{less}");
    assert_eq!(boxed(&rig, &walls).await, (Vec::new(), 0));
    let (status, all) = rig.call(Method::GET, "/api/inbox?all=true", Some(&walls), None).await;
    assert_eq!((status, &all["lines"]), (StatusCode::OK, &json!([])), "{all}");

    // Given it back, the line is there as it was.
    let (status, more) = rig.call(Method::PATCH, "/api/agents/walls", Some(&rig.token), scopes(READS)).await;
    assert_eq!(status, StatusCode::OK, "{more}");
    let (lines, unread) = boxed(&rig, &walls).await;
    assert_eq!((lines.len(), unread), (1, 1), "{lines:?}");
    assert_eq!((&lines[0]["kind"], &lines[0]["about"]), (&json!("given"), &json!(id)));
}

#[tokio::test]
async fn a_stop_between_giving_a_card_and_telling_it_tells_it_once_after_the_start() {
    let mut rig = Rig::new().await;
    shop(&rig).await;
    let walls = joined(&rig, "walls", Some(READS)).await;
    let id = card(&rig, "Hang the gate").await;
    // Stopped as the change that gives the card is written and said, before anything has heard it.
    let journal = rig.node().app.journal.clone();
    journal
        .shut_after(|event| event.topic == "board.item.updated" && event.data["assignee"] == "agent:walls");
    let path = format!("/api/board/items/{id}");
    let given = json!({ "assignee": "agent:walls" });
    tokio::select! {
        _ = rig.call(Method::PATCH, &path, Some(&rig.token), Some(given)) => {}
        () = journal.shut() => {}
    }
    rig.shut("as the card is given").await;
    rig.restart().await;

    told(&rig, 0, "agent:walls", &id).await;
    let (lines, unread) = boxed(&rig, &walls).await;
    assert_eq!((lines.len(), unread), (1, 1), "{lines:?}");
    assert_eq!((&lines[0]["about"], &lines[0]["count"]), (&json!(id), &json!(1)), "{}", lines[0]);
    // Told once: a card given after it is the next telling, and the first is not told again.
    let after = card(&rig, "Oil the latch").await;
    let mark = rig.mark();
    give(&rig, &rig.token, &after, "agent:walls").await;
    told(&rig, mark, "agent:walls", &after).await;
    let told = every_told(&rig).await;
    let of = |card: &str| told.iter().filter(|event| event.data["about"] == card).count();
    assert_eq!((of(&id), of(&after)), (1, 1), "{told:?}");
}

/// A `shop` project with the fleet of the fleet's suite, whose rule for Ready gives a card labelled `ui` to `walls`,
/// an external agent holding `scopes` (`joined`): walls's token.
async fn ruled(rig: &Rig, scopes: Option<&[&str]>) -> String {
    let stages = json!([
        {
            "title": "work", "column": "ready", "does": "work", "role": "worker", "pass": "review",
            "asks_first": "channel", "gives": "labels", "gives_to": ["ui=walls"],
        },
        {
            "title": "review", "column": "review", "does": "review", "role": "reviewer", "seats": 0, "needed": 0,
            "pass": "done", "fail": "doing", "rounds": 2, "merge": true, "in_flight": "finish",
        },
    ]);
    crate::fleets::shop(rig, json!({ "reviewers": 0, "stages": stages })).await;
    joined(rig, "walls", scopes).await
}

/// A card of `shop` labelled `ui`, moved to Ready, which its rule gives to walls: its id, once the round has left
/// it in hand for walls.
async fn taken_by_the_rule(rig: &Rig, title: &str) -> String {
    let added = rig.send("/api/board/shop/items", json!({ "title": title, "labels": ["ui"] })).await;
    let id = added["id"].as_str().unwrap().to_string();
    crate::lanes::move_card(rig, &id, "ready", None).await;
    let card = id.clone();
    rig.event("card.left", move |event| event.data["card"] == card.as_str()).await;
    id
}

#[tokio::test]
async fn a_card_a_rule_gives_to_an_external_agent_tells_it_one_line_in_the_cards_history_words() {
    let (rig, _) = crate::fleets::rig().await;
    let walls = ruled(&rig, Some(READS)).await;
    let mark = rig.mark();
    let id = taken_by_the_rule(&rig, "Fix the till's screen").await;
    told(&rig, mark, "agent:walls", &id).await;
    assert_eq!(crate::fleets::card(&rig, &id).await["assignee"], "agent:walls");
    crate::lanes::history(&rig, &id, "Shop conductor assigned it to walls · by the rule for Ready").await;

    // One line, of the card given, in the words its history says it in; no line of what the rule told besides.
    let (lines, unread) = boxed(&rig, &walls).await;
    assert_eq!((lines.len(), unread), (1, 1), "{lines:?}");
    assert_eq!(lines[0]["kind"], "given", "{}", lines[0]);
    assert_eq!(
        lines[0]["says"],
        format!("{id}: assigned it to walls · by the rule for Ready"),
        "{}",
        lines[0]
    );
    // (Whoever moved it is told it was left in hand for an external agent, as before.)
    let to_walls = told_to_walls(&rig).await;
    let kinds: Vec<&Value> = to_walls.iter().map(|event| &event.data["kind"]).collect();
    assert_eq!(kinds, [&json!("given")]);

    // A card it holds already, taken by the rule, is given nobody and tells nothing: it was told when given.
    let held = card(&rig, "Paint the door").await;
    let mark = rig.mark();
    give(&rig, &rig.token, &held, "agent:walls").await;
    told(&rig, mark, "agent:walls", &held).await;
    let mark = rig.mark();
    crate::lanes::move_card(&rig, &held, "ready", None).await;
    let card = held.clone();
    rig.event("card.left", move |event| event.seq > mark && event.data["card"] == card.as_str()).await;
    // Heard in the order it was said: once a card given after it is told, whatever the rule did was heard.
    let after = card_after(&rig).await;
    let told = told_to_walls(&rig).await;
    let of = |card: &str| told.iter().filter(|event| event.data["about"] == card).count();
    assert_eq!((of(&id), of(&held), of(&after)), (1, 1, 1), "{told:?}");
    let (lines, _) = boxed(&rig, &walls).await;
    let held_line = lines.iter().find(|line| line["about"] == held.as_str()).unwrap();
    assert_eq!(
        (&held_line["count"], &held_line["says"]),
        (&json!(1), &json!(format!("Ada gave you {held}")))
    );
}

/// Every `inbox.told` of walls's box there has been.
async fn told_to_walls(rig: &Rig) -> Vec<kernel::Event> {
    let mut all = every_told(rig).await;
    all.retain(|event| event.data["owner"] == "agent:walls");
    all
}

/// One more card given to walls by the owner, once it is told: its id.
async fn card_after(rig: &Rig) -> String {
    let after = card(rig, "Sweep the yard").await;
    let mark = rig.mark();
    give(rig, &rig.token, &after, "agent:walls").await;
    told(rig, mark, "agent:walls", &after).await;
    after
}

#[tokio::test]
async fn an_agent_with_its_inbox_alone_is_shown_a_card_given_once_it_may_read_the_board() {
    let (rig, _) = crate::fleets::rig().await;
    // Invited with what an external agent holds unless said: its own inbox alone.
    let walls = ruled(&rig, None).await;
    let mark = rig.mark();
    let id = taken_by_the_rule(&rig, "Fix the till's screen").await;
    let told = told(&rig, mark, "agent:walls", &id).await;

    // Told, and shown nothing: the line is of a card it may not read, whose title it is not handed either.
    assert_eq!(boxed(&rig, &walls).await, (Vec::new(), 0));
    let (status, line) = rig
        .call(Method::GET, &format!("/api/inbox/{}", told.data["line"].as_str().unwrap()), Some(&walls), None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{line}");

    // Once it may read the board the line is there, and nothing more was said for it.
    let mark = rig.mark();
    let reads = Some(json!({ "scopes": READS }));
    let (status, more) = rig.call(Method::PATCH, "/api/agents/walls", Some(&rig.token), reads).await;
    assert_eq!(status, StatusCode::OK, "{more}");
    let (lines, unread) = boxed(&rig, &walls).await;
    assert_eq!((lines.len(), unread), (1, 1), "{lines:?}");
    assert_eq!(
        lines[0]["says"],
        format!("{id}: assigned it to walls · by the rule for Ready"),
        "{}",
        lines[0]
    );
    // (Whoever moved the card is told it was left in hand for an external agent, whenever that comes.)
    let since =
        journal::EventQuery { topics: "inbox.told".into(), after: mark, limit: 100, ..Default::default() };
    let mut again = rig.said(since).await;
    again.retain(|event| event.data["owner"] == "agent:walls");
    assert!(again.is_empty(), "a line was told again as what it holds changed: {again:?}");
}
