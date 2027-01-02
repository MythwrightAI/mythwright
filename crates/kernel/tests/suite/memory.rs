//! What a factory's limits on memory come to: what somebody says read and said back, the usual for a machine, and what
//! is held of both.

use kernel::memory::{Held, LEAST, Limit, Past, Said, amount, held, sentence, size, usual};
use serde_json::json;

const MB: u64 = 1024 * 1024;
const GB: u64 = 1024 * MB;

#[test]
fn an_amount_is_read_as_a_person_writes_it_and_said_back_so_that_it_reads_the_same() {
    let cases = [
        ("12 GB", 12 * GB, "12 GB"),
        ("12gb", 12 * GB, "12 GB"),
        ("1.5 GiB", GB + 512 * MB, "1.5 GB"),
        ("800 MB", 800 * MB, "800 MB"),
        ("1300M", 1300 * MB, "1300 MB"),
        ("20g", 20 * GB, "20 GB"),
        ("1024 MB", GB, "1 GB"),
    ];
    for (said, bytes, back) in cases {
        assert_eq!(amount(said), Ok(bytes), "{said}");
        assert_eq!(size(bytes), back, "{said}");
        assert_eq!(amount(&size(bytes)), Ok(bytes), "{said}: said back, it reads the same");
    }
    for wrong in ["", "much", "12", "GB", "12 TB", "-3 GB", "1.2.3 GB"] {
        let why = amount(wrong).unwrap_err();
        assert!(why.contains("is no amount of memory"), "{wrong}: {why}");
    }
    assert!(amount("10 MB").unwrap_err().contains("256 MB at least"));
}

#[test]
fn the_usual_is_half_the_machine_with_four_gb_left_to_the_system_and_half_of_that_for_each() {
    let cases = [
        // the machine, all, each
        (40 * GB, 20 * GB, 10 * GB),
        (16 * GB, 8 * GB, 4 * GB),
        (6 * GB, 2 * GB, GB),
        (4 * GB, GB, 512 * MB),
        (512 * MB, LEAST, LEAST),
    ];
    for (machine, all, each) in cases {
        assert_eq!(usual(machine), Held { all: Some(all), each: Some(each) }, "{}", size(machine));
    }
}

#[test]
fn what_is_held_is_what_was_said_and_never_more_than_whoever_started_the_daemon_allows_it() {
    let said = |all, each| Said { all, each, ..Said::default() };
    let (none, usual) = (Limit::None, Limit::Usual);
    let of = |gb: u64| Limit::Bytes(gb * GB);
    let cases = [
        (said(usual, usual), None, (Some(20), Some(10))),
        (said(of(30), usual), None, (Some(30), Some(10))),
        (said(of(6), usual), None, (Some(6), Some(6))),
        (said(none, usual), None, (None, Some(10))),
        (said(usual, none), None, (Some(20), None)),
        (said(none, none), None, (None, None)),
        (said(usual, usual), Some(12), (Some(6), Some(3))),
        (said(of(30), of(20)), Some(12), (Some(12), Some(12))),
        (said(none, none), Some(12), (Some(12), None)),
    ];
    for (said, outer, (all, each)) in cases {
        let wanted = Held { all: all.map(|gb| gb * GB), each: each.map(|gb| gb * GB) };
        assert_eq!(held(said, 40 * GB, outer.map(|gb: u64| gb * GB)), wanted, "{said:?} under {outer:?}");
    }
}

#[test]
fn a_change_says_one_or_both_and_what_cannot_be_is_refused_in_a_sentence() {
    let now = Said::default().changed(&json!({ "all": "12 GB" })).unwrap();
    assert_eq!(now, Said { all: Limit::Bytes(12 * GB), each: Limit::Usual, ..Said::default() });
    assert_eq!(Said::read(&now.kept()), now, "read back as it is kept");
    let now = now.changed(&json!({ "each": "none", "all": null })).unwrap();
    assert_eq!(now, Said { all: Limit::Usual, each: Limit::None, ..Said::default() });
    assert_eq!(Said::read(&json!(null)), Said::default(), "nothing kept is the usual");
    for (asked, words) in [
        (json!({ "all": 12 }), "`all` is an amount as text"),
        (json!({ "turn": "1 GB" }), "nothing called `turn`"),
        (
            json!({ "all": "2 GB", "each": "3 GB" }),
            "cannot have more (3 GB) than all of them together (2 GB)",
        ),
        (json!("12 GB"), "say `all`, `each` or both"),
    ] {
        let why = Said::default().changed(&asked).unwrap_err();
        assert!(why.contains(words), "{asked}: {why}");
    }
}

#[test]
fn why_a_program_was_ended_says_which_limit_and_what_to_do() {
    let each = sentence("the turn of ada", Past::Each, Some(10 * GB));
    assert!(
        each.contains("the turn of ada") && each.contains("(10 GB)") && each.contains("Do less at once"),
        "{each}"
    );
    let all = sentence("the step build", Past::All, Some(20 * GB));
    assert!(all.contains("together (20 GB), and this used the most"), "{all}");
}

#[test]
fn a_missing_policy_refuses_and_a_warning_must_be_asked_for() {
    let old = Said::read(&json!({"all":"usual"}));
    assert_eq!(old.on_failure.said(), "refuse");
    assert!(old.changed(&json!({"on_failure":"ignore"})).is_err());
    let warn = old.changed(&json!({"on_failure":"warn"})).unwrap();
    assert_eq!(Said::read(&warn.kept()).on_failure.said(), "warn");
}

#[test]
fn numeric_limits_compare_whole_pages_and_only_max_is_unlimited() {
    use kernel::memory::verified_limit;
    for page in [4096, 65536] {
        let bytes = 2 * page - 1;
        assert!(verified_limit(Some(bytes), &format!("{page}\n"), page));
        assert!(!verified_limit(Some(bytes), &(2 * page).to_string(), page));
        assert!(!verified_limit(Some(bytes), "0", page));
        assert!(!verified_limit(Some(bytes), "max", page));
        assert!(!verified_limit(Some(0), "", page));
        assert!(!verified_limit(None, "0", page));
        assert!(verified_limit(None, "max\n", page));
    }
}
