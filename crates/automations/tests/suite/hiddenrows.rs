//! An automation tried on the pages, which are rows of the factory's own place each held to a place of its own (card
//! 1850; decision 0012, D5): it is tried on, and offers to be tried on, only those whoever tries it opens; and its
//! words call by its name only a row they may read. One that acts tells of a page only those who open its place (card
//! 1888). Grace opens `yard` and not `shop`.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use automations::Automations;
use journal::{Db, EventQuery, Journal, Logs};
use kernel::place::FACTORY;
use kernel::topics::TOPICS;
use kernel::{ErrorKind, ManualClock, Principal, Result};
use runner::{Apply, Engine, Registry, RunStatus};
use serde_json::{Map, Value, json};
use studio::collections::Spec;
use studio::{Collection, Studio};

use crate::plan;

/// What only a row Grace does not open says.
const WORD: &str = "Zanzibar";

pub(crate) struct Rig {
    pub(crate) studio: Studio,
    pub(crate) journal: Journal,
    pub(crate) ada: Principal,
    pub(crate) grace: Principal,
    pub(crate) dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.studio.halt();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Rig {
    pub(crate) async fn new() -> Rig {
        let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("automations-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&dir).unwrap();
        let (projects, attached) = (dir.join("projects"), dir.join("attached"));
        let studio = Studio::open(journal.clone(), Db::memory().unwrap(), projects, attached).await.unwrap();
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
        Rig { studio, journal, ada, grace, dir }
    }

    /// Counts what every database does from here on, by its own steps.
    async fn counted(&self) -> Arc<AtomicU64> {
        let done = Arc::new(AtomicU64::new(0));
        for db in self.journal.dbs() {
            let counting = done.clone();
            let told = db.call(move |connection| {
                connection.progress_handler(
                    1,
                    Some(move || {
                        counting.fetch_add(1, Ordering::SeqCst);
                        false
                    }),
                )
            });
            told.await.unwrap();
        }
        done
    }

    pub(crate) async fn table(&self, project: &str, name: &str, fields: Value) -> Collection {
        let spec = Spec::read(&fields, &Value::Null, None).unwrap();
        self.studio.collections.ensure(project, name, spec, None, &self.ada).await.unwrap()
    }

    async fn pages(&self) -> Collection {
        let text = json!({ "type": "text" });
        self.table(FACTORY, TOPICS, json!({ "title": text, "project": text, "workspace": text })).await
    }

    pub(crate) async fn row(&self, table: &Collection, said: Value) -> String {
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

pub(crate) fn cells(said: Value) -> Map<String, Value> {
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
async fn the_newest_rows_somebody_opens_are_found_without_reading_every_page_there_is() {
    let rig = Rig::new().await;
    let pages = rig.pages().await;
    let at = (FACTORY, TOPICS);
    let many = async |count: usize| {
        for _ in 0..count {
            rig.row(&pages, json!({ "title": WORD, "project": "shop" })).await;
        }
    };
    let mut hers = Vec::new();
    let mut costs = Vec::new();
    let spent = rig.counted().await;
    // As many pages older than hers each time, and twenty of hers the newest.
    for _ in 0..3 {
        many(300).await;
        hers.clear();
        for _ in 0..20 {
            hers.insert(0, rig.row(&pages, json!({ "title": "Sheds", "project": "yard" })).await);
        }
        let before = spent.load(Ordering::SeqCst);
        let tried = rig.tried(at, "{Title}!", None, &rig.grace).await.unwrap();
        costs.push(spent.load(Ordering::SeqCst) - before);
        assert_eq!(offered(&tried), hers);
    }
    println!("steps of an automation tried beside 300, 600 and 900 older pages: {costs:?}");
    assert!(costs[2] < costs[0] + costs[0] / 4, "it grows with the pages there are: {costs:?}");
    // And however many she does not open are newer, hers are the ones offered, in their order.
    many(250).await;
    let tried = rig.tried(at, "{Title}!", None, &rig.grace).await.unwrap();
    assert_eq!(offered(&tried), hers);
}

/// What `who` was told, each line's words, by their letters.
pub(crate) async fn told(rig: &Rig, who: &Principal) -> Vec<String> {
    let lines = rig.studio.channels.inbox.list(who, true).await.unwrap();
    let mut said: Vec<String> = lines.into_iter().map(|line| line.says.unwrap_or_default()).collect();
    said.sort_unstable();
    said
}

#[tokio::test]
async fn a_button_pressed_for_a_page_tells_only_those_who_open_its_place() {
    let rig = Rig::new().await;
    let text = json!({ "type": "text" });
    let to = [rig.ada.actor(), rig.grace.actor()];
    let tells = json!({ "label": "Tell", "do": { "do": "tell", "to": to, "says": "Look at {Title}" } });
    let fields = json!({
        "title": text, "project": text, "workspace": text, "tells": { "type": "button", "button": tells },
    });
    let pages = rig.table(FACTORY, TOPICS, fields).await;
    let automations = Automations::new(rig.studio.clone());
    for (title, project, whom) in [(WORD, "shop", &to[..1]), ("Sheds", "yard", &to[..])] {
        let page = rig.row(&pages, json!({ "title": title, "project": project })).await;
        let did = automations.press(&page, "tells", 1, &rig.ada).await.unwrap();
        assert_eq!(did["did"]["told"], json!(whom), "{title}");
    }
    assert_eq!(told(&rig, &rig.ada).await, ["Look at Sheds".to_string(), format!("Look at {WORD}")]);
    assert_eq!(told(&rig, &rig.grace).await, ["Look at Sheds"]);
}

#[tokio::test]
async fn an_automation_that_acts_tells_of_a_page_only_those_who_open_its_place() {
    let rig = Rig::new().await;
    rig.pages().await;
    // As `std/automations` declares it; the model gives it the rest.
    let text = json!({ "type": "text", "required": true });
    let fields = json!({ "title": text, "table": text, "then": text,
        "when": { "type": "choice", "of": ["matches", "added", "changed"] } });
    let mut spec = Spec::read(&fields, &Value::Null, None).unwrap();
    spec.model = Some("automation".into());
    rig.studio.collections.ensure(FACTORY, "automations", spec, None, &rig.ada).await.unwrap();
    // Told as a line that waits, and as a notice.
    let to = [rig.ada.actor(), rig.grace.actor()];
    let then = json!([
        { "do": "tell", "to": to, "says": "Told: {Title}" }, { "do": "ring", "to": to, "says": "Rung: {Title}" },
    ]);
    let news =
        json!({ "title": "News", "table": TOPICS, "when": "added", "then": then.to_string(), "on": true });
    rig.studio.records.add(FACTORY, "automations", cells(news), &rig.ada, None).await.unwrap();

    let mut registry = Registry::new();
    automations::register(&mut registry, &rig.studio);
    let logs = Logs::new(rig.dir.join("logs"));
    let engine = Engine::new(rig.journal.clone(), logs, registry).await.unwrap();
    let planned = Arc::new(plan::Planned::default());
    engine.set_behaviours(planned.clone());
    // What `std/automations` decides of one that does two things.
    let doing = |step: i64| json!({ "act": "${params.act}", "step": step, "project": FACTORY });
    let steps =
        vec![plan::step("first", "automation.do", doing(0)), plan::step("second", "automation.do", doing(1))];
    let plan = plan::plan("acts", &["act"], steps, json!({}));
    planned.add(plan.clone());
    for page in [json!({ "title": WORD, "project": "shop" }), json!({ "title": "Sheds", "project": "yard" })]
    {
        rig.studio.records.add(FACTORY, TOPICS, cells(page), &rig.ada, None).await.unwrap();
    }
    let query = EventQuery { topics: "automation.due".into(), limit: 10, ..Default::default() };
    let due = rig.journal.read(query).await.unwrap();
    assert_eq!(due.len(), 2, "{due:?}");
    for one in &due {
        let params = kernel::fields(json!({ "act": one.data["act"] }));
        let applied = engine.apply(Apply { params, ..Apply::new(plan.named(), rig.ada.clone()) }).await;
        let run = engine.wait_run(&applied.unwrap().run.unwrap()).await.unwrap();
        // One left out is no failure of it: the others are told.
        assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    }
    engine.halt();
    let all = ["Rung: Sheds", &format!("Rung: {WORD}"), "Told: Sheds", &format!("Told: {WORD}")];
    assert_eq!(told(&rig, &rig.ada).await, all);
    assert_eq!(told(&rig, &rig.grace).await, ["Rung: Sheds", "Told: Sheds"]);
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
