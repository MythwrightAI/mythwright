//! What `cargo xtask rate` works out from what it counted: the steps it
//! is asked for, a card's own share, and whether a step held its rate.
//! Nothing is run: the cards and samples are written here.

use xtask::json::{Json, quoted};
use xtask::rate::{self, Card, Sample, Step, Threads};

#[test]
fn steps_are_said_as_a_rate_and_a_number_in_flight() {
    let steps = rate::steps("0.35x100, 3x1000").unwrap();
    assert_eq!(steps, vec![Step { rate: 0.35, in_flight: 100 }, Step { rate: 3.0, in_flight: 1000 }]);
    assert!(rate::steps("3").unwrap_err().contains("RATExIN_FLIGHT"));
    assert!(rate::steps("0x10").is_err());
    assert!(rate::steps("1x0").is_err());
    assert!(rate::steps("").is_err());
    assert!(rate::steps(rate::BASELINE).is_ok());
}

#[test]
fn a_length_of_time_is_seconds_or_minutes() {
    assert_eq!(rate::seconds("600").unwrap(), 600.0);
    assert_eq!(rate::seconds("90s").unwrap(), 90.0);
    assert_eq!(rate::seconds("10m").unwrap(), 600.0);
    assert!(rate::seconds("ten").is_err());
}

#[test]
fn agents_are_held_for_as_long_as_keeps_the_cards_in_flight_by_littles_law() {
    let step = Step { rate: 3.0, in_flight: 500 };
    assert!((step.agent_s() - 166.67).abs() < 0.01);
    // Workers enough that no card waits for one.
    assert_eq!(step.workers(), 602);
    assert_eq!(step.reviewers(), 12);
    // No more than a role may have, each held so that nine in ten are busy.
    let most = Step { rate: 3.0, in_flight: 1000 };
    assert_eq!(most.workers(), rate::MOST_OF_A_ROLE);
    assert!((most.agent_s() - 300.0).abs() < 1e-9);
    assert_eq!(Step { rate: 0.1, in_flight: 10 }.reviewers(), 2);
    assert!((step.steady_from() - (step.agent_s() + rate::SETTLING_S)).abs() < 1e-9);
}

#[test]
fn the_factorys_share_of_a_card_is_its_time_through_less_its_agents_time() {
    let card = Card {
        asked: 10.0,
        answered: Some(10.01),
        worked: Some((10.2, Some(15.2))),
        looked: Some((15.6, Some(15.7))),
        merged: Some(16.0),
    };
    assert!((card.through_s().unwrap() - 6.0).abs() < 1e-9);
    assert!((card.factory_s().unwrap() - 0.9).abs() < 1e-9);
    assert_eq!(Card { merged: None, ..card }.factory_s(), None);
}

#[test]
fn the_middle_and_the_ninety_ninth_hundredth_are_by_nearest_rank() {
    let values: Vec<f64> = (1..=100).map(f64::from).collect();
    assert_eq!(rate::quantile(&values, 0.5), 50.0);
    assert_eq!(rate::quantile(&values, 0.99), 99.0);
    assert_eq!(rate::quantile(&[], 0.5), 0.0);
    assert_eq!(rate::quantile(&[3.0, 1.0, 2.0], 0.5), 2.0);
}

/// Cards made ready every `every` seconds from 0 to `until`, each through
/// in `through` seconds of which its worker took all but `own`.
fn cards(every: f64, until: f64, through: f64, own: f64) -> Vec<Card> {
    let mut made = Vec::new();
    let mut at = 0.0;
    while at < until {
        made.push(Card {
            asked: at,
            answered: Some(at + 0.01),
            worked: Some((at + own / 2.0, Some(at + through - own / 2.0))),
            looked: None,
            merged: Some(at + through),
        });
        at += every;
    }
    made
}

/// A sample a second, the daemon costing `cpu` a second.
fn samples(until: f64, cpu: f64) -> Vec<Sample> {
    (0..=until as u64)
        .map(|second| {
            let at = second as f64;
            Sample {
                at,
                cpu_s: at * cpu,
                written: second * 1_000_000,
                data_bytes: second * 100_000,
                ..Sample::default()
            }
        })
        .collect()
}

#[test]
fn a_step_whose_merges_keep_up_held_its_rate() {
    let step = Step { rate: 1.0, in_flight: 10 };
    let made = cards(1.0, 300.0, 10.0, 0.5);
    let summary = rate::summarise(&step, 300.0, &made, &samples(300.0, 0.25), &[], 0);
    assert!(summary.held, "{}", summary.why_not);
    assert!((summary.merge_rate - 1.0).abs() < 0.02, "{}", summary.merge_rate);
    assert!((summary.factory_s.0 - 0.5).abs() < 1e-9);
    assert!((summary.cpu_s_per_card - 0.25).abs() < 0.01, "{}", summary.cpu_s_per_card);
    assert!((summary.written_mb_per_card - 1.0).abs() < 0.02);
    assert!((summary.journal_mb_per_card - 0.1).abs() < 0.01);
    assert!((9..=11).contains(&summary.in_flight.1), "{:?}", summary.in_flight);
}

#[test]
fn a_step_whose_cards_pile_up_did_not_hold_its_rate_and_says_why() {
    let step = Step { rate: 1.0, in_flight: 10 };
    // Each card takes a second longer than the one before: the factory
    // falls further behind as it goes.
    let mut made = cards(1.0, 300.0, 10.0, 0.5);
    for (n, card) in made.iter_mut().enumerate() {
        card.merged = card.merged.map(|merged| merged + n as f64);
    }
    let summary = rate::summarise(&step, 300.0, &made, &samples(300.0, 0.25), &[], 0);
    assert!(!summary.held);
    assert!(summary.why_not.contains("merged a second"), "{}", summary.why_not);
    assert!(summary.why_not.contains("more cards in flight"), "{}", summary.why_not);
}

#[test]
fn how_long_the_machine_waited_on_its_disk_is_counted_in_the_window_with_its_worst_ten_seconds() {
    // A second of the disk's waiting each ten seconds, and eight in a row
    // from 200 s, as a machine whose disk stalled did (card 512).
    let samples: Vec<Sample> = (0..=300u64)
        .map(|second| {
            let stalled = second.clamp(200, 208) - 200;
            Sample { at: second as f64, io_full_ms: second * 100 + stalled * 900, ..Sample::default() }
        })
        .collect();
    let (waited, most, at) = rate::disk_waited(&samples, 100.0, 300.0);
    assert!((waited - (20.0 + 7.2)).abs() < 1e-9, "{waited}");
    assert!((most - 8.2).abs() < 1e-9 && (198.0..=200.0).contains(&at), "{most} at {at}");
    assert_eq!(rate::disk_waited(&[], 0.0, 10.0), (0.0, 0.0, 0.0));
}

#[test]
fn a_step_with_no_steady_time_left_is_not_read_as_held() {
    let step = Step { rate: 1.0, in_flight: 100 };
    let made = cards(1.0, 140.0, 100.0, 0.5);
    let summary = rate::summarise(&step, 140.0, &made, &samples(140.0, 0.25), &[], 0);
    assert!(!summary.held);
    assert!(summary.why_not.contains("too short"), "{}", summary.why_not);
}

#[test]
fn the_busiest_thread_is_the_one_that_kept_a_processor_busiest() {
    let first: Threads = vec![(1, "journal-db".into(), 10.0), (2, "worker".into(), 5.0)];
    let last: Threads =
        vec![(1, "journal-db".into(), 55.0), (2, "worker".into(), 15.0), (3, "begun later".into(), 20.0)];
    let found = rate::busiest(&first, &last, 50.0, 2);
    assert_eq!(found, vec![("journal-db (1)".to_string(), 0.9), ("begun later (3)".to_string(), 0.4)]);
}

#[test]
fn what_the_command_line_answers_is_read_as_json() {
    let said = Json::read(
        r#"{"id": "shop-12", "n": 3.5, "ok": true, "rows": [{"role": "worker"}, null], "say": "a \"b\" é"}"#,
    )
    .unwrap();
    assert_eq!(said.get("id").text(), Some("shop-12"));
    assert_eq!(said.get("n").number(), Some(3.5));
    assert_eq!(said.get("rows").list()[0].get("role").text(), Some("worker"));
    assert_eq!(said.get("say").text(), Some("a \"b\" é"));
    assert_eq!(said.get("missing"), &Json::Null);
    assert!(Json::read("{\"a\": 1} more").is_err());
    assert!(Json::read("[1, 2").is_err());
    assert_eq!(Json::read(&quoted("line\none \"two\"")).unwrap().text(), Some("line\none \"two\""));
}

#[test]
fn a_summary_is_kept_as_json_that_reads_back() {
    let step = Step { rate: 1.0, in_flight: 10 };
    let summary =
        rate::summarise(&step, 300.0, &cards(1.0, 300.0, 10.0, 0.5), &samples(300.0, 0.25), &[], 2400);
    let kept = Json::read(&summary.json()).unwrap();
    assert_eq!(kept.get("held"), &Json::Bool(true));
    assert!(kept.get("events_per_card").number().unwrap() > 0.0);
    assert!(rate::table(&[(step, summary)]).contains("| 1/s, 10 in flight |"));
}

#[test]
fn what_the_daemon_measured_of_itself_is_counted_a_card_leaving_out_what_waits_on_agents() {
    let step = Step { rate: 1.0, in_flight: 10 };
    let mut summary =
        rate::summarise(&step, 300.0, &cards(1.0, 300.0, 10.0, 0.5), &samples(300.0, 0.25), &[], 0);
    let by_kind = Json::read(
        r#"{"series": [{"labels": {"kind": "write"}, "total": {"count": 36000}}, {"labels": {"kind": "read"}, "total": {"count": 72000}}]}"#,
    )
    .unwrap();
    let steps = Json::read(
        r#"{"series": [
            {"labels": {"action": "agent.task"}, "total": {"sum": 900000, "avg": 5000}},
            {"labels": {"action": "${steps.first.out.name}"}, "total": {"sum": 900000, "avg": 5000}},
            {"labels": {"action": "std/lane-round"}, "total": {"sum": 900000, "avg": 5000}},
            {"labels": {"action": "place.make"}, "total": {"sum": 12000, "avg": 100}},
            {"labels": {"action": "place.merge"}, "total": {"sum": 24000, "avg": 200}}
        ]}"#,
    )
    .unwrap();
    summary.merge_rate = 1.0;
    let runs = Json::read(
        r#"{"series": [
            {"labels": {"blueprint": "std/pool", "flow": "asked"}, "total": {"sum": 60000, "count": 240, "avg": 250}},
            {"labels": {"blueprint": "std/working", "flow": "begun"}, "total": {"sum": 108000, "count": 120, "avg": 900}}
        ]}"#,
    )
    .unwrap();
    summary.measured(2, &by_kind, &steps, &runs);
    assert_eq!(
        summary.busiest_runs,
        vec![
            ("std/working:begun".to_string(), 0.9, 1.0, 900.0),
            ("std/pool:asked".to_string(), 0.5, 2.0, 250.0)
        ]
    );
    assert!((summary.db_writes_per_card - 300.0).abs() < 1e-9);
    assert!((summary.db_reads_per_card - 600.0).abs() < 1e-9);
    assert_eq!(
        summary.slowest_steps,
        vec![("place.merge".to_string(), 200.0, 200.0), ("place.make".to_string(), 100.0, 100.0)]
    );
}
