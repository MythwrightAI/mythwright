//! An agent's own moves have a card worked again as often as the project's own rows say, and no more (card 1992): what
//! the board writes of it with each move, whom it asks, and what it refuses. What is decided is `work::putback`'s,
//! with its own cases; here it is asked of a real board, by whoever may move its cards.

use kernel::{ErrorKind, Principal, Source};
use serde_json::{Map, Value, json};
use studio::Changes;
use studio::board::{FREED_BY, Through};
use studio::collections::{Say, Spec};

use crate::{Rig, ada, agent};

fn cells(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

fn lead() -> Principal {
    agent("lead", &["projects", "board"])
}

/// A stage's own step, applied by the person who applied the stage.
fn stage() -> Through {
    Through { behaviour: "std/stages".into(), ..Through::default() }
}

/// A shop with a card in Draft, and stages that work Ready and look Review over, twice at most.
async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.board("Shop").await;
    // As `std/board` declares it: with how often a card was sent back, beside what every board keeps.
    let fields = json!({
        "title": { "type": "text", "required": true },
        "status": { "type": "choice", "of": studio::board::DEFAULT_COLUMNS, "required": true },
        "rounds": { "type": "number" },
    });
    let views = json!({ "board": { "kind": "board", "by": "status" } });
    let spec = Spec::read(&fields, &views, None).unwrap();
    rig.studio.collections.ensure("shop", "board", spec, None, &ada()).await.unwrap();
    rig.studio.board.add("shop", "Add a cart", "", None, vec![], &ada()).await.unwrap();
    let fields = json!({
        "title": { "type": "text", "required": true }, "column": { "type": "text" }, "does": { "type": "text" },
        "fail": { "type": "text" }, "rounds": { "type": "number" },
    });
    let spec =
        Spec::read(&fields, &json!(null), None).unwrap().sitting(Some("board"), Some("column")).unwrap();
    rig.studio.collections.ensure("shop", "stages", spec, None, &ada()).await.unwrap();
    for row in [
        json!({ "title": "work", "column": "ready", "does": "work" }),
        // Says neither what it does nor how often: a look over, twice.
        json!({ "title": "review", "column": "review" }),
    ] {
        rig.studio.records.add("shop", "stages", cells(row), &ada(), None).await.unwrap();
    }
    rig
}

impl Rig {
    async fn by(&self, who: &Principal, through: Option<&Through>, to: &str) -> kernel::Result<()> {
        self.studio.board.move_through("shop-1", to, None, None, who, through).await.map(|_| ())
    }

    /// Taken to each column in turn by a stage.
    async fn staged(&self, to: &[&str]) {
        for to in to {
            self.by(&ada(), Some(&stage()), to).await.unwrap();
        }
    }

    async fn put_back(&self) -> Vec<String> {
        self.studio.board.get("shop-1").await.unwrap().put_back.clone()
    }
}

#[tokio::test]
async fn an_agents_own_moves_have_a_card_worked_again_as_often_as_its_stage_says_and_then_it_waits_for_a_person()
 {
    let rig = shop().await;
    rig.by(&ada(), None, "ready").await.unwrap();
    rig.staged(&["doing", "review"]).await;
    for _ in 0..2 {
        rig.by(&lead(), None, "draft").await.unwrap();
        rig.by(&lead(), None, "ready").await.unwrap();
        rig.staged(&["doing", "review"]).await;
    }
    let before = rig.events("board.item.*").await.len();
    for to in ["ready", "doing"] {
        let refused = rig.by(&lead(), None, to).await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Denied);
        let says = format!(
            "shop-1 was sent back 2 times, which is as often as Review allows: it waits for a person. Say on the \
             card what you would have done. A person has it worked again with `{} board move shop-1 {to} --give 1`.",
            brand::CLI
        );
        assert_eq!(refused.message, says);
        // Asked before a change that is made with the move, it is refused in the same words.
        let asks = (None, &Changes::default(), 0);
        let may = rig.studio.board.may_move("shop-1", to, &lead(), None, asks).await.unwrap_err();
        assert_eq!(may.message, says);
    }
    assert_eq!(rig.events("board.item.*").await.len(), before, "nothing refused is written");
    rig.by(&lead(), None, "draft").await.unwrap();
    for to in ["ready", "doing", "review"] {
        assert_eq!(
            rig.by(&lead(), None, to).await.unwrap_err().kind,
            ErrorKind::Denied,
            "from draft to {to}"
        );
    }
    // Closed, taken out again and put on, it has gone nowhere.
    rig.by(&lead(), None, "done").await.unwrap();
    rig.by(&lead(), None, "draft").await.unwrap();
    assert_eq!(rig.by(&lead(), None, "ready").await.unwrap_err().kind, ErrorKind::Denied);
    // A person is never refused, and nor is a stage.
    rig.by(&ada(), None, "review").await.unwrap();
    rig.staged(&["ready"]).await;
}

#[tokio::test]
async fn a_step_that_carries_an_agents_decision_is_the_agents_and_a_stages_own_step_is_not_whoever_applied_it()
 {
    let rig = shop().await;
    rig.staged(&["ready", "doing", "review", "ready", "doing", "review"]).await;
    rig.by(&ada(), Some(&stage()), "ready").await.unwrap();
    rig.staged(&["doing", "review"]).await;
    let decided = Through { decided: Some("agent:lead".into()), ..stage() };
    let refused = rig.by(&ada(), Some(&decided), "ready").await.unwrap_err();
    assert!(refused.message.starts_with("shop-1 was sent back 2 times"), "{refused}");
    // The same step done again once the card has moved on is left as it is, and is no refusal.
    let late = Through { had: Some(1), ..decided.clone() };
    rig.by(&ada(), Some(&late), "ready").await.unwrap();
    // A stage an agent applied is a stage: its verdict is not the agent's own move.
    rig.by(&lead(), Some(&stage()), "ready").await.unwrap();
}

#[tokio::test]
async fn a_card_put_back_before_it_was_looked_over_is_counted_apart_and_said_to_be_no_sending_back() {
    let rig = shop().await;
    rig.by(&lead(), None, "ready").await.unwrap();
    rig.staged(&["doing"]).await;
    for _ in 0..2 {
        rig.by(&lead(), None, "ready").await.unwrap();
        rig.staged(&["doing"]).await;
    }
    let refused = rig.by(&lead(), None, "ready").await.unwrap_err();
    assert_eq!(
        refused.message,
        format!(
            "shop-1 was put back to be worked 2 times since a person last moved it or its work was last handed on, \
             which is as often as Review allows: it waits for a person. Say on the card what you would have done. A \
             person has it worked again with `{} board move shop-1 ready`.",
            brand::CLI
        )
    );
    let said: Vec<bool> =
        rig.events("board.item.moved").await.iter().map(|event| event.data["uncounted"] == true).collect();
    assert_eq!(said, [false, false, true, false, true, false]);
    // Put there by a person, it begins anew.
    rig.by(&ada(), None, "ready").await.unwrap();
    rig.staged(&["doing"]).await;
    rig.by(&lead(), None, "ready").await.unwrap();
}

#[tokio::test]
async fn a_card_an_agent_routes_back_while_it_rides_a_train_is_asked_and_counted_as_that_is_said_and_stays_where_it_is()
 {
    let rig = shop().await;
    rig.staged(&["ready", "doing", "review"]).await;
    let route = async |who: &Principal, seen: &studio::Item, to: &str| {
        let said =
            Say::new("card.routed", (Source::actor(who.actor()), json!({ "card": "shop-1", "to": to })));
        rig.studio.board.routed(seen, to, who, said).await
    };
    for turn in 1..=2 {
        let seen = rig.studio.board.get("shop-1").await.unwrap();
        route(&lead(), &seen, "ready").await.unwrap();
        let now = rig.studio.board.get("shop-1").await.unwrap();
        assert_eq!((&now.status, now.position), (&seen.status, seen.position));
        assert_eq!(now.put_back.last(), Some(&format!("{turn} routed review")), "{:?}", now.put_back);
        assert_eq!(rig.events("card.routed").await.len(), turn);
        // The train moves it there once it lands, as a stage does.
        rig.staged(&["ready", "doing", "review"]).await;
    }
    let seen = rig.studio.board.get("shop-1").await.unwrap();
    let refused = route(&lead(), &seen, "ready").await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Denied);
    assert!(refused.message.starts_with("shop-1 was sent back 2 times"), "{refused}");
    assert_eq!(rig.events("card.routed").await.len(), 2, "nothing is said of one refused");
    assert_eq!(rig.put_back().await, seen.put_back);
    // Onward it goes, and a person routes it wherever they like: said, and nothing written.
    route(&lead(), &seen, "done").await.unwrap();
    route(&ada(), &seen, "ready").await.unwrap();
    assert_eq!(rig.events("card.routed").await.len(), 4);
    assert_eq!(rig.studio.board.get("shop-1").await.unwrap().updated, seen.updated);
    // Moved since it was looked at, an agent's sending it back is neither said nor counted.
    rig.by(&ada(), None, "done").await.unwrap();
    let was = rig.put_back().await;
    let late = route(&lead(), &seen, "ready").await.unwrap_err();
    assert_eq!(late.kind, ErrorKind::Conflict);
    assert!(late.message.contains("was moved from review to done"), "{late}");
    assert_eq!((rig.events("card.routed").await.len(), rig.put_back().await), (4, was));
}

#[tokio::test]
async fn how_often_a_card_was_sent_back_is_not_an_agents_to_change_and_what_else_it_asked_for_stays_as_it_was()
 {
    let rig = shop().await;
    let board = &rig.studio.board;
    let sent_back = |rounds: u64| Changes {
        title: Some("Another".into()),
        more: cells(json!({ "rounds": rounds })),
        ..Changes::default()
    };
    let refused = board.update("shop-1", sent_back(1), &lead()).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Denied);
    assert!(refused.message.starts_with("`rounds` of shop-1 is how often it was sent back"), "{refused}");
    assert_eq!(board.get("shop-1").await.unwrap().title, "Add a cart");
    // What counts it writes it by a step, whoever applied the board.
    board.update_through("shop-1", sent_back(1), &lead(), Some(&stage())).await.unwrap();
    // Said by a person, it is so, and what was counted beside it begins anew.
    rig.staged(&["ready", "doing", "review", "ready", "doing", "review", "ready", "doing", "review"]).await;
    assert_eq!(rig.by(&lead(), None, "ready").await.unwrap_err().kind, ErrorKind::Denied);
    board.update("shop-1", sent_back(0), &ada()).await.unwrap();
    assert!(rig.put_back().await.is_empty());
    rig.by(&lead(), None, "ready").await.unwrap();
    // What the board counts itself is nobody's to write.
    for who in [ada(), lead()] {
        let said = Changes { more: cells(json!({ "put_back": [] })), ..Changes::default() };
        assert!(rig.studio.board.update("shop-1", said, &who).await.is_err());
    }
}

#[tokio::test]
async fn a_board_with_no_stages_refuses_an_agent_nothing_and_a_card_freed_by_its_board_goes_by_what_was_kept()
{
    let rig = Rig::new().await;
    rig.board("Shop").await;
    rig.studio.board.add("shop", "Add a cart", "", None, vec![], &ada()).await.unwrap();
    for _ in 0..5 {
        for to in ["ready", "doing", "review", "draft"] {
            rig.by(&lead(), None, to).await.unwrap();
        }
    }

    let rig = shop().await;
    let freed = Through { behaviour: FREED_BY.into(), ..Through::default() };
    rig.by(&ada(), Some(&freed), "ready").await.unwrap();
    for _ in 0..2 {
        rig.staged(&["doing", "review"]).await;
        rig.by(&lead(), None, "draft").await.unwrap();
        rig.by(&ada(), Some(&freed), "ready").await.unwrap();
    }
    rig.staged(&["doing", "review"]).await;
    rig.by(&lead(), None, "draft").await.unwrap();
    assert_eq!(rig.by(&ada(), Some(&freed), "ready").await.unwrap_err().kind, ErrorKind::Denied);
    assert!(rig.put_back().await.contains(&"3 agent review".to_string()), "{:?}", rig.put_back().await);
}
