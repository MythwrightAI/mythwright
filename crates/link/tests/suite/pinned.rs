//! The formats as bytes, pinned under `pinned/`. Each file was written once,
//! by the hand writing (`hand`), and is never written again: a change to one
//! is a change of what installations already say to each other and keep on
//! their disks, so it comes as a new version beside the old one, never in
//! its place. Each test makes the bytes again by hand and holds them to the
//! file, then hands the file's bytes, as an installation of before would
//! have sent or kept them, to today's `link`.

use link::kept::Seal;
use link::own::{Own, Said, fingerprint};
use link::sealed::{self, Kind};

use crate::hand::{self, Hand, Kem};
use crate::{DEVICE_SEED, HUB_SEED, counting, hex, installation, known_keys, scratch, unhex};

/// The bytes pinned as `name`.
fn file(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/suite/pinned/{name}.hex", env!("CARGO_MANIFEST_DIR"));
    unhex(&std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("{path}: {err}")))
}

/// Holds `made` to the bytes pinned as `name`, and gives the pinned bytes.
fn pinned(name: &str, made: &[u8]) -> Vec<u8> {
    let kept = file(name);
    assert_eq!(
        hex(made),
        hex(&kept),
        "{name} is not what was pinned: the format changed, which a new version does"
    );
    kept
}

/// The ephemeral keys of the pinned transcripts.
const DEVICE_EPHEMERAL: u8 = 0x41;
const HUB_EPHEMERAL: u8 = 0x61;

#[test]
fn the_lengths_numbers_and_words_of_the_formats_are_as_written() {
    assert_eq!(link::own::KEY, 32);
    assert_eq!(link::own::SECRET_FILE, "installation.secret");
    assert_eq!(sealed::DEVICE_AND_HUB, b"a device and its hub, version 1");
    assert_eq!(sealed::DEVICE_AND_HUB_2, b"a device and its hub, version 2");
    assert_eq!(sealed::PSK_SLOT, 2);
    assert_eq!((sealed::EK, sealed::CT), (1184, 1088), "ML-KEM-768's encapsulation key and ciphertext");
    assert_eq!(sealed::MAX_FRAME, 1_900_000);
    assert_eq!(sealed::MAX_SEALED, 1_901_023, "the most a reader of a link reads for one frame");
    assert_eq!(sealed::MAX_FIRST, 65535 - 32 - 48 - 16);
    assert_eq!(sealed::MAX_ANSWER, 65535 - 32 - 16);
    assert_eq!(sealed::MAX_HELLO2, sealed::MAX_FIRST - 1184);
    assert_eq!(sealed::LEAST_ANSWER2, 1088 + 32 + 16);
    let kinds = [Kind::Open, Kind::Report, Kind::Command, Kind::Ack].map(|kind| kind as u8);
    assert_eq!(kinds, [1, 2, 3, 4]);
}

#[test]
fn an_installations_secret_is_a_line_of_hex_and_its_keys_are_the_hash_of_their_purpose_and_it() {
    let (dir, own) = installation("secret", DEVICE_SEED);
    let seed = counting(DEVICE_SEED);
    let link = own.link().unwrap();
    let by_hand = hand::public_of(&hand::derived(&seed, hand::LINK_PURPOSE));
    assert_eq!(link.public, by_hand);
    pinned("device-public", &link.public);
    pinned("hub-public", &known_keys(HUB_SEED).public);
    pinned("device-fingerprint", fingerprint(&link.public).as_bytes());
    // What the command line proves it read the data folder with: the hash
    // of a key made for that alone and the nonce.
    let mut proof = sha2::Sha256::default();
    sha2::Digest::update(&mut proof, hand::derived(&seed, hand::OPENS_PURPOSE));
    sha2::Digest::update(&mut proof, b"a nonce");
    assert_eq!(own.proves("a nonce"), hex(&sha2::Digest::finalize(proof)));
    pinned("device-proves-a-nonce", &unhex(&own.proves("a nonce")));
    // The file as the daemon writes it, read again the same.
    let written = std::fs::read_to_string(dir.join(link::own::SECRET_FILE)).unwrap();
    assert_eq!(written, format!("{}\n", hex(&seed)));
    assert_eq!(Own::kept(&dir).unwrap().link().unwrap().public, link.public);
}

#[test]
fn the_number_a_first_message_carries_is_kept_as_a_decimal_line() {
    let dir = scratch("said");
    let file = dir.join("said");
    std::fs::write(&file, "41\n").unwrap();
    let said = Said::at(file.clone());
    assert_eq!(said.next(7).unwrap(), 42, "above the one kept, where that is above the time");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "42");
    assert_eq!(said.above(100, 7).unwrap(), 101, "above what the other side says it has taken");
    assert_eq!(said.next(5_000).unwrap(), 5_000, "never below the time");
    assert_eq!(Said::at(file).next(0).unwrap(), 5_001, "kept across a start");
}

#[test]
fn what_is_kept_sealed_is_its_mark_a_nonce_and_xchacha20_poly1305_under_the_at_rest_key_with_its_name() {
    use chacha20poly1305::aead::{Aead, KeyInit, Payload};
    let (_dir, own) = installation("kept", DEVICE_SEED);
    let key = hand::derived(&counting(DEVICE_SEED), hand::AT_REST_PURPOSE);
    let nonce = counting(0x81);
    let cipher = chacha20poly1305::XChaCha20Poly1305::new((&key).into());
    let body = cipher
        .encrypt(
            <&chacha20poly1305::XNonce>::try_from(&nonce[..24]).unwrap(),
            Payload { msg: b"a value kept", aad: b"a name".as_slice() },
        )
        .unwrap();
    let made = [&b"sealed 1\n"[..], &nonce[..24], &body].concat();
    let kept = pinned("kept-a-value", &made);
    assert!(Seal::is_sealed(&kept));
    let seal = own.at_rest();
    assert_eq!(seal.open("a name", &kept).unwrap(), b"a value kept");
    assert!(
        seal.open("another name", &kept).is_err(),
        "a value is opened only under the name it was kept as"
    );
    let other = installation("kept-other", HUB_SEED).1.at_rest();
    assert!(other.open("a name", &kept).is_err(), "nor by another installation");
}

#[test]
fn the_psk_of_version_2_is_the_hash_of_the_purpose_psk_the_shared_secret_and_the_ciphertext() {
    let psk = sealed::psk_of(sealed::DEVICE_AND_HUB_2, &counting(0xa1), &[0xc3; 1088]);
    pinned("psk", psk.as_slice());
}

/// The pinned version 1 transcript, made by hand on both sides: the first
/// message, the answer, and the session each side has.
fn transcript_1() -> (Vec<u8>, Vec<u8>, snow::StatelessTransportState, snow::StatelessTransportState) {
    let device = hand::derived(&counting(DEVICE_SEED), hand::LINK_PURPOSE);
    let hub = hand::derived(&counting(HUB_SEED), hand::LINK_PURPOSE);
    let mut devices = Hand::device(
        hand::IK,
        sealed::DEVICE_AND_HUB,
        &device,
        &hand::public_of(&hub),
        Some(&counting(DEVICE_EPHEMERAL)),
    );
    let mut hubs = Hand::hub(hand::IK, sealed::DEVICE_AND_HUB, &hub, Some(&counting(HUB_EPHEMERAL)));
    let first = devices.write(b"may I come in");
    assert_eq!(hubs.read(&first).unwrap(), b"may I come in");
    let answer = hubs.write(b"you may");
    assert_eq!(devices.read(&answer).unwrap(), b"you may");
    (first, answer, devices.done(), hubs.done())
}

#[test]
fn a_version_1_transcript_pinned_as_bytes_is_read_by_the_hub_of_today() {
    let (first, answer, devices, hubs) = transcript_1();
    let first = pinned("v1-first", &first);
    pinned("v1-answer", &answer);
    let report = pinned("v1-report", &hand::seal(&devices, 0, Kind::Report as u8, b"a report"));
    let ack = pinned("v1-ack", &hand::seal(&hubs, 0, Kind::Ack as u8, b"heard"));
    assert_eq!(hand::open(&hubs, &report), (0, Kind::Report as u8, b"a report".to_vec()));
    assert_eq!(hand::open(&devices, &ack), (0, Kind::Ack as u8, b"heard".to_vec()));

    let heard = sealed::hear(&known_keys(HUB_SEED), &first).unwrap();
    assert_eq!(heard.from, known_keys(DEVICE_SEED).public, "the hub learns the device's key from it");
    assert_eq!(heard.payload, b"may I come in");
}

/// The pinned version 2 transcript: the device's ML-KEM key pair and the
/// ciphertext the hub made for it are pinned too, as what the KEM was given.
fn transcript_2() -> (Vec<u8>, Vec<u8>, snow::StatelessTransportState, snow::StatelessTransportState) {
    let kem = Kem::of(&file("v2-kem-private"), &file("v2-kem-public"));
    let ct = file("v2-ciphertext");
    let device = hand::derived(&counting(DEVICE_SEED), hand::LINK_PURPOSE);
    let hub = hand::derived(&counting(HUB_SEED), hand::LINK_PURPOSE);
    let purpose = sealed::DEVICE_AND_HUB_2;
    let mut devices = Hand::device(
        hand::IK_PSK2,
        purpose,
        &device,
        &hand::public_of(&hub),
        Some(&counting(DEVICE_EPHEMERAL)),
    );
    let mut hubs = Hand::hub(hand::IK_PSK2, purpose, &hub, Some(&counting(HUB_EPHEMERAL)));
    let first = devices.write(&[&kem.public[..], b"may I come in"].concat());
    let said = hubs.read(&first).unwrap();
    assert_eq!((&said[..1184], &said[1184..]), (&kem.public[..], &b"may I come in"[..]));
    // ML-KEM's decapsulation is a function of the key and the ciphertext alone.
    let shared = pinned("v2-shared", &kem.shared(&ct));
    hubs.psk(purpose, &shared, &ct);
    let answer = [&ct[..], &hubs.write(b"you may")].concat();
    devices.psk(purpose, &shared, &answer[..1088]);
    assert_eq!(devices.read(&answer[1088..]).unwrap(), b"you may");
    (first, answer, devices.done(), hubs.done())
}

#[test]
fn a_version_2_transcript_pinned_as_bytes_is_read_by_the_hub_of_today() {
    let (first, answer, devices, hubs) = transcript_2();
    let first = pinned("v2-first", &first);
    pinned("v2-answer", &answer);
    let report = pinned("v2-report", &hand::seal(&devices, 0, Kind::Report as u8, b"a report"));
    assert_eq!(hand::open(&hubs, &report), (0, Kind::Report as u8, b"a report".to_vec()));

    let heard = sealed::hear2(&known_keys(HUB_SEED), &first).unwrap();
    assert_eq!(heard.from, known_keys(DEVICE_SEED).public);
    assert_eq!(heard.payload, b"may I come in", "the encapsulation key is taken off the front");
}

#[test]
fn the_engine_and_owner_proofs_are_not_interchangeable() {
    let (_, own) = installation("engine", DEVICE_SEED);
    let (_, other) = installation("other-engine", DEVICE_SEED);
    let nonce = "local-engine/one";
    assert_eq!(own.proves_engine(nonce), other.proves_engine(nonce));
    assert_ne!(own.proves_engine(nonce), other.proves(nonce));
    assert_ne!(own.proves(nonce), other.proves_engine(nonce));
}
