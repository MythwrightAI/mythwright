use windowed::lane::{FIRST, Laid, Lane, window};

fn row(number: i64, position: f64) -> Laid<'static> {
    Laid { number, position, created: number * 10, priority: None, due: None }
}

/// The numbers of the rows a window holds.
fn numbers(rows: &[Laid<'_>], at: &[usize]) -> Vec<i64> {
    at.iter().map(|at| rows[*at].number).collect()
}

#[test]
fn a_long_column_as_placed_is_shown_from_where_rows_arrive_and_a_short_one_as_placed() {
    assert_eq!(Lane::Placed.shown(FIRST + 1, FIRST), Lane::Arrived);
    assert_eq!(Lane::Placed.shown(FIRST, FIRST), Lane::Placed);
    assert_eq!(Lane::Newest.shown(800, FIRST), Lane::Newest, "a column in an order of its own keeps it");
    assert_eq!(Lane::of("").unwrap(), Lane::Placed);
    assert!(Lane::of("sideways").is_err());
}

#[test]
fn a_column_is_read_a_window_at_a_time_each_row_once_in_its_order() {
    // Placed out of the order they were made in, as rows moved about are.
    let rows: Vec<Laid<'_>> = (1..=7).map(|number| row(number, f64::from((number as i32 * 5) % 7))).collect();
    let mut seen = Vec::new();
    let mut after = None;
    loop {
        let read = window("done", Lane::Arrived, &rows, &[], after.as_deref(), 3).unwrap();
        seen.extend(numbers(&rows, &read.rows));
        match read.after {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    let mut placed: Vec<&Laid<'_>> = rows.iter().collect();
    placed.sort_by(|one, two| two.position.total_cmp(&one.position));
    assert_eq!(
        seen,
        placed.iter().map(|one| one.number).collect::<Vec<_>>(),
        "the last placed first, each once"
    );
}

#[test]
fn a_row_moved_in_at_the_foot_meanwhile_is_not_read_again_on_and_one_moved_out_is_not_read() {
    let mut rows: Vec<Laid<'_>> = (1..=6).map(|number| row(number, number as f64)).collect();
    let first = window("done", Lane::Arrived, &rows, &[], None, 2).unwrap();
    assert_eq!(numbers(&rows, &first.rows), [6, 5]);
    // One arrives at the foot (the top, as it is shown), and one not yet read goes.
    rows.push(row(7, 7.0));
    rows.retain(|one| one.number != 4);
    let next = window("done", Lane::Arrived, &rows, &[], first.after.as_deref(), 2).unwrap();
    assert_eq!(numbers(&rows, &next.rows), [3, 2]);
}

#[test]
fn a_column_by_priority_or_by_day_is_in_the_order_the_client_shows_it() {
    let priorities = vec!["urgent".to_string(), "high".into(), "normal".into(), "low".into()];
    let rows = vec![
        Laid { number: 1, position: 3.0, created: 1, priority: Some("low"), due: Some("2026-12-02") },
        Laid { number: 2, position: 2.0, created: 2, priority: None, due: None },
        Laid { number: 3, position: 1.0, created: 3, priority: Some("urgent"), due: Some("2026-11-30") },
        Laid { number: 4, position: 0.5, created: 4, priority: Some("whenever"), due: Some("2026-12-02") },
        Laid { number: 5, position: 0.2, created: 5, priority: Some("normal"), due: Some("soon") },
    ];
    let all = |lane| numbers(&rows, &window("ready", lane, &rows, &priorities, None, 10).unwrap().rows);
    assert_eq!(
        all(Lane::Priority),
        [3, 5, 2, 1, 4],
        "a row that says none is normal, one the board does not offer last"
    );
    assert_eq!(all(Lane::Due), [3, 4, 1, 5, 2], "alike by the day, as placed; no day after a day, none last");
    assert_eq!(all(Lane::Newest), [5, 4, 3, 2, 1]);
    assert_eq!(all(Lane::Placed), [5, 4, 3, 2, 1]);
}

#[test]
fn a_cursor_of_one_column_or_order_is_no_cursor_of_another() {
    let rows: Vec<Laid<'_>> = (1..=4).map(|number| row(number, number as f64)).collect();
    let after = window("done", Lane::Arrived, &rows, &[], None, 2).unwrap().after.unwrap();
    assert!(window("review", Lane::Arrived, &rows, &[], Some(&after), 2).is_err());
    assert!(window("done", Lane::Newest, &rows, &[], Some(&after), 2).is_err());
    assert!(window("done", Lane::Arrived, &rows, &[], Some("not a place"), 2).is_err());
}

#[test]
fn a_page_of_a_column_is_read_by_the_rank_of_its_first_row_and_says_where_to_read_on() {
    let rows: Vec<Laid<'_>> = (1..=7).map(|number| row(number, number as f64)).collect();
    let page = windowed::lane::window_at("done", Lane::Placed, &rows, &[], 3, 3);
    assert_eq!(numbers(&rows, &page.rows), [4, 5, 6]);
    // Read on from where it ends, the row after it comes next.
    let next = window("done", Lane::Placed, &rows, &[], page.after.as_deref(), 3).unwrap();
    assert_eq!(numbers(&rows, &next.rows), [7]);
    let last = windowed::lane::window_at("done", Lane::Placed, &rows, &[], 6, 3);
    assert_eq!((numbers(&rows, &last.rows), last.after), (vec![7], None));
    let past = windowed::lane::window_at("done", Lane::Placed, &rows, &[], 40, 3);
    assert!(past.rows.is_empty() && past.after.is_none(), "a page past the end has nothing");
}
