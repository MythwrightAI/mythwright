//! A project's blueprints after its id is changed, as the factory's own
//! keeper of them finds them (card 1864): the data folder of a factory that
//! is stopped, carried by `folders::renamed`, and opened again as a start
//! opens it. Which rows are carried is `folders`' suite's; that what is
//! carried is found, runs and is not loaded over again is played here, in
//! the first suite that has the keeper and the carrying both.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use behaviour::{Behaviours, Kind, Loads};
use journal::{Db, Journal};
use kernel::{ManualClock, Principal};
use modules::{Kept, Loader, Loading};
use serde_json::{Value, json};

/// Where the file of the blueprint is in its project.
const FILE: &str = "own/blueprints/shop/deploy.js";

/// A text under `name` at `version` that ends at once, saying `word`.
fn text(name: &str, version: &str, word: &str) -> String {
    format!(
        "var meta = {{ name: \"{name}\", version: \"{version}\", ends: [\"on\"] }};\n\
         function next(view) {{ return {{ end: \"on\", said: {{ word: \"{word}\" }} }}; }}\n"
    )
}

/// A factory's data folder, gone with the test.
struct Data(PathBuf);

impl Drop for Data {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Data {
    fn new() -> Data {
        let dir =
            PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("reidentified-{}", kernel::id::secret()));
        std::fs::create_dir_all(&dir).unwrap();
        Data(dir)
    }

    /// The factory's journal and its keeper of blueprints, as a start opens them; `shop/deploy` and `std/review` ship.
    async fn opened(&self) -> (Journal, Kept) {
        let db = Db::open_unwaited(&self.0.join(folders::DATABASE_FILE)).unwrap();
        let journal = Journal::open(db, Arc::new(ManualClock::new()), "here").await.unwrap();
        journal.db().migrate("projects", projects::SCHEMA).await.unwrap();
        let kept = Kept::open(journal.clone(), Arc::new(Loader::new())).await.unwrap();
        let mut ships = behaviour::Shipped::new();
        for name in ["shop/deploy", "std/review"] {
            ships.add(Loader::new().load(Kind::Script, &text(name, "ships", "shipped")).unwrap());
        }
        kept.ships(Arc::new(ships));
        (journal, kept)
    }

    /// Has the project `from` be `to`, asked of the factory that `journal` is of, which is stopped first.
    async fn renamed(&self, journal: Journal, from: &str, to: &str) {
        let note = json!({ "to": to, "by": "user:ada", "at": 1 });
        journal.kv_set(projects::newid::RENAMING, from, &note).await.unwrap();
        drop(journal);
        assert_eq!(folders::renamed::carry(&self.0, None).unwrap(), [(from.to_string(), to.to_string())]);
    }
}

/// Loads `name` at `version` as `project`'s own, saying `word`.
async fn load(kept: &Kept, project: &str, (name, version, word): (&str, &str, &str)) {
    let (source, by, words) = (text(name, version, word), Principal::system(), BTreeMap::new());
    let vouch = |_: &behaviour::Meta| Ok(());
    let (kind, project) = (Kind::Script, Some(project));
    let loading =
        Loading { kind, source: &source, by: &by, project, name: Some(name), vouch: &vouch, words: &words };
    kept.load_in(loading).await.unwrap();
}

/// What begins in `project` under `name`: its version, and the word it says as it is run.
fn runs(kept: &Kept, project: &str, name: &str) -> (String, Value) {
    let found = kept.find_for(Some(project), name, None).unwrap_or_else(|why| panic!("{project}: {why}"));
    let answer = found.next(&json!({})).unwrap_or_else(|why| panic!("{project}: {}", why.0));
    (found.meta().version.clone(), answer["said"]["word"].clone())
}

#[tokio::test]
async fn a_blueprint_named_after_its_project_runs_after_the_id_changes_and_a_version_chosen_by_hand_stays() {
    let data = Data::new();
    let (journal, kept) = data.opened().await;
    load(&kept, "shop", ("shop/deploy", "1", "first")).await;
    // Saved as a file since, which loaded as version 2; and version 1 made current again by hand.
    load(&kept, "shop", ("shop/deploy", "2", "second")).await;
    kept.file_loaded("shop", FILE, "the hash of its text", "2").await.unwrap();
    kept.make_current_in(Some("shop"), "shop/deploy", "1", &Principal::system()).await.unwrap();
    assert_eq!(runs(&kept, "shop", "shop/deploy"), ("1".into(), json!("first")));
    drop(kept);
    data.renamed(journal, "shop", "argofab").await;

    let (_journal, kept) = data.opened().await;
    assert_eq!(
        runs(&kept, "argofab", "shop/deploy"),
        ("1".into(), json!("first")),
        "as it was chosen by hand"
    );
    assert_eq!(kept.own_of("shop", "shop/deploy"), None);
    // The file is known by what it said, so a start that looks at it passes it over and leaves the choice.
    let filed = kept.filed("argofab", FILE).await;
    assert_eq!(filed, Some(json!({ "hash": "the hash of its text", "version": "2" })));
    // Whoever has the old id has nothing said of a file at that path: theirs is loaded.
    assert_eq!(kept.filed("shop", FILE).await, None);
    // And the other version is there to be chosen.
    kept.make_current_in(Some("argofab"), "shop/deploy", "2", &Principal::system()).await.unwrap();
    assert_eq!(runs(&kept, "argofab", "shop/deploy"), ("2".into(), json!("second")));
}

#[tokio::test]
async fn a_project_called_std_takes_nobodys_blueprints_with_it_as_its_id_changes() {
    let data = Data::new();
    let (journal, kept) = data.opened().await;
    load(&kept, "yard", ("std/review", "yards", "yard")).await;
    load(&kept, "std", ("std/review", "its", "std")).await;
    drop(kept);
    data.renamed(journal, "std", "argofab").await;

    let (_journal, kept) = data.opened().await;
    assert_eq!(runs(&kept, "argofab", "std/review"), ("its".into(), json!("std")));
    assert_eq!(runs(&kept, "yard", "std/review"), ("yards".into(), json!("yard")));
}
