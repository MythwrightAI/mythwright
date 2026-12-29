//! Who did what, counted.

use analytics::counted::counted;
use serde_json::json;

use crate::{Said, changed, made, moved, write};

#[tokio::test]
async fn each_person_and_agent_is_counted_by_what_they_did_and_nothing_is_scored() {
    let db = made().await;
    let counts = db
        .call(|connection| {
            let lines = [
                ("shop-1", "board.item.created", "user:ann", json!({})),
                ("shop-2", "board.item.created", "user:ann", json!({})),
                ("shop-1", "board.item.moved", "agent:builder", moved("doing")),
                ("shop-1", "board.item.moved", "agent:builder", moved("done")),
                ("shop-2", "record.commented", "agent:builder", json!({ "body": "done" })),
                ("shop-2", "board.item.updated", "user:ann", changed(&["labels"])),
                ("shop-notes-1", "record.created", "user:ann", json!({})),
                ("shop-1", "board.item.created", "user:bob", json!({})),
            ];
            for (at, (record, topic, actor, data)) in lines.into_iter().enumerate() {
                let seq = at as i64 + 1;
                write(connection, &Said { record, seq, ts: 1000 * seq, topic, actor, data });
            }
            counted(connection, "shop-", (Some(0), Some(7000)), Some("done"), None)
        })
        .await
        .unwrap();
    let of = |actor: &str| counts.iter().find(|count| count.actor == actor).cloned().unwrap();
    let ann = of("user:ann");
    assert_eq!(
        (ann.made, ann.moved, ann.finished, ann.changed, ann.commented, ann.lines),
        (2, 0, 0, 1, 0, 3)
    );
    assert_eq!((ann.who.as_str(), ann.last), ("ann", 6000));
    let builder = of("agent:builder");
    assert_eq!(
        (builder.made, builder.moved, builder.finished, builder.commented, builder.lines),
        (0, 2, 1, 1, 3)
    );
    // Bob did nothing in the span, and the notes are another table's.
    assert_eq!(counts.len(), 2);
    // In the order of who did anything last: no ranking.
    assert_eq!(counts[0].actor, "user:ann");
}
