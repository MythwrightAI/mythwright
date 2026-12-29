//! What the histories of the factory's own two tables say to somebody who opens only some of the places their rows are
//! held to (card 1850; decision 0012, D5): a table's activity, its Analytics and everything's history leave out what
//! happened to a row they do not open, and that they were shown one is kept nowhere. Grace opens `yard` and the
//! workspace `ours`, and neither `shop` nor `theirs`.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

use analytics::Analytics;
use journal::{Db, EventQuery, Journal};
use kernel::place::{AGENT_REQUESTS, FACTORY};
use kernel::topics::TOPICS;
use kernel::{ManualClock, Opens, Principal, PrincipalKind};
use serde_json::{Value, json};
use studio::Studio;
use studio::collections::Spec;

use crate::{Said, write};

/// What only a row Grace does not open says.
const WORD: &str = "Zanzibar";

/// A factory of its own, whose folder goes with it.
struct Rig {
    studio: Studio,
    journal: Journal,
    analytics: Analytics,
    dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.studio.halt();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn who(name: &str, opens: Opens) -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: name.to_lowercase(),
        name: name.into(),
        scopes: vec!["*".into()],
        key: None,
        held_back: Vec::new(),
        opens,
    }
}

fn ada() -> Principal {
    who("Ada", Opens::Every)
}

fn grace() -> Principal {
    let set = |of: &str| BTreeSet::from([of.to_string()]);
    who("Grace", Opens::Only { projects: set("yard"), workspaces: set("ours") })
}

/// The rows Grace opens and those she does not, each table's, by their ids.
#[derive(Default)]
struct Rows {
    hers: Vec<String>,
    hidden: Vec<String>,
}

impl Rig {
    async fn new() -> Rig {
        // Some days in, so that thirty days back is a time.
        let clock = ManualClock::new();
        let journal = Journal::memory(Arc::new(clock)).await.unwrap();
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("analytics-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&dir).unwrap();
        let studio =
            Studio::open(journal.clone(), Db::memory().unwrap(), dir.join("projects"), dir.join("attached"))
                .await
                .unwrap();
        for project in ["Shop", "Yard"] {
            studio.projects.create(project, None, &ada()).await.unwrap();
        }
        Rig { analytics: Analytics::new(journal.clone(), studio.clone()), studio, journal, dir }
    }

    /// The table `name` of the factory's, with a row at each place, each made by Ada, changed by who is of its place
    /// (`user:hers`, `user:theirs`) and looked at by them.
    async fn rows(&self, name: &str) -> Rows {
        let text = json!({ "type": "text" });
        let fields = json!({ "title": text, "project": text, "workspace": text, "agent_project": text });
        let spec = Spec::read(&fields, &Value::Null, None).unwrap();
        let table = self.studio.collections.ensure(FACTORY, name, spec, None, &ada()).await.unwrap();
        let asks = name == AGENT_REQUESTS;
        let mut rows = Rows::default();
        for (at, (place, opened)) in [
            (json!({ "project": "yard", "agent_project": "yard" }), true),
            (json!({ "project": "shop", "agent_project": "shop" }), false),
            (json!({ "workspace": "ours" }), true),
            (json!({ "workspace": "theirs", "agent_project": "yard" }), false),
            // An ask is held to the agent's project too, and a page has no such thing.
            (json!({ "project": "yard", "agent_project": "shop" }), !asks),
            (json!({ "project": "shop", "agent_project": "yard" }), false),
        ]
        .into_iter()
        .enumerate()
        {
            let mut said = place.as_object().unwrap().clone();
            said.insert("title".into(), json!(if opened { "Sheds" } else { WORD }));
            let id = self.studio.collections.add(&table, said, 1.0, &ada()).await.unwrap().id;
            let actor = if opened { "user:hers" } else { "user:theirs" };
            let now = self.journal.now_ms();
            let (record, seq) = (id.clone(), 1_000 + 10 * at as i64);
            let kept = self.studio.collections.journal_of(FACTORY).db().call(move |connection| {
                for (n, topic) in ["record.asked", "record.updated"].into_iter().enumerate() {
                    let seq = seq + n as i64;
                    write(connection, &Said { record: &record, seq, ts: now, topic, actor, data: json!({}) });
                }
                Ok(())
            });
            kept.await.unwrap();
            self.analytics.viewed(&who(&actor[5..], Opens::Every), FACTORY, name, Some(&id)).await;
            if opened { rows.hers.push(id) } else { rows.hidden.push(id) }
        }
        rows
    }

    async fn activity(&self, name: &str, record: Option<&str>, by: &Principal) -> Value {
        let asked = record.map(|id| ("record".to_string(), id.to_string())).into_iter().collect();
        self.analytics.activity(FACTORY, name, &asked, by).await.unwrap()
    }
}

/// The records whose lines an answer holds, each once.
fn of(answer: &Value) -> BTreeSet<String> {
    let lines = answer["lines"].as_array().unwrap();
    lines.iter().map(|line| line["record"].as_str().unwrap().to_string()).collect()
}

fn set(ids: &[String]) -> BTreeSet<String> {
    ids.iter().cloned().collect()
}

#[tokio::test]
async fn a_tables_activity_is_what_happened_to_the_rows_whose_place_somebody_opens() {
    let rig = Rig::new().await;
    for name in [AGENT_REQUESTS, TOPICS] {
        let rows = rig.rows(name).await;
        let hers = rig.activity(name, None, &grace()).await;
        assert_eq!(of(&hers), set(&rows.hers), "{name}");
        assert!(!hers.to_string().contains(WORD) && !hers.to_string().contains("user:theirs"), "{hers}");
        // Held to one she does not open, it is as held to one nobody has.
        let nobodys = rig.activity(name, Some(&format!("@-{name}-999")), &grace()).await;
        for id in &rows.hidden {
            assert_eq!(rig.activity(name, Some(id), &grace()).await, nobodys, "{id}");
        }
        for id in &rows.hers {
            assert_eq!(of(&rig.activity(name, Some(id), &grace()).await), set(std::slice::from_ref(id)));
        }
        let all = of(&rig.activity(name, None, &ada()).await);
        assert_eq!(all, set(&[rows.hers, rows.hidden].concat()), "{name}: the owner reads every one");
    }
}

#[tokio::test]
async fn a_windows_place_goes_on_past_what_is_left_out() {
    let rig = Rig::new().await;
    let rows = rig.rows(AGENT_REQUESTS).await;
    let mut asked = HashMap::from([("limit".to_string(), "1".to_string())]);
    let mut read = Vec::new();
    loop {
        let window = rig.analytics.activity(FACTORY, AGENT_REQUESTS, &asked, &grace()).await.unwrap();
        read.extend(window["lines"].as_array().unwrap().clone());
        let Some(next) = window["next"].as_str() else { break };
        asked.insert("before".into(), next.into());
    }
    assert_eq!(of(&json!({ "lines": read })), set(&rows.hers));
}

#[tokio::test]
async fn who_did_what_and_who_looked_are_counted_of_the_rows_whose_place_somebody_opens() {
    let rig = Rig::new().await;
    for name in [AGENT_REQUESTS, TOPICS] {
        let rows = rig.rows(name).await;
        // The table itself is anybody's to have looked at.
        rig.analytics.viewed(&who("Zed", Opens::Every), FACTORY, name, None).await;
        let summed = async |by: &Principal| {
            let asked = HashMap::from([("since".to_string(), "0".to_string())]);
            let summed = rig.analytics.summary(FACTORY, name, &asked, by).await.unwrap();
            let actors = |of: &Value, name: &str| -> BTreeSet<String> {
                of.as_array().unwrap().iter().map(|one| one[name].as_str().unwrap().to_string()).collect()
            };
            let (viewers, days) = (&summed["views"]["viewers"], &summed["views"]["days"]);
            let views: i64 = days.as_array().unwrap().iter().map(|day| day["views"].as_i64().unwrap()).sum();
            (actors(&summed["counts"], "actor"), actors(viewers, "viewer"), views as usize)
        };
        let (did, looked, views) = summed(&grace()).await;
        assert!(did.contains("user:hers") && !did.contains("user:theirs"), "{name}: {did:?}");
        assert_eq!(looked, set(&["user:hers".into(), "user:zed".into()]), "{name}");
        assert_eq!(views, rows.hers.len() + 1, "{name}");
        let (did, looked, views) = summed(&ada()).await;
        assert!(did.contains("user:hers") && did.contains("user:theirs"), "{name}: {did:?}");
        assert_eq!((looked.len(), views), (3, rows.hers.len() + rows.hidden.len() + 1), "{name}");
    }
}

#[tokio::test]
async fn everythings_history_leaves_out_the_asks_of_agents_whose_place_somebody_does_not_open() {
    let rig = Rig::new().await;
    let (pages, asks) = (rig.rows(TOPICS).await, rig.rows(AGENT_REQUESTS).await);
    let read = async |asked: &[(&str, &str)], by: &Principal| {
        let asked = asked.iter().map(|(name, said)| (name.to_string(), said.to_string())).collect();
        rig.analytics.history(&asked, &[], by).await.unwrap()
    };
    for asked in [&[][..], &[("by", "user:hers")], &[("by", "user:theirs")], &[("q", "record")]] {
        let window = read(asked, &grace()).await;
        let hers = set(&[pages.hers.clone(), asks.hers.clone()].concat());
        assert!(of(&window).is_subset(&hers), "{asked:?}: {window}");
        assert!(!window.to_string().contains(WORD), "{asked:?}: {window}");
        // Held to whom only what she does not open is credited, there is nothing of the two tables at all.
        assert_eq!(of(&window), if asked == [("by", "user:theirs")] { set(&[]) } else { hers }, "{asked:?}");
    }
    let all = [pages.hers, pages.hidden, asks.hers, asks.hidden].concat();
    assert_eq!(of(&read(&[], &ada()).await), set(&all), "the owner reads every one");
}

#[tokio::test]
async fn that_somebody_was_shown_a_row_they_do_not_open_is_kept_nowhere_and_they_are_told_no_such_thing() {
    let rig = Rig::new().await;
    for name in [AGENT_REQUESTS, TOPICS] {
        let rows = rig.rows(name).await;
        let kept = async || {
            let query =
                EventQuery { topics: analytics::events::VIEWED.into(), limit: 1_000, ..Default::default() };
            let said = rig.journal.read(query).await.unwrap();
            let hers = said.iter().filter(|event| event.data["viewer"] == "user:grace");
            hers.filter(|event| event.data["collection"] == name)
                .map(|event| event.data["record"].as_str().unwrap_or_default().to_string())
                .collect::<Vec<_>>()
        };
        let nobodys = format!("@-{name}-999");
        for id in rows.hidden.iter().chain([&nobodys]) {
            let answered = rig.analytics.shown(&grace(), FACTORY, name, Some(id)).await;
            assert_eq!(answered, Ok(()), "{id}");
        }
        assert_eq!(kept().await, Vec::<String>::new(), "{name}");
        for id in &rows.hers {
            rig.analytics.shown(&grace(), FACTORY, name, Some(id)).await.unwrap();
        }
        rig.analytics.shown(&grace(), FACTORY, name, None).await.unwrap();
        let mut hers = rows.hers.clone();
        hers.push(String::new());
        assert_eq!(kept().await, hers, "{name}");
    }
}
