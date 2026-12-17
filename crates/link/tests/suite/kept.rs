//! What an installation keeps secret, sealed where it is kept: opened by
//! the installation that sealed it, under the name it was kept as, whole.

use link::kept::Seal;

use crate::{DEVICE_SEED, HUB_SEED, installation};

#[test]
fn a_value_sealed_opens_for_its_installation_under_its_name_and_nothing_altered_opens() {
    let (_dir, own) = installation("kept", DEVICE_SEED);
    let seal = own.at_rest();
    let sealed = seal.seal("a name", b"a value").unwrap();
    assert!(Seal::is_sealed(&sealed));
    assert!(!Seal::is_sealed(b"a value written as it is"));
    assert!(!sealed.windows(7).any(|window| window == b"a value"), "the value shows through");
    assert_ne!(seal.seal("a name", b"a value").unwrap(), sealed, "each sealing has a nonce of its own");
    assert_eq!(seal.open("a name", &sealed).unwrap(), b"a value");
    for at in 0..sealed.len() {
        let mut altered = sealed.clone();
        altered[at] ^= 0x01;
        assert!(seal.open("a name", &altered).is_err(), "byte {at} altered opened");
    }
    assert!(seal.open("a name", &sealed[..sealed.len() - 1]).is_err());
    let why = seal.open("another name", &sealed).unwrap_err();
    assert!(why.message.contains("does not open"), "{why}");
    assert!(installation("kept-other", HUB_SEED).1.at_rest().open("a name", &sealed).is_err());
}
