//! A process opens what its applier opens at each step (decision 0012, PM8): applied by a member given `a`, it writes in
//! `a` while she opens it; taken off `a`, its next step acts there as somebody who does not, and whoever manages the
//! factory is told so once.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const POKER: &str = r#"
blueprint: poker
on:
  heard:
    event: test.poke
    steps:
      add: { do: record.add, with: { project: a, collection: pokes, fields: { title: "${event.data.title}" } } }
steps:
  made:
    do: collection.ensure
    with: { name: pokes, by_hand: false, fields: { title: { type: text, required: true } } }
"#;

async fn titles(rig: &Rig) -> Vec<String> {
    let read = rig.read("/api/collections/a/pokes/records").await;
    read["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["data"]["title"].as_str().unwrap_or_default().to_string())
        .collect::<Vec<_>>()
}

#[tokio::test]
async fn a_process_whose_applier_is_taken_off_its_project_acts_there_as_one_who_does_not_and_admins_are_told()
{
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let (status, applied) = rig
        .call(
            Method::POST,
            "/api/apply",
            Some(&grace),
            Some(json!({ "source": POKER, "project": "a", "wait": true })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let poke = |title: &str| {
        let journal = rig.node().app.journal.clone();
        let title = title.to_string();
        async move {
            journal.emit("test.poke", kernel::Source::default(), json!({ "title": title })).await.unwrap()
        }
    };
    let mut written = rig.follow("record.created");
    poke("one").await;
    crate::soon("the first poke written", async {
        while !titles(&rig).await.contains(&"one".to_string()) {
            written.next().await.unwrap();
        }
    })
    .await;

    // The owner turns the notice of it on, as every notice of the work is off until chosen (card 760).
    let (status, said) = rig
        .call(
            Method::PUT,
            "/api/inbox/chosen/process.unopened",
            Some(&rig.token),
            Some(json!({ "told": true })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let (_, me) = rig.call(Method::GET, "/api/me", Some(&grace), None).await;
    let me = me["actor"].as_str().unwrap().to_string();
    let (status, _) =
        rig.call(Method::DELETE, &format!("/api/projects/a/members/{me}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    poke("two").await;
    let told: Value = rig.event("instance.unopened", |event| event.data["project"] == "a").await.data.clone();
    assert_eq!(told["applier"], me.as_str(), "{told}");
    rig.event("step.failed", |_| true).await;
    assert_eq!(titles(&rig).await, ["one"], "nothing written as somebody who no longer opens `a`");
    // In the owner's inbox, and in nobody's who does not manage the factory.
    let bell = crate::soon("the notice in the owner's inbox", async {
        loop {
            let found = rig.read("/api/inbox").await;
            if found.to_string().contains("acts there no more") {
                return found;
            }
            rig.follow("inbox.added").next().await.ok();
        }
    })
    .await;
    assert!(bell.to_string().contains(&me), "{bell}");
    let (_, hers) = rig.call(Method::GET, "/api/inbox", Some(&grace), None).await;
    assert!(!hers.to_string().contains("acts there no more"), "{hers}");
    // Said once, however often it steps.
    poke("three").await;
    rig.event("step.failed", |event| event.seq > 0).await;
    assert_eq!(rig.count_of("instance.unopened").await, 1);
}

/// Each writes in `b`, which its applier opens throughout, the `title` it was handed: a process in `a`, one in `b` that
/// hears the whole factory, a step in `b` that waits, and one that looks up an answer said before it waited.
const NEAR: &str = r#"
blueprint: near
on:
  heard:
    event: project.arranged
    steps:
      add: { do: record.add, with: { project: b, collection: heard, fields: { title: "near ${event.data.title}" } } }
"#;
const FAR: &str = r#"
blueprint: far
on:
  heard:
    event: project.arranged
    scope: fleet
    steps:
      add: { do: record.add, with: { project: b, collection: heard, fields: { title: "far ${event.data.title}" } } }
steps:
  made: { do: collection.ensure, with: { name: heard, fields: { title: { type: text, required: true } } } }
"#;
const WAITED: &str = r#"
blueprint: waited
steps:
  hold: { do: wait, with: { event: project.arranged, scope: fleet } }
  add: { do: record.add, with: { project: b, collection: heard, fields: { title: "waited ${steps.hold.out.event.data.title}" } } }
"#;
const LOOKED: &str = r#"
blueprint: looked
steps:
  begin: { do: operation.begin }
  ask: { do: emit, with: { topic: test.asked, project: b, operation: "${steps.begin.out.operation}" } }
  hold: { do: wait, with: { event: test.go } }
  answer: { do: wait, with: { event: project.drawn, replies_to: "${steps.begin.out.operation}", scope: fleet } }
  add: { do: record.add, with: { project: b, collection: heard, fields: { title: "looked ${steps.answer.out.event.data.title}" } } }
"#;

/// Waits until what was written in `b` is `wanted`, in whatever order.
async fn written_in_b(rig: &Rig, wanted: &[&str]) {
    let mut written = rig.follow("record.created");
    let what = format!("{wanted:?} written in `b`");
    crate::soon(&what, async {
        loop {
            let read = rig.read("/api/collections/b/heard/records").await;
            let rows = read["records"].as_array().unwrap().iter();
            let titles: Vec<String> =
                rows.map(|one| one["data"]["title"].as_str().unwrap_or_default().to_string()).collect();
            let extra: Vec<&String> = titles.iter().filter(|one| !wanted.contains(&one.as_str())).collect();
            assert!(extra.is_empty(), "{extra:?} was written in `b` beside {wanted:?}");
            if titles.len() == wanted.len() {
                return;
            }
            written.next().await.unwrap();
        }
    })
    .await;
}

#[tokio::test]
async fn what_is_said_in_a_project_its_applier_was_taken_off_is_heard_by_no_process_and_that_is_said_once() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let (_, me) = rig.call(Method::GET, "/api/me", Some(&grace), None).await;
    let me = me["actor"].as_str().unwrap().to_string();
    let member = async |method: Method, project: &str| {
        let path = format!("/api/projects/{project}/members/{me}");
        let (status, said) = rig.call(method, &path, Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
    };
    member(Method::PUT, "b").await;
    let apply = async |source: &str, project: &str, wait: bool| {
        let asked = json!({ "source": source, "project": project, "wait": wait });
        let (status, applied) = rig.call(Method::POST, "/api/apply", Some(&grace), Some(asked)).await;
        assert_eq!(status, StatusCode::OK, "{applied}");
        applied["instance"].as_str().unwrap().to_string()
    };
    // Topics the factory's own journal keeps whatever project they name, so that each hears all of them in the order
    // they are said.
    let say = async |topic: &str, project: &str, title: &str, answers: &Value| {
        let said = json!({
            "project": project, "title": title, "replies_to": answers,
            "nth": 1, "by": "user:ada", "forgot": false, "was": "top", "to": "under",
        });
        rig.node().app.journal.emit_here(topic, kernel::Source::default(), said).await.unwrap();
    };
    let arranged = async |project: &str, title: &str| {
        say("project.arranged", project, title, &Value::Null).await;
    };
    apply(FAR, "b", true).await;
    let near = apply(NEAR, "a", true).await;
    arranged("a", "first").await;
    written_in_b(&rig, &["near first", "far first"]).await;
    let waiting = async |id: &str, topic: &str| {
        rig.event("step.waiting", |event| {
            event.data["event"] == topic && event.source.instance.as_deref() == Some(id)
        })
        .await;
    };
    waiting(&apply(WAITED, "b", false).await, "project.arranged").await;
    let looked = apply(LOOKED, "b", false).await;
    waiting(&looked, "test.go").await;
    let operation = rig.event("test.asked", |_| true).await.data["operation"].clone();

    // Taken off `a`: what is said of it reaches none of them, and what is said of `b` after it reaches those there.
    member(Method::DELETE, "a").await;
    arranged("a", "second").await;
    say("project.drawn", "a", "of a", &operation).await;
    arranged("b", "third").await;
    say("project.drawn", "b", "of b", &operation).await;
    let go = json!({ "project": "b" });
    rig.node().app.journal.emit("test.go", kernel::Source::default(), go).await.unwrap();
    written_in_b(&rig, &["near first", "far first", "far third", "waited third", "looked of b"]).await;
    // The process in `a` began nothing that could fail, and says why it is quiet.
    let told = rig.event("instance.unopened", |_| true).await.data.clone();
    assert_eq!(
        (&told["instance"], &told["project"], &told["applier"]),
        (&json!(near), &json!("a"), &json!(me)),
        "{told}"
    );
    assert_eq!(rig.count_of("step.failed").await, 0);

    // Given it again, they hear it again, and what was said meanwhile stays unheard.
    member(Method::PUT, "a").await;
    arranged("a", "fourth").await;
    let all =
        ["near first", "far first", "far third", "waited third", "looked of b", "near fourth", "far fourth"];
    written_in_b(&rig, &all).await;
    assert_eq!(rig.count_of("instance.unopened").await, 1, "said once, and only of a process's own project");
}

/// The old setup read the maker before the project existed. Reproduces that saved reach while the node is down, for
/// every process of the shop's a person applied, leaving today's memberships intact: the blueprints it was done to.
pub(crate) fn recorded_without_the_shop(files: &[std::path::PathBuf]) -> Vec<(String, kernel::Principal)> {
    let old = serde_json::to_string(&kernel::Opens::project("a")).unwrap();
    let mut planted = Vec::new();
    for file in files {
        let db = rusqlite::Connection::open(file).unwrap();
        let there = "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name='instances')";
        if !db.query_row(there, [], |row| row.get::<_, bool>(0)).unwrap() {
            continue;
        }
        let mut stmt = db
            .prepare(
                "UPDATE instances SET principal=json_set(principal,'$.opens',json(?1))
            WHERE project='shop' AND json_extract(principal,'$.kind')='user' RETURNING behaviour,principal",
            )
            .unwrap();
        let rows = stmt.query_map([old.as_str()], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)));
        for row in rows.unwrap() {
            let (name, text) = row.unwrap();
            let holder: kernel::Principal = serde_json::from_str(&text).unwrap();
            assert!(holder.opens("a") && !holder.opens("shop"));
            planted.push((kernel::text::unversioned(&name).to_string(), holder));
        }
    }
    planted
}

/// The files the node keeps its journals in, for when it is stopped.
pub(crate) fn journals(rig: &Rig) -> Vec<std::path::PathBuf> {
    rig.node().app.journal.every().iter().map(|one| one.db().file().unwrap().to_owned()).collect()
}

/// What the project reports as it is upgraded is marked said whether or not it could be posted, so it is posted by
/// leave of what the fleet's applier opens now.
#[tokio::test]
async fn what_an_upgrade_says_in_a_projects_channel_is_posted_where_its_fleets_applier_was_recorded_without_it()
 {
    let (mut rig, _) = crate::fleets::rig().await;
    crate::fleets::shop(&rig, json!({})).await;
    let (files, place) = (journals(&rig), rig.node().app.studio.projects.place_of("shop"));
    rig.stop().await;
    let planted = recorded_without_the_shop(&files);
    assert!(planted.iter().any(|(name, _)| name == "std/fleet"), "{planted:?}");
    // A board from before its history was worded, and a fleet's text of the project's own that is run no longer.
    let mut boards = 0;
    for file in &files {
        let db = rusqlite::Connection::open(file).unwrap();
        let there = "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name='collections')";
        if db.query_row(there, [], |row| row.get::<_, bool>(0)).unwrap() {
            let older = "UPDATE collections SET history='[]' WHERE project='shop' AND name='board'";
            boards += db.execute(older, []).unwrap();
        }
    }
    assert_eq!(boards, 1);
    std::fs::create_dir_all(&place).unwrap();
    std::fs::write(place.join("fleet.bp"), "blueprint: fleet\nsteps: {}\n").unwrap();
    rig.start().await;
    let mut messages = rig.follow("channel.message");
    crate::soon("both notices in the shop's channel", async {
        loop {
            let said = crate::lanes::said(&rig).await;
            if said.contains("`board` was made by an earlier version") && said.contains("is no longer run") {
                return;
            }
            messages.next().await.unwrap();
        }
    })
    .await;
}

#[tokio::test]
async fn recorded_holder_takes_a_card_after_upgrade() {
    let (mut rig, _) = crate::fleets::rig().await;
    let grace = crate::opening::given_a(&rig).await;
    let (_, me) = rig.call(Method::GET, "/api/me", Some(&grace), None).await;
    let actor = me["actor"].as_str().unwrap().strip_prefix("user:").unwrap();
    let (status, made) = rig
        .call(Method::POST, "/api/projects", Some(&grace), Some(json!({"name":"Shop","set_up":["board"]})))
        .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert!(made["set_up"]["board"].is_string(), "{made}");
    let dir = std::path::PathBuf::from(made["path"].as_str().unwrap());
    for args in [
        &["init", "--quiet", "."][..],
        &["config", "user.name", "Grace"],
        &["config", "user.email", "grace@example.com"],
        &["add", "-A"],
        &["commit", "--quiet", "--allow-empty", "-m", "first"],
    ] {
        crate::lanes::git(&dir, args);
    }
    // Starting the fleet requires shell. Grace keeps exactly the scopes of a member.
    crate::fleets::fleet(&rig, json!({})).await;
    let files = journals(&rig);
    rig.stop().await;
    let planted = recorded_without_the_shop(&files);
    for expected in ["std/board", "std/fleet"] {
        assert!(planted.iter().any(|(name, _)| name == expected), "{planted:?}");
    }
    assert!(planted.iter().all(|(name, holder)| name != "std/board" || holder.id == actor), "{planted:?}");
    rig.start().await;
    let id = crate::fleets::detailed(&rig, "Add a cart").await;
    crate::lanes::move_card(&rig, &id, "ready", None).await;
    crate::lanes::moved(&rig, &id, "doing", 0).await;
}
