//! An ask an agent made in a turn of its own in a channel (`place.own`),
//! answered there by the factory's bot though the agent may not write in
//! channels: only while it is in the channel, opens its project and
//! nothing archived it, and never for what the agent took back itself
//! or what went stale, which it can bring about.

use kernel::Principal;
use serde_json::json;
use studio::CredentialKind;
use talk::Channels;
use talk::kept::Reader;
use told::Ask;

use crate::asks::{asked, asks, workers};
use crate::{Rig, agent};

/// An agent that may write records and nothing of the channels.
fn quiet() -> Principal {
    agent("helper", &["projects:read", "records"])
}

fn own() -> Reader {
    Channels::daemon("a test reads what the bot said and changes who is in a channel")
}

/// Has the helper hold `scopes` and nothing more.
async fn holding(rig: &Rig, scopes: &[&str]) {
    let identity = &rig.studio.identity;
    identity.revoke_subject(CredentialKind::Agent, "helper").await.unwrap();
    let scopes = scopes.iter().map(|scope| scope.to_string()).collect();
    identity.issue(CredentialKind::Agent, "helper", "helper", Some(scopes)).await.unwrap();
}

/// The shop's workers, with the helper holding what [`quiet`] says and in a
/// channel of the shop's: the row, the channel and a message said there.
async fn asked_there(rig: &Rig, kept: bool) -> (String, String, String) {
    let row = workers(rig).await;
    holding(rig, &["projects:read", "records"]).await;
    let channels = &rig.studio.channels;
    let channel = match kept {
        true => channels.create_kept("Hiring", Some("shop"), "", &rig.ada).await.unwrap(),
        false => channels.create("work", Some("shop"), "", &rig.ada).await.unwrap(),
    };
    channels.bring_asked(&own(), &channel.id, "helper").await.unwrap();
    let said = channels.post(&channel.id, &rig.ada, "@helper we need more hands", None).await.unwrap();
    (row, channel.id, said.id)
}

/// The change asked for in a turn of the helper's own, in that thread.
async fn from_its_turn(rig: &Rig, row: &str, channel: &str, thread: &str) -> Ask {
    let place = json!({ "channel": channel, "thread": thread, "own": true });
    asked(rig, &quiet(), row, json!({ "permission": "full" }), place).await
}

/// How much was said in the channel, its threads counted.
async fn said_in(rig: &Rig, channel: &str) -> usize {
    let messages = rig.studio.channels.messages(&own(), channel, None, 50).await.unwrap();
    messages.iter().map(|message| 1 + message.replies as usize).sum()
}

async fn boxed(rig: &Rig) -> Vec<String> {
    let lines = rig.studio.channels.inbox.list(&agent("helper", &["inbox"]), false).await.unwrap();
    lines.into_iter().filter_map(|line| line.says).collect()
}

#[tokio::test]
async fn an_ask_from_an_agents_own_turn_is_answered_once_where_it_was_asked_with_no_scope_of_the_channels() {
    for kept in [false, true] {
        let rig = Rig::new().await;
        let (row, channel, thread) = asked_there(&rig, kept).await;
        let ask = from_its_turn(&rig, &row, &channel, &thread).await;
        asks(&rig).decide(&rig.ada, &ask.id, true, "").await.unwrap();
        // What is owed is done once, however often a start looks.
        for _ in 0..2 {
            asks(&rig).settle().await.unwrap();
        }
        assert_eq!(boxed(&rig).await, Vec::<String>::new(), "kept: {kept}");
        let under = rig.studio.channels.thread(&own(), &thread).await.unwrap();
        let told: Vec<&str> = under.iter().skip(1).map(|message| message.body.as_str()).collect();
        assert_eq!(told, [format!("@helper Ada approved your change of {row}, and it is made.").as_str()]);
        assert_eq!(said_in(&rig, &channel).await, 2, "and nowhere else in it");
    }
}

#[tokio::test]
async fn an_agent_no_longer_there_or_a_channel_archived_since_has_the_answer_go_to_its_inbox() {
    for since in ["taken out", "archived", "its project closed to it"] {
        let rig = Rig::new().await;
        let (row, channel, thread) = asked_there(&rig, false).await;
        let ask = from_its_turn(&rig, &row, &channel, &thread).await;
        let channels = &rig.studio.channels;
        match since {
            "taken out" => channels.leave(&own(), &channel, "agent:helper").await.unwrap(),
            "archived" => {
                channels.archive(&own(), &channel, &rig.ada).await.unwrap();
            }
            _ => rig.studio.identity.unname_member("shop", "agent:helper", &rig.ada).await.unwrap(),
        }
        asks(&rig).decide(&rig.ada, &ask.id, false, "not today").await.unwrap();
        assert_eq!(boxed(&rig).await, [format!("Ada declined your change of {row}: not today.")], "{since}");
        assert_eq!(said_in(&rig, &channel).await, 1, "{since}: nothing is said there");
    }
}

#[tokio::test]
async fn an_ask_an_agent_takes_back_itself_is_said_in_the_channel_only_where_it_may_write_there() {
    for (writes, said) in [(false, 1), (true, 2)] {
        let rig = Rig::new().await;
        let (row, channel, thread) = asked_there(&rig, false).await;
        if writes {
            holding(&rig, &["projects:read", "records", "channels"]).await;
        }
        let ask = from_its_turn(&rig, &row, &channel, &thread).await;
        assert_eq!(asks(&rig).withdraw(&quiet(), &ask.id).await.unwrap().status, "withdrawn");
        assert_eq!(said_in(&rig, &channel).await, said, "writes: {writes}");
    }
}

/// It can bring that about itself, by changing the record it asked about: whoever did, it is told so alike.
#[tokio::test]
async fn an_ask_that_goes_stale_is_said_in_the_channel_only_where_its_asker_may_write_there() {
    for (writes, itself) in [(false, true), (false, false), (true, true), (true, false)] {
        let rig = Rig::new().await;
        let (row, channel, thread) = asked_there(&rig, false).await;
        if writes {
            holding(&rig, &["projects:read", "records", "channels"]).await;
        }
        let ask = from_its_turn(&rig, &row, &channel, &thread).await;
        let count = json!({ "count": 2 }).as_object().cloned().unwrap();
        let by = if itself { quiet() } else { rig.ada.clone() };
        let came = asks(&rig).ask(&by, &row, count, "", None, json!({})).await.unwrap();
        assert!(matches!(came, told::Came::Made(_)), "{came:?}");
        // What follows the writes does this as it hears of one, and a start does.
        asks(&rig).settle().await.unwrap();
        assert_eq!(asks(&rig).one(&ask.id).await.unwrap().status, "stale");

        let says = format!(
            "Your change of {row} was not made: the record was changed since you asked. Ask again if it is still \
             wanted."
        );
        let under = rig.studio.channels.thread(&own(), &thread).await.unwrap();
        let told: Vec<String> = under.into_iter().skip(1).map(|message| message.body).collect();
        let (there, inbox) = match writes {
            true => (vec![format!("@helper {says}")], vec![]),
            false => (vec![], vec![says]),
        };
        assert_eq!((told, boxed(&rig).await), (there, inbox), "writes: {writes}, itself: {itself}");
        assert_eq!(said_in(&rig, &channel).await, 1 + usize::from(writes), "and nowhere else in it");
    }
}

/// An ask that waits answers the same change asked again, wherever from: with the why and the place of the first.
#[tokio::test]
async fn the_same_change_asked_again_while_it_waits_is_the_first_ask_with_its_own_why() {
    let rig = Rig::new().await;
    let (row, channel, thread) = asked_there(&rig, false).await;
    // Outside a turn first, and then in one.
    let first = asked(&rig, &quiet(), &row, json!({ "permission": "full" }), json!({})).await;
    let set = json!({ "permission": "full" }).as_object().cloned().unwrap();
    let place = json!({ "channel": channel, "thread": thread, "own": true });
    let again = asks(&rig).ask(&quiet(), &row, set, "another why", None, place).await.unwrap();
    let told::Came::Asked(again) = again else { panic!("expected it to be asked, got {again:?}") };
    assert_eq!((again.id, again.why, again.place), (first.id, first.why, json!({})));
}

/// What was asked before asks kept a mark, or names a channel from outside a turn, is held to `channels:write`.
#[tokio::test]
async fn an_ask_with_a_channel_and_no_mark_of_an_agent_that_may_not_write_there_goes_to_its_inbox() {
    let rig = Rig::new().await;
    let (row, channel, thread) = asked_there(&rig, false).await;
    let place = json!({ "channel": channel, "thread": thread });
    let ask = asked(&rig, &quiet(), &row, json!({ "permission": "full" }), place).await;
    asks(&rig).decide(&rig.ada, &ask.id, true, "").await.unwrap();
    assert_eq!(boxed(&rig).await, [format!("Ada approved your change of {row}, and it is made.")]);
    assert_eq!(said_in(&rig, &channel).await, 1);
}
