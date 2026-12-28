//! What a window of a feed costs the database, however long the history.
//!
//! The figures of `docs/working/data.md`, *A table's whole history, and
//! who looked at it*, are of
//! `ROWS=400000 MEASURE=1 cargo test -p analytics --release costs`.

use std::time::Instant;

use analytics::counted::counted;
use analytics::feed::{After, Held, kept_as, statement};
use rusqlite::{Connection, StatementStatus, params, params_from_iter};
use serde_json::json;

use crate::made;

/// `lines` lines of history: most of a board's, a third of them said on a
/// card, a tenth another project's and a tenth another table's.
fn fill(connection: &Connection, lines: i64) {
    let mut add = connection
        .prepare("INSERT INTO record_history (record, seq, ts, topic, actor, who, said, data) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)")
        .unwrap();
    for seq in 1..=lines {
        let record = match seq % 10 {
            0 => format!("other-{}", seq % 97),
            1 => format!("shop-notes-{}", seq % 97),
            _ => format!("shop-{}", seq % 997),
        };
        let (topic, data) = match seq % 3 {
            0 => ("record.commented", json!({ "body": "said" })),
            1 => ("board.item.moved", json!({ "from": "ready", "to": "doing" })),
            _ => ("board.item.updated", json!({ "changed": ["title"] })),
        };
        let actor = ["user:ann", "agent:builder", "agent:reviewer", "user:bob"][(seq % 4) as usize];
        add.execute(params![record, seq, seq * 1000, topic, actor, actor, "said", data.to_string()]).unwrap();
    }
}

/// How many steps of the database's machine one window took.
fn steps(connection: &Connection, held: &Held, after: Option<After>) -> i32 {
    let (sql, bound) = statement(&kept_as("shop", "board", false), held, after, Some("done"), 50);
    let mut asked = connection.prepare(&sql).unwrap();
    let read = asked.query_map(params_from_iter(bound), |_| Ok(())).unwrap().count();
    assert!(read > 0, "{sql}");
    asked.get_status(StatementStatus::VmStep)
}

/// The ways a window is read: whole, by who, by kind, and further on.
fn ways() -> Vec<(&'static str, Held, Option<After>)> {
    vec![
        ("whole", Held::default(), None),
        ("by who", Held { by: Some("agent:builder".into()), ..Held::default() }, None),
        ("by kind", Held { kinds: vec!["commented".into()], ..Held::default() }, None),
        ("a span", Held { since: Some(10_000), until: Some(80_000), ..Held::default() }, None),
        ("further on", Held::default(), Some(After { ts: 50_000, seq: 50 })),
    ]
}

#[tokio::test]
async fn a_window_of_a_feed_costs_the_same_beside_a_long_history_and_a_short_one() {
    let short = made().await;
    let long = made().await;
    let rows: i64 = std::env::var("ROWS").ok().and_then(|rows| rows.parse().ok()).unwrap_or(20_000);
    let costs = |db: journal::Db, lines: i64| async move {
        db.call(move |connection| {
            fill(connection, lines);
            Ok(ways()
                .into_iter()
                .map(|(way, held, after)| (way, steps(connection, &held, after)))
                .collect::<Vec<_>>())
        })
        .await
        .unwrap()
    };
    let (few, many) = (costs(short, 2_000).await, costs(long, rows).await);
    for ((way, few), (_, many)) in few.iter().zip(&many) {
        // A window read further on walks from where it begins, as near the end of the short history.
        assert!(
            *many <= few + few / 10 + 50,
            "a window {way}: {few} steps beside 2,000 lines, {many} beside {rows}"
        );
    }
}

/// How long the indexes take to make over a history from before, and what
/// each way of reading takes beside it: printed, for the guide.
#[tokio::test]
async fn what_a_long_history_costs_is_measured_where_asked() {
    if std::env::var("MEASURE").is_err() {
        return;
    }
    let rows: i64 = std::env::var("ROWS").ok().and_then(|rows| rows.parse().ok()).unwrap_or(400_000);
    let db = made().await;
    let said = db
        .call(move |connection| {
            connection
                .execute_batch("DROP INDEX record_history_kept; DROP INDEX record_history_credited;")?;
            fill(connection, rows);
            let mut said = Vec::new();
            let began = Instant::now();
            connection.execute_batch(&crate::costs::step())?;
            said.push(format!("indexes made over {rows} lines: {:.2} s", began.elapsed().as_secs_f64()));
            for (way, held, after) in ways() {
                let began = Instant::now();
                steps(connection, &held, after);
                said.push(format!("a window {way}: {:.2} ms", began.elapsed().as_secs_f64() * 1000.0));
            }
            let began = Instant::now();
            counted(connection, "shop-", (Some(0), Some(rows * 1000)), Some("done"), None)?;
            said.push(format!(
                "who did what over all of it: {:.0} ms",
                began.elapsed().as_secs_f64() * 1000.0
            ));
            let began = Instant::now();
            counted(connection, "shop-", (Some(rows * 900), Some(rows * 1000)), Some("done"), None)?;
            said.push(format!(
                "who did what over the last tenth: {:.0} ms",
                began.elapsed().as_secs_f64() * 1000.0
            ));
            Ok(said)
        })
        .await
        .unwrap();
    println!("{}", said.join("\n"));
}

/// The indexes as the studio's step makes them.
fn step() -> String {
    format!(
        "CREATE INDEX record_history_kept ON record_history ({kept}, ts, seq);
         CREATE INDEX record_history_credited ON record_history ({kept}, {credited}, ts, seq);",
        kept = analytics::feed::KEPT,
        credited = analytics::feed::CREDITED
    )
}
