//! The two versions of the handshake never take one another's messages, nor
//! one made for another purpose: an installation of one version and one of
//! the other are refused in so many words, never read wrongly. That what an
//! installation of before said is still read today is `pinned`.

use link::sealed;

use crate::fresh_keys;

#[test]
fn a_first_message_of_either_version_is_not_heard_as_one_of_the_other() {
    let (device, hub) = (fresh_keys("device"), fresh_keys("hub"));
    let first = sealed::offer(&device, &hub.public, &[0u8; 1300]).unwrap();
    assert!(sealed::hear2(&hub, &first.message).is_err(), "a version 1 first message heard in version 2");
    let second = sealed::offer2(&device, &hub.public, b"hello").unwrap();
    assert!(sealed::hear(&hub, &second.message).is_err(), "a version 2 first message heard in version 1");
}

#[test]
fn an_answer_of_either_version_is_not_taken_by_a_device_of_the_other() {
    let (device, hub) = (fresh_keys("device"), fresh_keys("hub"));
    // A version 1 answer long enough to be read as version 2's.
    let offer = sealed::offer(&device, &hub.public, b"").unwrap();
    let (_, old) = sealed::hear(&hub, &offer.message).unwrap().answer(&[1u8; 1200]).unwrap();
    let offer2 = sealed::offer2(&device, &hub.public, b"").unwrap();
    assert!(offer2.accept(&old).is_err(), "a version 2 device took a version 1 answer");

    let offer2 = sealed::offer2(&device, &hub.public, b"").unwrap();
    let (_, new) = sealed::hear2(&hub, &offer2.message).unwrap().answer(b"").unwrap();
    let offer = sealed::offer(&device, &hub.public, b"").unwrap();
    assert!(offer.accept(&new).is_err(), "a version 1 device took a version 2 answer");
}

#[test]
fn a_first_message_made_for_another_purpose_is_not_heard_as_a_devices_and_the_other_way() {
    let (device, hub) = (fresh_keys("device"), fresh_keys("hub"));
    let other = sealed::offer_for(b"another pair, version 1", &device, &hub.public, b"").unwrap();
    assert!(sealed::hear(&hub, &other.message).is_err());
    assert!(sealed::hear_for(b"another pair, version 1", &hub, &other.message).is_ok());
    let devices = sealed::offer(&device, &hub.public, b"").unwrap();
    assert!(sealed::hear_for(b"another pair, version 1", &hub, &devices.message).is_err());
    let other2 = sealed::offer2_for(b"another pair, version 2", &device, &hub.public, b"").unwrap();
    assert!(sealed::hear2(&hub, &other2.message).is_err());
    assert!(sealed::hear2_for(b"another pair, version 2", &hub, &other2.message).is_ok());
}

#[test]
fn a_first_message_for_another_hub_is_not_heard() {
    let (device, hub, another) = (fresh_keys("device"), fresh_keys("hub"), fresh_keys("another"));
    let first = sealed::offer(&device, &hub.public, b"").unwrap();
    assert!(sealed::hear(&another, &first.message).is_err());
    let second = sealed::offer2(&device, &hub.public, b"").unwrap();
    assert!(sealed::hear2(&another, &second.message).is_err());
}
