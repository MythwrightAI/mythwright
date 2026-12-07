//! A table's lines of history, newest first, a window at a time.

use analytics::feed::{After, Held, Window, kept_as, read};
use serde_json::json;

use crate::{Said, changed, made, moved, write};

/// A board's history beside what is not its own: another table of the
/// project, a library, and a project whose name begins with the same.
async fn history() -> journal::Db {
    let db = made().await;
    db.call(|connection| {
        let lines = [
            ("shop-1", "board.item.created", "user:ann", json!({})),
            ("shop-1", "board.item.moved", "agent:builder", moved("doing")),
            ("shop-2", "board.item.created", "user:ann", json!({})),
            ("shop-notes-1", "record.created", "user:ann", json!({})),
            ("shop-docs:guide", "record.updated", "user:ann", changed(&["title"])),
            ("shop-2", "record.commented", "user:bob", json!({ "body": "looks good" })),
            ("shopping-1", "board.item.created", "user:ann", json!({})),
            ("shop-1", "board.item.moved", "user:ann", json!({ "to": "done", "through": "std/merge", "decided": "agent:reviewer" })),
            ("shop-2", "board.item.updated", "user:ann", changed(&["assignee"])),
            ("shop-1", "card.merged", "user:ann", json!({ "through": "std/merge" })),
        ];
        for (at, (record, topic, actor, data)) in lines.into_iter().enumerate() {
            let seq = at as i64 + 1;
            write(connection, &Said { record, seq, ts: 1000 * seq, topic, actor, data });
        }
        // Records still there say what they are called.
        connection.execute(
            "INSERT INTO records (id, project, collection, number, data, position, created_by, created, updated) \
             VALUES ('shop-1', 'shop', 'board', 1, '{\"title\":\"A cart\"}', 1, 'user:ann', 1, 1)",
            [],
        )?;
        Ok(())
    })
    .await
    .unwrap();
    db
}

async fn window(db: &journal::Db, kept: &str, held: Held, after: Option<After>, limit: usize) -> Window {
    let kept = kept.to_string();
    db.call(move |connection| read(connection, &kept, &held, after, Some("done"), limit)).await.unwrap()
}

fn seqs(window: &Window) -> Vec<i64> {
    window.lines.iter().map(|line| line.seq).collect()
}

#[tokio::test]
async fn a_board_s_feed_is_every_card_s_lines_newest_first_and_nothing_else() {
    let db = history().await;
    let all = window(&db, &kept_as("shop", "board", false), Held::default(), None, 50).await;
    assert_eq!(seqs(&all), vec![10, 9, 8, 6, 3, 2, 1]);
    assert_eq!(all.next, None);
    assert_eq!(all.lines.last().unwrap().title.as_deref(), Some("A cart"));
    assert_eq!(all.lines.iter().find(|line| line.seq == 3).unwrap().title, None);
    let notes = window(&db, &kept_as("shop", "notes", false), Held::default(), None, 50).await;
    assert_eq!(seqs(&notes), vec![4]);
    let docs = window(&db, &kept_as("shop", "docs", true), Held::default(), None, 50).await;
    assert_eq!(seqs(&docs), vec![5]);
}

#[tokio::test]
async fn a_window_goes_on_from_where_the_one_before_ended() {
    let db = history().await;
    let kept = kept_as("shop", "board", false);
    let first = window(&db, &kept, Held::default(), None, 3).await;
    assert_eq!(seqs(&first), vec![10, 9, 8]);
    let after = After::read(first.next.as_deref().unwrap()).unwrap();
    let second = window(&db, &kept, Held::default(), Some(after), 3).await;
    assert_eq!(seqs(&second), vec![6, 3, 2]);
    let after = After::read(second.next.as_deref().unwrap()).unwrap();
    let last = window(&db, &kept, Held::default(), Some(after), 3).await;
    assert_eq!((seqs(&last), last.next), (vec![1], None));
}

#[tokio::test]
async fn a_feed_is_held_to_who_what_kinds_which_card_and_when() {
    let db = history().await;
    let kept = kept_as("shop", "board", false);
    let by = |who: &str| Held { by: Some(who.into()), ..Held::default() };
    assert_eq!(seqs(&window(&db, &kept, by("user:ann"), None, 50).await), vec![9, 3, 1]);
    // What a blueprint's step did is the agent's whose decision it was, else the bot's.
    assert_eq!(seqs(&window(&db, &kept, by("agent:reviewer"), None, 50).await), vec![8]);
    assert_eq!(seqs(&window(&db, &kept, by("system"), None, 50).await), vec![10]);
    let kind = |kind: &str| Held { kinds: vec![kind.into()], ..Held::default() };
    assert_eq!(seqs(&window(&db, &kept, kind("moved"), None, 50).await), vec![8, 2]);
    assert_eq!(seqs(&window(&db, &kept, kind("finished"), None, 50).await), vec![8]);
    assert_eq!(seqs(&window(&db, &kept, kind("assigned"), None, 50).await), vec![9]);
    assert_eq!(seqs(&window(&db, &kept, kind("commented"), None, 50).await), vec![6]);
    // Several kinds take a line of any of them, the finished column bound wherever a kind asks it.
    let several = |kinds: &[&str]| Held {
        kinds: kinds.iter().map(|kind| kind.to_string()).collect(),
        ..Held::default()
    };
    assert_eq!(seqs(&window(&db, &kept, several(&["made", "commented"]), None, 50).await), vec![6, 3, 1]);
    assert_eq!(
        seqs(&window(&db, &kept, several(&["finished", "assigned", "made"]), None, 50).await),
        vec![9, 8, 3, 1]
    );
    let card = Held { record: Some("shop-2".into()), ..Held::default() };
    assert_eq!(seqs(&window(&db, &kept, card, None, 50).await), vec![9, 6, 3]);
    let span = Held { since: Some(2000), until: Some(8000), ..Held::default() };
    assert_eq!(seqs(&window(&db, &kept, span, None, 50).await), vec![8, 6, 3, 2]);
    let lines = window(&db, &kept, Held::default(), None, 50).await.lines;
    let kinds: Vec<&str> = lines.iter().map(|line| line.kind).collect();
    assert_eq!(kinds, vec!["merged", "assigned", "finished", "commented", "made", "moved", "made"]);
    assert_eq!(lines[1].actor, "user:ann");
}

#[test]
fn a_place_in_a_history_is_read_back_as_it_was_handed_out() {
    let after = After { ts: 1_700_000_000_000, seq: 42 };
    assert_eq!(After::read(&after.said()), Ok(after));
    assert!(After::read("yesterday").unwrap_err().contains("`next`"));
}
