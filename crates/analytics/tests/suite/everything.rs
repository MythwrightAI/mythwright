//! Everything's history in one place: every table's lines, newest first,
//! merged a window at a time, each table walked by its own index; words
//! looked for a stretch at a time; and what a window costs, however long
//! each history is.

use analytics::history::{Found, Held, Place, STRETCH, Table, found, kept, thing_of, window};
use rusqlite::{Connection, StatementStatus, params, params_from_iter};
use serde_json::json;

use crate::{Said, made, moved, write};

/// A walk of the table whose records' ids begin `kept`, read whole.
fn walk(kept: &str) -> Table {
    Table { kept: kept.into(), placed: None, owners: Vec::new(), apart: false }
}

/// Every window of `tables` held as `held`, `limit` at a time, from the
/// newest, each going on from where the one before ended: the records of
/// each window's lines.
fn windows(connection: &Connection, tables: &[Table], held: &Held, limit: usize) -> Vec<Vec<String>> {
    let mut read = Vec::new();
    let mut after: Option<Place> = None;
    loop {
        let Found { lines, cut } = found(connection, tables, held, after.as_ref(), limit).unwrap();
        let (chosen, next) = window(lines, cut, limit);
        read.push(chosen.into_iter().map(|(place, _)| place.record).collect());
        match next {
            Some(next) => after = Some(next),
            None => return read,
        }
    }
}

#[test]
fn each_table_is_a_kind_of_thing_by_where_it_is_and_what_says_it() {
    let settings = [("agents", "team"), ("stages", "board"), ("triggers", "pipelines"), ("flags", "hosting")];
    let cases = [
        (("shop", "board", false), "cards"),
        (("shop", "notes", false), "rows"),
        (("shop", "docs", true), "documents"),
        (("@", "topics", false), "pages"),
        (("@", "categories", false), "pages"),
        (("shop", "stages", false), "settings"),
        (("shop", "triggers", false), "settings"),
        (("shop", "agents", false), "agents"),
        (("shop", "flags", false), "environments"),
    ];
    for ((project, name, documents), thing) in cases {
        assert_eq!(thing_of(project, name, documents, &settings), thing, "{project}/{name}");
    }
    assert!(analytics::history::known("pages").is_ok());
    assert!(analytics::history::known("best").unwrap_err().contains("cards, rows, documents"));
}

#[test]
fn a_place_is_said_and_read_back_whatever_its_record_is_called() {
    let place = Place { ts: 1_700_000, seq: 42, record: "shop-docs:guide/intro.md".into() };
    assert_eq!(Place::read(&place.said()), Ok(place.clone()));
    assert!(Place { ts: 1_700_001, seq: 1, record: "a".into() } > place, "a later time is a later place");
    for wrong in ["", "12", "12.4", "12.x.shop-1", "x.4.shop-1", "12.4."] {
        assert!(Place::read(wrong).is_err(), "{wrong}");
    }
}

#[tokio::test]
async fn every_table_s_lines_are_merged_newest_first_and_each_window_goes_on_from_its_place() {
    let db = made().await;
    db.call(|connection| {
        // Two lines of one event at one time, another table's line at that time, and a project of the same beginning.
        let lines = [
            ("shop-1", 1, 1000, "agent:builder"),
            ("shop-notes-1", 2, 2000, "user:ann"),
            ("shop-2", 3, 3000, "user:ann"),
            ("shop-1", 4, 3000, "user:ann"),
            ("shop-2", 4, 3000, "user:ann"),
            ("shopping-1", 5, 4000, "user:ann"),
            ("shop-notes-2", 6, 5000, "agent:builder"),
            ("shop-1", 7, 6000, "user:ann"),
        ];
        for (record, seq, ts, actor) in lines {
            write(
                connection,
                &Said { record, seq, ts, topic: "board.item.moved", actor, data: moved("doing") },
            );
        }
        let tables = [walk("shop-"), walk("shop-notes-")];
        let whole = windows(connection, &tables, &Held::default(), 100);
        let newest_first = ["shop-1", "shop-notes-2", "shop-2", "shop-1", "shop-2", "shop-notes-1", "shop-1"];
        assert_eq!(whole, vec![newest_first.to_vec()], "another project's lines are not the table's");
        for limit in [1, 2, 3] {
            let read = windows(connection, &tables, &Held::default(), limit);
            assert!(read.iter().all(|one| one.len() <= limit));
            assert_eq!(read.concat(), newest_first, "{limit} at a time");
        }
        let builder = Held { by: Some("agent:builder".into()), ..Held::default() };
        assert_eq!(windows(connection, &tables, &builder, 1).concat(), ["shop-notes-2", "shop-1"]);
        let span = Held { since: Some(2500), until: Some(5000), ..Held::default() };
        assert_eq!(
            windows(connection, &tables, &span, 2).concat(),
            ["shop-notes-2", "shop-2", "shop-1", "shop-2"]
        );

        // What a window chose is read by its place, as it was kept.
        let places = [
            Place { ts: 6000, seq: 7, record: "shop-1".into() },
            Place { ts: 1, seq: 99, record: "shop-9".into() },
        ];
        let read = kept(connection, &places).unwrap();
        assert_eq!(read.len(), 1, "a line not there is left out");
        assert_eq!((read[0].1.topic.as_str(), read[0].1.actor.as_str()), ("board.item.moved", "user:ann"));
        Ok(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn words_are_looked_for_a_stretch_of_each_table_at_a_time_and_a_window_says_where_to_go_on() {
    let db = made().await;
    db.call(|connection| {
        let mut add = connection.prepare(
            "INSERT INTO record_history (record, seq, ts, topic, actor, who, said, data) VALUES (?1, ?2, ?3, 'record.commented', 'user:ann', 'Ann', ?4, '{}')",
        )?;
        // The one line with the words is the oldest, under more lines than one stretch.
        let lines = STRETCH as i64 * 2 + 10;
        for seq in 1..=lines {
            let said = if seq == 1 { "Ann said: the medlar ledger" } else { "Ann said: nothing much" };
            add.execute(params![format!("shop-{}", seq % 7 + 1), seq, seq * 10, said])?;
        }
        add.execute(params!["shop-notes-1", lines + 1, (lines + 1) * 10, "Ann said: a medlar too"])?;
        let tables = [walk("shop-"), walk("shop-notes-")];
        let held = Held { words: Some("MEDLAR".into()), ..Held::default() };
        let read = windows(connection, &tables, &held, 50);
        assert!(read.len() > 2, "a stretch at a time: {read:?}");
        assert_eq!(read[0], ["shop-notes-1"], "what is newer than where a table was cut is handed at once");
        assert!(read[1..read.len() - 1].iter().all(Vec::is_empty), "{read:?}");
        assert_eq!(read.concat(), ["shop-notes-1", "shop-2"]);
        let who = Held { words: Some("ann".into()), ..Held::default() };
        assert_eq!(windows(connection, &tables, &who, 500).concat().len() as i64, lines + 1, "whom a line says did it");
        let none = Held { words: Some("50%_off".into()), ..Held::default() };
        assert!(windows(connection, &tables, &none, 50).concat().is_empty(), "% and _ are themselves");
        Ok(())
    })
    .await
    .unwrap();
}

/// `lines` lines of history over forty tables of a project and a board.
fn fill(connection: &Connection, lines: i64) {
    let mut add = connection
        .prepare("INSERT INTO record_history (record, seq, ts, topic, actor, who, said, data) VALUES (?1, ?2, ?3, 'record.updated', ?4, ?4, 'said', ?5)")
        .unwrap();
    for seq in 1..=lines {
        let record = match seq % 41 {
            0 => format!("shop-{}", seq % 997),
            table => format!("shop-t{table}-{}", seq % 97),
        };
        let actor = ["user:ann", "agent:builder"][(seq % 2) as usize];
        add.execute(params![record, seq, seq * 1000, actor, json!({ "changed": ["title"] }).to_string()])
            .unwrap();
    }
}

/// How many steps of the database's machine a window of every table took.
fn steps(connection: &Connection, held: &Held, after: Option<&Place>) -> i32 {
    let tables: Vec<Table> =
        std::iter::once(walk("shop-")).chain((1..41).map(|at| walk(&format!("shop-t{at}-")))).collect();
    let mut all = 0;
    for table in &tables {
        let (sql, bound) = analytics::history::statement(table, held, after, 51);
        let mut asked = connection.prepare(&sql).unwrap();
        asked.query_map(params_from_iter(bound), |_| Ok(())).unwrap().count();
        all += asked.get_status(StatementStatus::VmStep);
        assert!(!plan(connection, &sql).contains("TEMP B-TREE"), "a walk of the index, never sorted: {sql}");
    }
    all
}

/// What the database says it will do for `sql`.
fn plan(connection: &Connection, sql: &str) -> String {
    let mut explained = connection.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
    let count = explained.parameter_count();
    let bound: Vec<rusqlite::types::Value> = (0..count).map(|_| rusqlite::types::Value::Integer(0)).collect();
    explained
        .query_map(params_from_iter(bound), |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
        .join("; ")
}

#[tokio::test]
async fn a_window_of_everything_costs_the_same_beside_a_long_history_and_a_short_one() {
    let rows: i64 = std::env::var("ROWS").ok().and_then(|rows| rows.parse().ok()).unwrap_or(40_000);
    let costs = |lines: i64| async move {
        let db = made().await;
        db.call(move |connection| {
            fill(connection, lines);
            let ways = [
                ("whole", Held::default(), None),
                ("by who", Held { by: Some("agent:builder".into()), ..Held::default() }, None),
                ("a span", Held { since: Some(lines * 500), ..Held::default() }, None),
                (
                    "further on",
                    Held::default(),
                    Some(Place { ts: lines * 500, seq: lines / 2, record: "shop-1".into() }),
                ),
                ("words", Held { words: Some("said".into()), ..Held::default() }, None),
            ];
            Ok(ways
                .into_iter()
                .map(|(way, held, after)| (way, steps(connection, &held, after.as_ref())))
                .collect::<Vec<_>>())
        })
        .await
        .unwrap()
    };
    let (few, many) = (costs(4_000).await, costs(rows).await);
    for ((way, few), (_, many)) in few.iter().zip(&many) {
        assert!(
            *many <= few + few / 10 + 200,
            "a window {way}: {few} steps beside 4,000 lines, {many} beside {rows}"
        );
    }
}
