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

/// The three kinds whose delivery requires read access. Use the same
/// record for the page line so one declaration closes all three together.
async fn lines_for_nell() -> (Rig, Principal, [String; 3]) {
    let (rig, nell, table) = followed().await;
    let channels = &rig.studio.channels;
    let row = channels.changes_of(&nell, &table).await.unwrap().pop().unwrap().record;
    rig.studio.records.comment(&row, "@nell please count", false, &ada(), None).await.unwrap();
    rig.studio.record_history(&row).await.unwrap();
    let comment =
        channels.inbox.list(&nell, true).await.unwrap().into_iter().find(|line| line.place == row).unwrap();
    channels.choose_notice(&nell, "followed", None, false, Some(true)).await.unwrap();
    let page = talk::inbox::Tell::followed(&nell.actor(), &row, &row, 1, &ada().actor());
    let page = channels.inbox.tell(page).await.unwrap().unwrap();
    (rig, nell, [table, page.id, comment.id])
}

async fn hidden(rig: &Rig, by: &Principal, ids: &[String]) {
    let inbox = &rig.studio.channels.inbox;
    let absent = inbox.one(by, "inb_missing").await.unwrap_err();
    let mut answers = Vec::new();
    for id in ids {
        let mut error = inbox.one(by, id).await.unwrap_err();
        error.message = error.message.replace(id, "inb_missing");
        answers.push(error);
    }
    assert_eq!(answers, vec![absent; ids.len()]);
}

#[tokio::test]
async fn a_narrow_key_cannot_discover_lines_its_owner_can_read() {
    let (rig, nell, ids) = lines_for_nell().await;
    for id in &ids {
        rig.studio.channels.inbox.one(&nell, id).await.unwrap();
    }
    let key = Principal { key: Some("cred_narrow".into()), scopes: vec!["inbox:read".into()], ..nell };
    hidden(&rig, &key, &ids).await;
}

#[tokio::test]
async fn a_restricted_session_does_not_mean_the_owner_lost_access() {
    let (rig, nell, ids) = lines_for_nell().await;
    let restricted = Principal { scopes: vec!["inbox:read".into()], ..nell };
    hidden(&rig, &restricted, &ids).await;
}

#[tokio::test]
async fn a_narrow_key_cannot_discover_lines_after_the_owner_loses_access() {
    let (rig, nell, ids) = lines_for_nell().await;
    declare(&rig, true, false).await;
    for id in &ids {
        assert_eq!(rig.studio.channels.inbox.one(&nell, id).await.unwrap_err().kind.name(), "inbox_closed");
    }
    let key = Principal { key: Some("cred_narrow".into()), scopes: vec!["inbox:read".into()], ..nell };
    hidden(&rig, &key, &ids).await;
}

#[tokio::test]
async fn a_key_that_read_the_lines_is_told_nothing_when_the_table_closes() {
    let (rig, nell, ids) = lines_for_nell().await;
    let key = Principal {
        key: Some("cred_records".into()),
        scopes: vec!["inbox:read".into(), "records:read".into()],
        ..nell
    };
    for id in &ids {
        rig.studio.channels.inbox.one(&key, id).await.unwrap();
    }
    declare(&rig, true, false).await;
    hidden(&rig, &key, &ids).await;
}
