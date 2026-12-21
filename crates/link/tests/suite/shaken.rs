//! A handshake and a session both ways: `link` on both sides, and `link` on
//! either side with the hand writing on the other, in each version; then
//! frames each way, of one record and of several.

use link::own::Keys;
use link::sealed::{self, Kind, Session};
use snow::StatelessTransportState;

use crate::hand::{self, Hand, Kem};
use crate::{DEVICE_SEED, HUB_SEED, counting, fresh_keys, known_keys};

/// More than one record carries: four records' worth, the last part short.
fn long() -> Vec<u8> {
    (0..3 * hand::PART + 1234).map(|index| (index % 251) as u8).collect()
}

/// Frames of one record and of several, sealed by `link` on one side and
/// opened by the hand writing on the other, and back.
fn both_ways(ours: &Session, theirs: &StatelessTransportState, ours_says: Kind, theirs_says: Kind) {
    for content in [b"a few words".to_vec(), long()] {
        let (first, frame) = ours.seal(ours_says, &content).unwrap();
        assert_eq!(hand::open(theirs, &frame), (first, ours_says as u8, content.clone()));
    }
    let mut next = 0;
    for content in [b"back".to_vec(), long(), b"and again".to_vec()] {
        let frame = hand::seal(theirs, next, theirs_says as u8, &content);
        let (first, said) = ours.open_next(theirs_says, &frame).unwrap();
        assert_eq!((first, said), (next, content.clone()));
        // A frame takes a number for each of its records.
        next += (3 + content.len()).div_ceil(hand::PART).max(1) as u64;
    }
}

fn private(seed: u8) -> [u8; 32] {
    hand::derived(&counting(seed), hand::LINK_PURPOSE)
}

#[test]
fn two_installations_of_today_shake_hands_in_either_version_and_talk_both_ways() {
    let (device, hub) = (fresh_keys("device"), fresh_keys("hub"));
    let ways: [(Session, Session); 2] = [
        {
            let offer = sealed::offer(&device, &hub.public, b"hello").unwrap();
            let heard = sealed::hear(&hub, &offer.message).unwrap();
            assert_eq!((heard.from, heard.payload.as_slice()), (device.public, &b"hello"[..]));
            let (hubs, answer) = heard.answer(b"welcome").unwrap();
            let (devices, said) = offer.accept(&answer).unwrap();
            assert_eq!(said, b"welcome");
            (devices, hubs)
        },
        {
            let offer = sealed::offer2(&device, &hub.public, b"hello").unwrap();
            let heard = sealed::hear2(&hub, &offer.message).unwrap();
            assert_eq!((heard.from, heard.payload.as_slice()), (device.public, &b"hello"[..]));
            let (hubs, answer) = heard.answer(b"welcome").unwrap();
            let (devices, said) = offer.accept(&answer).unwrap();
            assert_eq!(said, b"welcome");
            (devices, hubs)
        },
    ];
    for (devices, hubs) in ways {
        for (kind, content) in
            [(Kind::Open, b"open".to_vec()), (Kind::Report, long()), (Kind::Report, vec![])]
        {
            let (first, frame) = devices.seal(kind, &content).unwrap();
            assert_eq!(hubs.open_next(kind, &frame).unwrap(), (first, content));
        }
        for (kind, content) in [(Kind::Command, long()), (Kind::Ack, b"ok".to_vec())] {
            let (first, frame) = hubs.seal(kind, &content).unwrap();
            assert_eq!(devices.open_next(kind, &frame).unwrap(), (first, content));
        }
        let most = vec![7u8; sealed::MAX_FRAME];
        let (_, frame) = devices.seal(Kind::Report, &most).unwrap();
        assert!(
            frame.len() <= sealed::MAX_SEALED,
            "a reader that reads MAX_SEALED reads the longest frame whole"
        );
        assert_eq!(hubs.open_next(Kind::Report, &frame).unwrap().1, most);
    }
}

#[test]
fn a_hub_of_today_and_a_device_written_by_hand_shake_hands_in_version_1_and_talk_both_ways() {
    let hub = fresh_keys("hub");
    let mut device = Hand::device(hand::IK, sealed::DEVICE_AND_HUB, &private(DEVICE_SEED), &hub.public, None);
    let heard = sealed::hear(&hub, &device.write(b"by hand")).unwrap();
    assert_eq!((heard.from, heard.payload.as_slice()), (known_keys(DEVICE_SEED).public, &b"by hand"[..]));
    let (hubs, answer) = heard.answer(b"welcome").unwrap();
    assert_eq!(device.read(&answer).unwrap(), b"welcome");
    both_ways(&hubs, &device.done(), Kind::Command, Kind::Report);
}

#[test]
fn a_device_of_today_and_a_hub_written_by_hand_shake_hands_in_version_1_and_talk_both_ways() {
    let device = fresh_keys("device");
    let hub_private = private(HUB_SEED);
    let offer = sealed::offer(&device, &hand::public_of(&hub_private), b"hello").unwrap();
    let mut hub = Hand::hub(hand::IK, sealed::DEVICE_AND_HUB, &hub_private, None);
    assert_eq!(hub.read(&offer.message).unwrap(), b"hello");
    assert_eq!(hub.state.get_remote_static().unwrap(), device.public);
    let (devices, said) = offer.accept(&hub.write(b"by hand")).unwrap();
    assert_eq!(said, b"by hand");
    both_ways(&devices, &hub.done(), Kind::Report, Kind::Command);
}

#[test]
fn a_hub_of_today_and_a_device_written_by_hand_shake_hands_in_version_2_and_talk_both_ways() {
    let hub = fresh_keys("hub");
    let kem = Kem::fresh();
    let purpose = sealed::DEVICE_AND_HUB_2;
    let mut device = Hand::device(hand::IK_PSK2, purpose, &private(DEVICE_SEED), &hub.public, None);
    let heard = sealed::hear2(&hub, &device.write(&[&kem.public[..], b"by hand"].concat())).unwrap();
    assert_eq!(heard.payload, b"by hand");
    let (hubs, answer) = heard.answer(b"welcome").unwrap();
    let (ct, rest) = answer.split_at(sealed::CT);
    device.psk(purpose, &kem.shared(ct), ct);
    assert_eq!(device.read(rest).unwrap(), b"welcome");
    both_ways(&hubs, &device.done(), Kind::Command, Kind::Report);
}

#[test]
fn a_device_of_today_and_a_hub_written_by_hand_shake_hands_in_version_2_and_talk_both_ways() {
    let device = fresh_keys("device");
    let hub_private = private(HUB_SEED);
    let purpose = sealed::DEVICE_AND_HUB_2;
    let offer = sealed::offer2(&device, &hand::public_of(&hub_private), b"hello").unwrap();
    let mut hub = Hand::hub(hand::IK_PSK2, purpose, &hub_private, None);
    let said = hub.read(&offer.message).unwrap();
    let (ek, hello) = said.split_at(sealed::EK);
    assert_eq!(hello, b"hello");
    let (ct, shared) = hand::encapsulated(ek);
    hub.psk(purpose, &shared, &ct);
    let answer = [&ct[..], &hub.write(b"by hand")].concat();
    let (devices, said) = offer.accept(&answer).unwrap();
    assert_eq!(said, b"by hand");
    both_ways(&devices, &hub.done(), Kind::Report, Kind::Command);
}

/// The device of the pinned transcripts, which says exactly the pinned first message again.
fn device_of_before(pattern: &str, purpose: &[u8], hub: &Keys) -> Hand {
    Hand::device(pattern, purpose, &private(DEVICE_SEED), &hub.public, Some(&counting(0x41)))
}

#[test]
fn a_device_of_before_whose_first_message_is_pinned_finishes_with_a_hub_of_today_in_either_version() {
    let hub = known_keys(HUB_SEED);
    let pinned = |name: &str| {
        let path = format!("{}/tests/suite/pinned/{name}.hex", env!("CARGO_MANIFEST_DIR"));
        crate::unhex(&std::fs::read_to_string(path).unwrap())
    };

    let mut device = device_of_before(hand::IK, sealed::DEVICE_AND_HUB, &hub);
    let first = device.write(b"may I come in");
    assert_eq!(first, pinned("v1-first"));
    let (hubs, answer) = sealed::hear(&hub, &first).unwrap().answer(b"you may").unwrap();
    assert_eq!(device.read(&answer).unwrap(), b"you may");
    both_ways(&hubs, &device.done(), Kind::Command, Kind::Report);

    let kem = Kem::of(&pinned("v2-kem-private"), &pinned("v2-kem-public"));
    let purpose = sealed::DEVICE_AND_HUB_2;
    let mut device = device_of_before(hand::IK_PSK2, purpose, &hub);
    let first = device.write(&[&kem.public[..], b"may I come in"].concat());
    assert_eq!(first, pinned("v2-first"));
    let (hubs, answer) = sealed::hear2(&hub, &first).unwrap().answer(b"you may").unwrap();
    let (ct, rest) = answer.split_at(sealed::CT);
    device.psk(purpose, &kem.shared(ct), ct);
    assert_eq!(device.read(rest).unwrap(), b"you may");
    both_ways(&hubs, &device.done(), Kind::Command, Kind::Report);
}
