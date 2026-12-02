//! What kind of change a line is, and that the database tells it the same.

use analytics::kinds::{KINDS, condition, fits, kind_of, known};
use serde_json::{Value, json};

use crate::{Said, changed, made, moved, write};

/// A line of each kind there is, and the kind it is said to be.
fn cases() -> Vec<(&'static str, Value, &'static str)> {
    vec![
        ("board.item.created", json!({}), "made"),
        ("record.created", json!({}), "made"),
        ("board.item.moved", moved("doing"), "moved"),
        ("board.item.moved", moved("done"), "finished"),
        ("board.item.updated", changed(&["assignee"]), "assigned"),
        ("board.item.updated", changed(&["labels", "title"]), "labelled"),
        ("board.item.updated", changed(&["title"]), "changed"),
        ("record.updated", changed(&["assignee"]), "assigned"),
        ("record.commented", json!({ "body": "hello" }), "commented"),
        ("card.merged", json!({ "branch": "b" }), "merged"),
        ("card.worked", json!({ "agent": "builder" }), "worked"),
        ("board.item.removed", json!({}), "removed"),
        ("record.attached", json!({ "name": "a.png" }), "attached"),
        ("card.asked", json!({}), "other"),
        ("board.item.pressed", json!({}), "other"),
    ]
}

#[test]
fn a_line_is_the_most_exact_kind_that_fits_it() {
    for (topic, data, kind) in cases() {
        assert_eq!(kind_of(topic, &data, Some("done")), kind, "{topic} {data}");
    }
}

#[test]
fn a_card_finished_was_moved_and_a_card_given_to_somebody_was_changed() {
    assert!(fits("moved", "board.item.moved", &moved("done"), Some("done")));
    assert!(fits("changed", "board.item.updated", &changed(&["assignee"]), Some("done")));
    assert!(!fits("other", "board.item.moved", &moved("done"), Some("done")));
}

#[test]
fn a_table_that_is_no_board_finishes_nothing() {
    assert_eq!(kind_of("board.item.moved", &moved("done"), None), "moved");
    assert!(!fits("finished", "board.item.moved", &moved("done"), None));
}

#[test]
fn a_kind_that_is_not_one_is_refused_naming_those_there_are() {
    let refused = known("scored").unwrap_err();
    assert!(refused.contains("`scored`") && refused.contains("finished"), "{refused}");
    assert!(KINDS.iter().all(|(kind, _)| known(kind).is_ok()));
}

#[tokio::test]
async fn the_database_holds_each_kind_to_the_lines_it_fits() {
    let db = made().await;
    let lines = cases();
    let all = lines.clone();
    let asked = db
        .call(move |connection| {
            for (at, (topic, data, _)) in all.iter().enumerate() {
                let seq = at as i64 + 1;
                write(
                    connection,
                    &Said { record: "shop-1", seq, ts: seq, topic, actor: "user:a", data: data.clone() },
                );
            }
            let mut found = Vec::new();
            for (kind, _) in KINDS {
                let test = condition(kind).unwrap().replace("?last", "?1");
                // Bound with the last column whether or not the kind asks it.
                let sql =
                    format!("SELECT seq FROM record_history WHERE ({test}) AND ?1 IS NOT NULL ORDER BY seq");
                let seqs: Vec<i64> = connection
                    .prepare(&sql)?
                    .query_map(["done"], |row| row.get(0))?
                    .collect::<rusqlite::Result<_>>()?;
                found.push((kind.to_string(), seqs));
            }
            Ok(found)
        })
        .await
        .unwrap();
    for (kind, seqs) in asked {
        let meant: Vec<i64> = lines
            .iter()
            .enumerate()
            .filter(|(_, (topic, data, _))| fits(&kind, topic, data, Some("done")))
            .map(|(at, _)| at as i64 + 1)
            .collect();
        assert_eq!(seqs, meant, "{kind}");
    }
}
