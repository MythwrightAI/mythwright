//! Version 2 of the link between a device and its hub (card 969, `docs/design/pqlink.md` §3): known before the join
//! by the invitation, sticky once told on both sides, never fallen back from, and let back to version 1 at the device
//! alone. A hub of a program from before version 2 is shown by this program answering as one would
//! (`Gateway::as_before_version_2`); the upgrade play shows the program from before itself.

use std::net::IpAddr;
use std::sync::atomic::Ordering;

use gateway::door::{Hello, Welcome};
use gateway::own::{Keys, Own};
use gateway::sealed;
use gateway::{Invitation, Shut};

use crate::{Rig, ada};

/// The device's record of its hub, as it keeps it.
fn membership(rig: &Rig) -> serde_json::Value {
    let saved = std::fs::read_to_string(rig.member.dir.join("gateway").join("hub.json")).unwrap();
    serde_json::from_str(&saved).unwrap()
}

/// The version the hub has its member `builder-1` at.
async fn hub_has(rig: &Rig) -> Option<u8> {
    let devices = rig.hub.gateway.devices().await.unwrap();
    devices.iter().find(|device| device.name == "builder-1").and_then(|device| device.link)
}

/// Handshakes the member began in version 1 and in version 2, as the wire carried them.
fn shaken(rig: &Rig) -> (usize, usize) {
    let (all, two) = (rig.wire.attempts.load(Ordering::SeqCst), rig.wire.seconds.load(Ordering::SeqCst));
    (all - two, two)
}

/// The member's keys, as whoever held them could speak for it.
fn member_keys(rig: &Rig) -> Keys {
    Own::open(&rig.member.dir).unwrap().link().unwrap()
}

#[tokio::test]
async fn a_device_whose_invitation_says_version_2_joins_in_it_and_both_sides_keep_to_it() {
    let rig = Rig::apart().await;
    assert_eq!(Invitation::read(&rig.invitation).unwrap().links, vec![1, 2], "the invitation says it");
    rig.link(vec!["*".into()]).await;
    assert_eq!(shaken(&rig).0, 0, "no handshake in version 1, the join's included");
    assert!(shaken(&rig).1 >= 1);
    assert_eq!(rig.member.gateway.link_version(), 2);
    assert_eq!(membership(&rig)["link"], 2, "kept in its record of the hub");
    assert_eq!(hub_has(&rig).await, Some(2), "the hub keeps it as a member of version 2");
    assert_eq!(rig.member.gateway.uplink().unwrap().link, 2, "and says so");
}

#[tokio::test]
async fn a_device_with_an_invitation_from_before_is_told_by_the_hubs_answer_and_links_again_at_once_in_version_2()
 {
    let rig = Rig::apart().await;
    let mut before = Invitation::read(&rig.invitation).unwrap();
    before.links.clear();
    rig.member.gateway.join(&before.written(), Some(vec!["*".into()]), &ada()).await.unwrap();
    rig.until_linked().await;
    let (one, two) = shaken(&rig);
    assert_eq!(one, 1, "the join in version 1, whose sealed answer said the hub has version 2");
    assert!(two >= 1, "and at once again in version 2");
    assert_eq!(rig.member.gateway.link_version(), 2);
    assert_eq!(membership(&rig)["link"], 2);
    assert_eq!(hub_has(&rig).await, Some(2));
    assert_eq!(rig.hub.topics("device.added").await.len(), 1, "let in once, by the one invitation");
}

#[tokio::test]
async fn a_device_never_told_keeps_to_version_1_with_a_hub_from_before_and_links() {
    let rig = Rig::apart().await;
    rig.hub.gateway.as_before_version_2(true);
    let invited = rig.hub.gateway.invite("builder-1", None, vec!["http://hub".into()], &ada()).await.unwrap();
    assert!(
        Invitation::read(&invited.invitation).unwrap().links.is_empty(),
        "a hub from before says nothing of it"
    );
    rig.member.gateway.join(&invited.invitation, Some(vec!["*".into()]), &ada()).await.unwrap();
    rig.until_linked().await;
    assert_eq!(shaken(&rig).1, 0, "version 2 is not tried where it was never said");
    assert_eq!(rig.member.gateway.link_version(), 1);
    assert_eq!(hub_has(&rig).await, Some(1));
}

#[tokio::test]
async fn a_told_device_refuses_a_hub_that_does_not_answer_version_2_and_is_let_back_to_version_1_at_the_device_alone()
 {
    let rig = Rig::linked().await;
    // The hub is put back on a program from before version 2, and the link is made again.
    rig.hub.gateway.as_before_version_2(true);
    let (one_before, _) = shaken(&rig);
    rig.wire.cut();
    rig.wire.restore();
    let told = || rig.member.gateway.uplink().and_then(|link| link.status.error).unwrap_or_default();
    rig.until("the member to find no version 2 there", || told().contains("did not answer in version 2"))
        .await;
    assert!(told().contains("devices hub --link 1") || told().contains("device hub --link 1"), "{}", told());
    assert!(!rig.member.gateway.uplink().unwrap().status.connected);
    assert_eq!(shaken(&rig).0, one_before, "never fallen back from to version 1 by itself");
    assert_eq!(rig.member.gateway.link_version(), 2, "nor lowered by anything the way said");

    // Said at the device, by whoever manages it: version 1 again, while the hub has no version 2.
    assert_eq!(rig.member.gateway.link_in(1, &ada()).await.unwrap(), 1);
    assert_eq!(membership(&rig)["link"].as_u64().unwrap_or(1), 1);
    rig.until_linked().await;
    assert_eq!(rig.member.gateway.link_version(), 1);
    assert_eq!(rig.member.topics("device.link.version").await.len(), 1);
    // The hub upgraded again: its sealed answer tells the device, which goes to version 2 at once.
    rig.hub.gateway.as_before_version_2(false);
    rig.wire.cut();
    rig.wire.restore();
    rig.until("the member to go to version 2 again", || rig.member.gateway.link_version() == 2).await;
    rig.until_linked().await;
    assert!(
        rig.member.gateway.link_in(2, &ada()).await.is_err(),
        "version 2 is gone to by itself, never said"
    );
}

/// A version 1 hello from `keys`, saying `hello`, read by the hub from `from`: the session's name and the answer.
async fn version_1(rig: &Rig, keys: &Keys, hello: &Hello, from: IpAddr) -> Result<(Vec<u8>, Welcome), Shut> {
    let hub = Invitation::read(&rig.invitation).unwrap().hub_key();
    let offer = sealed::offer(keys, &hub, &serde_json::to_vec(hello).unwrap()).unwrap();
    let answer = rig.hub.gateway.hello(&offer.message, from).await?;
    let (_, said) = offer.accept(&answer[16..]).expect("the hub's own answer");
    Ok((answer[..16].to_vec(), serde_json::from_slice(&said).unwrap()))
}

#[tokio::test]
async fn a_hub_answers_version_1_from_a_member_of_version_2_with_its_versions_sealed_and_never_lets_it_in_by_it()
 {
    let rig = Rig::linked().await;
    let keys = member_keys(&rig);
    let secret = Invitation::read(&rig.invitation).unwrap().secret;
    let number = rig.member.journal.now_ms() as u64 + 400 * 24 * 3600 * 1000;
    let hello = Hello { invitation: Some(secret.clone()), number };
    let from: IpAddr = [203, 0, 113, 90].into();
    let (name, welcome) = version_1(&rig, &keys, &hello, from).await.unwrap();
    assert!(!welcome.ok, "not let in by version 1");
    assert_eq!(name, vec![0u8; 16], "and no session made for it");
    assert_eq!(welcome.links, vec![1, 2], "told, sealed, the versions the hub has");
    let why = welcome.error.unwrap_or_default();
    assert!(why.contains("let in by version 2 alone") && why.contains("device remove builder-1"), "{why}");
    assert_eq!(rig.hub.topics("device.added").await.len(), 1, "nothing let in and nothing spent again");
    assert_eq!(hub_has(&rig).await, Some(2));
    // Said again by whoever saw it: turned away as anything said before is.
    let (_, again) = version_1(&rig, &keys, &hello, from).await.unwrap();
    assert!(again.above.is_some(), "{:?}", again.error);

    // The device itself, let to version 1 at its end, is told by that answer and goes to version 2 with no re-join.
    rig.member.gateway.link_in(1, &ada()).await.unwrap();
    rig.wire.cut();
    rig.wire.restore();
    rig.until("the member to go to version 2 again", || rig.member.gateway.link_version() == 2).await;
    rig.until_linked().await;
    assert_eq!(rig.hub.topics("device.added").await.len(), 1);
}

#[tokio::test]
async fn a_version_2_hello_that_is_not_read_is_counted_and_from_one_place_put_off_before_anything_is_encapsulated()
 {
    let rig = Rig::apart().await;
    let from: IpAddr = [203, 0, 113, 91].into();
    for _ in 0..5 {
        let refused = rig.hub.gateway.hello2(b"not a handshake", from).await.unwrap_err();
        assert!(matches!(refused, Shut::Unread(_)), "{refused:?}");
    }
    let put_off = rig.hub.gateway.hello2(b"not a handshake", from).await.unwrap_err();
    assert!(matches!(put_off, Shut::Later { .. }), "{put_off:?}");
}

#[tokio::test]
async fn a_stranger_in_version_2_is_told_it_is_unknown_sealed_and_counted() {
    let rig = Rig::apart().await;
    let stranger = Own::open(&rig.member.dir.join("stranger")).unwrap().link().unwrap();
    let hub = Invitation::read(&rig.invitation).unwrap().hub_key();
    let from: IpAddr = [203, 0, 113, 92].into();
    let mut answered = 0;
    for number in 1..=6u64 {
        let said = serde_json::to_vec(&Hello { invitation: None, number }).unwrap();
        let offer = sealed::offer2(&stranger, &hub, &said).unwrap();
        match rig.hub.gateway.hello2(&offer.message, from).await {
            Ok(answer) => {
                let (_, said) = offer.accept(&answer[16..]).unwrap();
                let welcome: Welcome = serde_json::from_slice(&said).unwrap();
                assert!(!welcome.ok && welcome.unknown, "{:?}", welcome.error);
                answered += 1;
            }
            Err(Shut::Later { .. }) => break,
            Err(other) => panic!("{other:?}"),
        }
    }
    assert_eq!(answered, 5, "answered, each an encapsulation, until the place is put off");
}
