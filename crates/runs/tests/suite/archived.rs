//! A part of a project's archive of runs (`runs::archive`), with no engine:
//! packed and read back byte for byte; written again by two at once, each
//! change kept; and read by a reader that read the row just before two
//! rewrites, which reads where the row names now and says nothing unread.

use std::sync::Arc;

use journal::{Db, EventQuery, Journal};
use kernel::{Cancel, ManualClock};
use runs::archive::{Archive, Days, Line};
use runs::{RunStatus, StepStatus, Store};
use serde_json::{Value, json};

use crate::{instance, run, scratch, step};

/// How many runs the part holds.
const RUNS: usize = 5;

/// A factory with a data folder, and `RUNS` runs of nobody's that ended,
/// each with two steps and an event with data, all packed into one part.
async fn packed(name: &str) -> (crate::Scratch, Journal, Store, Vec<String>) {
    let dir = scratch(name);
    let journal =
        Journal::open(Db::open(&dir.0.join("journal.db")).unwrap(), Arc::new(ManualClock::new()), "here")
            .await
            .unwrap();
    let store = Store::open(&journal).await.unwrap();
    store.insert_process(instance("none-a"), None, Vec::new()).await.unwrap();
    let mut ids = Vec::new();
    for n in 0..RUNS {
        let id = format!("none-run-{n}");
        let event = json!({ "seq": n + 1, "topic": "test.said", "ts": 5, "source": { "actor": "user:ada" },
                            "data": { "words": format!("the {n}th words"), "n": n } });
        let ended = runs::RunInfo {
            status: RunStatus::Ok,
            event,
            outputs: json!({ "n": n }),
            finished: Some(10 + n as i64),
            ..run(&id, "none-a")
        };
        store.insert_run(ended).await.unwrap();
        for (name, said) in
            [("first", json!({ "said": format!("first of {n}") })), ("second", json!([n, "two"]))]
        {
            let one = runs::StepInfo {
                step: name.into(),
                output: said,
                finished: Some(9),
                error: (name == "second").then(|| format!("a \"quoted\" error of {n}")),
                ..step(&id, 1, StepStatus::Ok)
            };
            crate::put(&store, one).await;
        }
        ids.push(id);
    }
    (dir, journal, store, ids)
}

/// Packs everything that ended, in UTC's days.
async fn pack(journal: &Journal) -> runs::archive::Packed {
    let cut = journal.now_ms() + 2 * 86_400_000;
    Archive::of(journal).pack(journal, ("", &Days::utc()), cut, None).await.unwrap()
}

/// A run as `Store::run` gives it, without where it is kept.
async fn read(store: &Store, id: &str) -> Value {
    let mut run = serde_json::to_value(store.run(id).await.unwrap().unwrap()).unwrap();
    run.as_object_mut().unwrap().remove("archived");
    run
}

/// The part a run's row names now.
async fn stem_of(store: &Store, id: &str) -> String {
    let row = store.run_row(id).await.unwrap().unwrap();
    runs::archive::Place::read(&row.archived.unwrap().place).unwrap().stem
}

/// Writes the part `stem` again with `n` set in the data of the line of `run`.
async fn marked(journal: &Journal, stem: &str, run: &str, n: u64) -> runs::archive::Rewritten {
    let run = run.to_string();
    let change = move |line: &mut Line| {
        if line.run != run {
            return false;
        }
        line.value["data"]["marked"] = json!(n);
        true
    };
    let also = |_: &rusqlite::Connection, _: &str| Ok(());
    Archive::of(journal).rewrite(journal, "", stem, change, also).await.unwrap().unwrap()
}

#[tokio::test]
async fn a_part_packed_reads_each_run_back_byte_for_byte() {
    let (_dir, journal, store, ids) = packed("archived-bytes").await;
    let mut before = Vec::new();
    for id in &ids {
        before.push(read(&store, id).await.to_string());
    }
    let packed = pack(&journal).await;
    assert_eq!((packed.parts, packed.runs, packed.steps), (1, RUNS, 2 * RUNS), "{packed:?}");
    for (id, was) in ids.iter().zip(&before) {
        let now = store.run(id).await.unwrap().unwrap();
        assert_eq!(now.archived.as_ref().unwrap().day, "1970-01-01");
        assert!(now.archived.as_ref().unwrap().unread.is_none());
        assert_eq!(&read(&store, id).await.to_string(), was, "{id}");
        // Its row keeps its event without its data, and no step is a row.
        let row = store.run_row(id).await.unwrap().unwrap();
        assert_eq!(row.event["data"], json!({ "archived": true }));
        assert!(row.steps.is_empty());
    }
}

#[tokio::test]
async fn two_rewrites_of_one_part_started_together_each_leave_their_change() {
    let (_dir, journal, store, ids) = packed("archived-two").await;
    pack(&journal).await;
    let stem = stem_of(&store, &ids[0]).await;
    let archive = Archive::of(&journal);
    let (reached, go) = (Cancel::new(), Cancel::new());
    archive.holds_once("rewrite.named", reached.clone(), go.clone());
    // The first reads the part and is held before its naming write; the second writes it whole meanwhile.
    let first = tokio::spawn({
        let (journal, stem, run) = (journal.clone(), stem.clone(), ids[1].clone());
        async move { marked(&journal, &stem, &run, 1).await }
    });
    reached.cancelled().await;
    let second = marked(&journal, &stem, &ids[3], 3).await;
    go.cancel();
    let first = first.await.unwrap();
    // The first found the rows changed, and wrote the part again from what the second named.
    assert_ne!(first.stem, second.stem);
    assert_eq!(stem_of(&store, &ids[0]).await, first.stem);
    let (one, three) = (read(&store, &ids[1]).await, read(&store, &ids[3]).await);
    assert_eq!(
        (one["event"]["data"]["marked"].as_u64(), three["event"]["data"]["marked"].as_u64()),
        (Some(1), Some(3))
    );
    for id in [&ids[0], &ids[2], &ids[4]] {
        assert!(read(&store, id).await["event"]["data"].get("marked").is_none(), "{id}");
    }
    // Only the part the rows name is on the disk.
    let folder = archive.folder("").unwrap();
    let files: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(files, [format!("{}.gz", first.stem)]);
}

#[tokio::test]
async fn a_reader_that_read_the_row_before_two_rewrites_reads_the_part_named_now_and_says_nothing_unread() {
    let (_dir, journal, store, ids) = packed("archived-reader").await;
    pack(&journal).await;
    let stem = stem_of(&store, &ids[2]).await;
    let archive = Archive::of(&journal);
    let (reached, go) = (Cancel::new(), Cancel::new());
    archive.holds_once("read.member", reached.clone(), go.clone());
    let reader = tokio::spawn({
        let (store, id) = (store.clone(), ids[2].clone());
        async move { store.run(&id).await.unwrap().unwrap() }
    });
    reached.cancelled().await;
    // Two rewrites name the part twice again; the file the reader's row named is gone.
    let once = marked(&journal, &stem, &ids[2], 1).await;
    let twice = marked(&journal, &once.stem, &ids[2], 2).await;
    assert!(!archive.folder("").unwrap().join(format!("{stem}.gz")).exists());
    go.cancel();
    let run = reader.await.unwrap();
    assert_eq!(run.event["data"]["marked"], 2);
    assert_eq!(run.steps.len(), 2);
    assert!(run.archived.as_ref().unwrap().unread.is_none(), "{:?}", run.archived);
    assert!(run.archived.as_ref().unwrap().place.starts_with(&twice.stem));
    let unread = journal.read(EventQuery { topics: runs::archive::UNREAD.into(), ..Default::default() });
    assert!(unread.await.unwrap().is_empty());
}

#[tokio::test]
async fn where_the_steps_of_a_list_acted_is_said_of_a_run_with_none_and_not_of_one_packed_or_gone() {
    let (_dir, journal, store, mut ids) = packed("archived-listed").await;
    let there = |read: std::collections::HashMap<String, Vec<runs::StepInfo>>| {
        let mut there: Vec<(String, usize)> =
            read.into_iter().map(|(run, steps)| (run, steps.len())).collect();
        there.sort();
        there
    };
    let each: Vec<(String, usize)> = ids.iter().map(|id| (id.clone(), 2)).collect();
    assert_eq!(there(store.acted_in(ids.clone()).await.unwrap()), each);
    pack(&journal).await;
    store.insert_run(run("none-run-bare", "none-a")).await.unwrap();
    ids.extend(["none-run-bare".to_string(), "none-run-gone".to_string()]);
    assert_eq!(there(store.acted_in(ids).await.unwrap()), [("none-run-bare".to_string(), 0)]);
}

#[tokio::test]
async fn a_packed_run_deleted_after_its_row_was_read_is_no_run_and_not_one_with_no_steps() {
    let (dir, journal, store, ids) = packed("archived-deleted").await;
    pack(&journal).await;
    let archive = Archive::of(&journal);
    let (reached, go) = (Cancel::new(), Cancel::new());
    archive.holds_once("read.member", reached.clone(), go.clone());
    let reader = tokio::spawn({
        let (store, id) = (store.clone(), ids[0].clone());
        async move { store.run(&id).await.unwrap() }
    });
    reached.cancelled().await;
    // Every run but the last is deleted: the file the reader's row named is gone, and so is the row.
    let logs = journal::Logs::new(dir.0.join("logs"));
    let cut = journal.now_ms() + 2 * 86_400_000;
    let deleted = archive.delete((&journal, &logs), ("", "1970-01-02"), (cut, &[]), None).await.unwrap();
    assert_eq!(deleted.runs, RUNS - 1, "{deleted:?}");
    go.cancel();
    let read = reader.await.unwrap();
    assert!(read.is_none(), "its row alone would say that it did nothing: {read:?}");
}

#[tokio::test]
async fn a_run_whose_part_cannot_be_read_is_not_taken_for_one_that_acted_nowhere_until_it_is_mended() {
    let (_dir, journal, store, ids) = packed("archived-cut").await;
    pack(&journal).await;
    let stem = stem_of(&store, &ids[0]).await;
    let file = Archive::of(&journal).folder("").unwrap().join(format!("{stem}.gz"));
    let bytes = std::fs::read(&file).unwrap();
    for (what, holds) in [("cut short", Some(&bytes[..bytes.len() / 2])), ("gone", None)] {
        match holds {
            Some(holds) => std::fs::write(&file, holds).unwrap(),
            None => std::fs::remove_file(&file).unwrap(),
        }
        // The last run's line is at the end of the part, which was cut.
        let run = store.run(&ids[RUNS - 1]).await.unwrap().unwrap();
        let reason = run.archived.as_ref().unwrap().unread.clone();
        assert!(reason.is_some() && run.steps.is_empty(), "{what}: {run:?}");
        let places = runs::handed::places(&run);
        assert_eq!(places.why, reason, "{what}: it says why, as the run does");
        assert!(!places.unread, "{what}: which is an event that cannot be read, and no other: {places:?}");
        assert!(places.channels.is_empty() && places.tables.is_empty() && places.heard.is_empty());
    }
    std::fs::write(&file, &bytes).unwrap();
    let run = store.run(&ids[RUNS - 1]).await.unwrap().unwrap();
    let places = runs::handed::places(&run);
    assert_eq!((run.steps.len(), places.unread, places.why), (2, false, None), "{run:?}");
}
