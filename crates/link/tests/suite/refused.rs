//! Nothing changed on the way is taken: a frame with any byte altered, a
//! frame cut, its records dropped, moved or added, a frame taken twice or
//! after one sealed later, and a handshake's message with any byte altered.

use link::sealed::{self, Kind, Session};

use crate::{HUB_SEED, fresh_keys, known_keys, unhex};

fn shaken() -> (Session, Session) {
    let (device, hub) = (fresh_keys("device"), fresh_keys("hub"));
    let offer = sealed::offer(&device, &hub.public, b"").unwrap();
    let (hubs, answer) = sealed::hear(&hub, &offer.message).unwrap().answer(b"").unwrap();
    (offer.accept(&answer).unwrap().0, hubs)
}

/// The records of a sealed frame, each whole with its head.
fn records(frame: &[u8]) -> Vec<Vec<u8>> {
    let mut rest = frame;
    let mut out = Vec::new();
    while !rest.is_empty() {
        let length = 10 + u16::from_be_bytes([rest[8], rest[9]]) as usize;
        out.push(rest[..length].to_vec());
        rest = &rest[length..];
    }
    out
}

#[test]
fn a_frame_with_any_byte_altered_is_refused_and_the_session_takes_the_frame_whole_after() {
    let (devices, hubs) = shaken();
    let (_, frame) = devices.seal(Kind::Report, b"what was reported").unwrap();
    for at in 0..frame.len() {
        for bit in [0x01, 0x80] {
            let mut altered = frame.clone();
            altered[at] ^= bit;
            assert!(
                hubs.open_any(Kind::Report, &altered).is_err(),
                "byte {at} altered by {bit:#x} was taken"
            );
        }
    }
    assert_eq!(hubs.open_next(Kind::Report, &frame).unwrap().1, b"what was reported");
}

#[test]
fn a_frame_of_several_records_cut_short_or_with_records_dropped_moved_added_or_altered_is_refused() {
    let (devices, hubs) = shaken();
    let content: Vec<u8> = (0..150_000).map(|index| (index % 253) as u8).collect();
    let (_, frame) = devices.seal(Kind::Report, &content).unwrap();
    let parts = records(&frame);
    assert_eq!(parts.len(), 3);
    let (_, other) = devices.seal(Kind::Report, &content).unwrap();
    let others = records(&other);
    let joined = |parts: &[&Vec<u8>]| parts.iter().flat_map(|part| part.iter().copied()).collect::<Vec<u8>>();
    let refused = [
        ("cut short", frame[..frame.len() - 1].to_vec()),
        ("only its head", frame[..9].to_vec()),
        ("the last record dropped", joined(&[&parts[0], &parts[1]])),
        ("a middle record dropped", joined(&[&parts[0], &parts[2]])),
        ("two records moved", joined(&[&parts[0], &parts[2], &parts[1]])),
        ("a record said twice", joined(&[&parts[0], &parts[1], &parts[1], &parts[2]])),
        ("a record of another frame added", joined(&[&parts[0], &parts[1], &parts[2], &others[0]])),
        ("a record of another frame in its place", joined(&[&parts[0], &others[1], &parts[2]])),
        ("a record that continues it, alone", parts[1].clone()),
        ("nothing", vec![]),
    ];
    for (what, altered) in refused {
        assert!(hubs.open_any(Kind::Report, &altered).is_err(), "a frame with {what} was taken");
    }
    // A byte altered in each record's number, length, body and tag.
    let mut start = 0;
    for part in &parts {
        for at in [0, 7, 8, 9, 10, 500, part.len() - 1] {
            let mut altered = frame.clone();
            altered[start + at] ^= 0x01;
            assert!(hubs.open_any(Kind::Report, &altered).is_err(), "byte {} altered was taken", start + at);
        }
        start += part.len();
    }
    assert_eq!(hubs.open_next(Kind::Report, &frame).unwrap().1, content);
}

#[test]
fn a_frame_is_taken_only_as_its_kind_only_once_and_never_after_one_sealed_later() {
    let (devices, hubs) = shaken();
    let (_, early) = devices.seal(Kind::Report, b"early").unwrap();
    let (_, late) = devices.seal(Kind::Report, b"late").unwrap();
    assert!(hubs.open_next(Kind::Open, &early).is_err(), "a report taken where a link is opened");
    assert_eq!(hubs.open_next(Kind::Report, &late).unwrap().1, b"late");
    assert!(hubs.open_next(Kind::Report, &late).is_err(), "a frame taken twice");
    assert!(hubs.open_next(Kind::Report, &early).is_err(), "a frame taken after one sealed later");
    let (_, theirs) = shaken().0.seal(Kind::Report, b"of another session").unwrap();
    assert!(hubs.open_any(Kind::Report, &theirs).is_err(), "a frame of another session was taken");
    assert!(devices.open_any(Kind::Report, &late).is_err(), "a side took what it sealed itself");
}

#[test]
fn a_first_message_pinned_with_any_byte_altered_is_not_heard_in_either_version() {
    let hub = known_keys(HUB_SEED);
    for (name, version_2) in [("v1-first", false), ("v2-first", true)] {
        let path = format!("{}/tests/suite/pinned/{name}.hex", env!("CARGO_MANIFEST_DIR"));
        let first = unhex(&std::fs::read_to_string(path).unwrap());
        for at in 0..first.len() {
            let mut altered = first.clone();
            altered[at] ^= 0x01;
            let heard = match version_2 {
                false => sealed::hear(&hub, &altered).map(|heard| heard.payload),
                true => sealed::hear2(&hub, &altered).map(|heard| heard.payload),
            };
            assert!(heard.is_err(), "{name} with byte {at} altered was heard");
        }
    }
}

#[test]
fn an_answer_with_any_byte_altered_is_not_taken_in_either_version() {
    let (device, hub) = (fresh_keys("device"), fresh_keys("hub"));
    let (_, answer) = sealed::hear(&hub, &sealed::offer(&device, &hub.public, b"").unwrap().message)
        .unwrap()
        .answer(b"you may")
        .unwrap();
    for at in 0..answer.len() {
        let offer = sealed::offer(&device, &hub.public, b"").unwrap();
        let (_, mut answer) = sealed::hear(&hub, &offer.message).unwrap().answer(b"you may").unwrap();
        answer[at] ^= 0x01;
        assert!(offer.accept(&answer).is_err(), "a version 1 answer with byte {at} altered was taken");
    }
    // Version 2's answer is the ciphertext and then the hub's half: a byte of
    // each part, and each end, altered.
    let ends =
        [0, 1, sealed::CT - 1, sealed::CT, sealed::CT + 31, sealed::CT + 32, sealed::LEAST_ANSWER2 + 6];
    for at in ends {
        let offer = sealed::offer2(&device, &hub.public, b"").unwrap();
        let (_, mut answer) = sealed::hear2(&hub, &offer.message).unwrap().answer(b"you may").unwrap();
        answer[at] ^= 0x01;
        assert!(offer.accept(&answer).is_err(), "a version 2 answer with byte {at} altered was taken");
    }
}
