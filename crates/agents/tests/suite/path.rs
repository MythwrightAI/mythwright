//! Who holds a card now, as its path says it.

use crate::{Rig, ada};
use serde_json::json;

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
        // A card's history is written a moment after what it says was done, and its path is read from it: waited for.
        let path = async || {
            rig.studio.record_history(&card.id).await.unwrap();
            rig.agents.path(&card.id, &Default::default(), &ada()).await.unwrap()
        };
        assert_eq!(path().await["now"]["holder"]["actor"], "agent:helper");
        let review = board.move_to(&card.id, "review", None, &ada()).await.unwrap();
        if column == "done" {
            let approval = studio::board::Approval { words: "Pass", seen: &review };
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
