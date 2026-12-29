//! Who looked, kept once a viewer a page a half hour.

use std::collections::HashSet;

use analytics::viewed::{HALF_HOUR, half_of, keep, read};

use crate::made;

const NOON: i64 = 1_764_504_000_000; // 2025-11-30 12:00 UTC

#[test]
fn a_view_lasts_half_an_hour() {
    assert_eq!(half_of(NOON), half_of(NOON + HALF_HOUR - 1));
    assert_ne!(half_of(NOON), half_of(NOON + HALF_HOUR));
}

#[tokio::test]
async fn a_viewer_is_counted_once_a_page_a_half_hour_and_each_day_is_the_asker_s_own() {
    let db = made().await;
    let (viewers, days, again) = db
        .call(|connection| {
            let first = keep(connection, "shop", "board", "", "user:ann", NOON)?;
            let again = keep(connection, "shop", "board", "", "user:ann", NOON + 60_000)?;
            keep(connection, "shop", "board", "shop-1", "user:ann", NOON + 60_000)?;
            keep(connection, "shop", "board", "", "user:ann", NOON + HALF_HOUR)?;
            keep(connection, "shop", "board", "", "agent:builder", NOON + 13 * 3600 * 1000)?;
            keep(connection, "shop", "board", "", "user:hid", NOON)?;
            keep(connection, "shop", "notes", "", "user:bob", NOON)?;
            let hidden: HashSet<String> = ["user:hid".to_string()].into();
            // An asker two hours ahead: the builder's view at one in the morning is the next day.
            let span = (0, i64::MAX, 2 * 3600 * 1000);
            let (viewers, days) = read(connection, ("shop", "board"), span, &hidden, None)?;
            Ok((viewers, days, first && !again))
        })
        .await
        .unwrap();
    assert!(again);
    let viewers: Vec<(String, i64, i64)> =
        viewers.into_iter().map(|one| (one.viewer, one.views, one.last)).collect();
    assert_eq!(
        viewers,
        vec![
            ("agent:builder".to_string(), 1, NOON + 13 * 3600 * 1000),
            ("user:ann".to_string(), 3, NOON + HALF_HOUR)
        ]
    );
    let said: Vec<(String, i64, i64)> =
        days.into_iter().map(|day| (day.day, day.views, day.viewers)).collect();
    assert_eq!(said, vec![("2025-11-30".to_string(), 3, 1), ("2025-12-01".to_string(), 1, 1)]);
}
