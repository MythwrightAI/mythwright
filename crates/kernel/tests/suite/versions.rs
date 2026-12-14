//! A package's version and what it needs of another's, as a table of cases.

use kernel::versions::{version, wanted};

#[test]
fn a_version_is_three_numbers_and_a_word_after_a_dash_comes_before_the_same_numbers_without_one() {
    let cases = [
        ("1.2.0", Some("1.2.0")),
        (" 0.5.10 ", Some("0.5.10")),
        ("1.2.0-rc1", Some("1.2.0-rc1")),
        ("1.2", None),
        ("1", None),
        ("1.2.x", None),
        ("v1.2.0", None),
        ("1.2.0-", None),
        ("", None),
    ];
    for (text, read) in cases {
        assert_eq!(version(text).ok().map(|one| one.to_string()).as_deref(), read, "{text:?}");
    }
    let order = ["0.9.9", "1.0.0-alpha", "1.0.0-beta", "1.0.0", "1.0.1", "1.10.0", "2.0.0"];
    for pair in order.windows(2) {
        assert!(version(pair[0]).unwrap() < version(pair[1]).unwrap(), "{} < {}", pair[0], pair[1]);
    }
    let said = version("1.2").unwrap_err();
    assert!(said.contains("three numbers with dots between, such as 1.2.0"), "{said}");
}

#[test]
fn what_is_wanted_is_comparisons_with_commas_between_each_of_which_must_hold() {
    let cases = [
        ("*", "0.0.1", true),
        (">= 1.2", "1.2.0", true),
        (">= 1.2", "1.1.9", false),
        (">=1.2, < 2", "1.9.9", true),
        (">=1.2, < 2", "2.0.0", false),
        ("> 1", "1.0.0", false),
        ("> 1", "1.0.1", true),
        ("<= 0.5", "0.5.0", true),
        ("<= 0.5", "0.5.1", false),
        ("= 1.2.3", "1.2.3", true),
        ("= 1.2.3", "1.2.4", false),
        (">= 0.5.0", "0.5.0-dev", false),
    ];
    for (text, of, meets) in cases {
        assert_eq!(wanted(text).unwrap().meets(&version(of).unwrap()), meets, "{of} against {text}");
    }
    for (text, says) in [
        ("1.2", "says no comparison"),
        (">= 1.2.3.4", "one to three numbers"),
        (">= 1.2,", "says no comparison"),
        ("~1.2", "says no comparison"),
    ] {
        let refused = wanted(text).unwrap_err();
        assert!(refused.contains(says), "{text}: {refused}");
    }
}
