//! A test's new factory is a copy of one made by the same steps (card
//! 1148, `journal::template`): a node of the suite makes each database
//! anew as a copy of the first of its kind, and a copy holds what a
//! database made by the same lists of steps holds, table by table and
//! row by row: the factory's own database, its search index and a
//! project's journal. A node whose databases were copies is made with
//! the tables, and has run the steps, that a node made by its steps has.

use std::path::Path;

use journal::{Db, Made};
use serde_json::json;

use crate::Rig;

/// What a database holds that a program reads: each table, index, view
/// and trigger as it was made, and every row of every table, as text.
/// Where a table's pages fall is not among it.
type Held = (Vec<String>, Vec<String>);

fn held(file: &Path) -> Held {
    let database = rusqlite::Connection::open(file).unwrap();
    let mut statement = database
        .prepare("SELECT type, name, tbl_name, coalesce(sql, '') FROM sqlite_master ORDER BY type, name")
        .unwrap();
    let made: Vec<(String, String, String, String)> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let mut rows = Vec::new();
    for (_, name, _, _) in made.iter().filter(|(kind, ..)| kind == "table") {
        let mut statement = database.prepare(&format!("SELECT * FROM \"{name}\"")).unwrap();
        let columns = statement.column_count();
        let mut read = statement.query([]).unwrap();
        while let Some(row) = read.next().unwrap() {
            let values: Vec<String> = (0..columns)
                .map(|at| format!("{:?}", row.get::<_, rusqlite::types::Value>(at).unwrap()))
                .collect();
            rows.push(format!("{name}: {}", values.join(", ")));
        }
    }
    rows.sort();
    let made =
        made.into_iter().map(|(kind, name, table, sql)| format!("{kind} {name} on {table}: {sql}")).collect();
    (made, rows)
}

/// The files a node's databases are in, as its folder has them.
const FILES: [&str; 3] = ["journal.db", "search.db", "journals/shop.db"];

/// A node made as `made` says, with its owner and a project set up,
/// stopped: whether its own database and the project's journal were
/// each a copy, and the node, whose folder is there until it is let go.
async fn node(made: Made) -> ([bool; 2], Rig) {
    let mut rig = Rig::owned(Rig::with("api-madecopies", |config, _| config.made = made).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": true })).await;
    let journal = &rig.node().app.journal;
    let project = journal.of_project("shop").expect("the project has a journal of its own");
    let copied = [journal.db().copied(), project.db().copied()];
    rig.stop().await;
    (copied, rig)
}

#[tokio::test]
async fn a_factory_made_for_a_test_is_a_copy_holding_what_its_steps_make_and_is_made_as_one_made_by_them() {
    if journal::apart() == Some(false) {
        // Played with every project in the factory's own journal there is
        // no project's journal to make; the factory's own is made a copy
        // in every way the suite is played, and held to its lists as it is.
        return;
    }
    // The first node of this program may be the first of each kind,
    // which the next is then a copy of; or a copy of one another test made.
    let (_, first) = node(Made::Copied).await;
    let (copied, copy) = node(Made::Copied).await;
    assert_eq!(copied, [true, true], "the factory's database and the project's journal are each a copy");
    let (copied, migrated) = node(Made::Migrated).await;
    assert_eq!(copied, [false, false], "a factory not made for a test is made by its steps");

    // A copy of each kind, as it is before anything is written in it,
    // holds every table and every row that the same lists of steps make
    // in a database made by them, as a factory that is run is made.
    let dir = first.dir.join("kinds");
    for kind in [
        "journal.db".to_string(),
        "search.db".to_string(),
        journal::template::of_project(journal::keeps::TURNS),
    ] {
        let lists = journal::template::lists(&kind).expect("the suite made one of each kind");
        let copy = Db::open_made_as(&dir.join("copy").join(&kind), Made::Copied, &kind).unwrap();
        assert!(copy.copied(), "{kind}");
        let made = Db::open_unwaited(&dir.join("made").join(&kind)).unwrap();
        for (namespace, steps) in &lists {
            made.migrate(namespace, steps).await.unwrap();
        }
        for db in [&copy, &made] {
            db.close();
            db.closed().await;
        }
        let (copied, made) = (held(&dir.join("copy").join(&kind)), held(&dir.join("made").join(&kind)));
        assert_eq!(
            copied.0, made.0,
            "{kind}: a copy has the tables, indexes, views and triggers its steps make"
        );
        assert_eq!(copied.1, made.1, "{kind}: and every row of every table");
        assert!(copied.1.iter().any(|row| row.starts_with("schema_versions:")), "{kind}");
    }

    // And a node whose databases were copies was made with the tables a
    // node made by its steps is, and says it ran every step of every
    // list as that one does. What each wrote as it started and was used
    // (its keys, ids, times, and what it got to before it stopped) is
    // its own, as it is between two nodes made by their steps.
    for within in FILES {
        let (copied, made) =
            (held(&copy.config.data_dir.join(within)), held(&migrated.config.data_dir.join(within)));
        assert_eq!(copied.0, made.0, "{within}: made with the same tables");
        let versions = |rows: &[String]| {
            rows.iter().filter(|row| row.starts_with("schema_versions:")).cloned().collect::<Vec<_>>()
        };
        assert_eq!(versions(&copied.1), versions(&made.1), "{within}: every list's steps, each as it was");
    }
}

/// Every Rust file under `folder`, and under each folder in it.
fn sources(folder: &Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap().map(Result::unwrap) {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn no_program_makes_a_factory_whose_databases_are_copies_only_a_test_does() {
    // What a crate builds into a program is its `src`; a test's rig is in
    // its `tests`, and the journal's own `src` says what a copy is.
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut found = Vec::new();
    for entry in std::fs::read_dir(crates).unwrap().map(Result::unwrap) {
        let src = entry.path().join("src");
        if src.is_dir() && entry.file_name() != "journal" {
            sources(&src, &mut found);
        }
    }
    assert!(found.len() > 100, "the crates' sources are read: {}", found.len());
    let copied: Vec<String> = found
        .iter()
        .filter(|file| std::fs::read_to_string(file).unwrap().contains("Made::Copied"))
        .map(|file| file.display().to_string())
        .collect();
    assert!(copied.is_empty(), "a program makes its factory's databases as copies: {copied:?}");
}
