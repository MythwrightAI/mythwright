//! A database a test's factory makes anew is a copy of the first of its
//! kind, made by the same steps (`journal::template`): its tables and
//! their rows are those its steps make, a copy is held to having been
//! asked for the same steps, and a database that is not made for a test
//! is never a copy.

use std::path::Path;
use std::sync::Arc;

use journal::{Db, Journal, Made};
use kernel::{Clock, ManualClock};

use crate::scratch;

/// Two lists of steps, as two crates would say them: the second makes an
/// index, a view and a trigger over the first's table and copies the
/// first's rows, and each puts rows of its own in.
const KINDS: &[&str] = &[
    "CREATE TABLE kinds (id INTEGER PRIMARY KEY, name TEXT NOT NULL);",
    "INSERT INTO kinds (name) VALUES ('tool'), ('part');",
    "ALTER TABLE kinds ADD COLUMN weight INTEGER NOT NULL DEFAULT 1;",
];
const LATER: &[&str] = &[
    "CREATE TABLE later (name TEXT PRIMARY KEY, kind INTEGER REFERENCES kinds (id)) WITHOUT ROWID;
     CREATE INDEX later_kind ON later (kind);",
    "INSERT INTO later (name, kind) SELECT name, id FROM kinds;
     CREATE VIEW heavy AS SELECT name FROM kinds WHERE weight > 1;
     CREATE TRIGGER weighed AFTER UPDATE ON kinds BEGIN UPDATE later SET kind = new.id WHERE name = new.name; END;",
];

/// Everything a database holds that a program reads: its tables, indexes,
/// views and triggers as they were made, and every row of every table,
/// as text. Where a table's pages fall is not among it.
async fn held(db: &Db) -> (Vec<String>, Vec<String>) {
    db.call(|connection| {
        let mut statement = connection.prepare(
            "SELECT type, name, tbl_name, coalesce(sql, '') FROM sqlite_master ORDER BY type, name",
        )?;
        let made: Vec<(String, String, String, String)> = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let mut rows = Vec::new();
        for (_, name, _, _) in made.iter().filter(|(kind, ..)| kind == "table") {
            let mut statement = connection.prepare(&format!("SELECT * FROM \"{name}\""))?;
            let columns = statement.column_count();
            let mut read = statement.query([])?;
            while let Some(row) = read.next()? {
                let values: Vec<String> = (0..columns)
                    .map(|at| row.get::<_, rusqlite::types::Value>(at).map(|value| format!("{value:?}")))
                    .collect::<rusqlite::Result<_>>()?;
                rows.push(format!("{name}: {}", values.join(", ")));
            }
        }
        rows.sort();
        let made = made
            .into_iter()
            .map(|(kind, name, table, sql)| format!("{kind} {name} on {table}: {sql}"))
            .collect();
        Ok((made, rows))
    })
    .await
    .unwrap()
}

/// A database in `dir` of the kind `kind`, made as `made` says by both
/// lists, with a row written between them as a program writes its own.
async fn made_in(dir: &Path, kind: &str, made: Made) -> Db {
    let db = Db::open_made(&dir.join(kind), made).unwrap();
    db.migrate("kinds", KINDS).await.unwrap();
    db.call(|connection| connection.execute("UPDATE kinds SET weight = 2 WHERE name = 'tool'", []))
        .await
        .unwrap();
    db.migrate("later", LATER).await.unwrap();
    db
}

/// A kind of database no other test here makes, as the copies are kept
/// for as long as the program runs.
fn kind() -> String {
    format!("templated-{}.db", &kernel::id::secret()[..12])
}

#[tokio::test]
async fn a_database_made_anew_for_a_test_is_a_copy_of_the_first_of_its_kind_and_holds_what_its_steps_make() {
    let (dir, kind) = (scratch("templated"), kind());
    let first = made_in(&dir.join("first"), &kind, Made::Copied).await;
    assert!(!first.copied(), "the first of its kind is made by its steps");
    first.made().unwrap();

    let copy = made_in(&dir.join("copy"), &kind, Made::Copied).await;
    assert!(copy.copied(), "the next is a copy of it");
    copy.made().unwrap();
    // And one made by its steps, as every factory that is run is made.
    let migrated = made_in(&dir.join("migrated"), &kind, Made::Migrated).await;
    assert!(!migrated.copied());
    migrated.made().unwrap();

    let (copied, steps) = (held(&copy).await, held(&migrated).await);
    assert_eq!(copied.0, steps.0, "a copy has the tables, indexes, views and triggers its steps make");
    assert_eq!(
        copied.1, steps.1,
        "and every row of every table, what the steps wrote and what was written after"
    );
    assert!(copied.1.iter().any(|row| row.starts_with("schema_versions: Text(\"later\"), Integer(2)")));
    // It is a database in a file as any other is: its pages as small,
    // keeping a log, and nothing left beside it of the copying.
    for db in [&copy, &migrated] {
        let (size, mode): (i64, String) = db
            .call(|connection| {
                Ok((
                    connection.query_row("PRAGMA page_size", [], |row| row.get(0))?,
                    connection.query_row("PRAGMA journal_mode", [], |row| row.get(0))?,
                ))
            })
            .await
            .unwrap();
        assert_eq!((size, mode.as_str()), (2048, "wal"));
    }
    assert!(!dir.join("copy").join(format!("{kind}-journal")).exists());
    // What is written in a copy is its own: the first is as it was.
    copy.call(|connection| connection.execute("INSERT INTO kinds (name) VALUES ('copied')", []))
        .await
        .unwrap();
    assert_eq!(held(&first).await, steps);
    for db in [first, copy, migrated] {
        db.close();
    }
}

#[tokio::test]
async fn a_copy_asked_for_other_steps_than_the_first_of_its_kind_is_refused_as_it_is_made_whole() {
    let (dir, kind) = (scratch("templated-other"), kind());
    let first = made_in(&dir.join("first"), &kind, Made::Copied).await;
    first.made().unwrap();

    // One asked for the lists the other way round.
    let other = Db::open_made(&dir.join("other").join(&kind), Made::Copied).unwrap();
    assert!(other.copied());
    other.migrate("later", LATER).await.unwrap();
    other.migrate("kinds", KINDS).await.unwrap();
    let refused = other.made().unwrap_err().to_string();
    assert!(refused.contains("other lists of steps"), "{refused}");
    assert!(
        refused.contains("later (2), kinds (3)") && refused.contains("kinds (3), later (2)"),
        "{refused}"
    );
    // Said once: it is made whole only once.
    other.made().unwrap();
    for db in [first, other] {
        db.close();
    }
}

#[tokio::test]
async fn a_database_that_is_not_made_for_a_test_is_made_by_its_steps_whatever_was_made_before() {
    let (dir, kind) = (scratch("templated-never"), kind());
    let first = made_in(&dir.join("first"), &kind, Made::Copied).await;
    first.made().unwrap();
    // Opened as a factory that is run opens it, and as a test's that says nothing.
    for (at, db) in [
        ("run", Db::open(&dir.join("run").join(&kind)).unwrap()),
        ("unwaited", Db::open_unwaited(&dir.join("unwaited").join(&kind)).unwrap()),
    ] {
        assert!(!db.copied(), "{at}");
        let tables: i64 = db
            .call(|connection| {
                connection.query_row("SELECT count(*) FROM sqlite_master WHERE name = 'kinds'", [], |row| {
                    row.get(0)
                })
            })
            .await
            .unwrap();
        assert_eq!(tables, 0, "{at}: nothing is in it before its steps are run");
        db.close();
    }
    // And a file that is there is opened as it is, never copied over.
    first.close();
    first.closed().await;
    let again = Db::open_made(&dir.join("first").join(&kind), Made::Copied).unwrap();
    assert!(!again.copied());
    again.made().unwrap();
    again.close();
}

#[tokio::test]
async fn a_projects_journal_made_for_a_test_is_a_copy_once_one_was_made_for_a_project_before() {
    let clock: Arc<dyn Clock> = Arc::new(ManualClock::new());
    let dir = scratch("templated-projects");
    let mut copied = Vec::new();
    for at in ["first", "second"] {
        let db = Db::open_made(&dir.join(at).join(kind()), Made::Copied).unwrap();
        let factory = Journal::open(db, clock.clone(), "dev").await.unwrap();
        factory.keeps_projects_in(dir.join(at).join("journals")).await.unwrap();
        factory.makes(journal::keeps::RECORDS, "kinds", KINDS, None).await.unwrap();
        let project = factory.own("shop").await.unwrap();
        project.db().migrate("later", LATER).await.unwrap();
        project.made_for_project().unwrap();
        // The factory's own says nothing of it.
        factory.made_for_project().unwrap();
        copied.push((project.db().copied(), held(project.db()).await));
        for db in factory.dbs() {
            db.close();
        }
    }
    if journal::apart() == Some(false) {
        // Played with every project kept in the factory's own journal, a
        // project has no journal of its own to make.
        return;
    }
    assert!(!copied[0].0 && copied[1].0, "the second project's journal is a copy of the first's");
    // What it is called is written in it after it was made, as in the first.
    assert_eq!(copied[0].1, copied[1].1);
    assert!(copied[1].1.1.iter().any(|row| row.contains("project:shop")), "{:?}", copied[1].1.1);
}

/// A list whose steps read what was written in another's table.
const NOTES: &[&str] = &["CREATE TABLE notes (said TEXT NOT NULL);"];
const READS: &[&str] = &["CREATE TABLE read (said TEXT NOT NULL); INSERT INTO read SELECT said FROM notes;"];

#[tokio::test]
async fn a_database_whose_steps_read_what_a_program_wrote_before_them_is_not_made_a_kind_to_copy() {
    let (dir, kind) = (scratch("templated-reads"), kind());
    let first = Db::open_made(&dir.join(&kind), Made::Copied).unwrap();
    first.migrate("notes", NOTES).await.unwrap();
    first
        .call(|connection| connection.execute("INSERT INTO notes (said) VALUES ('hello')", []))
        .await
        .unwrap();
    first.migrate("reads", READS).await.unwrap();
    let refused = first.made().unwrap_err().to_string();
    assert!(
        refused.contains("the `reads` steps wrote 2 rows") && refused.contains("and 1 in one"),
        "{refused}"
    );
    first.close();
    // Nothing is made a copy of it.
    let next = Db::open_made(&dir.join("next").join(&kind), Made::Copied).unwrap();
    assert!(!next.copied());
    next.close();
}
