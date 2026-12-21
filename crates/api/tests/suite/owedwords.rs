//! A word a conductor could not say in its project's channel is kept as
//! owed, never marked told: played as the analysts played it, with many of
//! what one conductor looks after failing at once, each having stood, and
//! the conductor no member of the channel its failures are said in. Each
//! is decided `unsaid` with why, its inbox line arrives, and nothing is
//! said or told; once the conductor is added there, what is owed is said
//! and told, once.

use std::path::Path;

use serde_json::{Value, json};

use crate::Rig;
use crate::conductors::conducted;
use crate::watched::said_in_the_shop;

/// How many fail at once, as the analysts played it.
const MANY: usize = 500;

/// A factory with the project Shop and its channel, the shop's conductor a member of it where `heard` (its bot has
/// spoken there) and otherwise not, and `many` counters of it that stood, made to fail together as the daemon starts.
pub(crate) async fn failing(label: &str, many: usize, heard: bool) -> (Rig, Vec<String>, u64) {
    let (mut rig, data) = crate::apart::rig(label).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    conducted(&rig, "shop").await;
    if heard {
        crate::projectbots::said_by_a_step(&rig, "shop", Some("shop"), "The shop is open.").await;
    }
    let mut ids = Vec::new();
    for nth in 0..many {
        let asked = json!({ "source": crate::apart::COUNTER, "project": "shop", "key": format!("counter-{nth}"), "wait": true });
        let applied = rig.send("/api/apply", asked).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
        ids.push(applied["instance"].as_str().unwrap().to_string());
    }
    rig.stop().await;
    texts_gone(&data, &ids);
    let mark = rig.mark();
    rig.start().await;
    (rig, ids, mark)
}

/// Takes away the text each of `ids` runs, wherever its row is kept, so that each fails as the next start takes it up.
fn texts_gone(data: &Path, ids: &[String]) {
    let mut files = vec![data.join("journal.db")];
    if let Ok(journals) = std::fs::read_dir(data.join("journals")) {
        files.extend(
            journals
                .flatten()
                .map(|one| one.path())
                .filter(|one| one.extension().is_some_and(|it| it == "db")),
        );
    }
    let mut gone = 0;
    for file in files {
        let connection = journal::copy::Connection::open(&file).unwrap();
        for id in ids {
            gone += connection
                .execute(
                    "UPDATE instances SET source = 'behaviour:std/gone@1', text = NULL WHERE id = ?1",
                    [id],
                )
                .unwrap_or(0);
            let _ = connection.execute(
                "UPDATE instance_versions SET source = 'behaviour:std/gone@1' WHERE instance = ?1",
                [id],
            );
        }
    }
    assert_eq!(gone, ids.len(), "each is kept somewhere");
}

/// What was decided of each of `ids`, counted by what it was.
pub(crate) async fn decided(rig: &Rig, ids: &[String]) -> std::collections::BTreeMap<String, usize> {
    // Past the 500 a list hands out where it is asked for all: the project's conductor is listed beside them.
    let all = rig.read("/api/processes?project=shop&roots=true&limit=2000").await;
    let mut by = std::collections::BTreeMap::new();
    let ours = |one: &&Value| one["id"].as_str().is_some_and(|id| ids.iter().any(|ours| ours == id));
    for one in all["instances"].as_array().unwrap().iter().filter(ours) {
        *by.entry(one["decided"].as_str().unwrap_or("undecided").to_string()).or_insert(0) += 1;
    }
    by
}

/// How many of `ids` a line in an inbox was told about since `mark`.
pub(crate) async fn inbox_lines(rig: &Rig, ids: &[String], mark: u64) -> usize {
    let query = journal::EventQuery { topics: "inbox.told".into(), limit: 10_000, ..Default::default() };
    let told: Vec<Value> =
        rig.said(query).await.into_iter().filter(|event| event.seq > mark).map(|event| event.data).collect();
    ids.iter().filter(|id| told.iter().any(|one| one["about"] == id.as_str())).count()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn many_failures_whose_word_could_not_be_said_in_the_channel_are_kept_as_owed_and_none_is_marked_told()
{
    let (rig, ids, mark) = failing("owed-many", MANY, false).await;
    // Every failure decided, one way or the other: as long as each comes within a wait of nothing said, however
    // long all of them take on a crowded machine.
    let mut follow = rig.follow_after(mark, "process.told,process.unsaid");
    for nth in 0..MANY {
        crate::soon(&format!("failure {} of {MANY} to be decided", nth + 1), follow.next()).await.unwrap();
    }
    assert!(said_in_the_shop(&rig, mark).await.is_empty(), "nothing was said in the shop's channel");
    assert_eq!(rig.count_of("process.told").await, 0, "a failure whose word was not said is never told");
    assert_eq!(decided(&rig, &ids).await, [("unsaid".to_string(), MANY)].into(), "each kept as owed");
    // And each says why, which is what a person does about it.
    let query = journal::EventQuery { topics: "process.unsaid".into(), limit: 10_000, ..Default::default() };
    let unsaid = rig.said(query).await;
    assert_eq!(unsaid.len(), MANY);
    assert!(
        unsaid
            .iter()
            .all(|one| one.data["why"].as_str().is_some_and(|why| why.contains("no member of #shop"))),
        "{:?}",
        unsaid.first().map(|one| &one.data)
    );
    // The inbox's word is not the channel's: each line arrived.
    assert_eq!(inbox_lines(&rig, &ids, mark).await, MANY);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_word_kept_as_owed_is_said_and_told_once_the_conductor_is_added_to_the_channel_and_never_again() {
    let (mut rig, ids, mark) = failing("owed-said", 3, false).await;
    rig.count("process.unsaid", 3).await;
    assert!(said_in_the_shop(&rig, mark).await.is_empty());
    // The project's bot speaks in its channel, and its conductor is a member of it from then.
    crate::projectbots::said_by_a_step(&rig, "shop", Some("shop"), "The shop is open.").await;
    rig.count("process.told", 3).await;
    let said = said_in_the_shop(&rig, mark).await;
    let named: Vec<&str> = said.iter().filter_map(|one| one["body"].as_str()).collect();
    assert_eq!(named.len(), 3, "each said once: {named:?}");
    assert!(named.iter().all(|body| body.ends_with("failed.")), "{named:?}");
    assert_eq!(decided(&rig, &ids).await, [("told".to_string(), 3)].into());
    assert_eq!(inbox_lines(&rig, &ids, mark).await, 3, "and told in the inbox once, as before");
    // Started again, nothing more is said or told.
    let again = rig.mark();
    rig.restart().await;
    let shops = conducted(&rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    rig.event("run.finished", |event| {
        event.seq > again
            && event.data["flow"] == "on.started"
            && event.source.instance.as_deref() == Some(shops.as_str())
    })
    .await;
    assert!(said_in_the_shop(&rig, again).await.is_empty());
    assert_eq!(rig.count_of("process.told").await, 3);
}
