//! A decision about a card made for one commit of its branch
//! (`kernel::looked`): where the branch is elsewhere, nothing of it is
//! written, whichever way it is decided; where it is there, what is said
//! of it names the commit.

use kernel::ErrorKind;
use kernel::looked::Looked;
use serde_json::json;
use studio::Approval;
use studio::board::Moving;

use crate::{Rig, ada};

fn commit(digit: char) -> String {
    digit.to_string().repeat(40)
}

/// A board of `shop` with one card in review.
async fn waiting(rig: &Rig) -> studio::Item {
    rig.board("Shop").await;
    let card = rig.studio.board.add("shop", "Add a cart", "", Some("review"), vec![], &ada()).await.unwrap();
    rig.studio.board.get(&card.id).await.unwrap()
}

#[tokio::test]
async fn a_card_is_released_only_as_it_was_seen_whatever_was_written_on_it_since() {
    let rig = Rig::new().await;
    let (board, who) = (&rig.studio.board, ada());
    let id = waiting(&rig).await.id;
    board.move_to(&id, "doing", None, &who).await.unwrap();
    let given = studio::Changes { assignee: Some(Some("agent:ann".into())), ..Default::default() };
    board.update(&id, given, &who).await.unwrap();
    let seen = board.get(&id).await.unwrap();
    // Written since, it has kept its column, its visit and its agent.
    let since = studio::Changes { body: Some("Handed back.".into()), ..Default::default() };
    board.update(&id, since, &who).await.unwrap();
    let release = |seen| Moving { release: Some(seen), ..Moving::default() };
    let refused = board.move_said(&id, "ready", release(&seen), &who, "user:ada").await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Conflict);
    let now = board.get(&id).await.unwrap();
    assert_eq!((now.status.as_str(), now.assignee.as_deref()), ("doing", Some("agent:ann")));
    let back = board.move_said(&id, "ready", release(&now), &who, "user:ada").await.unwrap();
    assert_eq!((back.status.as_str(), back.assignee.as_deref()), ("ready", None));
}

#[tokio::test]
async fn a_decision_made_for_another_commit_than_the_branch_is_at_writes_nothing_whichever_way_it_is_made() {
    let rig = Rig::new().await;
    let seen = waiting(&rig).await;
    let (board, who, id) = (&rig.studio.board, ada(), seen.id.as_str());
    let looked = Looked { seen: commit('a'), now: commit('b') };
    let approval = Approval { words: "", seen: &seen, looked: Some(&looked) };
    let topics = "board.*,card.*,record.*";
    let before = rig.topics(topics).await;

    let sent_back = Moving { note: Some("The total is wrong."), looked: Some(&looked), ..Moving::default() };
    let came = [
        ("approved", board.approve(id, &who, None, &approval).await),
        ("approved and moved", board.move_approved(id, "done", &who, "user:ada", &approval).await.map(drop)),
        ("failed", board.fail(id, &who, None, &approval).await),
        ("sent back", board.move_said(id, "doing", sent_back, &who, "user:ada").await.map(drop)),
        ("pressed", board.press(id, ("signed", false), &who, (None, None, Some(&approval))).await.map(drop)),
    ];
    for (how, came) in came {
        let refused = came.expect_err(how);
        assert_eq!(refused.kind, ErrorKind::Conflict, "{how}: {refused}");
        assert!(
            refused.message.contains("looked at as of aaaaaaaaaa")
                && refused.message.contains("at bbbbbbbbbb now"),
            "{how}: {refused}"
        );
    }
    assert_eq!(rig.topics(topics).await, before, "nothing was written");
    assert_eq!(board.get(id).await.unwrap().status, "review");
}

#[tokio::test]
async fn a_decision_made_for_the_commit_the_branch_is_at_says_which_and_one_that_names_none_says_none() {
    let rig = Rig::new().await;
    let seen = waiting(&rig).await;
    let (board, who, id) = (&rig.studio.board, ada(), seen.id.as_str());
    let looked = Looked { seen: commit('a'), now: commit('a') };
    let named = Approval { words: "", seen: &seen, looked: Some(&looked) };
    let unnamed = Approval { looked: None, ..named };

    board.fail(id, &who, None, &named).await.unwrap();
    board.approve(id, &who, None, &unnamed).await.unwrap();
    board.move_approved(id, "done", &who, "user:ada", &named).await.unwrap();
    board.move_said(id, "review", Moving::default(), &who, "user:ada").await.unwrap();

    let said: Vec<_> = rig
        .events("card.approved,card.failed,board.item.moved")
        .await
        .into_iter()
        .map(|event| (event.topic, event.data["seen"].clone()))
        .collect();
    let (at, none) = (json!(commit('a')), json!(null));
    assert_eq!(
        said,
        [
            ("card.failed".to_string(), at.clone()),
            ("card.approved".to_string(), none.clone()),
            ("card.approved".to_string(), at.clone()),
            ("board.item.moved".to_string(), at),
            ("board.item.moved".to_string(), none),
        ]
    );
}
