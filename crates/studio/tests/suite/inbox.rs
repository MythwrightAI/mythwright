//! Permission checks at the moment a table changes, even with history stopped.
use std::sync::Arc;

use kernel::{Principal, following::Often};
use serde_json::json;
use studio::collections::Spec;
use talk::following::{Pended, Setting, Told};

use crate::{Rig, ada};

async fn declare(rig: &Rig, closed: bool, changed: bool) {
    let history = if changed { json!(["record.*"]) } else { json!(["record.commented"]) };
    let spec = Spec::read(&json!({"title":{"type":"text"}}), &json!(null), None)
        .unwrap()
        .with_history(&history)
        .unwrap()
        .read_by(closed.then_some("private:stock"))
        .unwrap();
    rig.studio.collections.ensure("shop", "stock", spec, None, &ada()).await.unwrap();
}

async fn followed() -> (Rig, Principal, String) {
    let rig = Rig::new().await;
    let studio = &rig.studio;
    studio.identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
    let invite = studio.identity.invite(&ada(), None).await.unwrap();
    let nell = studio
        .identity
        .register("nell@example.com", "Nell", "correct horse", Some(&invite), true)
        .await
        .unwrap()
        .account
        .principal();
    studio.projects.create("Shop", None, &ada()).await.unwrap();
    declare(&rig, false, false).await;
    let row = studio
        .records
        .add("shop", "stock", json!({"title":"Basket"}).as_object().unwrap().clone(), &ada(), None)
        .await
        .unwrap();
    studio.record_history(&row.id).await.unwrap();
    let channels = &studio.channels;
    channels.choose_notice(&nell, "following", None, false, Some(true)).await.unwrap();
    let setting = Setting { pages: false, often: Often::Once, at: "09:00".into() };
    channels.follow(&nell, "table", "shop/stock", setting).await.unwrap();
    let ts = rig.journal.now_ms();
    let told = Told {
        things: vec![("table".into(), "shop/stock".into(), "Stock".into())],
        pended: Pended {
            seq: 1,
            record: row.id,
            noun: "row".into(),
            verb: "added".into(),
            topic: "record.created".into(),
            takes: None,
            from: ada().actor(),
            at: ts,
        },
        by: ada().actor(),
        ts,
    };
    assert_eq!(channels.tell_things(told, Arc::new(|_, _, _, _| true), None).await.unwrap(), 1);
    let id = channels.inbox.list(&nell, true).await.unwrap().pop().unwrap().id;
    assert_eq!(channels.changes_of(&nell, &id).await.unwrap().len(), 1);
    (rig, nell, id)
}

#[tokio::test]
async fn a_table_closes_and_reopens_even_when_history_is_stopped() {
    let (rig, nell, id) = followed().await;
    rig.studio.halt();
    let channels = &rig.studio.channels;
    declare(&rig, true, false).await;
    assert!(channels.changes_of(&nell, &id).await.is_err());
    declare(&rig, false, false).await;
    assert_eq!(channels.changes_of(&nell, &id).await.unwrap().len(), 1);
    rig.studio.collections.forget_project("shop").await.unwrap();
    assert!(channels.changes_of(&nell, &id).await.is_err());
}

#[tokio::test]
async fn changing_history_does_not_delay_a_closing_or_lose_a_mention_after_reopening() {
    let (rig, nell, id) = followed().await;
    let channels = &rig.studio.channels;
    declare(&rig, true, true).await;
    assert!(channels.changes_of(&nell, &id).await.is_err());
    declare(&rig, false, false).await;
    let row = channels.changes_of(&nell, &id).await.unwrap().pop().unwrap().record;
    rig.studio.records.comment(&row, "@nell please count", false, &ada(), None).await.unwrap();
    rig.studio.record_history(&row).await.unwrap();
    let comment =
        channels.inbox.list(&nell, true).await.unwrap().into_iter().find(|line| line.place == row).unwrap();
    declare(&rig, true, false).await;
    assert_eq!(channels.inbox.one(&nell, &comment.id).await.unwrap_err().kind.name(), "inbox_closed");
}

#[tokio::test]
async fn every_closing_is_effective_as_soon_as_its_event_is_heard() {
    let (rig, nell, id) = followed().await;
    for n in 0..32 {
        let mut events = rig.journal.follow(rig.journal.last_seq(), "collection.ensured");
        let reader = async {
            events.next().await.unwrap();
            assert_eq!(
                rig.studio.channels.changes_of(&nell, &id).await.unwrap_err().kind.name(),
                "inbox_closed",
                "closing {n}"
            );
        };
        tokio::join!(reader, declare(&rig, true, n % 2 == 0));
        declare(&rig, false, false).await;
        assert_eq!(rig.studio.channels.changes_of(&nell, &id).await.unwrap().len(), 1);
    }
}

#[tokio::test]
async fn only_the_owner_of_a_previously_readable_line_is_told_it_closed() {
    let (rig, nell, id) = followed().await;
    let channels = &rig.studio.channels;
    let private = channels.create_kept("Quiet", None, "", &ada()).await.unwrap();
    let message = channels.post(&private.id, &ada(), "secret", None).await.unwrap();
    // Keep a mention even when the normal delivery check would skip it.
    let mention = talk::inbox::Tell::named(&nell.actor(), &message.id, &private.id, &ada().actor());
    let hidden = channels.inbox.tell(mention).await.unwrap().unwrap().id;
    declare(&rig, true, false).await;
    for (who, line) in [(&ada(), id.as_str()), (&nell, "inb_nothing"), (&nell, &hidden)] {
        assert_eq!(
            channels.changes_of(who, line).await.unwrap_err(),
            kernel::Error::not_found(format!("there is no line `{line}` in your inbox"))
        );
    }
    let refused = channels.changes_of(&nell, &id).await.unwrap_err();
    assert_eq!(refused.message, "What this line is about is no longer open to you.");
    assert_eq!(refused.kind.name(), "inbox_closed");
}

#[tokio::test]
async fn the_keepers_older_list_cannot_reopen_a_table() {
    let (rig, nell, id) = followed().await;
    let old = rig.studio.collections.declarations().await.unwrap();
    declare(&rig, true, false).await;
    rig.studio.record_history("shop-stock-1").await.unwrap();
    assert!(rig.studio.channels.changes_of(&nell, &id).await.is_err());
    old.publish();
    assert!(rig.studio.channels.changes_of(&nell, &id).await.is_err());
}
