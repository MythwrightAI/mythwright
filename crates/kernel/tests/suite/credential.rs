//! What git is answered when it asks who a remote is reached as (`kernel::git::answer`, `mw credential`).

use kernel::git::answer;

const ASKED: &str = "protocol=https\nhost=example.org\n";

#[test]
fn the_key_is_given_to_the_remote_it_is_for_and_to_nothing_else() {
    let remote = Some("https://example.org/shop.git");
    assert_eq!(answer(ASKED, Some("k-1"), remote).unwrap(), "username=token\npassword=k-1\n");
    // Who it is given as: as git asks, else as the address names, else the usual.
    let named = Some("https://bot@example.org/shop.git");
    assert_eq!(answer(ASKED, Some("k-1"), named).unwrap(), "username=bot\npassword=k-1\n");
    let asked = format!("{ASKED}username=ci\n");
    assert_eq!(answer(&asked, Some("k-1"), named).unwrap(), "username=ci\npassword=k-1\n");
    // No key handed: nothing said. Another host, a remote not understood, a key of two lines: refused.
    assert_eq!(answer(ASKED, None, remote).unwrap(), "");
    assert!(
        answer("protocol=https\nhost=elsewhere.org\n", Some("k-1"), remote)
            .unwrap_err()
            .contains("It was not given")
    );
    assert!(answer(ASKED, Some("k-1"), Some("git@example.org:shop.git")).is_err());
    assert!(answer(ASKED, Some("k-1\nmore"), remote).unwrap_err().contains("more than one line"));
}
