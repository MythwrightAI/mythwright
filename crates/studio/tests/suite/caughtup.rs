//! Whoever waits for the keeper of histories to have read up to now
//! (`Studio::record_history`) looks up the last event a journal kept only
//! where the keeper is behind and the journal's last number is of an event
//! passed on and not kept. Whether it is goes by which came first, so each
//! such look is counted as itself (`history::LAST_READ`), and what one card
//! cost is read without them (`costed.rs` in the API suite). Here the order
//! is brought about: the keeper is ended, or is waited for.

use std::pin::pin;
use std::task::{Context, Waker};

use journal::{Journal, MetricQuery};
use kernel::Source;
use serde_json::{Map, Value, json};
use studio::collections::Spec;
use studio::history::LAST_READ;

use crate::looked::hold;
use crate::{Rig, ada};

const SPRINT: &str = "shop-sprints-1";

/// A project with a journal of its own and one sprint in it, whose history
/// the keeper has written up to now.
async fn kept() -> (Rig, Journal) {
    let rig = Rig::with_journals_apart().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    let fields = json!({ "title": { "type": "text", "required": true }, "size": { "type": "number" } });
    let spec = Spec::read(&fields, &json!(null), None).unwrap().with_history(&json!(["record.*"])).unwrap();
    rig.studio.collections.ensure("shop", "sprints", spec, None, &ada()).await.unwrap();
    let november = data(json!({ "title": "November" }));
    let sprint = rig.studio.records.add("shop", "sprints", november, &ada(), None).await.unwrap();
    assert_eq!(sprint.id, SPRINT);
    assert_eq!(rig.studio.record_history(SPRINT).await.unwrap().len(), 1);
    let shop = rig.journal.of_project("shop").expect("the project has a journal of its own");
    (rig, shop)
}

fn data(fields: Value) -> Map<String, Value> {
    fields.as_object().unwrap().clone()
}

async fn sized(rig: &Rig, size: u64) {
    rig.studio.records.update(SPRINT, data(json!({ "size": size })), &ada(), None).await.unwrap();
}

/// Says something in `journal` that is passed on and not kept, as a step of
/// the runner is.
async fn passed_on(journal: &Journal) {
    journal.pass_on("thing.passed", Source::actor("user:ada"), json!({})).await.unwrap();
}

/// How often the last kept event of a journal has been looked up so far.
async fn looked_up(rig: &Rig) -> u64 {
    let query = MetricQuery { name: LAST_READ.into(), ..Default::default() };
    rig.journal.query_metrics(query).await.unwrap().iter().map(|series| series.total.count).sum()
}

#[tokio::test]
async fn the_last_kept_event_is_counted_once_for_each_journal_it_is_looked_up_in_while_the_keeper_is_behind()
{
    if crate::one_journal() {
        return;
    }
    let (rig, shop) = kept().await;
    // Ended, the keeper never comes to anything said from here on, and whoever waits for it is told so at once.
    rig.studio.halt();
    let behind = async || {
        let refused = rig.studio.record_history(SPRINT).await.unwrap_err();
        assert!(refused.message.contains("still catching up"), "{refused}");
    };

    sized(&rig, 5).await;
    behind().await;
    assert_eq!(looked_up(&rig).await, 0, "the last number is of an event that is kept: nothing to look up");

    // Asked once and let go of, with the read asked for and not done: the database's thread is held meanwhile,
    // since it may otherwise answer within the one time it is asked.
    passed_on(&shop).await;
    let (go, held) = hold(shop.db()).await;
    {
        let asked = pin!(rig.studio.record_history(SPRINT));
        assert!(asked.poll(&mut Context::from_waker(Waker::noop())).is_pending());
    }
    go.send(()).unwrap();
    held.await.unwrap();
    assert_eq!(looked_up(&rig).await, 1, "whoever asked was let go of, and the read was begun");

    behind().await;
    assert_eq!(looked_up(&rig).await, 2, "the project's journal alone is behind with nothing kept last");

    // The record may be the factory's too, by its id: one asking looks in both.
    passed_on(&rig.journal).await;
    behind().await;
    assert_eq!(looked_up(&rig).await, 4, "one for the project's journal and one for the factory's");
}

#[tokio::test]
async fn nothing_is_looked_up_or_counted_once_the_keeper_is_through() {
    if crate::one_journal() {
        return;
    }
    let (rig, shop) = kept().await;
    passed_on(&shop).await;
    sized(&rig, 5).await;
    let lines = rig.studio.record_history(SPRINT).await.unwrap();
    assert_eq!(lines.len(), 2, "the keeper was waited for: {lines:?}");
    let before = looked_up(&rig).await;
    assert_eq!(rig.studio.record_history(SPRINT).await.unwrap(), lines);
    assert_eq!(looked_up(&rig).await, before);
}
