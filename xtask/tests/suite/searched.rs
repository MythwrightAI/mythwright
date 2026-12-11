//! What a search costs (card 1299): the times the measuring set wrote,
//! put together a group and a query, kept, and the `budget` gate holding
//! the last run.

use xtask::searched::{COLUMNS, GROUP, Row, held, history, last_run, percentile, rows, samples};

/// What the set's run writes: two groups, a query each in one and two in the other, five passes, warm and cold.
fn written() -> String {
    let mut text = "# entries\t7394\n# bytes\t16018361\n".to_string();
    for mode in ["warm", "cold"] {
        for pass in 0..5 {
            let base = if mode == "cold" { 10.0 } else { 0.0 };
            text.push_str(&format!("{mode}\tshort\tQ1\t{pass}\t{}\n", base + 100.0 + pass as f64));
            text.push_str(&format!("{mode}\twords\tQ5\t{pass}\t{}\n", base + 10.0 + pass as f64));
            text.push_str(&format!("{mode}\twords\tQ9\t{pass}\t{}\n", base + 1.0));
        }
    }
    text
}

fn like(quiet: bool) -> Row {
    Row {
        date: "2026-12-11".into(),
        at: if quiet { "2026-12-11T09:00:00+00:00" } else { "2026-12-11T10:00:00+00:00" }.into(),
        commit: "abc1234".into(),
        entries: 7394,
        profile: "fast".into(),
        cpus: 32,
        load: Some(if quiet { 1.5 } else { 20.0 }),
        quiet,
        ..Row::default()
    }
}

fn kept(rows: &[Row]) -> String {
    format!("{COLUMNS}\n{}", rows.iter().map(|row| format!("{}\n", row.csv())).collect::<String>())
}

#[test]
fn a_percentile_is_the_nearest_rank_of_what_was_measured() {
    let five = [5.0, 1.0, 4.0, 2.0, 3.0];
    assert_eq!(percentile(&five, 50.0), Some(3.0));
    assert_eq!(percentile(&five, 95.0), Some(5.0), "of five, the slowest");
    let ten: Vec<f64> = (1..=10).map(f64::from).collect();
    assert_eq!(percentile(&ten, 50.0), Some(5.0));
    assert_eq!(percentile(&ten, 95.0), Some(10.0));
    let hundred: Vec<f64> = (1..=100).map(f64::from).collect();
    assert_eq!(percentile(&hundred, 95.0), Some(95.0));
    assert_eq!(percentile(&[], 50.0), None);
}

#[test]
fn the_times_are_put_together_a_group_and_a_query_cold_before_warm() {
    let (said, taken) = samples(&written()).unwrap();
    assert_eq!(said["entries"], "7394");
    assert_eq!(taken.len(), 30);
    let made = rows(&taken, &like(true));
    let shown: Vec<(&str, &str, &str, usize)> = made
        .iter()
        .map(|row| (row.mode.as_str(), row.group.as_str(), row.what.as_str(), row.samples))
        .collect();
    assert_eq!(
        shown,
        [
            ("cold", "short", GROUP, 5),
            ("cold", "short", "Q1", 5),
            ("cold", "words", GROUP, 10),
            ("cold", "words", "Q5", 5),
            ("cold", "words", "Q9", 5),
            ("warm", "short", GROUP, 5),
            ("warm", "short", "Q1", 5),
            ("warm", "words", GROUP, 10),
            ("warm", "words", "Q5", 5),
            ("warm", "words", "Q9", 5),
        ]
    );
    let words = &made[7];
    assert_eq!((words.p50_ms, words.p95_ms), (1.0, 14.0), "a group is all its queries' times together");
    assert_eq!((made[1].p50_ms, made[1].p95_ms), (112.0, 114.0));
    assert_eq!(made[0].key("p95"), "search_cold_short_p95_ms");

    // Kept and read back as they were.
    let read = history(&kept(&made));
    assert_eq!(read, made);
    assert!(samples("warm\tshort\tQ1\t0\tslow\n").unwrap_err().contains("line 1"));
    assert!(samples("# entries\t1\n").is_err(), "a run that wrote no times");
}

#[test]
fn the_gate_holds_a_quiet_run_to_its_figures_and_a_busy_one_only_to_having_them() {
    let (_, taken) = samples(&written()).unwrap();
    let figures = |short_p95: u32| {
        let mut budget = String::from("[search]\n");
        for mode in ["cold", "warm"] {
            for group in ["short", "words"] {
                let p95 = if group == "short" { short_p95 } else { 100 };
                budget.push_str(&format!(
                    "search_{mode}_{group}_p50_ms = 200\nsearch_{mode}_{group}_p95_ms = {p95}\n"
                ));
            }
        }
        budget
    };

    // Nothing is held where the budget holds no search.
    assert_eq!(held("rebuild_bottom_s = 30\n", ""), (Vec::new(), None));
    // A budget that holds it and no run is a problem.
    let (problems, _) = held(&figures(200), &format!("{COLUMNS}\n"));
    assert!(problems[0].contains("cargo xtask search-costs"), "{problems:?}");

    let quiet = kept(&rows(&taken, &like(true)));
    let (problems, note) = held(&figures(200), &quiet);
    assert!(problems.is_empty(), "{problems:?}");
    let note = note.unwrap();
    assert!(note.contains("114.0 ms (short) cold and 104.0 ms (short) warm"), "{note}");
    assert!(note.contains("(quiet)"), "{note}");

    // Over a figure: said with the group, the mode and the figure to raise.
    let (problems, _) = held(&figures(110), &quiet);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("short queries took 114.0 ms at p95 cold"), "{}", problems[0]);
    assert!(problems[0].contains("search_cold_short_p95_ms"), "{}", problems[0]);

    // A busy run's times are not held, but a group with no figure is.
    let busy = kept(&rows(&taken, &like(false)));
    let (problems, note) = held(&figures(110), &busy);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(note.unwrap().contains("busy at a load of 20.0, its times not held"));
    let missing = figures(200).replace("search_warm_words_p95_ms = 100\n", "");
    let (problems, _) = held(&missing, &busy);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("no `search_warm_words_p95_ms`"), "{}", problems[0]);

    // Only the last run is held.
    let both = format!("{quiet}{}", busy.lines().skip(1).map(|line| format!("{line}\n")).collect::<String>());
    let all = history(&both);
    assert_eq!(all.len(), 20);
    let last = last_run(&all);
    assert_eq!(last.len(), 10);
    assert!(last.iter().all(|row| !row.quiet), "the busy run, written last");
}
