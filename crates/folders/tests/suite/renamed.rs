//! A project's id changed, as the factory's small durable state (`kv`) is
//! carried with it (card 1864): each kind that says the project, in its key
//! or in what is kept, says the new id; what is another project's, or is
//! kept by the name of something else, is as it was, whatever the project is
//! called. Which kinds there are is `kinds.rs`'s; the rest of a change of id
//! is played through the daemon (the API suite's `reidentified.rs`).

use std::path::Path;
use std::sync::Arc;

use folders::renamed::{Stop, carry};
use journal::copy::Connection;
use journal::{Db, Journal};
use kernel::ManualClock;
use serde_json::{Value, json};

use crate::{Scratch, scratch};

/// One thing kept: its namespace, its key and what is kept.
type Kept = (&'static str, String, Value);

/// A factory's data folder with the project `id` and another whose id begins with it, `kept` in its small durable
/// state, and `id` asked to be `argofab`.
async fn factory(label: &str, id: &str, kept: &[Kept]) -> Scratch {
    let data = scratch(label);
    let db = Db::open_unwaited(&data.0.join(folders::DATABASE_FILE)).unwrap();
    let journal = Journal::open(db, Arc::new(ManualClock::new()), "here").await.unwrap();
    journal.db().migrate("projects", projects::SCHEMA).await.unwrap();
    for (namespace, key, value) in kept {
        journal.kv_set(namespace, key, value).await.unwrap();
    }
    let note = json!({ "to": "argofab", "by": "user:ada", "at": 1 });
    journal.kv_set(projects::newid::RENAMING, id, &note).await.unwrap();
    let folder = data.0.to_string_lossy().to_string();
    let ids = [id.to_string(), format!("{id}2")];
    let added = journal.db().call(move |connection| {
        for id in ids {
            connection.execute(
                "INSERT INTO projects (id, name, path, brownfield, created) VALUES (?1, ?1, ?2, 0, 1)",
                [&id, &format!("{folder}/{id}")],
            )?;
        }
        Ok(())
    });
    added.await.unwrap();
    data
}

/// Everything the database `file` keeps of the kinds of `kept`, in order.
fn kept_in(file: &Path, kept: &[Kept]) -> Vec<(String, String, Value)> {
    let connection = Connection::open(file).unwrap();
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

/// That `file` keeps `wanted` and nothing else of its kinds: said a thing at a time, all together.
fn holds_in(file: &Path, wanted: Vec<Kept>, when: &str) {
    let found = kept_in(file, &wanted);
    let wanted =
        sorted(wanted.into_iter().map(|(kind, key, value)| (kind.to_string(), key, value)).collect());
    let missed: Vec<_> = wanted.iter().filter(|one| !found.contains(one)).collect();
    let over: Vec<_> = found.iter().filter(|one| !wanted.contains(one)).collect();
    assert!(missed.is_empty() && over.is_empty(), "{when}\nnot there: {missed:#?}\nthere instead: {over:#?}");
}

/// The same of the factory's own database.
fn holds(data: &Scratch, wanted: Vec<Kept>, when: &str) {
    holds_in(&data.0.join(folders::DATABASE_FILE), wanted, when);
}

/// Carries what was asked of `id`, stopped at `stop` first where it says so, and then as the next start does.
fn carried(data: &Scratch, id: &str, stop: Option<Stop>) {
    if let Some(stop) = stop {
        assert!(carry(&data.0, Some(stop)).unwrap_err().message.contains("stopped at"), "{stop:?}");
    }
    assert_eq!(carry(&data.0, None).unwrap(), [(id.to_string(), "argofab".to_string())]);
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
        // The file the first was saved as, which is passed over while it says what it said.
        ("behaviours.files", format!("{id} own/blueprints/std/lane-round.js"), json!({ "version": round })),
    ]
}

#[tokio::test]
async fn a_project_given_another_id_keeps_its_own_blueprints_wherever_the_change_was_stopped() {
    let factorys: Kept = ("behaviours.current", "recipe".to_string(), json!({ "version": "a-soup" }));
    for stop in [None, Some(Stop::Journal), Some(Stop::Files)] {
        let mut kept = blueprints("shop", "a");
        kept.extend(blueprints("shop2", "b"));
        kept.push(factorys.clone());
        let data = factory("blueprints", "shop", &kept).await;
        carried(&data, "shop", stop);
        let mut wanted = blueprints("argofab", "a");
        wanted.extend(blueprints("shop2", "b"));
        wanted.push(factorys.clone());
        holds(&data, wanted, &format!("stopped at {stop:?}"));
    }
}

/// Every kind a project is the key of, as kept of the project `id`: which each is, is held by `kinds.rs` to have a
/// line here.
pub fn by_key(id: &str) -> Vec<Kept> {
    let said = || json!({ "said": "shop" });
    let found = format!("own:{id}/recipe/laksa");
    // What was put in keeps its words, the id among them.
    let put = json!({ "reference": found, "project": id, "kind": "recipe", "title": "shop", "link": { "id": "laksa" } });
    vec![
        // By the id alone.
        ("agent.local.team", id.into(), said()),
        ("blueprints.folder", id.into(), said()),
        ("board.columns", id.into(), json!(["backlog", "shop"])),
        ("board.kinds.described", id.into(), json!("done")),
        ("branches", id.into(), json!({ "main": "abc" })),
        ("features.carried", id.into(), json!({ "told": true })),
        ("otlp.setting", id.into(), said()),
        ("outline", id.into(), json!({ "nth": 1, "next": 1, "items": [{ "thing": "table:notes" }] })),
        ("pages.parts", id.into(), json!({ "table:notes": "t1" })),
        ("project.drawn", id.into(), json!({ "group": "shop" })),
        ("project.making", id.into(), said()),
        ("project.moved.owed", id.into(), said()),
        ("project.moving", id.into(), said()),
        ("project.renamed.owed", id.into(), said()),
        ("project.setup.owed", id.into(), said()),
        ("services.held", id.into(), json!(["shop"])),
        ("visuals.written", id.into(), said()),
        // By the id and a `/`.
        ("agent.local.audit", format!("{id}/3"), said()),
        ("collection.grown.left", format!("{id}/notes/area"), said()),
        ("collection.grown.owed", format!("{id}/notes"), said()),
        ("collection.grown.refused", format!("{id}/notes"), said()),
        ("features.carried", format!("{id}/checkout"), json!({ "card": "shop-1" })),
        ("otlp.redacted", format!("{id}/logs"), said()),
        ("project.texts.retired", format!("{id}/std/fleet"), json!({ "said": true })),
        ("project.fleets.left", format!("{id}/proc_1"), json!({ "why": "cbf29ce484222325" })),
        ("records.renamed", format!("{id}/notes/area"), json!("area-2")),
        ("records.retired", format!("{id}/notes"), json!(7)),
        ("rows.defaults", format!("{id}/notes"), said()),
        ("runs.deleted.told", format!("{id}/2026-12-29"), json!({ "runs": 4 })),
        ("settings", format!("{id}/team"), json!({ "version": 1, "body": "shop" })),
        ("watcher", format!("{id}/guarded"), json!(7)),
        // By the id and a line break.
        ("fits", format!("{id}\nfleet"), said()),
        ("forked", format!("{id}\nfleet"), said()),
        ("project.environments", format!("{id}\nproduction"), json!({ "vars": {} })),
        ("project.environments.members", format!("{id}\n"), json!(["user:ada"])),
        // By the id and a space, and after a word of the kind's own.
        (
            "behaviours.files",
            format!("{id} own/blueprints/deploy.js"),
            json!({ "hash": "h", "version": "1" }),
        ),
        (
            "behaviours.own",
            format!("{id} deploy"),
            json!({ "version": "1", "project": id, "name": "deploy" }),
        ),
        ("branches", format!("@noted/{id}"), json!({ "main": "abc" })),
        ("search.own", found, put),
    ]
}

/// Every kind that says a project in what is kept and not in its key, as kept of the project `id` under `other`.
fn by_value(id: &str, other: &str) -> Vec<Kept> {
    let place = json!({
        "name": "helper", "project": id, "channel": null, "card": "shop-1", "root": true, "revision": 1,
        "created": 1, "scopes": ["channels:read"],
    });
    let tree = json!({ "nth": 2, "next": 2, "items": [
        { "thing": format!("project:{id}") },
        { "folder": "w1", "name": "shop", "items": [
            { "thing": format!("link:table:{id}/notes") },
            { "thing": format!("link:project:{id}") },
            { "thing": "page:shop" },
        ] },
    ] });
    vec![
        // Its cards keep their ids.
        ("agent.local.place", other.into(), place),
        ("agent.plans", other.into(), json!({ "slot": "helper", "project": id, "card": "shop-1" })),
        ("comments.owed", other.into(), json!({ "project": id, "record": "shop-1", "seq": 3 })),
        ("compared", other.into(), json!({ "name": other, "project": id, "ways": [] })),
        // Its topic, and the project it was given to; the secret is called as it is.
        (
            "callers",
            other.into(),
            json!({ "topic": format!("{id}.build"), "secret": "shop", "project": id, "project_made": 7 }),
        ),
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
    let of = |id: &str, other: &str| [by_key(id), by_value(id, other)].concat();
    let mut kept = [of("shop", "one"), of("shop2", "two")].concat();
    kept.push(parts("shop"));
    let data = factory("kinds", "shop", &kept).await;
    carried(&data, "shop", None);
    let mut wanted = [of("argofab", "one"), of("shop2", "two")].concat();
    wanted.push(parts("argofab"));
    holds(&data, wanted, "carried");
}

/// Carries a factory that keeps `kept`, none of it the project `id`'s, as `id` is given another id: whether all of it
/// is as it was.
async fn untouched(id: &str, kept: Vec<Kept>) {
    let data = factory("others", id, &kept).await;
    carried(&data, id, None);
    holds(&data, kept, &format!("with a project called `{id}`"));
}

#[tokio::test]
async fn what_is_kept_by_the_name_of_something_else_is_left_where_a_project_of_that_name_is_given_another_id()
{
    // Each is called `shop` too, and is no project: a blueprint of the factory's, an agent, a comparison and the rest.
    untouched(
        "shop",
        vec![
            ("behaviours.current", "shop".into(), json!({ "version": "one" })),
            ("agent.session", "shop/general".into(), json!({ "session": "s" })),
            ("agent.model", "shop".into(), json!("large")),
            ("agent.local.names", "shop".into(), json!("digest")),
            ("agent.connected", "shop".into(), json!({ "since": 1 })),
            ("agent.worked", "shop".into(), json!({ "since": 1 })),
            ("identity.members.held", "shop".into(), json!({ "by": "user:ada" })),
            ("callers", "shop".into(), json!({ "topic": "paid", "secret": "s", "project": "yard" })),
            ("compared", "shop".into(), json!({ "name": "shop", "project": null })),
            ("compared.went", "shop\nyard-1".into(), json!({ "way": "a" })),
            ("compared.once", "shop\nyard-1\ncame\n1".into(), json!(1)),
            ("gateway.devices", "shop".into(), json!({ "key": "k", "scopes": [], "joined": 1 })),
            ("project.setups", "shop".into(), json!({ "rows": [] })),
            ("types", "shop".into(), json!({ "name": "shop" })),
            ("names", "shop".into(), json!({ "by": "user:ada" })),
        ],
    )
    .await;
}

#[tokio::test]
async fn the_blueprints_that_ship_under_std_stay_where_a_project_called_std_is_given_another_id() {
    let version =
        json!({ "name": "std/lane-round", "version": "2", "source": "", "project": "yard", "ran": [] });
    untouched(
        "std",
        vec![
            ("behaviours", "std/lane-round@2".into(), version),
            ("behaviours.brought", "std/told@3".into(), json!({ "name": "std/told", "version": "3" })),
            ("behaviours.current", "std/lane-round".into(), json!({ "version": "2" })),
        ],
    )
    .await;
}

#[tokio::test]
async fn the_factorys_own_parts_stay_where_a_project_called_state_is_given_another_id() {
    let state = json!({ "workspace": "given", "space": "home", "application": "app", "internal": "inside" });
    untouched("state", vec![("parts", "state".into(), state)]).await;
}

#[tokio::test]
async fn the_places_read_from_stay_where_a_project_called_cursor_is_given_another_id() {
    let at = || json!({ "factory": 41 });
    untouched(
        "cursor",
        vec![
            ("search", "cursor".into(), at()),
            ("agents", "cursor".into(), at()),
            ("agent-requests", "cursor".into(), at()),
            ("compared.counted", "cursor".into(), at()),
        ],
    )
    .await;
}

#[tokio::test]
async fn a_setting_of_the_factorys_stays_where_a_project_called_as_it_is_given_another_id() {
    for (id, kept) in [
        (
            "factory",
            vec![("trash.kept", "factory".into(), json!(30)), ("logs.kept", "factory".into(), json!({}))],
        ),
        ("limits", vec![("talk", "limits".into(), json!({ "shown": 9 }))]),
        (
            "settings",
            vec![("search", "settings".into(), json!({})), ("storage", "settings".into(), json!({}))],
        ),
        ("started", vec![("agents", "started/say/c1".into(), json!({ "at": 1 }))]),
        ("named", vec![("comments.owed", "named/3/1".into(), json!({ "project": "yard", "seq": 3 }))]),
        ("removed", vec![("comments.owed", "removed/3".into(), json!({ "project": "yard", "seq": 3 }))]),
    ] {
        untouched(id, kept).await;
    }
}

#[tokio::test]
async fn a_workspaces_tree_stays_the_workspaces_where_a_project_of_its_id_is_given_another() {
    // Both are slugs of a name, so a workspace called Shop with a project called Shop have one id.
    let tree = |id: &str| -> Kept {
        let items = json!([{ "thing": format!("project:{id}") }, { "thing": "channel:shop" }]);
        ("workspace.tree", "shop".into(), json!({ "nth": 1, "next": 1, "items": items }))
    };
    let data = factory("workspace", "shop", &[tree("shop")]).await;
    carried(&data, "shop", None);
    holds(
        &data,
        vec![tree("argofab")],
        "the tree is the workspace's still, and names the project by its new id",
    );
}

#[tokio::test]
async fn a_blueprint_whose_name_begins_with_the_project_keeps_its_name_as_the_project_is_given_another_id() {
    let of = |id: &str| -> Vec<Kept> {
        let row = json!({ "name": "shop/deploy", "version": "1", "source": "", "project": id, "ran": [id] });
        let own = json!({ "version": "1", "project": id, "name": "shop/deploy" });
        vec![
            ("behaviours", "shop/deploy@1".into(), row),
            ("behaviours.brought", "shop/deploy@0".into(), json!({ "name": "shop/deploy", "version": "0" })),
            ("behaviours.own", format!("{id} shop/deploy"), own),
            ("behaviours.files", format!("{id} own/blueprints/shop/deploy.js"), json!({ "version": "1" })),
        ]
    };
    let data = factory("deploy", "shop", &of("shop")).await;
    carried(&data, "shop", None);
    holds(&data, of("argofab"), "carried");
}

#[tokio::test]
async fn what_a_projects_own_journal_keeps_is_carried_there_and_what_its_conductor_keeps_is_left() {
    // The conductor keeps what is so of its project under a word (`held`), which a project may be called.
    let of = |id: &str| -> Vec<Kept> {
        vec![
            ("project", "held".into(), json!({ "by": "user:ada", "since": 1 })),
            ("rows.defaults", format!("{id}/notes"), json!({ "had": ["one"] })),
            ("project.environments", format!("{id}\nproduction"), json!({ "vars": {} })),
        ]
    };
    let data = factory("own-journal", "held", &[]).await;
    std::fs::create_dir_all(data.0.join("journals")).unwrap();
    let file = data.0.join("journals/held.db");
    let own = journal::moved::made(&file, "held", Arc::new(ManualClock::new())).await.unwrap();
    for (namespace, key, value) in of("held") {
        own.kv_set(namespace, &key, &value).await.unwrap();
    }
    let factory = Connection::open(data.0.join(folders::DATABASE_FILE)).unwrap();
    let listed = "INSERT INTO journals (name, project, file, made) VALUES ('held', 'held', 'held.db', 1)";
    factory.execute(listed, []).unwrap();
    drop(factory);
    carried(&data, "held", Some(Stop::Journal));
    holds_in(&file, of("argofab"), "carried");
}
