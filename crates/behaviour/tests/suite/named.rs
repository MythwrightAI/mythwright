//! How a behaviour is named where a text would be, and kept as a source.

use behaviour::{named, of_source, split};

#[test]
fn a_behaviour_is_named_by_its_name_and_version_and_kept_as_a_source_saying_so() {
    assert_eq!(named("std/review", "12"), "std/review@12");
    let cases = [
        ("std/review@12", Some(("std/review", "12"))),
        ("council@4a1c", Some(("council", "4a1c"))),
        ("std/review", None),
        ("@12", None),
        ("std/review@", None),
    ];
    for (written, meant) in cases {
        assert_eq!(split(written), meant, "{written}");
    }
    assert_eq!(of_source("behaviour:std/review@12"), Some(("std/review", "12")));
    assert_eq!(of_source("blueprint: std/review"), None);
}
