//! What a date field keeps (`typed::dated`, card 1093): a day, or a day with
//! its time as ISO 8601 writes one, and nothing else.

use typed::dated::{is_date, is_moment};

#[test]
fn a_date_is_a_day_or_a_day_with_its_time_and_its_zone_where_said() {
    for kept in [
        "2026-11-30",
        "2026-11-30T18:17",
        "2026-11-30T18:17:05",
        "2026-11-30T18:17:05.25",
        "2026-11-30T18:17:05Z",
        "2026-11-30T18:17+01:00",
        "2026-12-07T23:59:59-05:30",
    ] {
        assert!(is_date(kept), "{kept}");
    }
    for refused in [
        "Dec 7, 6:17 PM CET",
        "2026-11-30 18:17",
        "2026-11-30T",
        "2026-11-30T24:00",
        "2026-11-30T18:60",
        "2026-11-30T18",
        "2026-11-30T18:17.5",
        "2026-11-30T18:17:05+1",
        "2026-11-30T18:17:05CET",
        "2026-13-01T10:00",
        "26-11-30",
    ] {
        assert!(!is_date(refused), "{refused}");
    }
    assert!(!is_moment("2026-11-30"), "a day alone is no time");
}

#[test]
fn a_time_is_kept_to_the_second_in_utc() {
    assert_eq!(kernel::flags::moment_of(1_764_523_025_000), "2025-11-30T17:17:05Z");
    assert_eq!(kernel::flags::moment_of(0), "1970-01-01T00:00:00Z");
}
