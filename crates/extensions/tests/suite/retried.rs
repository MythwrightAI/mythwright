//! When a turn that failed is tried once more (`agent.retry`, card 644):
//! a package says the files its program reads as it starts and the words
//! it says of one it could not read, and a failure is one of those where
//! it came soon and names one of the files with one of the words. A table
//! of cases, and what a manifest that says it wrongly is told.

use extensions::retried::Cause;
use extensions::{Extension, Failure};

/// A manifest of a program there is not, saying `retry` under `agent`.
fn manifest(retry: &str) -> String {
    format!(
        "extension: flaky\ntitle: Flaky\ndescription: Not a real agent.\nagent:\n  program: flaky\n  \
         input: ${{ turn.prompt }}\n  output:\n    - when: ${{ event.text != null }}\n      reply: ${{ event.text }}\n{retry}"
    )
}

fn failure(message: &str, stderr: &str) -> Failure {
    Failure { message: message.into(), stderr: stderr.into(), ..Failure::default() }
}

#[test]
fn a_failure_is_tried_again_where_it_came_soon_and_names_one_of_its_files_as_unreadable() {
    let retry = "  retry:\n    files: [\".flaky.json\", \".flaky/settings.json\", \"settings.json\"]\n    \
                 says: [\"is empty\", \"Unexpected end of JSON\"]\n    within: 5s\n    after: 250ms\n";
    let extension = Extension::load(&manifest(retry)).unwrap_or_else(|wrong| panic!("{wrong:#?}"));
    let retry = extension.retry.as_ref().expect("it says when");
    assert_eq!(retry.after().as_millis(), 250);
    let cases: [(&str, Failure, i64, Option<&str>); 9] = [
        (
            "named and said empty",
            failure("`flaky` ended (exit 1) without a result: .flaky.json is empty", ""),
            300,
            Some(".flaky.json"),
        ),
        (
            "said on standard error",
            failure(
                "`flaky` ended (exit 1)",
                "SyntaxError: Unexpected end of JSON input in /home/a/.flaky.json",
            ),
            10,
            Some(".flaky.json"),
        ),
        ("in any case", failure("/HOME/A/.FLAKY.JSON IS EMPTY", ""), 10, Some(".flaky.json")),
        (
            "the longest file named",
            failure("/home/a/.flaky/settings.json is empty", ""),
            10,
            Some(".flaky/settings.json"),
        ),
        ("at the edge of soon", failure(".flaky.json is empty", ""), 5_000, Some(".flaky.json")),
        ("too late", failure(".flaky.json is empty", ""), 5_001, None),
        ("no file of its own", failure("/etc/hosts is empty", ""), 10, None),
        ("its file, but not unreadable", failure(".flaky.json says the model is unknown", ""), 10, None),
        ("nothing said", failure("", ""), 10, None),
    ];
    for (said, failed, took, file) in cases {
        assert_eq!(retry.met(&failed, took), file.map(|name| Cause::File(name.into())), "{said}");
    }
}

#[test]
fn a_package_that_says_nothing_of_it_never_tries_again_and_one_that_says_it_wrongly_is_told() {
    let extension = Extension::load(&manifest("")).unwrap();
    assert!(extension.retry.is_none());
    // The usual waits, where it says only what to look for.
    let plain = Extension::load(&manifest("  retry:\n    files: [a.json]\n    says: [empty]\n")).unwrap();
    assert_eq!(plain.retry.unwrap().after().as_secs(), 2);
    let cases = [
        ("  retry:\n    says: [empty]\n", "`agent.retry.files` is needed"),
        ("  retry:\n    files: []\n    says: [empty]\n", "`agent.retry.files` is empty"),
        ("  retry:\n    files: a.json\n    says: [empty]\n", "`agent.retry.files` must be a list"),
        ("  retry:\n    files: [a.json]\n    says: [empty]\n    after: soon\n", "`agent.retry.after`"),
        (
            "  retry:\n    files: [a.json]\n    says: [empty]\n    within: 0s\n",
            "`agent.retry.within` must be longer than nothing",
        ),
        (
            "  retry:\n    files: [a.json]\n    says: [empty]\n    times: 3\n",
            "`agent.retry.times` is not a known field",
        ),
    ];
    for (retry, wanted) in cases {
        let wrong = Extension::load(&manifest(retry)).err().unwrap_or_else(|| panic!("{retry} was taken"));
        assert!(wrong.iter().any(|one| one.contains(wanted)), "{retry}: {wrong:#?}");
    }
}

#[test]
fn a_renewal_failure_needs_no_file_and_can_come_long_after_startup() {
    let rules = "  retry:\n    renewal: [\"Could not renew\"]\n    files: [a.json]\n    says: [empty]\n";
    let retry = Extension::load(&manifest(rules)).unwrap().retry.unwrap();
    let expired = failure("session expired: could not renew", "");
    assert_eq!(retry.met(&expired, 10_000), Some(Cause::Renewal));
    assert_eq!(retry.met(&expired, 2_760_118), Some(Cause::Renewal));
    assert_eq!(retry.met(&failure("", "COULD NOT RENEW"), 1), Some(Cause::Renewal));
    assert_eq!(retry.met(&failure("session expired", ""), 1), None);
    assert_eq!(retry.met(&failure("empty a.json", ""), 1), Some(Cause::File("a.json".into())));
    assert!(Extension::load(&manifest("  retry:\n    renewal: []\n")).is_err());
}
