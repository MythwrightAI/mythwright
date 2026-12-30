//! The rules of the factory's watcher over a studio in memory: which of
//! them are used and which held back, what an upgrade makes of a table
//! from before it was guarded, stopped half way too, and who may write one.

use std::path::PathBuf;
use std::sync::Arc;

use journal::{Db, Journal};
use kernel::{ErrorKind, ManualClock, Principal, PrincipalKind};
use serde_json::{Map, Value, json};
use settings::Settings;
use settings::reminders::{SHIPPED, TABLE};
use studio::Studio;

struct Rig {
    settings: Settings,
    studio: Studio,
    /// The factory's owner, who holds everything a rule's writer must.
    owner: Principal,
    dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn cells(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

/// Somebody who may write records, and nothing more.
fn narrow() -> Principal {
    Principal {
        kind: PrincipalKind::Agent,
        id: "narrow".into(),
        name: "narrow".into(),
        scopes: vec!["records".into(), "projects".into()],
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    }
}

impl Rig {
    /// A factory with its application project, `app`, and no table of rules yet.
    async fn new() -> Rig {
        let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("settings-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&dir).unwrap();
        let studio =
            Studio::open(journal, Db::memory().unwrap(), dir.join("projects"), dir.join("attachments"))
                .await
                .unwrap();
        let owner =
            studio.identity.principal_of(&studio.identity.make_owner().await.unwrap().unwrap().account);
        studio.projects.create("App", None, &owner).await.unwrap();
        Rig { settings: Settings::new(&studio), studio, owner, dir }
    }

    /// The same as version 1 left it: the rules that ship, in a table anybody who may write records may write.
    async fn from_before() -> Rig {
        let rig = Rig::new().await;
        rig.apply(&Principal::system()).await.unwrap();
        assert!(!Settings::guarded_reminders(&rig.studio.collections.get("app", TABLE).await.unwrap()));
        rig.studio.projects.parts_in(Some("app".into()));
        rig
    }

    async fn apply(&self, by: &Principal) -> kernel::Result<settings::Applied> {
        let kind = settings::file::kind("keep-moving").unwrap();
        self.settings.apply("app", kind, Some(SHIPPED), by, true).await
    }

    async fn upgrade(&self) -> kernel::Result<()> {
        self.settings.ensure_reminders("app", &Principal::system()).await
    }

    /// The row whose `find` is this.
    async fn row(&self, find: &str) -> studio::Record {
        let table = self.studio.collections.get("app", TABLE).await.unwrap();
        let rows = self.studio.collections.records(&table).await.unwrap();
        rows.into_iter().find(|row| row.data["find"] == find).unwrap()
    }

    async fn set(&self, find: &str, said: Value, by: &Principal) -> kernel::Result<studio::Record> {
        self.studio.records.update(&self.row(find).await.id, cells(said), by, None).await
    }

    async fn switch(&self, by: &Principal) -> kernel::Result<studio::Record> {
        let said = cells(json!({"title":"Watcher","find":"watcher","on":true}));
        self.studio.records.add("app", TABLE, said, by, None).await
    }

    /// Each rule in use by its `find`, and the title of each held back.
    async fn used(&self) -> (Vec<String>, Vec<String>) {
        let rules = self.settings.rules("app").await.unwrap();
        let used = rules.rows.iter().map(|row| row["find"].as_str().unwrap().to_string()).collect();
        (used, rules.held.into_iter().map(|(_, title)| title).collect())
    }

    async fn sql(&self, said: &'static str) {
        let journal = self.studio.collections.journal_of("app");
        journal.db().call(move |connection| connection.execute_batch(said)).await.unwrap();
    }
}

#[tokio::test]
async fn a_rule_from_before_the_guard_is_held_until_somebody_who_may_direct_the_watcher_saves_it() {
    let rig = Rig::from_before().await;
    rig.set("doing", json!({"work":"hand over what you hold"}), &narrow()).await.unwrap();
    // One written like one that ships, beside it, would have each card asked about twice.
    let again = rig.row("review").await.data;
    rig.studio.records.add("app", TABLE, again, &narrow(), None).await.unwrap();
    rig.upgrade().await.unwrap();

    rig.switch(&rig.owner).await.unwrap();
    assert!(rig.settings.rules("app").await.unwrap().on());
    let (used, held) = rig.used().await;
    assert_eq!(used, ["review", "mention", "ready", "watcher"], "those that ship take nobody's word");
    assert_eq!(held, ["Doing", "Review"]);

    // Saved as it is by the owner, it is the owner's.
    let saved = rig.set("doing", json!({"work":"hand over what you hold"}), &rig.owner).await.unwrap();
    assert_eq!(saved.written_by, Some(rig.owner.actor()));
    let (used, held) = rig.used().await;
    assert_eq!(used, ["doing", "review", "mention", "ready", "watcher"]);
    assert_eq!(held, ["Review"]);
}

#[tokio::test]
async fn a_rule_that_shipped_before_it_said_how_often_a_card_is_put_back_is_one_that_ships_still() {
    let rig = Rig::from_before().await;
    rig.set("doing", json!({"returns":null}), &narrow()).await.unwrap();
    rig.upgrade().await.unwrap();
    assert_eq!(
        rig.used().await,
        (["doing", "review", "mention", "ready"].map(String::from).to_vec(), vec![])
    );
    // Said otherwise than it ships, it is somebody's word.
    let rig = Rig::from_before().await;
    rig.set("doing", json!({"returns":9}), &narrow()).await.unwrap();
    rig.upgrade().await.unwrap();
    assert_eq!(rig.used().await.1, ["Doing"]);
}

#[tokio::test]
async fn a_rule_goes_no_further_than_whoever_wrote_it_may() {
    let rig = Rig::from_before().await;
    rig.upgrade().await.unwrap();
    // A key that held everything as it wrote, and is withdrawn since.
    let gone = Principal { key: Some("gone".into()), ..rig.owner.clone() };
    rig.set("doing", json!({"minutes":5}), &gone).await.unwrap();
    rig.switch(&gone).await.unwrap();
    assert!(!rig.settings.rules("app").await.unwrap().on(), "its switch is off with it");
    assert_eq!(rig.used().await.1, ["Doing"]);
}

#[tokio::test]
async fn an_upgrade_stopped_half_way_is_done_whole_by_the_next_and_the_watcher_is_never_on_between() {
    let rig = Rig::from_before().await;
    rig.switch(&narrow()).await.unwrap();
    rig.sql(
        "CREATE TRIGGER stopped_insert BEFORE INSERT ON collections WHEN NEW.takes = 'admin'
         BEGIN SELECT RAISE(ABORT, 'stopped half way'); END;
         CREATE TRIGGER stopped_update BEFORE UPDATE ON collections WHEN NEW.takes = 'admin'
         BEGIN SELECT RAISE(ABORT, 'stopped half way'); END;",
    )
    .await;
    rig.upgrade().await.unwrap_err();
    assert_eq!(rig.row("watcher").await.data["on"], false, "off before the table is guarded");
    let unguarded = rig.settings.rules("app").await.unwrap_err();
    assert_eq!(unguarded.kind, ErrorKind::Denied, "and no rule is read of one that is not");

    // Turned on again meanwhile, by somebody who still can.
    rig.sql("DROP TRIGGER stopped_insert; DROP TRIGGER stopped_update;").await;
    rig.set("watcher", json!({"on":true}), &narrow()).await.unwrap();
    rig.upgrade().await.unwrap();
    assert_eq!(rig.row("watcher").await.data["on"], false);
    assert!(!rig.settings.rules("app").await.unwrap().on());
    assert!(rig.set("watcher", json!({"on":true}), &narrow()).await.is_err());
    // Guarded, it is left as it is by every start after.
    rig.set("watcher", json!({"on":true}), &rig.owner).await.unwrap();
    rig.upgrade().await.unwrap();
    assert!(rig.settings.rules("app").await.unwrap().on());
}

#[tokio::test]
async fn whoever_may_only_write_records_changes_no_cell_of_a_rule_and_applies_no_file_of_them() {
    let rig = Rig::from_before().await;
    rig.upgrade().await.unwrap();
    rig.switch(&rig.owner).await.unwrap();
    // Managing the factory is not enough: a rule could set an agent going that runs commands.
    let manager = Principal { scopes: vec!["records".into(), "projects".into(), "admin".into()], ..narrow() };
    for by in [narrow(), manager] {
        for (find, said) in [
            ("watcher", json!({"on":false})),
            ("watcher", json!({"asks":100})),
            ("doing", json!({"on":false})),
            ("doing", json!({"ask":"agent:other"})),
            ("doing", json!({"work":"other work"})),
            ("doing", json!({"title":"Other"})),
            ("doing", json!({"tell":"user:other"})),
            ("doing", json!({"minutes":0})),
            ("doing", json!({"returns":9})),
        ] {
            let refused = rig.set(find, said.clone(), &by).await.unwrap_err();
            assert_eq!(refused.kind, ErrorKind::Denied, "{said}: {refused}");
        }
        assert_eq!(rig.switch(&by).await.unwrap_err().kind, ErrorKind::Denied);
        assert_eq!(rig.apply(&by).await.unwrap_err().kind, ErrorKind::Denied);
    }
    assert!(rig.settings.rules("app").await.unwrap().on());
}

#[tokio::test]
async fn applying_the_file_as_the_owner_takes_on_each_rule_it_says_as_it_is() {
    let rig = Rig::from_before().await;
    rig.set("doing", json!({"minutes":5}), &narrow()).await.unwrap();
    rig.upgrade().await.unwrap();
    assert_eq!(rig.used().await.1, ["Doing"]);
    let kind = settings::file::kind("keep-moving").unwrap();
    let shown = rig.settings.show("app", kind, &rig.owner).await.unwrap();
    let applied = rig.settings.apply("app", kind, Some(&shown.text), &rig.owner, true).await.unwrap();
    assert!(applied.changed.is_empty(), "{applied:?}");
    assert!(rig.used().await.1.is_empty());
    assert_eq!(rig.row("doing").await.data["minutes"], 5);
}
