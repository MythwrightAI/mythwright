//! A block's hidden tests (`ran::tested`): kept beside its page, run after
//! the block as one program, counted, and read through one door, for
//! whoever may change the page. A reader runs a challenge against them and
//! is told how many passed and what failed, never a line of them, by any
//! route: the page, its record, its file, a search, the kept run, what is
//! said of it.
#![cfg(unix)]

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::coderuns::{page, ready, run, runners_package};

/// What only the tests say: found nowhere a reader is shown anything.
const MARK: &str = "kept-from-readers-5521";

/// A challenge: write `rate`, its starter returning nought.
const CHALLENGE: &str =
    "# Rates\n\nWrite `rate(d)`, twice `d`.\n\n```python tests=rate\ndef rate(d):\n    return 0\n```\n";

/// Tests that print a line each, as TAP does.
fn counted_tests() -> String {
    format!(
        "def check(name, got, want):\n    print(('ok - ' if got == want else 'not ok - ') + name + ('' if got == want else f': got {{got}}, want {{want}}'))\n\nprint('1..3')  # {MARK}\ncheck('rate(1) is 2', rate(1), 2)\ncheck('rate(2) is 4', rate(2), 4)\ncheck('rate(0) is 0', rate(0), 0)\n"
    )
}

async fn key(rig: &Rig, scopes: &[&str]) -> String {
    let made = rig.send("/api/credentials", json!({ "name": "reader", "scopes": scopes })).await;
    made["token"].as_str().unwrap().to_string()
}

async fn keep(rig: &Rig, page: &str, tests: &str) -> Value {
    let body = json!({ "page": page, "name": "rate", "tests": tests });
    let (status, kept) = rig.call(Method::PUT, "/api/code/tests", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    kept
}

#[tokio::test]
async fn a_blocks_hidden_tests_run_after_it_and_say_how_many_passed_and_what_each_that_failed_said() {
    let Some(rig) = ready(&["python"]).await else { return };
    let page = page(&rig, "Rates", CHALLENGE).await;
    let mark = rig.mark();
    let kept = keep(&rig, &page, &counted_tests()).await;
    assert_eq!(kept["kept"], true, "{kept}");
    let said = rig.event("code.tests", |event| event.seq > mark).await;
    assert_eq!((said.data["name"].as_str(), said.data["kept"].as_bool()), (Some("rate"), Some(true)));
    assert!(!said.data.to_string().contains(MARK), "what is said of them is no word of them");

    // The starter, as the page keeps it: one of three.
    let ran = run(&rig, json!({ "page": page, "block": 0 })).await;
    let tests = &ran["run"]["outcome"]["tests"];
    assert_eq!(
        (tests["name"].as_str(), tests["passed"].as_u64(), tests["total"].as_u64()),
        (Some("rate"), Some(1), Some(3)),
        "{ran}"
    );
    assert_eq!(
        tests["failed"],
        json!(["rate(1) is 2: got 0, want 2", "rate(2) is 4: got 0, want 4"]),
        "{ran}"
    );
    // The run kept is of the block alone: the tests are no part of its code.
    assert_eq!(ran["run"]["code"], "def rate(d):\n    return 0", "{ran}");

    // A solution, as it is being written: every one.
    let solved =
        run(&rig, json!({ "page": page, "block": 0, "code": "def rate(d):\n    return 2 * d" })).await;
    let tests = &solved["run"]["outcome"]["tests"];
    assert_eq!(
        (tests["passed"].as_u64(), tests["total"].as_u64(), tests["failed"].clone()),
        (Some(3), Some(3), json!([])),
        "{solved}"
    );

    // Tests that print nothing of their own are one test, passed where the program ends well; failed, its message.
    keep(&rig, &page, &format!("assert rate(2) == 4, 'rate(2) should be 4'  # {MARK}\n")).await;
    let failed = run(&rig, json!({ "page": page, "block": 0 })).await;
    let outcome = &failed["run"]["outcome"];
    assert_eq!(
        (outcome["tests"]["passed"].as_u64(), outcome["tests"]["total"].as_u64()),
        (Some(0), Some(1)),
        "{failed}"
    );
    assert_eq!(outcome["tests"]["failed"], json!(["AssertionError: rate(2) should be 4"]), "{failed}");
    let errors = outcome["errors"].as_str().unwrap();
    assert!(
        errors.contains(ran::tested::HIDDEN_LINE) && !errors.contains(MARK),
        "the traceback's line of source is hidden: {errors}"
    );

    // Taken away, the block runs alone.
    keep(&rig, &page, "").await;
    let alone = run(&rig, json!({ "page": page, "block": 0 })).await;
    assert!(alone["run"]["outcome"]["tests"].is_null(), "{alone}");
}

#[tokio::test]
async fn hidden_tests_are_read_and_kept_only_by_whoever_may_change_the_page_and_go_out_through_no_other_door()
{
    let Some(rig) = ready(&["python"]).await else { return };
    let page = page(&rig, "Rates", CHALLENGE).await;
    let id = page.strip_prefix("topic:").unwrap().to_string();
    keep(&rig, &page, &format!("assert rate(2) == 4, 'rate(2) should be 4'  # {MARK}\n")).await;
    // The owner, who may change the page, reads them.
    let read = rig.read(&format!("/api/code/tests?page={page}")).await;
    assert!(read["tests"][0]["tests"].as_str().unwrap().contains(MARK), "{read}");

    // A reader who may run blocks and read everything, and change nothing.
    let package = runners_package(&rig, "packages").await.unwrap();
    let using = format!("extensions:{package}");
    let reader = key(&rig, &["records:read", "projects:read", "channels:read", using.as_str()]).await;
    let as_reader = |path: String| {
        let (rig, reader) = (&rig, reader.clone());
        async move { rig.call(Method::GET, &path, Some(&reader), None).await }
    };
    let (status, refused) = as_reader(format!("/api/code/tests?page={page}")).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused.to_string().contains("whoever may change the page"), "{refused}");
    let body = json!({ "page": page, "name": "rate", "tests": "assert True" });
    let (status, refused) = rig.call(Method::PUT, "/api/code/tests", Some(&reader), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");

    // They run the challenge, and are told how it went and not a line of the tests.
    let body = json!({ "page": page, "block": 0, "allow": ["theirs"] });
    let (status, ran) = rig.call(Method::POST, "/api/code/run", Some(&reader), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{ran}");
    assert_eq!(
        ran["run"]["outcome"]["tests"]["failed"],
        json!(["AssertionError: rate(2) should be 4"]),
        "{ran}"
    );

    // Nothing of them by any door the page goes out through.
    rig.node().app.studio.search.catch_up().await.unwrap();
    for path in [
        format!("/api/pages/{id}"),
        format!("/api/pages/{id}/revisions"),
        format!("/api/records/{id}"),
        format!("/api/code/runs?page={page}"),
        format!("/api/search?q={MARK}"),
        "/api/pages".to_string(),
        "/api/events/recent?limit=200".to_string(),
    ] {
        let (status, answer) = as_reader(path.clone()).await;
        assert!(!answer.to_string().contains(MARK), "{path} ({status}) said the tests: {answer}");
    }
    let (_, found) = as_reader(format!("/api/search?q={MARK}")).await;
    assert!(!found.to_string().contains(&id), "a search for the tests' words finds no page: {found}");
}

#[tokio::test]
async fn a_documents_hidden_tests_are_kept_beside_its_file_and_never_written_into_it() {
    let Some(rig) = ready(&["python"]).await else { return };
    rig.send("/api/projects", json!({ "name": "learn", "set_up": false })).await;
    let written = json!({ "path": "docs/practice/rates.md", "content": CHALLENGE });
    let (status, said) =
        rig.call(Method::PUT, "/api/projects/learn/file", Some(&rig.token), Some(written)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let page = "file:learn:docs/practice/rates.md";
    keep(&rig, page, &counted_tests()).await;
    let ran = run(&rig, json!({ "page": page, "block": 0, "code": "def rate(d):\n    return 2 * d" })).await;
    assert_eq!(ran["run"]["outcome"]["tests"]["passed"], 3, "{ran}");
    // The file is the challenge as it was written, to anybody who reads the project's files.
    let reader = key(&rig, &["projects:read", "records:read"]).await;
    let (status, file) = rig
        .call(Method::GET, "/api/projects/learn/file?path=docs/practice/rates.md", Some(&reader), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{file}");
    assert_eq!(file["content"], CHALLENGE, "{file}");
    let on_disk = std::fs::read_to_string(
        rig.node().app.studio.projects.dir_of("learn").unwrap().join("docs/practice/rates.md"),
    )
    .unwrap();
    assert!(!on_disk.contains(MARK), "{on_disk}");
    let (status, refused) =
        rig.call(Method::GET, &format!("/api/code/tests?page={page}"), Some(&reader), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}
