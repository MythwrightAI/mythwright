//! What every row has that nobody writes (`kernel::stamped`), read a
//! window at a time from a large table: sorted by an index made of the
//! row's own column as one is made of any field's, and held to how far
//! back a time reaches and to whoever reads.

use serde_json::json;
use studio::collections::Spec;
use studio::window::Asked;
use windowed::window::Sort;
use windowed::window::statements::Shape;
use windowed::window::{Column, Order};

use crate::{Rig, ada};

/// Ten thousand rows, each last edited a minute after the one before it,
/// the last now,
/// by Ada or Bea in turn, and made at once by Ada.
async fn planted(rig: &Rig) -> studio::Collection {
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    let fields = json!({ "title": { "type": "text" } });
    let views = json!({
        "rows": { "kind": "table" },
        "mine": { "kind": "table", "only": { "edited_by": ["me"] } },
        "lately": { "kind": "table", "only": { "edited": ["hour"] } },
    });
    let spec = Spec::read(&fields, &views, Some("local")).unwrap();
    rig.studio.collections.ensure("shop", "big", spec, None, &ada()).await.unwrap();
    let shop = rig.journal.records_of(Some("shop"));
    let now = rig.journal.now_ms();
    let planting = shop.db().call(move |connection| {
        connection.execute(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 10000)
             INSERT INTO records (id, project, collection, number, data, position, created_by, created, updated, edited, edited_by)
             SELECT 'shop-big-' || i, 'shop', 'big', i, json_object('title', 'row ' || i), i, 'user:ada', 1, 1,
                    ?1 - (10000 - i) * 60000, CASE i % 2 WHEN 0 THEN 'user:ada' ELSE 'user:bea' END
             FROM n",
            [now],
        )
    });
    planting.await.unwrap();
    rig.studio.collections.get("shop", "big").await.unwrap()
}

fn ids(answer: &studio::window::Answer) -> Vec<&str> {
    answer.rows.iter().map(|row| row["id"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn a_large_table_is_sorted_by_when_its_rows_were_last_edited_by_an_index_of_the_rows_own_column() {
    let rig = Rig::new().await;
    let table = planted(&rig).await;
    let collections = &rig.studio.collections;
    let asked =
        Asked { sort: Some(Sort { field: "edited".into(), down: true }), limit: 3, ..Asked::default() };
    let first = collections.window(&table, &asked, &ada()).await.unwrap();
    assert_eq!(ids(&first), ["shop-big-10000", "shop-big-9999", "shop-big-9998"]);
    assert_eq!(first.rows[0]["edited_by"], "user:ada", "{:?}", first.rows[0]);
    let after =
        Asked { reading: studio::window::Reading::After(first.after.clone().unwrap()), ..asked.clone() };
    assert_eq!(
        ids(&collections.window(&table, &after, &ada()).await.unwrap()),
        ["shop-big-9997", "shop-big-9996", "shop-big-9995"]
    );

    // The walk reads by the index made of the row's column, and sorts nothing it reads.
    let column = Column::stamp(kernel::stamped::of("edited").unwrap());
    let order = Order::of(std::slice::from_ref(&column), asked.sort.as_ref()).unwrap();
    let shape = Shape {
        record: windowed::RECORD.to_string(),
        project: "shop".into(),
        table: "big".into(),
        order,
        shows: "1".into(),
    };
    let statement = shape.walk(0, None, false);
    let shop = rig.journal.records_of(Some("shop"));
    let plan = shop
        .db()
        .call(move |connection| {
            let mut prepared = connection.prepare(&format!("EXPLAIN QUERY PLAN {statement}"))?;
            let lines: Vec<String> =
                prepared.query_map([], |row| row.get::<_, String>(3))?.collect::<rusqlite::Result<_>>()?;
            Ok(lines.join("\n"))
        })
        .await
        .unwrap();
    assert!(plan.contains("records_by shop/big/edited"), "{plan}");
    assert!(!plan.contains("TEMP B-TREE"), "{plan}");

    // Held to whoever reads, and to the last hour of the factory's clock.
    let mine = Asked { view: Some("mine".into()), sort: asked.sort.clone(), limit: 2, ..Asked::default() };
    let read = collections.window(&table, &mine, &ada()).await.unwrap();
    assert_eq!(ids(&read), ["shop-big-10000", "shop-big-9998"]);
    let counted = collections.counted_rows(&table, &mine, None, &ada()).await.unwrap();
    assert_eq!(counted["count"], json!(5000), "{counted}");
    let now = rig.journal.now_ms();
    let lately = Asked { view: Some("lately".into()), limit: 200, ..Asked::default() };
    let read = collections.window(&table, &lately, &ada()).await.unwrap();
    let edited: Vec<i64> = read.rows.iter().map(|row| row["edited"].as_i64().unwrap()).collect();
    // The hour is the factory's as the window is read, a moment after `now`: the row edited an hour before may be out.
    assert!((60..=61).contains(&edited.len()), "the rows edited in the last hour: {}", edited.len());
    assert!(edited.iter().all(|at| *at >= now - 3_600_000), "{edited:?}");
}
