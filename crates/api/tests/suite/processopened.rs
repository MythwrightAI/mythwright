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

/// The old setup read the maker before the project existed. Reproduce that
/// saved reach while the node is down, leaving today's memberships intact.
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
    let files: Vec<_> =
        rig.node().app.journal.every().iter().map(|j| j.db().file().unwrap().to_owned()).collect();
    rig.stop().await;
    let old = serde_json::to_string(&kernel::Opens::project("a")).unwrap();
    let mut planted = Vec::new();
    for file in files {
        let db = rusqlite::Connection::open(file).unwrap();
        if !db
            .query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name='instances')", [], |r| {
                r.get::<_, bool>(0)
            })
            .unwrap()
        {
            continue;
        }
        let mut stmt = db
            .prepare(
                "UPDATE instances SET principal=json_set(principal,'$.opens',json(?1))
            WHERE project='shop' AND json_extract(principal,'$.kind')='user' RETURNING behaviour,principal",
            )
            .unwrap();
        for row in
            stmt.query_map([old.as_str()], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).unwrap()
        {
            let (name, text) = row.unwrap();
            let holder: kernel::Principal = serde_json::from_str(&text).unwrap();
            assert!(holder.opens("a") && !holder.opens("shop"));
            if kernel::text::unversioned(&name) == "std/board" {
                assert_eq!(holder.id, actor);
            }
            planted.push(name);
        }
    }
    for expected in ["std/board", "std/fleet"] {
        assert!(planted.iter().any(|name| kernel::text::unversioned(name) == expected), "{planted:?}");
    }
    rig.start().await;
    let id = crate::fleets::detailed(&rig, "Add a cart").await;
    crate::lanes::move_card(&rig, &id, "ready", None).await;
    crate::lanes::moved(&rig, &id, "doing", 0).await;
}
