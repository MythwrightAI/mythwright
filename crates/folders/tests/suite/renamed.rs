//! A project's id changed, as the factory's small durable state (`kv`) is
//! carried with it (card 1864): each kind that says the project, in its key
//! or in what is kept, says the new id; what is another project's, or is
//! kept by the name of something else, is as it was. The rest of a change of
//! id is played through the daemon (the API suite's `reidentified.rs`).

use std::sync::Arc;

use folders::renamed::{Stop, carry};
use journal::copy::Connection;
use journal::{Db, Journal};
use kernel::ManualClock;
use serde_json::{Value, json};

use crate::{Scratch, scratch};

/// One thing kept: its namespace, its key and what is kept.
type Kept = (&'static str, String, Value);

/// A factory's data folder with `shop` and `shop2`, `kept` in its small durable state, and `shop` asked to be `argofab`.
async fn factory(label: &str, kept: &[Kept]) -> Scratch {
    let data = scratch(label);
    let db = Db::open_unwaited(&data.0.join(folders::DATABASE_FILE)).unwrap();
    let journal = Journal::open(db, Arc::new(ManualClock::new()), "here").await.unwrap();
    journal.db().migrate("projects", projects::SCHEMA).await.unwrap();
    for (namespace, key, value) in kept {
        journal.kv_set(namespace, key, value).await.unwrap();
    }
    let note = json!({ "to": "argofab", "by": "user:ada", "at": 1 });
    journal.kv_set(projects::newid::RENAMING, "shop", &note).await.unwrap();
    let folder = data.0.to_string_lossy().to_string();
    let added = journal.db().call(move |connection| {
        for id in ["shop", "shop2"] {
            connection.execute(
                "INSERT INTO projects (id, name, path, brownfield, created) VALUES (?1, ?1, ?2, 0, 1)",
                [id, &format!("{folder}/{id}")],
            )?;
        }
        Ok(())
    });
    added.await.unwrap();
    data
}

/// Everything kept of the kinds of `kept`, in order.
fn kept_in(data: &Scratch, kept: &[Kept]) -> Vec<(String, String, Value)> {
    let connection = Connection::open(data.0.join(folders::DATABASE_FILE)).unwrap();
    let mut read = connection.prepare("SELECT namespace, key, value FROM kv").unwrap();
    let rows = read
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?, row.get::<_, String>(2)?)))
        .unwrap()
        .map(|row| row.unwrap())
        .filter(|(namespace, ..)| kept.iter().any(|(kind, ..)| kind == namespace))
        .map(|(namespace, key, value)| (namespace, key, serde_json::from_str(&value).unwrap()));
    sorted(rows.collect())
}

fn sorted(mut kept: Vec<(String, String, Value)>) -> Vec<(String, String, Value)> {
    kept.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    kept
}

/// That what is kept is `wanted` and nothing else of its kinds: said a thing at a time, all together.
fn holds(data: &Scratch, wanted: Vec<Kept>, when: &str) {
    let found = kept_in(data, &wanted);
    let wanted =
        sorted(wanted.into_iter().map(|(kind, key, value)| (kind.to_string(), key, value)).collect());
    let missed: Vec<_> = wanted.iter().filter(|one| !found.contains(one)).collect();
    let over: Vec<_> = found.iter().filter(|one| !wanted.contains(one)).collect();
    assert!(missed.is_empty() && over.is_empty(), "{when}\nnot there: {missed:#?}\nthere instead: {over:#?}");
}

/// Carries what was asked, stopped at `stop` first where it says so, and then as the next start does.
fn carried(data: &Scratch, stop: Option<Stop>) {
    if let Some(stop) = stop {
        assert!(carry(&data.0, Some(stop)).unwrap_err().message.contains("stopped at"), "{stop:?}");
    }
    assert_eq!(carry(&data.0, None).unwrap(), [("shop".to_string(), "argofab".to_string())]);
    assert!(carry(&data.0, None).unwrap().is_empty(), "nothing is carried twice");
}

/// What `id` runs of its own (as `modules::kept` keeps it): one under a name that ships and one under a name of its
/// own, at versions that begin with `versions`. The first was loaded for it, the other for `yard` before it ran it.
fn blueprints(id: &str, versions: &str) -> Vec<Kept> {
    let own = |name: &str, version: &str| {
        let kept = json!({ "version": version, "project": id, "name": name });
        ("behaviours.own", format!("{id} {name}"), kept)
    };
    let row = |name: &str, version: &str, project: &str, ran: Value| {
        // What a text says stays as it was said, the id in it too: a version is one text, whoever's it is.
        let source = "var meta = { name: \"recipe\", with: { project: \"shop\" } };";
        let meta = json!({ "name": name, "with": { "project": "shop" } });
        let kept = json!({
            "name": name, "version": version, "kind": "script", "source": source, "meta": meta, "by": "user:ada",
            "at": 1, "nth": 1, "project": project, "ran": ran, "words": {},
        });
        ("behaviours", format!("{name}@{version}"), kept)
    };
    let (round, recipe) = (format!("{versions}-round"), format!("{versions}-soup"));
    vec![
        own("std/lane-round", &round),
        own("recipe", &recipe),
        row("std/lane-round", &round, id, json!([])),
        row("recipe", &recipe, "yard", json!(["@factory", id])),
    ]
}

#[tokio::test]
async fn a_project_given_another_id_keeps_its_own_blueprints_wherever_the_change_was_stopped() {
    let factorys: Kept = ("behaviours.current", "recipe".to_string(), json!({ "version": "a-soup" }));
    for stop in [None, Some(Stop::Journal), Some(Stop::Files)] {
        let mut kept = blueprints("shop", "a");
        kept.extend(blueprints("shop2", "b"));
        kept.push(factorys.clone());
        let data = factory("blueprints", &kept).await;
        carried(&data, stop);
        let mut wanted = blueprints("argofab", "a");
        wanted.extend(blueprints("shop2", "b"));
        wanted.push(factorys.clone());
        holds(&data, wanted, &format!("stopped at {stop:?}"));
    }
}

/// Every kind kept by a project, or that says one in what is kept, as kept of the project `id`; `other` tells apart
/// the keys that say no project.
fn by_project(id: &str, other: &str) -> Vec<Kept> {
    let found = format!("own:{id}/recipe/laksa");
    let place = json!({
        "name": "helper", "project": id, "channel": null, "card": "shop-1", "root": true, "revision": 1,
        "created": 1, "scopes": ["channels:read"],
    });
    // What was put in keeps its words, the id among them.
    let put = json!({ "reference": found, "project": id, "kind": "recipe", "title": "shop", "link": { "id": "laksa" } });
    let tree = json!({ "nth": 2, "next": 2, "items": [
        { "thing": format!("project:{id}") },
        { "folder": "w1", "name": "shop", "items": [
            { "thing": format!("link:table:{id}/notes") },
            { "thing": format!("link:project:{id}") },
            { "thing": "page:shop" },
        ] },
    ] });
    vec![
        // By the id itself, by the id and a `/`, and by the id and a line break.
        ("outline", id.into(), json!({ "nth": 1, "next": 1, "items": [{ "thing": "table:notes" }] })),
        ("settings", format!("{id}/team"), json!({ "version": 1, "body": "shop" })),
        ("project.environments", format!("{id}\nproduction"), json!({ "vars": {} })),
        // By a key that says it otherwise.
        ("branches", format!("@noted/{id}"), json!({ "main": "abc" })),
        ("search.own", found, put),
        // In what is kept. Its cards keep their ids.
        ("agent.local.place", other.into(), place),
        ("agent.plans", other.into(), json!({ "slot": "helper", "project": id, "card": "shop-1" })),
        ("comments.owed", other.into(), json!({ "project": id, "record": "shop-1", "seq": 3 })),
        ("compared", other.into(), json!({ "name": other, "project": id, "ways": [] })),
        ("callers", other.into(), json!({ "topic": format!("{id}.build"), "secret": "shop" })),
        ("gateway.devices", other.into(), json!({ "scopes": ["runs:read", format!("emit:{id}.build")] })),
        ("workspace.tree", other.into(), tree),
    ]
}

#[tokio::test]
async fn everything_kept_by_a_project_is_its_own_under_its_new_id_and_none_of_another_projects_is_touched() {
    let parts = |application: &str| -> Kept {
        let state = json!({ "space": "shop", "application": application, "internal": "shop2" });
        ("parts", "state".into(), state)
    };
    let mut kept = by_project("shop", "one");
    kept.extend(by_project("shop2", "two"));
    kept.push(parts("shop"));
    let data = factory("kinds", &kept).await;
    carried(&data, None);
    let mut wanted = by_project("argofab", "one");
    wanted.extend(by_project("shop2", "two"));
    wanted.push(parts("argofab"));
    holds(&data, wanted, "carried");
}

#[tokio::test]
async fn what_is_kept_by_the_name_of_something_else_is_left_where_a_project_of_that_name_is_given_another_id()
{
    // Each is called `shop` too, and is no project: a blueprint of the factory's, an agent, a comparison and the rest.
    let kept: Vec<Kept> = vec![
        ("behaviours.current", "shop".into(), json!({ "version": "one" })),
        ("agent.session", "shop/general".into(), json!({ "session": "s" })),
        ("agent.model", "shop".into(), json!("large")),
        ("agent.local.names", "shop".into(), json!("digest")),
        ("agent.connected", "shop".into(), json!({ "since": 1 })),
        ("agent.worked", "shop".into(), json!({ "since": 1 })),
        ("identity.members.held", "shop".into(), json!({ "by": "user:ada" })),
        ("callers", "shop".into(), json!({ "topic": "paid", "secret": "s" })),
        ("compared", "shop".into(), json!({ "name": "shop", "project": null })),
        ("compared.went", "shop\nyard-1".into(), json!({ "way": "a" })),
        ("compared.once", "shop\nyard-1\ncame\n1".into(), json!(1)),
        ("gateway.devices", "shop".into(), json!({ "key": "k", "scopes": [], "joined": 1 })),
        ("project.setups", "shop".into(), json!({ "rows": [] })),
        ("types", "shop".into(), json!({ "name": "shop" })),
        ("names", "shop".into(), json!({ "by": "user:ada" })),
    ];
    let data = factory("others", &kept).await;
    carried(&data, None);
    holds(&data, kept, "carried");
}
