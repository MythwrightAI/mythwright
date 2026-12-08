//! What a night's deleting of runs costs the journal's thread (`runs::archive::deleted`):
//! the figures of `docs/design/runs-kept.md`, §2, *Measured by K3*, are of
//! `MEASURE=1 cargo test --release -p runs deletedcost`, which fills a
//! journal with eight parts of 8,000 runs shaped as a telemetry round's
//! (the most runs a part holds), packs them, and deletes them, timing each
//! batch's one checked write and the whole.

use std::sync::Arc;
use std::time::Instant;

use journal::{Db, Journal, Logs};
use kernel::ManualClock;
use runs::Store;
use runs::archive::{Archive, Days};
use rusqlite::params;

use crate::{instance, scratch};

/// The runs: eight parts of the most a part holds, and the one run held as its process's latest.
const RUNS: usize = 8 * runs::archive::PART_RUNS + 1;

#[tokio::test]
async fn what_a_night_deleting_eight_full_parts_costs_is_measured_where_asked() {
    if std::env::var("MEASURE").is_err() {
        return;
    }
    let dir = scratch("deletedcost");
    let journal =
        Journal::open(Db::open(&dir.0.join("journal.db")).unwrap(), Arc::new(ManualClock::new()), "here")
            .await
            .unwrap();
    let store = Store::open(&journal).await.unwrap();
    store.insert_process(instance("none-a"), None, Vec::new()).await.unwrap();
    let began = Instant::now();
    journal
        .db()
        .call(|connection| {
            let transaction = journal::whole(connection)?;
            {
                let mut run = transaction.prepare(
                    "INSERT INTO runs (id, instance, flow, revision, status, event, outputs, started, finished, project)
                     VALUES (?1, 'none-a', 'main', 'r', 'ok', ?2, '{}', ?3, ?3, '')",
                )?;
                let mut step = transaction.prepare(
                    "INSERT INTO steps (run, step, status, attempt, output, started, finished) VALUES (?1, ?2, 'ok', 1, ?3, ?4, ?4)",
                )?;
                for n in 0..RUNS {
                    let id = format!("none-run-{n:06}");
                    // A span as a telemetry round writes it: about 600 bytes of data.
                    let event = format!(
                        r#"{{"seq":{},"topic":"otel.span","ts":{n},"source":{{"actor":"key:otel"}},"data":{{"name":"GET /api/items/{n}","trace":"{n:032x}","span":"{n:016x}","attributes":{{"http.status":200,"http.route":"/api/items/{{id}}","service":"shop","host":"web-{}"}},"took_ms":{}}}}}"#,
                        n + 1,
                        n % 7,
                        n % 300
                    );
                    run.execute(params![id, event, 10 + n as i64])?;
                    for name in ["read", "fill"] {
                        step.execute(params![id, name, format!(r#"{{"row":"{n}","said":"filled {name}"}}"#), 10 + n as i64])?;
                    }
                }
            }
            transaction.commit()
        })
        .await
        .unwrap();
    println!("filled {RUNS} runs in {:.1} s", began.elapsed().as_secs_f64());
    let archive = Archive::of(&journal);
    let cut = journal.now_ms();
    let began = Instant::now();
    let packed = archive.pack(&journal, ("", &Days::utc()), cut, None).await.unwrap();
    println!(
        "packed {} runs into {} parts in {:.1} s, the longest naming write {:.0} ms",
        packed.runs,
        packed.parts,
        began.elapsed().as_secs_f64(),
        packed.longest_write_ms
    );
    let logs = Logs::new(dir.0.join("logs"));
    let began = Instant::now();
    let deleted = archive.delete((&journal, &logs), ("", "2026-01-01"), (cut, &[]), None).await.unwrap();
    let took = began.elapsed().as_secs_f64();
    println!(
        "deleted {} runs in {} batches ({} parts, {} held) in {took:.1} s: {:.2} s a batch, the longest batch write {:.0} ms, deletions files {} bytes",
        deleted.runs,
        deleted.batches,
        deleted.parts,
        deleted.held,
        took / deleted.batches.max(1) as f64,
        deleted.longest_write_ms,
        deleted.bytes
    );
    assert_eq!(deleted.runs, RUNS - 1, "{deleted:?}");
}
