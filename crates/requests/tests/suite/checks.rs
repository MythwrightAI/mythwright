//! What a saved request checks of an answer: each check read from its
//! line, a path into JSON, and what came of each on an answer.

use requests::checks::{Answer, Check, Is, Status, Step, at, check, passed, path, read, run, same};
use serde_json::json;

const BODY: &str = r#"{"data": {"title": "Pack an order", "n": 5, "labels": ["red", "blue"], "a key": null}, "id": "shop-12"}"#;

fn answer(status: u16, ms: u64) -> Answer<'static> {
    Answer { status, ms, body: BODY }
}

#[test]
fn a_check_is_read_from_its_line() {
    assert_eq!(check("status is 200").unwrap(), Check::Status(Status::Exactly(200)));
    assert_eq!(check("Status 404").unwrap(), Check::Status(Status::Exactly(404)));
    assert_eq!(check("status is 2xx").unwrap(), Check::Status(Status::Of(2)));
    assert_eq!(check("within 500 ms").unwrap(), Check::Within(500));
    assert_eq!(check("within 500ms").unwrap(), Check::Within(500));
    assert_eq!(check("within 2 s").unwrap(), Check::Within(2000));
    assert_eq!(
        check(r#"$.data.title equals "Pack an order""#).unwrap(),
        Check::Value {
            path: vec![Step::Key("data".into()), Step::Key("title".into())],
            written: "$.data.title".into(),
            is: Is::Equals(json!("Pack an order")),
        }
    );
    // What is not JSON is text, as it is written.
    assert!(
        matches!(check("$.id equals shop-12").unwrap(), Check::Value { is: Is::Equals(value), .. } if value == json!("shop-12"))
    );
    assert!(
        matches!(check("$.data.n equals 5").unwrap(), Check::Value { is: Is::Equals(value), .. } if value == json!(5))
    );
    assert!(matches!(check(r#"$["a key"] exists"#).unwrap(), Check::Value { is: Is::Exists, .. }));
    assert!(matches!(check(r"$.id matches ^shop-\d+$").unwrap(), Check::Value { is: Is::Matches(_), .. }));
}

#[test]
fn a_line_that_is_no_check_is_refused_by_what_it_says() {
    for (wrong, says) in [
        ("status is", "say one status"),
        ("status is 700", "is no status"),
        ("status is 6xx", "is no status"),
        ("within soon", "is no time to be answered in"),
        ("within 0 ms", "is no time to be answered in"),
        ("$.id", "after a path comes"),
        ("$.id equals", "after a path comes"),
        ("$.id resembles x", "after a path comes"),
        ("$.id matches (", "is no pattern"),
        ("$..id exists", "is no path"),
        ("$.list[x] exists", "is no path"),
        ("the answer is good", "is no check"),
    ] {
        let refused = check(wrong).unwrap_err().message;
        assert!(refused.contains(says), "{wrong}: {refused}");
    }
    // Lines of nothing are passed over; one that is no check refuses them all.
    assert_eq!(read("\nstatus is 200\n\n within 9 ms \n").unwrap().len(), 2);
    assert!(read("status is 200\nnonsense").is_err());
}

#[test]
fn a_path_goes_by_keys_places_and_quoted_keys() {
    assert_eq!(path("$").unwrap(), vec![]);
    assert_eq!(
        path(r#"$.data.labels[1]["a \"b\""]"#).unwrap(),
        vec![Step::Key("data".into()), Step::Key("labels".into()), Step::At(1), Step::Key("a \"b\"".into())]
    );
    let body: serde_json::Value = serde_json::from_str(BODY).unwrap();
    assert_eq!(at(&body, &path("$.data.labels[1]").unwrap()), Some(&json!("blue")));
    assert_eq!(at(&body, &path(r#"$.data["a key"]"#).unwrap()), Some(&json!(null)));
    assert_eq!(at(&body, &path("$.data.labels[2]").unwrap()), None);
    assert_eq!(at(&body, &path("$.id.more").unwrap()), None);
    for wrong in ["data.title", "$.", "$[", "$[\"open", "$x"] {
        assert!(path(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn a_number_is_the_same_number_however_it_is_written() {
    assert!(same(&json!(5), &json!(5.0)));
    assert!(same(&json!({"a": [1, 2.0]}), &json!({"a": [1.0, 2]})));
    assert!(!same(&json!("5"), &json!(5)));
    assert!(!same(&json!([1]), &json!([1, 2])));
}

#[test]
fn each_check_passes_or_says_what_was_found_instead() {
    let lines = "status is 200\nstatus is 2xx\n$.data.title equals \"Pack an order\"\n$.data.n equals 5.0\n\
                 $.data.labels[0] exists\n$.id matches ^shop-\\d+$\nwithin 500 ms";
    let came = run(lines, answer(200, 120)).unwrap();
    assert_eq!(came.len(), 7);
    assert!(came.iter().all(|one| one.passed), "{came:?}");
    assert_eq!(passed(&came), Some(true));
    assert_eq!(came[0].line(), "passed: status is 200");

    let came = run(lines, answer(404, 900)).unwrap();
    assert_eq!(came[0].line(), "failed: status is 200: it was 404");
    assert_eq!(came[1].line(), "failed: status is 2xx: it was 404");
    assert_eq!(came[6].line(), "failed: within 500 ms: it took 900 ms");
    assert_eq!(passed(&came), Some(false));

    let wrong =
        run("$.data.title equals \"Ship it\"\n$.data.gone exists\n$.data.n matches ^9", answer(200, 1))
            .unwrap();
    assert_eq!(wrong[0].line(), "failed: $.data.title equals \"Ship it\": it was \"Pack an order\"");
    assert_eq!(wrong[1].line(), "failed: $.data.gone exists: nothing is at `$.data.gone`");
    assert_eq!(wrong[2].line(), "failed: $.data.n matches ^9: it was 5");
    // Nothing that is not JSON has a value at a path; checking nothing passes nothing.
    let text = Answer { status: 200, ms: 1, body: "plain words" };
    assert_eq!(
        run("$.id exists", text).unwrap()[0].line(),
        "failed: $.id exists: what came back is not JSON"
    );
    assert_eq!(passed(&run("", text).unwrap()), None);
}
