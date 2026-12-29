//! Who holds a card now, as its path says it, and what else is read of a
//! card's history straight after the change that wrote it.

use agents::Invite;
use kernel::principal::AGENT_SCOPES;
use kernel::{ErrorKind, Principal};
use serde_json::json;

use crate::{Rig, ada};

#[tokio::test]
async fn a_worker_who_handed_a_card_back_is_no_longer_its_holder() {
    let mut seen = Vec::new();
    for (column, removed) in [("review", false), ("review", true), ("done", false)] {
        let rig = Rig::new().await;
        rig.agent("helper", "fake").await;
        let board = &rig.studio.board;
        let card = board.add("shop", "Paint the door", "", Some("doing"), vec![], &ada()).await.unwrap();
        let given =
            studio::board::Changes { assignee: Some(Some("agent:helper".into())), ..Default::default() };
        board.update(&card.id, given, &ada()).await.unwrap();
        let path =
            async || rig.agents.path(&card.id, &Default::default(), &rig.engine, &ada()).await.unwrap();
        assert_eq!(path().await["now"]["holder"]["actor"], "agent:helper");
        let review = board.move_to(&card.id, "review", None, &ada()).await.unwrap();
        if column == "done" {
            let approval = studio::board::Approval { words: "Pass", seen: &review, looked: None };
            board.move_approved(&card.id, column, &ada(), "Pass", &approval).await.unwrap();
        }
        if removed {
            assert!(rig.agents.remove("helper", &ada(), &rig.engine, false).await.unwrap().removed);
        }
        assert_eq!(board.get(&card.id).await.unwrap().assignee.as_deref(), Some("agent:helper"));
        let now = path().await;
        seen.push(json!([column, removed, now["now"].get("holder").unwrap()]));
        if column == "review" && !removed {
            board.move_to(&card.id, "doing", None, &ada()).await.unwrap();
            assert_eq!(path().await["now"]["holder"]["actor"], "agent:helper");
            board.move_to(&card.id, "review", None, &ada()).await.unwrap();
            let actor = ada().actor();
            let changed =
                studio::board::Changes { assignee: Some(Some(actor.clone())), ..Default::default() };
            board.update(&card.id, changed, &ada()).await.unwrap();
            assert_eq!(path().await["now"]["holder"]["actor"], actor);
        }
    }
    assert_eq!(
        seen,
        [json!(["review", false, null]), json!(["review", true, null]), json!(["done", false, null])]
    );
}

/// A card of the shop in Doing, given to `helper`, with its history written so far.
async fn given(rig: &Rig) -> String {
    rig.agent("helper", "fake").await;
    let board = &rig.studio.board;
    let card = board.add("shop", "Paint the door", "", Some("doing"), vec![], &ada()).await.unwrap();
    give(rig, &card.id, "agent:helper").await;
    rig.studio.record_history(&card.id).await.unwrap();
    card.id
}

async fn give(rig: &Rig, card: &str, actor: &str) {
    let given = studio::board::Changes { assignee: Some(Some(actor.into())), ..Default::default() };
    rig.studio.board.update(card, given, &ada()).await.unwrap();
}

#[tokio::test]
async fn a_path_whose_history_cannot_catch_up_says_to_try_again_and_names_no_holder_from_before() {
    let rig = Rig::new().await;
    let id = given(&rig).await;
    // Nothing writes histories from here on: the move is made, and no line of it comes.
    rig.studio.halt();
    rig.studio.board.move_to(&id, "review", None, &ada()).await.unwrap();
    let path = rig.agents.path(&id, &Default::default(), &rig.engine, &ada()).await;
    let refused = path.map(|path| path["now"]["holder"].clone()).unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Unavailable);
    assert_eq!(refused.message, "The record's history is still catching up. Try again.");
}

#[tokio::test]
async fn a_path_asked_straight_after_each_of_many_moves_has_the_holder_that_move_left() {
    let rig = Rig::new().await;
    let id = given(&rig).await;
    for round in 0..50 {
        for (column, holder) in [("review", json!(null)), ("doing", json!("agent:helper"))] {
            rig.studio.board.move_to(&id, column, None, &ada()).await.unwrap();
            let path = rig.agents.path(&id, &Default::default(), &rig.engine, &ada()).await.unwrap();
            let now = (&path["status"], &path["now"]["holder"]["actor"]);
            assert_eq!(now, (&json!(column), &holder), "round {round}");
        }
    }
}

#[tokio::test]
async fn what_a_card_came_to_has_its_done_when_asked_as_it_comes_there() {
    let rig = Rig::new().await;
    given(&rig).await;
    for _ in 0..20 {
        let card = rig.studio.board.add("shop", "A shelf", "", Some("doing"), vec![], &ada()).await.unwrap();
        rig.studio.board.move_to(&card.id, "done", None, &ada()).await.unwrap();
        let came = rig.agents.measures(&card.id, &ada()).await.unwrap();
        assert_eq!(came["column"], "done");
        assert!(came["done"].is_i64() && came["whole_ms"].is_i64(), "{came}");
    }
}

#[tokio::test]
async fn what_a_card_came_to_is_said_of_what_is_written_where_its_history_cannot_catch_up() {
    let rig = Rig::new().await;
    let id = given(&rig).await;
    rig.studio.halt();
    rig.studio.board.move_to(&id, "done", None, &ada()).await.unwrap();
    let came = rig.agents.measures(&id, &ada()).await.unwrap();
    assert_eq!((&came["column"], &came["done"]), (&json!("done"), &json!(null)), "{came}");
    assert!(came["added"].is_i64(), "what is written is still said: {came}");
}

/// `walls`, an agent from outside that has joined the shop, as it asks.
async fn outside(rig: &Rig) -> Principal {
    let scopes = AGENT_SCOPES.iter().map(|scope| scope.to_string()).collect();
    let asked = Invite {
        name: "walls".into(),
        project: Some("shop".into()),
        scopes: Some(scopes),
        ..Default::default()
    };
    let invitation = rig.agents.invite(asked, &ada()).await.unwrap().invitation;
    let token = rig.agents.join(&invitation).await.unwrap().token;
    rig.studio.identity.authenticate(&token).await.unwrap()
}

#[tokio::test]
async fn an_outside_agents_plan_said_as_it_is_given_a_card_is_of_that_stay_and_stays_shown() {
    let rig = Rig::new().await;
    let id = given(&rig).await;
    let walls = outside(&rig).await;
    for round in 0..20 {
        give(&rig, &id, "agent:helper").await;
        give(&rig, &id, "agent:walls").await;
        let said = json!({ "action": "set", "lines": ["Read the spec"], "card": id });
        rig.agents.say_working(&walls, said).await.unwrap();
        // Once the history has caught up, the plan is still the one of this stay.
        rig.studio.record_history(&id).await.unwrap();
        let live = rig.agents.working("walls", &ada()).await.unwrap();
        assert_eq!(live["working"][0]["card"], json!(id), "round {round}: {live}");
    }
}

#[tokio::test]
async fn an_outside_agents_plan_is_not_kept_of_the_stay_before_where_the_history_cannot_catch_up() {
    let rig = Rig::new().await;
    let id = given(&rig).await;
    let walls = outside(&rig).await;
    rig.studio.halt();
    give(&rig, &id, "agent:walls").await;
    let said = json!({ "action": "set", "lines": ["Read the spec"], "card": id });
    let refused = rig.agents.say_working(&walls, said).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Unavailable);
    assert_eq!(rig.agents.working("walls", &ada()).await.unwrap()["working"], json!([]));
}
