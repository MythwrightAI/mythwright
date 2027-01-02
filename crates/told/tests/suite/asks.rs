//! A change somebody asks for that they may not make themselves: made at
//! once where they may, kept and told to whoever could make it where they
//! may not, approved (the change and its approval one write, made as the
//! asker) or declined, said back to the asker where they asked, and
//! nothing made once its record moved on or it waited its time.

use std::time::Duration;

use kernel::{ErrorKind, Principal};
use serde_json::{Map, Value, json};
use studio::CredentialKind;
use studio::collections::Spec;
use told::{Asks, Came};

use crate::{Rig, agent};

fn data(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

/// The helper, an agent that may write records and nothing more.
/// Grace as she is let in now: opening what her rows say at this request.
async fn grace(rig: &Rig) -> Principal {
    let identity = &rig.studio.identity;
    identity.principal_of(&identity.account(&rig.grace.id).await.unwrap())
}

fn helper() -> Principal {
    agent("helper", &["projects", "records", "channels"])
}

/// A project with a table of workers, whose `permission` set to `full`
/// takes `admin`, which a member does not hold, and one row of it.
pub(crate) async fn workers(rig: &Rig) -> String {
    rig.studio.projects.create("Shop", None, &rig.ada).await.unwrap();
    // The helper can act, with what it holds: a change is made as it only while it can.
    let scopes = Some(helper().scopes);
    rig.studio.identity.issue(CredentialKind::Agent, "helper", "helper", scopes).await.unwrap();
    // Both open the shop (decision 0012): what they may do there is what this holds them to.
    let identity = &rig.studio.identity;
    identity.name_member("shop", "agent:helper", &rig.ada).await.unwrap();
    identity.name_member("shop", &rig.grace.actor(), &rig.ada).await.unwrap();
    let fields = json!({
        "title": { "type": "text", "required": true },
        "count": { "type": "number" },
        "permission": { "type": "choice", "of": ["edit", "full"], "takes": { "full": "admin" } },
    });
    let spec = Spec::read(&fields, &json!(null), None).unwrap();
    rig.studio.collections.ensure("shop", "workers", spec, None, &rig.ada).await.unwrap();
    let row = data(json!({ "title": "Worker", "count": 1, "permission": "edit" }));
    rig.studio.records.add("shop", "workers", row, &rig.ada, None).await.unwrap().id
}

pub(crate) fn asks(rig: &Rig) -> Asks {
    Asks::new(&rig.journal, &rig.studio)
}

pub(crate) async fn asked(rig: &Rig, by: &Principal, row: &str, fields: Value, place: Value) -> told::Ask {
    match asks(rig).ask(by, row, data(fields), "it needs to run the tests", None, place).await.unwrap() {
        Came::Asked(ask) => ask,
        other => panic!("expected it to be asked, got {other:?}"),
    }
}

#[tokio::test]
async fn a_change_the_asker_may_make_is_made_at_once_as_theirs_and_nothing_is_kept() {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    let came =
        asks(&rig).ask(&helper(), &row, data(json!({ "count": 2 })), "", None, json!({})).await.unwrap();
    let Came::Made(record) = came else { panic!("expected it to be made, got {came:?}") };
    assert_eq!(record.data["count"], json!(2));
    let updated = rig.events("record.updated").await;
    assert_eq!(updated.last().unwrap().source.actor.as_deref(), Some("agent:helper"));
    assert!(updated.last().unwrap().data.get("approved_by").is_none());
    assert!(rig.events("record.asked").await.is_empty(), "nothing was asked");
    // Asked for what is so already, nothing happens.
    let again =
        asks(&rig).ask(&helper(), &row, data(json!({ "count": 2 })), "", None, json!({})).await.unwrap();
    assert!(matches!(again, Came::Nothing(_)), "{again:?}");
}

#[tokio::test]
async fn a_change_the_asker_may_not_make_is_kept_unmade_and_told_to_whoever_could_make_it_and_asked_again_is_the_same()
 {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    let ask = asked(&rig, &helper(), &row, json!({ "permission": "full" }), json!({})).await;
    assert_eq!((ask.status.as_str(), ask.named.clone()), ("waiting", vec![format!("user:{}", rig.ada.id)]));
    assert_eq!(ask.cells, json!([{ "name": "permission", "before": "edit", "after": "full" }]));
    let (_, kept) = rig.studio.collections.record(&row).await.unwrap();
    assert_eq!(kept.data["permission"], json!("edit"), "nothing changes until it is approved");
    // Ada, who holds `admin`, is told; Grace, who does not, is not.
    let lines = rig.studio.channels.inbox.list(&rig.ada, false).await.unwrap();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0].from, "agent:helper");
    assert!(rig.studio.channels.inbox.list(&grace(&rig).await, false).await.unwrap().is_empty());
    let told = rig.events("record.asked").await;
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].data["cells"], json!(["permission"]), "the cells' names, and never their values");
    // A turn begun again asks the same words again, and is answered with the ask there is.
    let again = asked(&rig, &helper(), &row, json!({ "permission": "full" }), json!({})).await;
    assert_eq!(again.id, ask.id);
    assert_eq!(rig.events("record.asked").await.len(), 1);
}

#[tokio::test]
async fn approved_it_is_made_as_the_asker_with_who_approved_it_and_approving_again_changes_nothing() {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    let ask = asked(&rig, &helper(), &row, json!({ "permission": "full" }), json!({})).await;
    // Grace could not make it, so she may not approve it, nor may the asker.
    let refused = asks(&rig).decide(&grace(&rig).await, &ask.id, true, "").await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Denied, "{refused:?}");
    let refused = asks(&rig).decide(&helper(), &ask.id, true, "").await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Denied, "{refused:?}");

    let approved = asks(&rig).decide(&rig.ada, &ask.id, true, "").await.unwrap();
    assert_eq!(approved.status, "approved");
    let (_, kept) = rig.studio.collections.record(&row).await.unwrap();
    assert_eq!(kept.data["permission"], json!("full"));
    let updated = rig.events("record.updated").await;
    let made = updated.last().unwrap();
    assert_eq!(made.source.actor.as_deref(), Some("agent:helper"), "credited to whoever asked");
    assert_eq!(made.data["approved_by"], json!(format!("user:{}", rig.ada.id)));
    assert_eq!(made.data["asked"], json!(ask.id));
    let decided: Vec<String> =
        rig.events("record.ask.*").await.into_iter().map(|event| event.topic).collect();
    assert_eq!(decided, ["record.ask.approved", "record.ask.decided"]);
    // Pressed again, it is as it was decided, and nothing more is made or said.
    let again = asks(&rig).decide(&rig.ada, &ask.id, true, "").await.unwrap();
    assert_eq!(again.status, "approved");
    assert_eq!(rig.events("record.updated").await.len(), updated.len());
    assert_eq!(rig.events("record.ask.*").await.len(), 2);
}

#[tokio::test]
async fn declined_nothing_is_made_and_the_asker_is_told_in_the_thread_it_asked_from_once() {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    let channel = rig.studio.channels.create("work", Some("shop"), "", &rig.ada).await.unwrap();
    let place = json!({ "channel": channel.id });
    let ask = asked(&rig, &helper(), &row, json!({ "permission": "full" }), place).await;
    let declined = asks(&rig).decide(&rig.ada, &ask.id, false, "not on a Friday").await.unwrap();
    assert_eq!(declined.status, "declined");
    let (_, kept) = rig.studio.collections.record(&row).await.unwrap();
    assert_eq!(kept.data["permission"], json!("edit"));
    // What is owed is done once, however often a start looks.
    asks(&rig).settle().await.unwrap();
    let reader = talk::Channels::daemon("a test reads what the bot said");
    let said = rig.studio.channels.messages(&reader, &channel.id, None, 50).await.unwrap();
    let told: Vec<&str> = said.iter().map(|message| message.body.as_str()).collect();
    assert_eq!(told, [format!("@helper Ada declined your change of {row}: not on a Friday.").as_str()]);
    // One that may no longer write there is told in its box instead.
    rig.studio.identity.revoke_subject(CredentialKind::Agent, "helper").await.unwrap();
    let place = json!({ "channel": channel.id });
    let ask = asked(&rig, &helper(), &row, json!({ "permission": "full" }), place).await;
    asks(&rig).decide(&rig.ada, &ask.id, false, "still no").await.unwrap();
    assert_eq!(rig.studio.channels.messages(&reader, &channel.id, None, 50).await.unwrap().len(), 1);
    let boxed = rig.studio.channels.inbox.list(&agent("helper", &["inbox"]), false).await.unwrap();
    let says: Vec<_> = boxed.iter().filter_map(|line| line.says.as_deref()).collect();
    assert_eq!(says, [format!("Ada declined your change of {row}: still no.").as_str()]);
}

#[tokio::test]
async fn an_ask_whose_record_moved_on_or_that_waited_its_time_makes_nothing() {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    let ask = asked(&rig, &helper(), &row, json!({ "permission": "full" }), json!({})).await;
    rig.clock.advance(Duration::from_millis(10));
    rig.studio.records.update(&row, data(json!({ "count": 3 })), &rig.ada, None).await.unwrap();
    let stale = asks(&rig).decide(&rig.ada, &ask.id, true, "").await.unwrap();
    assert_eq!(stale.status, "stale", "changed since it was asked");
    let (_, kept) = rig.studio.collections.record(&row).await.unwrap();
    assert_eq!(kept.data["permission"], json!("edit"));

    let late = asked(&rig, &helper(), &row, json!({ "permission": "full" }), json!({})).await;
    rig.clock.advance(Duration::from_millis(kernel::approvals::LASTS_MS as u64));
    let expired = asks(&rig).decide(&rig.ada, &late.id, true, "").await.unwrap();
    assert_eq!(expired.status, "expired");
}

#[tokio::test]
async fn an_asker_has_at_most_so_many_asks_waiting_at_once() {
    let rig = Rig::new().await;
    workers(&rig).await;
    for n in 0..kernel::approvals::MOST_WAITING {
        let row = data(json!({ "title": format!("Worker {n}"), "permission": "edit" }));
        let row = rig.studio.records.add("shop", "workers", row, &rig.ada, None).await.unwrap().id;
        asked(&rig, &helper(), &row, json!({ "permission": "full" }), json!({})).await;
    }
    let row = data(json!({ "title": "One more", "permission": "edit" }));
    let row = rig.studio.records.add("shop", "workers", row, &rig.ada, None).await.unwrap().id;
    let refused =
        asks(&rig).ask(&helper(), &row, data(json!({ "permission": "full" })), "", None, json!({})).await;
    assert_eq!(refused.unwrap_err().kind, ErrorKind::Conflict);
}

#[tokio::test]
async fn a_change_nobody_here_could_make_is_refused_and_a_change_refused_for_other_than_scopes_is_refused_as_it_was()
 {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    // A value the field does not offer is refused as the change would be, and nothing is kept.
    let refused = asks(&rig)
        .ask(&helper(), &row, data(json!({ "permission": "root" })), "", None, json!({}))
        .await
        .unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Invalid, "{refused:?}");
    // Somebody who may not read the records asks nothing.
    let blind = agent("blind", &["projects"]);
    let refused = asks(&rig)
        .ask(&blind, &row, data(json!({ "permission": "full" })), "", None, json!({}))
        .await
        .unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Denied, "{refused:?}");
    assert!(rig.events("record.asked").await.is_empty());
}

#[tokio::test]
async fn nothing_is_made_as_an_asker_that_cannot_act_and_one_taken_away_has_its_asks_withdrawn_telling_nobody()
 {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    let first = asked(&rig, &helper(), &row, json!({ "permission": "full" }), json!({})).await;
    rig.studio.identity.revoke_subject(CredentialKind::Agent, "helper").await.unwrap();
    let refused = asks(&rig).decide(&rig.ada, &first.id, true, "").await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Conflict, "{refused:?}");
    assert!(refused.message.starts_with("helper cannot act now"), "{refused:?}");
    let withdrawn = asks(&rig).withdraw_all_of("agent:helper", "helper was taken away").await.unwrap();
    assert_eq!(withdrawn, 1);
    let ask = asks(&rig).one(&first.id).await.unwrap();
    assert_eq!(
        (ask.status.as_str(), &ask.decided.unwrap()["why"]),
        ("withdrawn", &json!("helper was taken away"))
    );
    // Nobody is told back, and nothing is owed.
    let boxed = rig.studio.channels.inbox.list(&agent("helper", &["inbox"]), true).await.unwrap();
    assert!(boxed.is_empty(), "{boxed:?}");
    assert_eq!(asks(&rig).withdraw_all_of("agent:helper", "again").await.unwrap(), 0);
    let (_, kept) = rig.studio.collections.record(&row).await.unwrap();
    assert_eq!(kept.data["permission"], json!("edit"));
}

async fn waiting(rig: &Rig, row: &str) -> told::Ask {
    asked(rig, &helper(), row, json!({"permission":"full"}), json!({})).await
}

async fn change(rig: &Rig, row: &str) {
    rig.clock.advance(Duration::from_millis(1));
    rig.studio.records.update(row, data(json!({"count":3})), &rig.ada, None).await.unwrap();
}

async fn hear(follow: &mut journal::Follow, count: usize) {
    for _ in 0..count {
        tokio::time::timeout(Duration::from_secs(3), follow.next()).await.unwrap().unwrap();
    }
}

#[tokio::test]
async fn a_hand_edit_closes_both_asks_and_tells_each_asker_once() {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    waiting(&rig, &row).await;
    let grace = grace(&rig).await;
    asked(&rig, &grace, &row, json!({"permission":"full"}), json!({})).await;
    let watcher = asks(&rig).watch().await.unwrap();
    let mut told = rig.journal.follow(rig.journal.last_seq(), "inbox.told");
    change(&rig, &row).await;
    hear(&mut told, 2).await;
    watcher.abort();
    asks(&rig).settle().await.unwrap();
    let events = rig.events("record.ask.decided").await;
    assert_eq!(events.len(), 2);
    assert!(events.iter().all(|e| e.data["status"] == "stale" && e.data["by"] == "system"));
    let inbox = &rig.studio.channels.inbox;
    for who in [agent("helper", &["inbox"]), grace] {
        assert_eq!(inbox.list(&who, false).await.unwrap().len(), 1);
    }
    assert!(inbox.list(&rig.ada, false).await.unwrap().is_empty());
}

#[tokio::test]
async fn approval_spends_only_its_own_ask_and_the_other_goes_stale() {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    let first = waiting(&rig, &row).await;
    let second = asked(&rig, &helper(), &row, json!({"permission":"full","count":5}), json!({})).await;
    let watcher = asks(&rig).watch().await.unwrap();
    let mut events = rig.journal.follow(rig.journal.last_seq(), "record.ask.decided");
    // Even two writes within one millisecond have distinct revisions.
    assert_eq!(asks(&rig).decide(&rig.ada, &first.id, true, "").await.unwrap().status, "approved");
    hear(&mut events, 2).await;
    assert_eq!(asks(&rig).one(&second.id).await.unwrap().status, "stale");
    watcher.abort();
}

#[tokio::test]
async fn seven_days_end_an_ask_without_a_reader() {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    let watcher = asks(&rig).watch().await.unwrap();
    let mut events = rig.journal.follow(rig.journal.last_seq(), "record.ask.decided");
    let before = rig.clock.sleep_count();
    waiting(&rig, &row).await;
    tokio::time::timeout(Duration::from_secs(3), rig.clock.sleeps_started(before + 1)).await.unwrap();
    assert_eq!(rig.clock.sleeping(), 1);
    rig.clock.advance(Duration::from_millis(kernel::approvals::LASTS_MS as u64));
    hear(&mut events, 1).await;
    let events = rig.events("record.ask.decided").await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].data["status"], "expired");
    watcher.abort();
}

#[tokio::test]
async fn a_start_catches_an_edit_a_removal_or_seven_days_away() {
    for cause in ["edit", "remove", "expire"] {
        let rig = Rig::new().await;
        let row = workers(&rig).await;
        waiting(&rig, &row).await;
        match cause {
            "edit" => change(&rig, &row).await,
            "remove" => {
                rig.studio.records.remove(&row, &rig.ada, None).await.unwrap();
            }
            _ => rig.clock.advance(Duration::from_millis(kernel::approvals::LASTS_MS as u64)),
        }
        for _ in 0..2 {
            asks(&rig).settle().await.unwrap();
        }
        let events = rig.events("record.ask.decided").await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].data["status"], if cause == "expire" { "expired" } else { "stale" });
    }
}

#[tokio::test]
async fn twenty_stale_asks_leave_room_for_another() {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    for n in 0..20 {
        asked(&rig, &helper(), &row, json!({"permission":"full","count":n+10}), json!({})).await;
    }
    change(&rig, &row).await;
    waiting(&rig, &row).await;
}

#[tokio::test]
async fn the_boards_own_write_closes_a_card_ask() {
    let rig = Rig::new().await;
    workers(&rig).await;
    let board = &rig.studio.board;
    board
        .make("shop", vec!["ready".into(), "done".into()], studio::Store::Local, None, &rig.ada)
        .await
        .unwrap();
    let card = board.add("shop", "Basket", "", None, vec![], &rig.ada).await.unwrap();
    let ask = asked(
        &rig,
        &agent("helper", &["board:read", "records"]),
        &card.id,
        json!({"title":"Cart"}),
        json!({}),
    )
    .await;
    let watcher = asks(&rig).watch().await.unwrap();
    let mut events = rig.journal.follow(rig.journal.last_seq(), "record.ask.decided");
    rig.clock.advance(Duration::from_millis(1));
    board.update(&card.id, studio::Changes::of(data(json!({"title":"Other"}))), &rig.ada).await.unwrap();
    hear(&mut events, 1).await;
    assert_eq!(asks(&rig).one(&ask.id).await.unwrap().status, "stale");
    watcher.abort();
}

#[tokio::test]
async fn restoring_before_the_removal_is_heard_does_not_revive_the_ask() {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    let ask = waiting(&rig, &row).await;
    let trash = rig.studio.records.remove(&row, &rig.ada, None).await.unwrap().unwrap();
    let shop = rig.journal.records_of(Some("shop"));
    let entries = studio::trash::rows(&shop, Some(trash)).await.unwrap();
    rig.studio.collections.restore_record(&shop, &entries[0], &rig.ada).await.unwrap();
    asks(&rig).settle().await.unwrap();
    assert_eq!(asks(&rig).one(&ask.id).await.unwrap().status, "stale");
}

#[tokio::test]
async fn a_private_rows_removal_keeps_the_decision_private() {
    let rig = Rig::new().await;
    workers(&rig).await;
    let fields = json!({"title":{"type":"text","takes":"admin"}});
    let mut spec = Spec::read(&fields, &Value::Null, None).unwrap();
    spec.reads = Some("channels:read".into());
    rig.studio.collections.ensure("shop", "private", spec, None, &rig.ada).await.unwrap();
    let row = rig
        .studio
        .records
        .add("shop", "private", data(json!({"title":"Door"})), &rig.ada, None)
        .await
        .unwrap();
    asked(&rig, &helper(), &row.id, json!({"title":"Window"}), json!({})).await;
    let watcher = asks(&rig).watch().await.unwrap();
    let mut events = rig.journal.follow(rig.journal.last_seq(), "record.ask.decided");
    rig.studio.records.remove(&row.id, &rig.ada, None).await.unwrap();
    hear(&mut events, 1).await;
    let event = &rig.events("record.ask.decided").await[0];
    assert!(rig.journal.may_tell(&helper(), event));
    assert!(!rig.journal.may_tell(&agent("other", &["records"]), event));
    watcher.abort();
}

#[tokio::test]
async fn asking_again_after_an_edit_gives_a_fresh_ask_that_alone_can_make_the_change() {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    let first = waiting(&rig, &row).await;
    change(&rig, &row).await;
    // No follower yet. Both rows still say waiting when the turn starts again.
    let second = waiting(&rig, &row).await;
    assert_ne!(second.id, first.id);
    assert_eq!(second.status, "waiting");
    assert_eq!(waiting(&rig, &row).await.id, second.id);
    assert_eq!(rig.events("record.asked").await.len(), 2);

    let service = asks(&rig);
    assert_eq!(service.shown(&rig.ada, &first.id).await.unwrap()["status"], "stale");
    let before = rig.events("record.updated").await.len();
    assert_eq!(service.decide(&rig.ada, &first.id, true, "").await.unwrap().status, "stale");
    assert_eq!(rig.events("record.updated").await.len(), before);
    assert_eq!(rig.studio.collections.record(&row).await.unwrap().1.data["permission"], "edit");
    for _ in 0..2 {
        assert_eq!(service.decide(&rig.ada, &second.id, true, "").await.unwrap().status, "approved");
    }
    let updates = rig.events("record.updated").await;
    assert_eq!(updates.len(), before + 1);
    assert_eq!(updates.last().unwrap().data["asked"], second.id);
    let (_, kept) = rig.studio.collections.record(&row).await.unwrap();
    assert_eq!(kept.data["permission"], "full");
    assert_eq!(kept.data["count"], 3);
    assert_eq!(service.one(&first.id).await.unwrap().status, "stale");
}

#[tokio::test]
async fn asking_before_or_after_the_follower_closes_the_old_ask_gives_the_same_fresh_ask() {
    for caught_up in [false, true] {
        let rig = Rig::new().await;
        let row = workers(&rig).await;
        let first = waiting(&rig, &row).await;
        let mut events = rig.journal.follow(rig.journal.last_seq(), "record.ask.decided");
        let (watcher, second) = if caught_up {
            let watcher = asks(&rig).watch().await.unwrap();
            change(&rig, &row).await;
            hear(&mut events, 1).await;
            (watcher, waiting(&rig, &row).await)
        } else {
            // Start the follower late so the retry certainly beats it.
            change(&rig, &row).await;
            let second = waiting(&rig, &row).await;
            let watcher = asks(&rig).watch().await.unwrap();
            hear(&mut events, 1).await;
            (watcher, second)
        };
        assert_ne!(second.id, first.id);
        assert_eq!(second.status, "waiting");
        assert_eq!(asks(&rig).one(&first.id).await.unwrap().status, "stale");
        assert_eq!(waiting(&rig, &row).await.id, second.id);
        assert_eq!(rig.events("record.asked").await.len(), 2);
        let before = rig.events("record.updated").await.len();
        assert_eq!(asks(&rig).decide(&rig.ada, &second.id, true, "").await.unwrap().status, "approved");
        assert_eq!(rig.events("record.updated").await.len(), before + 1);
        watcher.abort();
    }
}

#[tokio::test]
async fn asking_again_after_seven_days_gives_a_fresh_ask_before_the_old_one_is_closed() {
    let rig = Rig::new().await;
    let row = workers(&rig).await;
    let first = waiting(&rig, &row).await;
    rig.clock.advance(Duration::from_secs(7 * 24 * 60 * 60 + 1));
    let second = waiting(&rig, &row).await;
    assert_ne!(second.id, first.id);
    assert_eq!(second.status, "waiting");
    assert_eq!(asks(&rig).shown(&rig.ada, &first.id).await.unwrap()["status"], "expired");
    assert_eq!(waiting(&rig, &row).await.id, second.id);
    assert_eq!(rig.events("record.asked").await.len(), 2);
}

#[tokio::test]
async fn an_old_ask_cannot_give_a_fleet_row_a_bad_folder_on_approval() {
    let rig = Rig::new().await;
    workers(&rig).await;
    let fields = json!({
        "title": {"type":"text"},
        "reads": {"type":"list", "takes":"shell"},
        "changes": {"type":"list", "takes":"shell"},
    });
    let team = Spec::read(&fields, &Value::Null, None).unwrap().taking(Some("agents:write")).unwrap();
    rig.studio.collections.ensure("shop", "agents", team, None, &rig.ada).await.unwrap();
    let records = &rig.studio.records;
    let row = records.add("shop", "agents", data(json!({"title":"reviewer"})), &rig.ada, None).await.unwrap();
    let mut accepted = Vec::new();
    for field in ["reads", "changes"] {
        let ask = asked(&rig, &helper(), &row.id, json!({field:["~/tools"]}), json!({})).await;
        // Leave a waiting ask as a daemon from before the check could have kept it.
        let id = ask.id.clone();
        let changed = rig
            .journal
            .records_of(Some("shop"))
            .db()
            .call(move |connection| {
                connection.execute(
                    "UPDATE asked SET cells = json_set(cells, '$[0].after', json_array('tools')) WHERE id = ?1",
                    [id],
                )
            })
            .await
            .unwrap();
        assert_eq!(changed, 1);
        match asks(&rig).decide(&rig.ada, &ask.id, true, "").await {
            Ok(_) => accepted.push(field),
            Err(error) => {
                assert_eq!(error.kind, ErrorKind::Invalid, "{error}");
                for word in [field, "`tools`", "/opt/tools", "~/.cargo"] {
                    assert!(error.message.contains(word), "{error}");
                }
            }
        }
    }
    assert!(accepted.is_empty(), "{accepted:?}");
    assert_eq!(records.get(&row.id, &rig.ada).await.unwrap().data, row.data);
    assert!(rig.events("record.ask.approved").await.is_empty());
}
