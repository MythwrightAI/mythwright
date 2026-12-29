//! The commit a decision names, as it is read and as it is held.

use kernel::ErrorKind;
use kernel::looked::{Looked, named};
use serde_json::{Value, json};

const ONE: &str = "1111111111111111111111111111111111111111";
const TWO: &str = "2222222222222222222222222222222222222222";

#[test]
fn a_commit_is_named_by_its_whole_id_or_not_at_all() {
    let long = "a".repeat(64);
    for (said, read) in [
        (None, None),
        (Some(Value::Null), None),
        (Some(json!(ONE)), Some(ONE.to_string())),
        (Some(json!(format!(" {ONE}\n"))), Some(ONE.to_string())),
        (Some(json!("ABCDEF1111111111111111111111111111111111")), Some(format!("abcdef{}", &ONE[6..]))),
        (Some(json!(long)), Some(long.clone())),
    ] {
        assert_eq!(named(said.as_ref()).unwrap(), read, "{said:?}");
    }
    for said in [json!(""), json!("1111111"), json!("main"), json!(format!("{}g", &ONE[1..])), json!(7)] {
        let refused = named(Some(&said)).unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Invalid, "{said}");
        assert!(refused.message.contains("by its whole id"), "{refused}");
    }
}

#[test]
fn a_decision_holds_only_while_the_branch_is_at_the_commit_looked_at() {
    let looked = |now: &str| Looked { seen: ONE.into(), now: now.into() };
    looked(ONE).holds("shop-1").unwrap();
    for (now, says) in [(TWO, "its branch is at 2222222222 now"), ("", "it has no branch now")] {
        let refused = looked(now).holds("shop-1").unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Conflict);
        for part in ["`shop-1` was looked at as of 1111111111", says, "Look at it again"] {
            assert!(refused.message.contains(part), "{refused}");
        }
    }
}
