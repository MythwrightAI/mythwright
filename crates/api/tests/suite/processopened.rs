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
            "/api/notices/chosen/process.unopened",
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
    // On the owner's bell, and on nobody's who does not manage the factory.
    let bell = crate::soon("the notice on the owner's bell", async {
        loop {
            let found = rig.read("/api/notices").await;
            if found.to_string().contains("acts there no more") {
                return found;
            }
            rig.follow("inbox.added").next().await.ok();
        }
    })
    .await;
    assert!(bell.to_string().contains(&me), "{bell}");
    let (_, hers) = rig.call(Method::GET, "/api/notices", Some(&grace), None).await;
    assert!(!hers.to_string().contains("acts there no more"), "{hers}");
    // Said once, however often it steps.
    poke("three").await;
    rig.event("step.failed", |event| event.seq > 0).await;
    assert_eq!(rig.count_of("instance.unopened").await, 1);
}
