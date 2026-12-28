//! An automation tried on the pages, which are rows of the factory's own place each held to a place of its own (card
//! 1850; decision 0012, D5): it is tried on, and offers to be tried on, only those whoever tries it opens; and its
//! words call by its name only a row they may read. Grace opens `yard` and not `shop`.

use std::path::PathBuf;
use std::sync::Arc;

use automations::Automations;
use journal::{Db, Journal};
use kernel::place::FACTORY;
use kernel::topics::TOPICS;
use kernel::{ErrorKind, ManualClock, Principal, Result};
use serde_json::{Map, Value, json};
use studio::collections::Spec;
use studio::{Collection, Studio};

/// What only a row Grace does not open says.
const WORD: &str = "Zanzibar";

struct Rig {
    studio: Studio,
    ada: Principal,
    grace: Principal,
    dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.studio.halt();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Rig {
    async fn new() -> Rig {
        let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("automations-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&dir).unwrap();
        let studio = Studio::open(journal, Db::memory().unwrap(), dir.join("projects"), dir.join("attached"))
            .await
            .unwrap();
        let identity = &studio.identity;
        let ada = identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
        let ada = ada.account.principal();
        let code = identity.invite(&ada, Some("grace@example.com")).await.unwrap();
        let grace =
            identity.register("grace@example.com", "Grace", "correct horse", Some(&code), false).await;
        let grace = grace.unwrap().account;
        for project in ["Shop", "Yard"] {
            studio.projects.create(project, None, &ada).await.unwrap();
        }
        identity.name_member("yard", &grace.principal().actor(), &ada).await.unwrap();
        let grace = identity.principal_of(&grace);
        assert!(grace.opens("yard") && !grace.opens("shop"));
        Rig { studio, ada, grace, dir }
    }

    async fn table(&self, project: &str, name: &str, fields: Value) -> Collection {
        let spec = Spec::read(&fields, &Value::Null, None).unwrap();
        self.studio.collections.ensure(project, name, spec, None, &self.ada).await.unwrap()
    }

    async fn pages(&self) -> Collection {
        let text = json!({ "type": "text" });
        self.table(FACTORY, TOPICS, json!({ "title": text, "project": text, "workspace": text })).await
    }

    async fn row(&self, table: &Collection, said: Value) -> String {
        self.studio.collections.add(table, cells(said), 1.0, &self.ada).await.unwrap().id
    }

    /// What an automation of `table` that tells `by` `says` comes to, tried by them.
    async fn tried(
        &self,
        (project, table): (&str, &str),
        says: &str,
        record: Option<&str>,
        by: &Principal,
    ) -> Result<Value> {
        let then = json!([{ "do": "tell", "to": [by.actor()], "says": says }]).to_string();
        let fields = cells(json!({ "title": "News", "table": table, "when": "added", "then": then }));
        Automations::new(self.studio.clone()).tried(project, &fields, record, by).await
    }
}

fn cells(said: Value) -> Map<String, Value> {
    said.as_object().unwrap().clone()
}

/// The ids of the rows an automation offers to be tried on.
fn offered(tried: &Value) -> Vec<&str> {
    tried["rows"].as_array().unwrap().iter().map(|row| row["id"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn an_automation_of_the_pages_is_tried_on_those_alone_whose_place_is_opened() {
    let rig = Rig::new().await;
    let pages = rig.pages().await;
    let at = (FACTORY, TOPICS);
    let hidden = rig.row(&pages, json!({ "title": WORD, "project": "shop" })).await;
    // Of a table with none she opens, she is answered as of one with none.
    let none = rig.tried(at, "{Title}", None, &rig.grace).await.unwrap();
    assert_eq!(none, json!({ "row": null, "rows": [], "matches": false, "says": [] }));

    let sheds = rig.row(&pages, json!({ "title": "Sheds", "project": "yard" })).await;
    let gates = rig.row(&pages, json!({ "title": "Gates", "project": "yard" })).await;
    // More than are ever offered, each newer than hers.
    for _ in 0..25 {
        rig.row(&pages, json!({ "title": WORD, "project": "shop" })).await;
    }
    let newest = rig.row(&pages, json!({ "title": WORD, "workspace": "theirs" })).await;
    let tried = rig.tried(at, "{Title}!", None, &rig.grace).await.unwrap();
    assert!(!tried.to_string().contains(WORD), "{tried}");
    assert_eq!(offered(&tried), [&gates, &sheds]);
    assert_eq!((&tried["row"]["id"], &tried["says"][0]["says"]), (&json!(gates), &json!("Gates!")));
    let tried = rig.tried(at, "{Title}!", Some(&sheds), &rig.grace).await.unwrap();
    assert_eq!(tried["says"][0]["says"], "Sheds!");
    // One she does not open is none of them, as is one nobody has.
    let nobodys = "@-topics-999";
    let missing = rig.tried(at, "{Title}", Some(nobodys), &rig.grace).await.unwrap_err();
    assert_eq!(missing.kind, ErrorKind::NotFound);
    for id in [&hidden, &newest] {
        let refused = rig.tried(at, "{Title}", Some(id), &rig.grace).await.unwrap_err();
        assert_eq!(
            (refused.kind, refused.message.replace(id, nobodys)),
            (missing.kind, missing.message.clone())
        );
    }
    // The owner is offered the newest twenty of all.
    let tried = rig.tried(at, "{Title}!", None, &rig.ada).await.unwrap();
    assert_eq!((offered(&tried).len(), &tried["row"]["id"]), (20, &json!(newest)));
}

#[tokio::test]
async fn a_row_an_automation_names_is_called_by_its_name_only_where_whoever_reads_it_may_read_that_row() {
    let rig = Rig::new().await;
    let pages = rig.pages().await;
    let fields = json!({ "title": { "type": "text" }, "about": { "type": "records", "of": "@pages" } });
    let notes = rig.table("yard", "notes", fields).await;
    let hidden = rig.row(&pages, json!({ "title": WORD, "project": "shop" })).await;
    let hers = rig.row(&pages, json!({ "title": "Sheds", "project": "yard" })).await;
    rig.row(&notes, json!({ "title": "One", "about": [hidden, hers] })).await;
    for (by, called) in [(&rig.grace, format!("{hidden}, Sheds")), (&rig.ada, format!("{WORD}, Sheds"))] {
        let tried = rig.tried(("yard", "notes"), "{About}", None, by).await.unwrap();
        assert_eq!(tried["says"][0]["says"], called.as_str());
    }
}
