//! What each query of the measuring set takes (card 1299), cold and warm,
//! asked by `cargo xtask search-costs`, which names a file in
//! `SEARCH_COSTS_TO` and reads what is written there: a line a query a
//! pass. Run by the gate with none named, it does nothing; what each query
//! finds is held in every gate by `sifting`.
//!
//! *Warm* is the index in memory, every query asked once to warm it and
//! then five times over. *Cold* is the index in a database file, seeded
//! once and closed; each query of each pass is asked on a connection just
//! opened to it, which has read none of it and prepared nothing, as the
//! first search after the daemon starts is. The system's own cache of the
//! file is warm either way (it was just written), as on a machine where
//! the daemon has run. What is timed is the engine's `find` alone (and of
//! Q19 what is called so, beside it): no thread of the factory's search,
//! no queue before it, no route, no reader of the factory's.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;

use kernel::ManualClock;
use sifted::held::Held;
use sifted::index::Index;

use crate::corpus::{self, Factory};
use crate::sifting::{SET, ask, seeded, tops};

/// Where the times are to be written.
const TO: &str = "SEARCH_COSTS_TO";
/// Passes asked and thrown away, then passes timed.
const WARMING: usize = 1;
const PASSES: usize = 5;

/// One query asked, in milliseconds.
async fn timed(index: &dyn Index, factory: &Factory, clock: &ManualClock, at: usize) -> f64 {
    let started = Instant::now();
    let (hits, _) = ask(index, factory, clock, &SET[at]).await;
    let took = started.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(hits.first().map(|hit| hit.reference.as_str()), SET[at].top, "{}", SET[at].id);
    took
}

fn line(out: &mut String, mode: &str, at: usize, pass: usize, ms: f64) {
    let query = &SET[at];
    let _ = writeln!(out, "{mode}\t{}\t{}\t{pass}\t{ms:.3}", query.group, query.id);
}

#[tokio::test]
async fn the_measuring_set_is_timed_cold_and_warm_where_asked() {
    let Some(to) = std::env::var_os(TO).map(PathBuf::from) else { return };
    let clock = ManualClock::new();
    let factory = corpus::factory(kernel::Clock::now_ms(&clock));
    let mut out = String::new();

    let started = Instant::now();
    let warm = seeded(Held::memory().unwrap(), &factory).await;
    let seeding = started.elapsed().as_secs_f64() * 1000.0;
    let problems = tops(warm.as_ref(), &factory, &clock).await;
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for pass in 0..WARMING + PASSES {
        for at in 0..SET.len() {
            let ms = timed(warm.as_ref(), &factory, &clock, at).await;
            if pass >= WARMING {
                line(&mut out, "warm", at, pass - WARMING, ms);
            }
        }
    }
    drop(warm);

    let file = to.with_file_name("corpus.db");
    for ending in ["", "-journal", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ending}", file.display()));
    }
    drop(seeded(Held::file(&file).unwrap(), &factory).await);
    for pass in 0..WARMING + PASSES {
        for at in 0..SET.len() {
            let cold = Held::open(&file).unwrap();
            let ms = timed(cold.as_ref(), &factory, &clock, at).await;
            if pass >= WARMING {
                line(&mut out, "cold", at, pass - WARMING, ms);
            }
        }
    }
    let file_bytes = std::fs::metadata(&file).map_or(0, |meta| meta.len());
    let _ = std::fs::remove_file(&file);

    let head = format!(
        "# entries\t{}\n# bytes\t{}\n# file_bytes\t{file_bytes}\n# seeding_ms\t{seeding:.0}\n# passes\t{PASSES}\n",
        factory.entries.len(),
        factory.bytes()
    );
    std::fs::write(&to, format!("{head}{out}")).unwrap();
}
