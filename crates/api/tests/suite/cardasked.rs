//! Who may ask an agent on a card (card 1920; decision 0012, §3), over HTTP: an agent of another project that works a
//! card there does not answer somebody who opens the card's project alone, whether they name it, reply to it, or go on
//! in the card's conversation. The factory says so on the card, naming no project. Whoever opens both asks it as before,
//! and so does a worker of the fleet that ships that asks its card's lead.
//!
//! The factory is `namedhidden`'s: Grace opens `a` alone, and `hewer` is of `quarry` and is named on `a` too.

use kernel::Event;
use reqwest::Method;
use serde_json::json;

use crate::Rig;
use crate::fleets::{add, shop};
use crate::kept::Person;
use crate::namedhidden::{asks, card, played};

/// The ways a comment asks an agent that is on a card.
const WAYS: [&str; 3] = ["a name", "a reply", "going on"];

/// What was said on `card`, oldest first.
async fn comments(rig: &Rig, card: &str) -> Vec<Event> {
    let query = journal::EventQuery { topics: "record.commented".into(), limit: 1000, ..Default::default() };
    rig.said(query).await.into_iter().filter(|event| event.data["id"] == card).collect()
}

fn body(said: &Event) -> &str {
    said.data["body"].as_str().unwrap_or_default()
}

/// How many turns `hewer` has been given.
async fn turns(rig: &Rig) -> usize {
    let query = journal::EventQuery { topics: "agent.turn.queued".into(), limit: 1000, ..Default::default() };
    rig.said(query).await.iter().filter(|event| event.data["slot"] == "hewer").count()
}

/// A card of `a` that `hewer` works and has answered the owner on, on which `by` then asks it one way: the card, and how
/// many turns that gave it.
async fn asked(rig: &Rig, way: &str, by: &Person) -> (String, usize) {
    let id = card(rig, "Cut the stone").await;
    let (status, given) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{id}"),
            Some(&rig.token),
            Some(json!({ "assignee": "agent:hewer" })),
        )
        .await;
    assert!(status.is_success(), "{given}");
    let says = format!("/api/records/{id}/comments");
    rig.send(&says, json!({ "body": "@hewer cut it" })).await;
    let answered = |event: &Event| event.data["id"] == id.as_str() && event.data["by"] == "agent:hewer";
    let its = rig.event("record.commented", answered).await.seq;
    let before = turns(rig).await;
    let words = match way {
        "a name" => json!({ "body": "@hewer what does the plan of the other one say?" }),
        "a reply" => {
            json!({ "body": "And what does the plan of the other one say?", "parent": rig.number(its) })
        }
        _ => json!({ "body": "And what does the plan of the other one say?" }),
    };
    asks(rig, by, Method::POST, &says, Some(words)).await;
    // What is said on a card is heard in the order it was said: once an agent of `a` named after is asked, that was.
    let mark = rig.mark();
    rig.send(&says, json!({ "body": "@builder-a is it dry?" })).await;
    rig.event("agent.named", move |event| event.seq > mark && event.data["slot"] == "builder-a").await;
    (id, turns(rig).await - before)
}

#[tokio::test]
async fn an_agent_working_a_card_does_not_answer_somebody_who_opens_less_than_it_and_the_card_says_so_once() {
    let (rig, grace) = played("api-cardasked").await;
    // Every way is said, and not the first alone.
    let mut wrong = Vec::new();
    for way in WAYS {
        let (id, more) = asked(&rig, way, &grace).await;
        if more != 0 {
            wrong.push(format!("{way}: it was asked, {more} turn(s)"));
        }
        let said = comments(&rig, &id).await;
        // Of `hewer` alone: `builder-a`, named after, may not read a card, and that is said too.
        let its = |one: &&Event| one.data["by"] == "system" && body(one).starts_with("hewer ");
        let notes: Vec<&str> = said.iter().filter(its).map(body).collect();
        let words = "hewer was not asked: `hewer` opens projects you do not open, and is asked only by whoever opens \
                     everything it does";
        if notes.len() != 1 || !notes[0].starts_with(words) {
            wrong.push(format!("{way}: the card says so once: {notes:?}"));
        }
        // Her words are there, for whoever reads the card; and what she reads there names nothing hidden from her.
        assert!(said.iter().any(|one| one.data["by"] == grace.actor.as_str()), "{said:?}");
        asks(&rig, &grace, Method::GET, &format!("/api/records/{id}/history"), None).await;
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn whoever_opens_all_an_agent_opens_asks_it_on_a_card_every_way_as_before() {
    let (rig, grace) = played("api-cardaskedboth").await;
    crate::following::membership(&rig, &grace, "quarry", Method::PUT).await;
    for way in WAYS {
        let (id, more) = asked(&rig, way, &grace).await;
        let said = comments(&rig, &id).await;
        assert_eq!(more, 1, "{way}: {said:?}");
        assert!(!said.iter().any(|one| body(one).starts_with("hewer was not asked")), "{way}: {said:?}");
    }
}

#[tokio::test]
async fn a_worker_of_the_fleet_that_ships_asks_its_cards_lead_which_opens_more_than_the_project_and_is_answered()
 {
    let rig = Rig::with("api-cardaskedlead", |config, _| {
        let does = ["append", "CHANGES.md", "blue", "say", "Done in blue.", "say", "DECISION: done"];
        let asks = ["say", "Which colour should the lamp be?", "say", "DECISION: ask"];
        let asker = [&["read", "where", "Blue, please", "("][..], &does, &[")"], &asks].concat();
        let leads = ["read", "where", "Which colour", "(", "say", "Blue, please.", ")", "say", "Noted."];
        for (name, does) in [("asker", asker), ("leads", leads.to_vec())] {
            config.adapters.push((name.into(), crate::standin::argv(&does)));
        }
    })
    .await;
    let rig = Rig::owned(rig).await;
    // Beside the shop there is another project, which the lead opens too: it is the factory's own, of no project.
    rig.send("/api/projects", json!({ "name": "Quarry", "set_up": false })).await;
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "asker" },
        { "title": "reviewer", "role": "reviewer", "count": 0, "adapter": "asker" },
    ]);
    shop(&rig, json!({ "agents": agents, "asks_first": "" })).await;
    rig.send("/api/agents", json!({ "name": "assistant", "adapter": "leads", "template": "helper" })).await;
    let id = add(&rig, "Add a lamp", &[]).await;
    rig.send(&format!("/api/records/{id}/comments"), json!({ "body": "@assistant keep an eye on this one" }))
        .await;
    let answers = |words: &'static str| {
        let id = id.clone();
        move |event: &Event| {
            event.data["id"] == id.as_str()
                && event.data["by"] == "agent:assistant"
                && event.data["body"] == words
        }
    };
    rig.event("record.commented", answers("Noted.")).await;
    crate::lanes::move_card(&rig, &id, "ready", None).await;
    rig.event("record.commented", answers("Blue, please.")).await;
    let said = comments(&rig, &id).await;
    let question = said.iter().find(|one| one.data["by"] == "agent:shop-worker-1").unwrap();
    assert!(body(question).contains("Which colour should the lamp be?"), "{said:?}");
    assert_eq!(question.data["naming"], json!(["assistant"]), "{said:?}");
    assert!(!said.iter().any(|one| body(one).contains("was not asked")), "{said:?}");
}
