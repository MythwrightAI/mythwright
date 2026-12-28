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
    studio.identity.open_project("shop", false, &ada()).await.unwrap();
    studio.identity.name_member("shop", &nell.actor(), &ada()).await.unwrap();
    let opener = studio.identity.opener();
    rig.journal.opened_with(journal::Opened {
        actor: Arc::new(move |actor| opener.opens_of_actor(actor)),
        process: Arc::new(|_| None),
    });
    assert!(rig.journal.opens_now(&nell.actor()).unwrap().project_opened("shop"));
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
    let private = channels.create_kept("Quiet", Some("shop"), "", &ada()).await.unwrap();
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

/// Two declare one table, and both find none. The first is still asking the
/// store that is to keep it when the second makes the table, so it passes
/// every check but the one made as it is written: refused there, it leaves
/// what the inbox goes by alone.
#[tokio::test]
async fn a_declaration_refused_as_it_is_written_leaves_who_may_read_the_table_as_it_was() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    for closed in [false, true] {
        let (rig, nell, _) = followed().await;
        let (tables, by) = (&rig.studio.collections, ada());
        let store = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = format!("http://{}", store.local_addr().unwrap());
        let spec = |kept: &str, closed: bool| {
            Spec::read(&json!({"title":{"type":"text"}}), &json!(null), Some(kept))
                .unwrap()
                .read_by(closed.then_some("private:stock"))
                .unwrap()
                .anew(true)
        };
        let slower = spec("service", !closed).kept_at(Some(&at));
        let slower = tables.ensure("shop", "notes", slower, Some("one"), &by);
        let quicker = async {
            let (mut asked, _) = store.accept().await.unwrap();
            assert!(asked.read(&mut [0; 4096]).await.unwrap() > 0);
            tables.ensure("shop", "notes", spec("local", closed), Some("two"), &by).await.unwrap();
            let answer = "HTTP/1.1 200 OK\r\nContent-Length: 14\r\nConnection: close\r\n\r\n{\"records\":[]}";
            asked.write_all(answer.as_bytes()).await.unwrap();
        };
        let (refused, ()) = tokio::join!(slower, quicker);
        let refused = refused.unwrap_err();
        assert!(refused.message.contains("was declared by someone else"), "{refused}");
        let kept = tables.get("shop", "notes").await.unwrap();
        assert_eq!((kept.owner.as_deref(), kept.reads.is_some()), (Some("two"), closed));
        let inbox = &rig.studio.channels.inbox;
        let line = talk::inbox::Tell::commented(&nell.actor(), "shop-notes-1", 1, &ada().actor());
        let line = inbox.tell(line).await.unwrap().unwrap();
        assert_eq!(inbox.one(&nell, &line.id).await.is_ok(), !closed);
    }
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

async fn leave(rig: &Rig, nell: &Principal) {
    rig.studio.identity.unname_member("shop", &nell.actor(), &ada()).await.unwrap();
    assert!(!rig.journal.opens_now(&nell.actor()).unwrap().project_opened("shop"));
}

async fn back(rig: &Rig, nell: &Principal) {
    rig.studio.identity.name_member("shop", &nell.actor(), &ada()).await.unwrap();
}

fn change(rig: &Rig, seq: u64) -> Told {
    let ts = rig.journal.now_ms();
    Told {
        things: vec![
            ("table".into(), "shop/stock".into(), "Stock".into()),
            ("project".into(), "shop".into(), "Shop".into()),
        ],
        pended: Pended {
            seq,
            record: "shop-stock-1".into(),
            noun: "row".into(),
            verb: "changed".into(),
            topic: "record.updated".into(),
            takes: None,
            from: ada().actor(),
            at: ts,
        },
        by: ada().actor(),
        ts,
    }
}

async fn project_follow(rig: &Rig, nell: &Principal, often: Often) {
    let setting = Setting { pages: false, often, at: "09:00".into() };
    rig.studio.channels.follow(nell, "project", "shop", setting).await.unwrap();
}

async fn card_and_message(rig: &Rig, nell: &Principal, channel: &str, seq: u64) {
    let studio = &rig.studio;
    let card = studio.board.add("shop", "Basket", "", None, vec![], &ada()).await.unwrap();
    studio.records.comment(&card.id, "@nell please count", false, &ada(), None).await.unwrap();
    studio.record_history(&card.id).await.unwrap();
    let mut given = talk::inbox::Tell::commented(&nell.actor(), &card.id, seq, &ada().actor());
    given.kind = talk::inbox::Kind::Given;
    given.said_by = Some(seq.to_string());
    given.about = card.id;
    given.why = "given".into();
    studio.channels.inbox.tell(given).await.unwrap();
    studio.channels.post(channel, &ada(), "@nell hello", None).await.unwrap();
}

#[tokio::test]
async fn leaving_a_project_hides_its_lines_until_return() {
    let (rig, nell, table) = followed().await;
    let channels = &rig.studio.channels;
    let inbox = &channels.inbox;
    rig.board("shop").await;
    let channel = channels.create("general", Some("shop"), "", &ada()).await.unwrap();
    project_follow(&rig, &nell, Often::Once).await;
    channels.tell_things(change(&rig, 2), Arc::new(|_, _, _, _| true), None).await.unwrap();
    card_and_message(&rig, &nell, &channel.id, 3).await;
    let mut notice = talk::inbox::Tell::named(&nell.actor(), "news", "shop", &ada().actor());
    notice.kind = talk::inbox::Kind::Notice;
    notice.noticed = Some(talk::noticing::Noticed { project: Some("shop".into()), ..Default::default() });
    inbox.tell(notice).await.unwrap().unwrap();
    let before = inbox.list(&nell, true).await.unwrap();
    assert_eq!(before.len(), 6, "{before:?}");
    assert_eq!(inbox.unread(&nell).await.unwrap(), 6);
    for line in &before {
        assert_eq!(inbox.one(&nell, &line.id).await.unwrap(), *line);
    }
    assert!(channels.save(&table, &nell).await.unwrap());
    assert_eq!(channels.saved(&nell, None, 10).await.unwrap().0.len(), 1);
    let changes = channels.changes_of(&nell, &table).await.unwrap();
    leave(&rig, &nell).await;
    let listed = inbox.list(&nell, true).await.unwrap();
    let count = inbox.unread(&nell).await.unwrap();
    let mut opened = vec![];
    for line in &before {
        let one = inbox.one(&nell, &line.id).await;
        let changes = channels.changes_of(&nell, &line.id).await;
        if one.is_ok() || changes.is_ok() {
            opened.push(line.kind);
        }
    }
    assert!(
        listed.is_empty() && count == 0 && opened.is_empty(),
        "listed {:?}, unread {count}, opened {opened:?}",
        listed.iter().map(|l| l.kind).collect::<Vec<_>>()
    );
    assert_eq!(inbox.read_in(&nell, None).await.unwrap(), 0);
    assert!(channels.saved(&nell, None, 10).await.unwrap().0.is_empty());
    back(&rig, &nell).await;
    assert_eq!(inbox.list(&nell, true).await.unwrap(), before);
    assert_eq!(channels.changes_of(&nell, &table).await.unwrap(), changes);
}

/// A line told on purpose, about an ask of `project` where one is said.
fn asked(nell: &Principal, about: &str, project: Option<&str>) -> talk::inbox::Tell {
    talk::inbox::Tell {
        kind: talk::inbox::Kind::Told,
        why: format!("asked {about}"),
        says: Some(format!("{about} waits for your go-ahead")),
        said_by: Some(about.into()),
        project: project.map(str::to_string),
        ..talk::inbox::Tell::named(&nell.actor(), about, about, &ada().actor())
    }
}

#[tokio::test]
async fn leaving_a_project_hides_the_lines_about_its_asks_and_no_other_line_that_is_told() {
    let (rig, nell, _) = followed().await;
    let inbox = &rig.studio.channels.inbox;
    inbox.read_in(&nell, None).await.unwrap();
    let of_shop = inbox.tell(asked(&nell, "run_1", Some("shop"))).await.unwrap().unwrap();
    // A run of the factory's own, and what a blueprint or a conductor tells whom it names, say no project.
    let of_none = inbox.tell(asked(&nell, "run_2", None)).await.unwrap().unwrap();
    assert_eq!((of_shop.project.as_deref(), of_none.project.as_deref()), (Some("shop"), None));
    let before = inbox.list(&nell, true).await.unwrap();
    assert_eq!(inbox.unread(&nell).await.unwrap(), 2);

    leave(&rig, &nell).await;
    hidden(&rig, &nell, std::slice::from_ref(&of_shop.id)).await;
    let left: Vec<String> = inbox.list(&nell, true).await.unwrap().into_iter().map(|line| line.id).collect();
    assert_eq!((left, inbox.unread(&nell).await.unwrap()), (vec![of_none.id.clone()], 1));
    // Said while she is away, one is not told, and raises nothing of what is hidden; one of no project is.
    assert!(inbox.tell(asked(&nell, "run_3", Some("shop"))).await.unwrap().is_none());
    let again = talk::inbox::Tell { said_by: Some("again".into()), ..asked(&nell, "run_1", Some("shop")) };
    assert!(inbox.tell(again).await.unwrap().is_none());

    back(&rig, &nell).await;
    assert_eq!(inbox.list(&nell, true).await.unwrap(), before, "as they were, and nothing said meanwhile");
    assert_eq!(inbox.unread(&nell).await.unwrap(), 2);
}

#[tokio::test]
async fn leaving_a_project_stops_new_card_and_message_lines() {
    let (rig, nell, _) = followed().await;
    rig.board("shop").await;
    let channels = &rig.studio.channels;
    let channel = channels.create("general", Some("shop"), "", &ada()).await.unwrap();
    let before = channels.inbox.list(&nell, true).await.unwrap();
    leave(&rig, &nell).await;
    card_and_message(&rig, &nell, &channel.id, 4).await;
    back(&rig, &nell).await;
    let after = channels.inbox.list(&nell, true).await.unwrap();
    assert_eq!(
        after.iter().map(|l| l.kind).collect::<Vec<_>>(),
        before.iter().map(|l| l.kind).collect::<Vec<_>>()
    );
}

#[tokio::test]
async fn leaving_a_project_stops_immediate_changes_and_hides_follows() {
    let (rig, nell, id) = followed().await;
    project_follow(&rig, &nell, Often::Once).await;
    let channels = &rig.studio.channels;
    let before = channels.following(&nell).await.unwrap();
    assert_eq!(before.len(), 2);
    leave(&rig, &nell).await;
    let told = channels.tell_things(change(&rig, 2), Arc::new(|_, _, _, _| true), None).await.unwrap();
    let visible = channels.following(&nell).await.unwrap().len();
    back(&rig, &nell).await;
    assert_eq!((told, visible), (0, 0));
    assert_eq!(channels.following(&nell).await.unwrap(), before);
    assert_eq!(channels.changes_of(&nell, &id).await.unwrap().len(), 1);
}

#[tokio::test]
async fn leaving_a_project_stops_a_waiting_digest() {
    let (rig, nell, _) = followed().await;
    let channels = &rig.studio.channels;
    project_follow(&rig, &nell, Often::Hourly).await;
    channels.tell_things(change(&rig, 2), Arc::new(|_, _, _, _| true), None).await.unwrap();
    let (follow, at) = channels.waiting().await.unwrap().pop().unwrap();
    leave(&rig, &nell).await;
    let digest = channels.digest(follow, at + 1, "Shop".into(), Arc::new(|_, _, _, _| true)).await.unwrap();
    assert!(digest.is_none(), "digest told after removal");
    back(&rig, &nell).await;
    assert!(channels.waiting().await.unwrap().is_empty());
    assert_eq!(channels.inbox.list(&nell, true).await.unwrap().len(), 1);
}

#[tokio::test]
async fn leaving_a_project_directly_keeps_group_and_owner_access() {
    let (rig, nell, id) = followed().await;
    let people = &rig.studio.identity;
    let group = people.make_group("crew", &[], &ada()).await.unwrap();
    people.join_group(&group.id, &nell.actor(), &ada()).await.unwrap();
    people.name_member("shop", &format!("group:{}", group.id), &ada()).await.unwrap();
    people.unname_member("shop", &nell.actor(), &ada()).await.unwrap();
    let channels = &rig.studio.channels;
    assert_eq!(channels.changes_of(&nell, &id).await.unwrap().len(), 1);
    let owner = people
        .account(people.owner().await.unwrap().unwrap().strip_prefix("user:").unwrap())
        .await
        .unwrap()
        .principal();
    assert!(people.opens_of_actor(&owner.actor()).every());
    channels.choose_notice(&owner, "following", None, false, Some(true)).await.unwrap();
    project_follow(&rig, &owner, Often::Once).await;
    assert_eq!(channels.tell_things(change(&rig, 2), Arc::new(|_, _, _, _| true), None).await.unwrap(), 2);
    assert_eq!(channels.inbox.unread(&owner).await.unwrap(), 1);
    assert_eq!(channels.changes_of(&nell, &id).await.unwrap().len(), 2);
}

#[tokio::test]
async fn leaving_a_project_closes_channel_follows_and_table_digests() {
    let (rig, nell, _) = followed().await;
    let channels = &rig.studio.channels;
    let channel = channels.create("news", Some("shop"), "", &ada()).await.unwrap();
    let setting = Setting { pages: false, often: Often::Hourly, at: "09:00".into() };
    channels.follow(&nell, "channel", &channel.id, setting.clone()).await.unwrap();
    channels.follow(&nell, "table", "shop/stock", setting.clone()).await.unwrap();
    let news = |seq| {
        let mut told = change(&rig, seq);
        told.things.push(("channel".into(), channel.id.clone(), "News".into()));
        told
    };
    let may: Arc<talk::following::May> = Arc::new(|_, _, _, _| true);
    assert_eq!(channels.tell_things(news(2), may.clone(), None).await.unwrap(), 2);
    let waiting = channels.waiting().await.unwrap();
    assert_eq!(waiting.len(), 2);
    leave(&rig, &nell).await;
    let queued = channels.tell_things(news(3), may.clone(), None).await.unwrap();
    let mut sent = 0;
    for (follow, at) in waiting {
        sent +=
            usize::from(channels.digest(follow, at + 1, "News".into(), may.clone()).await.unwrap().is_some());
    }
    let mut accepted = 0;
    for (kind, thing) in [("channel", channel.id.as_str()), ("table", "shop/stock"), ("project", "shop")] {
        accepted += usize::from(channels.follow(&nell, kind, thing, setting.clone()).await.is_ok());
    }
    assert_eq!((queued, sent, accepted), (0, 0, 0));
    back(&rig, &nell).await;
    assert!(channels.waiting().await.unwrap().is_empty());
    assert_eq!(channels.inbox.list(&nell, true).await.unwrap().len(), 1);
}
