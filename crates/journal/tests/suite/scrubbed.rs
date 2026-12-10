//! Words taken out of a database written over where SQLite's own
//! overwriting leaves a copy of them (`journal::scrubbed`): in the middle
//! of a page rebuilt as its table grew.

use std::path::Path;

use journal::Db;
use journal::scrubbed::{scrub, scrub_table};

use crate::scratch;

/// How many rows are written: enough that pages are rebuilt many times.
const ROWS: u64 = 3000;

/// What every row says before it is cleared, with its number after it: words long enough to be looked for
/// by pieces.
const SAID: &str = "SCRUBSECRET, as somebody said it";

/// The rows whose words the file at `path` and its log still hold.
fn left(path: &Path) -> Vec<u64> {
    let mut bytes = std::fs::read(path).unwrap();
    bytes.extend(std::fs::read(path.with_extension("db-wal")).unwrap_or_default());
    let mut found: Vec<u64> = bytes
        .windows(SAID.len() + 6)
        .filter(|at| at.starts_with(SAID.as_bytes()))
        .filter_map(|at| std::str::from_utf8(&at[SAID.len() + 1..]).ok()?.parse().ok())
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// A table whose rows, each saying something with its number, were written in no order and grown as a table's rows are, so
/// that its pages were rebuilt with rows moved off them; and then what each says cleared from it but
/// `kept`'s, which says them as somebody's own words still. The words, and the file.
async fn cleared(name: &str, kept: u64) -> (Db, Vec<String>, std::path::PathBuf, crate::Scratch) {
    let dir = scratch(name);
    let path = dir.join("journal.db");
    let db = Db::open(&path).unwrap();
    db.call(move |connection| {
        connection.execute_batch("CREATE TABLE notes (name TEXT PRIMARY KEY, said TEXT NOT NULL)")?;
        // Rows put in out of order, as names are, and grown afterwards, as rows of a table are: what
        // rebuilds pages, each of a size of its own from a sequence that is the same each time.
        let mut next = 7u64;
        let mut step = || {
            next = next.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            next >> 33
        };
        let mut order: Vec<u64> = (0..ROWS).collect();
        for at in (1..order.len()).rev() {
            order.swap(at, (step() % (at as u64 + 1)) as usize);
        }
        for row in order {
            let said = format!(
                "{{\"body\":\"{SAID} {row:05}\",\"pad\":\"{}\"}}",
                "p".repeat(10 + (step() % 290) as usize)
            );
            connection.execute(
                "INSERT INTO notes VALUES (?1, ?2)",
                rusqlite::params![format!("note{row:05}"), said],
            )?;
        }
        for _ in 0..ROWS {
            let row = step() % ROWS;
            let more = "g".repeat(10 + (step() % 190) as usize);
            connection.execute(
                "UPDATE notes SET said = said || ?1 WHERE name = ?2",
                rusqlite::params![more, format!("note{row:05}")],
            )?;
        }
        for row in (0..ROWS).filter(|row| *row != kept) {
            connection.execute("UPDATE notes SET said = '{}' WHERE name = ?1", [format!("note{row:05}")])?;
        }
        Ok(())
    })
    .await
    .unwrap();
    (db, vec![SAID.to_string()], path, dir)
}

async fn closed(db: Db) {
    db.close();
    db.closed().await;
}

#[tokio::test]
async fn the_database_is_built_able_to_write_a_page_as_it_is() {
    let db = Db::memory().unwrap();
    let able: bool = db
        .call(|connection| {
            connection
                .query_row("SELECT sqlite_compileoption_used('ENABLE_DBPAGE_VTAB')", [], |row| row.get(0))
        })
        .await
        .unwrap();
    assert!(
        able,
        "the database library was built unable to write a page as it is (`sqlite_dbpage`), which a removal \
         of words writes over what SQLite leaves with: `LIBSQLITE3_FLAGS` in `.cargo/config.toml` says to, and \
         is read only where cargo is run from inside this repository"
    );
}

#[tokio::test]
async fn words_cleared_from_their_rows_are_left_in_pages_rebuilt_and_written_over_there_but_in_a_row_that_says_them()
 {
    // What SQLite leaves, as this program builds it: otherwise there is nothing here to write over.
    let (db, _, path, _dir) = cleared("left", u64::MAX).await;
    closed(db).await;
    assert!(!left(&path).is_empty(), "secure_delete wrote over every copy: the case this is for is gone");

    let kept = 17;
    let (db, words, path, _dir) = cleared("over", kept).await;
    let done = scrub(&db, &words).await.unwrap();
    assert!(done.written > 0 && !done.passed, "{done:?}");
    // What a row says stays, and the table reads as it did.
    let (said, checked): (String, String) = db
        .call(move |connection| {
            let said = connection.query_row(
                "SELECT said FROM notes WHERE name = ?1",
                [format!("note{kept:05}")],
                |row| row.get(0),
            )?;
            let checked = connection.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
            Ok((said, checked))
        })
        .await
        .unwrap();
    assert!(said.contains(&format!("{SAID} {kept:05}")), "{said}");
    assert_eq!(checked, "ok");
    // Done again, there is nothing more to write.
    assert_eq!(scrub(&db, &words).await.unwrap().written, 0);
    closed(db).await;
    assert_eq!(left(&path), vec![kept]);
}

#[tokio::test]
async fn a_table_is_written_over_by_what_the_database_says_its_pages_are_in_the_work_under_way() {
    let (db, words, path, _dir) = cleared("table", u64::MAX).await;
    let written = db
        .call(move |connection| {
            let written = scrub_table(connection, "notes", &words)?;
            let checked: String = connection.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
            assert_eq!(checked, "ok");
            Ok(written)
        })
        .await
        .unwrap();
    assert!(written > 0);
    closed(db).await;
    assert_eq!(left(&path), Vec::<u64>::new());
}
