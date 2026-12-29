//! Where the steps of a list of runs acted, and what set each off, where
//! the list is only their rows: a packed run is read whole for it, and
//! carries the event that set it off as it was (card 1869). One whose part
//! in the archive cannot be read says why, alone (card 1855), and the rest
//! of the list is answered as it is. So does one that has gone since the
//! list was read; and one packed since says where it acted all the same.
//! None of those is `unread`, which is an event a step heard. Runs that are
//! together in the archive are read from it once (card 1909).

use std::collections::HashMap;
use std::time::Duration;

use behaviour::{Hears, Shipped, View};
use kernel::{Cancel, Source};
use runner::{RunInfo, RunStatus};
use runs::archive::{Archive, Days};
use runs::handed::Places;
use serde_json::{Value, json};

use crate::Rig;
use crate::behaved::{add, meta, staged};

const DAY: i64 = 86_400_000;

/// For each word it hears (`tells.go`), gives something in the channel the word names; and does nothing as it begins.
fn tells(view: &View) -> Value {
    if view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let with = json!({ "channel": view.heard["data"]["channel"] });
    staged(view, &[vec![json!({ "key": "say", "do": "test.echo", "with": with })]], json!({ "end": "done" }))
}

/// Gives something in `ch_few` as it begins, and then waits at a gate.
fn tells_and_waits(view: &View) -> Value {
    let say = json!({ "key": "say", "do": "test.echo", "with": { "channel": "ch_few" } });
    let gate = json!({ "key": "gate", "do": "test.gate", "with": { "name": "told" } });
    staged(view, &[vec![say], vec![gate]], json!({ "end": "done" }))
}

/// The behaviours these tests list the runs of.
pub(crate) fn behaviours(shipped: &mut Shipped) {
    let mut telling = meta("test/in-channel", &["test.echo"], &["done"]);
    telling.hears = vec![Hears { name: Some("go".into()), on: "tells.go".into(), ..Hears::default() }];
    add(shipped, telling, tells);
    let mut keeping_none = meta("test/in-channel-held", &["test.echo", "test.gate"], &["done"]);
    keeping_none.keeps_nothing = true;
    add(shipped, keeping_none, tells_and_waits);
}

/// Packs every run that ended before `cut`, and says how many.
async fn pack_before(rig: &Rig, cut: i64) -> usize {
    let archive = Archive::of(&rig.journal);
    archive.pack(&rig.journal, ("", &Days::utc()), cut, None).await.expect("it packs").runs
}

/// Packs the one run that has ended since the last was, into a part of its own.
async fn pack(rig: &Rig) {
    assert_eq!(pack_before(rig, rig.journal.now_ms() + 2 * DAY).await, 1);
}

/// Has `test/in-channel` hear a word for each of `channels`, a day after one another, and gives the row of the run each
/// began, as a list has it.
async fn told(rig: &Rig, channels: &[&str]) -> Vec<RunInfo> {
    let applied = rig.apply("behaviour:test/in-channel@1", json!({})).await;
    rig.finished(&applied).await;
    let mut over = rig.follow("run.finished");
    for channel in channels {
        let data = json!({ "channel": channel, "word": "quince" });
        rig.journal.emit("tells.go", Source::actor("user:ada"), data).await.unwrap();
        let of_it = async { while over.next().await.unwrap().data["flow"] != "on.go" {} };
        rig.soon("the run of what was said to end", of_it).await;
        rig.clock.advance(Duration::from_millis(DAY as u64));
    }
    let mut listed = rig.engine.runs(&applied.instance, 10).await.unwrap();
    listed.retain(|run| run.flow != "main");
    listed.reverse();
    assert_eq!(listed.len(), channels.len(), "{listed:?}");
    assert!(listed.iter().all(|run| run.steps.is_empty() && run.status == RunStatus::Ok), "{listed:?}");
    listed
}

/// The channels `run` is found to have acted in.
fn channels<'a>(found: &'a HashMap<String, Places>, run: &RunInfo) -> Vec<&'a str> {
    found[&run.id].channels.iter().map(String::as_str).collect()
}

#[tokio::test]
async fn a_run_whose_part_cannot_be_read_alone_says_why_in_a_list_and_the_others_are_answered() {
    let rig = Rig::on_a_file().await;
    let mut ids = Vec::new();
    for word in ["cut", "whole", "gone"] {
        let run = rig.run("behaviour:test/one@1", json!({ "say": word })).await;
        assert_eq!(run.status, RunStatus::Ok);
        ids.push(run.id);
        pack(&rig).await;
    }
    ids.push(rig.run("behaviour:test/one@1", json!({ "say": "kept" })).await.id);
    let listed = rig.engine.recent_runs(10, None).await.unwrap();
    let mut listed: Vec<RunInfo> = listed.into_iter().filter(|run| ids.contains(&run.id)).collect();
    assert_eq!(listed.len(), 4, "{listed:?}");

    // The first part is cut short; and one run has gone since the list was read.
    let place = &listed.iter().find(|run| run.id == ids[0]).unwrap().archived.as_ref().unwrap().place;
    let file =
        Archive::of(&rig.journal).folder("").unwrap().join(runs::archive::Place::read(place).unwrap().file());
    let bytes = std::fs::read(&file).unwrap();
    std::fs::write(&file, &bytes[..bytes.len() / 2]).unwrap();
    listed.iter_mut().find(|run| run.id == ids[2]).unwrap().id = "run_gone".into();

    let places = rig.engine.places(&listed).await.expect("one broken part does not take the list down");
    assert_eq!(places.len(), 4);
    for (id, says) in [(ids[0].as_str(), "could not be read"), ("run_gone", "there is no run")] {
        let Places { unread, why, event, .. } = &places[id];
        assert!(why.as_ref().expect("it says why").contains(says), "{id}: {places:?}");
        assert!(!unread, "{id}: no event it heard was found that cannot be read: {places:?}");
        assert_eq!(event, &None, "{id}: what its row keeps is not taken for the event it was: {places:?}");
    }
    // Neither of the others acted anywhere, and the packed one carries what its archive keeps of what set it off.
    let nowhere = |event: Option<Value>| Places { event, ..Places::default() };
    let packed = rig.engine.run(&ids[1]).await.unwrap();
    assert_eq!(places[&ids[1]], nowhere(Some(packed.event)));
    assert_eq!(places[&ids[3]], nowhere(None));

    // Read alone it says the same; and its part mended, it is read whole again.
    let alone = rig.engine.run(&ids[0]).await.unwrap();
    assert!(alone.steps.is_empty(), "{alone:?}");
    assert_eq!(runs::handed::places(&alone), places[&ids[0]], "{alone:?}");
    std::fs::write(&file, &bytes).unwrap();
    let mended = rig.engine.run(&ids[0]).await.unwrap();
    assert!(!mended.steps.is_empty(), "{mended:?}");
    assert_eq!(runs::handed::places(&mended), nowhere(Some(mended.event.clone())), "{mended:?}");
    assert_eq!(rig.engine.places(&listed).await.unwrap()[&ids[0]], nowhere(Some(mended.event)));
}

#[tokio::test]
async fn a_packed_run_in_a_list_carries_the_event_that_set_it_off_with_its_data() {
    let rig = Rig::on_a_file().await;
    let whole = told(&rig, &["ch_few"]).await.remove(0);
    let found = rig.engine.places(std::slice::from_ref(&whole)).await.unwrap();
    assert_eq!((channels(&found, &whole), &found[&whole.id].event), (vec!["ch_few"], &None));

    pack_before(&rig, rig.journal.now_ms()).await;
    let listed = rig.engine.runs(&whole.instance, 10).await.unwrap();
    let row = listed.into_iter().find(|run| run.id == whole.id).unwrap();
    assert_eq!(row.event["data"], json!({ "archived": true }), "its row says no more of it than that");
    let alone = rig.engine.run(&whole.id).await.unwrap();
    for of in [&row, &alone] {
        let found = rig.engine.places(std::slice::from_ref(of)).await.unwrap();
        assert_eq!(channels(&found, of), ["ch_few"]);
        let event = found[&whole.id].event.as_ref().expect("it carries its event");
        assert_eq!(event["data"], json!({ "channel": "ch_few", "word": "quince" }));
        // And who may read the run is asked of that event, which the row cannot answer for.
        let asked = |event: &kernel::Event| event.data["channel"] == "ch_few";
        assert!(found[&whole.id].whole_for(&row, asked), "{found:?}");
        assert!(!runs::handed::whole_for(&row, asked), "{row:?}");
    }
}

#[tokio::test]
async fn a_run_packed_or_deleted_since_the_list_was_read_is_not_taken_for_one_that_acted_nowhere() {
    let rig = Rig::on_a_file().await;
    let listed = told(&rig, &["ch_gone", "ch_packed", "ch_kept"]).await;
    let before = rig.engine.places(&listed).await.unwrap();
    // Two are packed and the first of them is deleted, as nights do once each is old enough.
    let after = |at: usize| listed[at].finished.unwrap() + 1;
    assert!(pack_before(&rig, after(1)).await >= 2);
    let archive = Archive::of(&rig.journal);
    let deleting = archive.delete((&rig.journal, &rig.logs), ("", "2026-01-05"), (after(0), &[]), None);
    let deleted = deleting.await.unwrap();
    assert_eq!(deleted.runs, 1, "{deleted:?}");

    let places = rig.engine.places(&listed).await.unwrap();
    assert_eq!(channels(&places, &listed[1]), ["ch_packed"], "the packed one: {places:?}");
    assert_eq!(places[&listed[1].id].event.as_ref().unwrap()["data"]["channel"], "ch_packed");
    let why = places[&listed[0].id].why.as_ref().expect("the deleted one says why");
    assert!(why.contains("there is no run"), "{why}");
    assert_eq!(channels(&places, &listed[2]), ["ch_kept"]);
    assert_eq!(places[&listed[2].id], before[&listed[2].id], "the rest are as they were");
}

#[tokio::test]
async fn a_run_whose_steps_were_held_as_it_was_listed_says_where_it_acted_held_written_and_packed() {
    let rig = Rig::on_a_file().await;
    let applied = rig.apply("behaviour:test/in-channel-held@1", json!({})).await;
    rig.reached("told").await;
    let listed = rig.engine.runs(&applied.instance, 5).await.unwrap();
    assert!(listed.len() == 1 && listed[0].steps.is_empty(), "{listed:?}");
    for when in ["held", "written", "packed"] {
        match when {
            "written" => {
                rig.open("told");
                assert_eq!(rig.finished(&applied).await.status, RunStatus::Ok);
            }
            "packed" => pack(&rig).await,
            _ => {}
        }
        let count = "SELECT count(*) FROM steps";
        let written =
            rig.journal.db().call(move |rows| rows.query_row(count, [], |row| row.get::<_, i64>(0)));
        assert_eq!(written.await.unwrap(), if when == "written" { 2 } else { 0 }, "{when}");
        let places = rig.engine.places(&listed).await.unwrap();
        assert_eq!(channels(&places, &listed[0]), ["ch_few"], "{when}: {places:?}");
        assert_eq!(places[&listed[0].id].why, None, "{when}");
    }
}

#[tokio::test]
async fn a_run_that_is_there_and_has_no_steps_acted_nowhere_listed_and_read_alone() {
    let rig = Rig::on_a_file().await;
    let applied = rig.apply("behaviour:test/in-channel@1", json!({})).await;
    let alone = rig.finished(&applied).await;
    let listed = rig.engine.runs(&applied.instance, 5).await.unwrap();
    assert!(alone.steps.is_empty() && listed.len() == 1, "{alone:?}");
    for of in [&listed[0], &alone] {
        let places = rig.engine.places(std::slice::from_ref(of)).await.unwrap();
        assert_eq!(places[&alone.id], Places::default());
    }
}

#[tokio::test]
async fn a_run_read_alone_with_no_steps_yet_is_asked_again_once_it_is_packed() {
    let rig = Rig::on_a_file().await;
    let mut run = told(&rig, &["ch_few"]).await.remove(0);
    // As one read whole just as it was begun: with its event, and no step yet.
    run = RunInfo { steps: Vec::new(), ..rig.engine.run(&run.id).await.unwrap() };
    pack_before(&rig, rig.journal.now_ms()).await;
    let places = rig.engine.places(std::slice::from_ref(&run)).await.unwrap();
    assert_eq!(channels(&places, &run), ["ch_few"], "{places:?}");
    assert_eq!(places[&run.id].event, Some(run.event.clone()));
}

/// How many times the archive is read for `asked`, and what that is answered.
async fn reads_for<T>(rig: &Rig, asked: impl Future<Output = T>) -> (usize, T) {
    let archive = Archive::of(&rig.journal);
    // Each read passes one of these, and stops at none.
    let passed: Vec<Cancel> = (0..50).map(|_| Cancel::new()).collect();
    for one in &passed {
        let go = Cancel::new();
        go.cancel();
        archive.holds_once("read.member", one.clone(), go);
    }
    let answer = asked.await;
    // Those left are let go of, so that the next count is of its own.
    let reads = passed.iter().filter(|one| one.is_cancelled()).count();
    for _ in reads..passed.len() {
        archive.held_at("read.member").await;
    }
    (reads, answer)
}

#[tokio::test]
async fn packed_runs_that_are_together_in_the_archive_are_read_from_it_once_and_say_what_each_says_alone() {
    let rig = Rig::on_a_file().await;
    let mut ids = Vec::new();
    for word in ["quince", "medlar", "sloe"] {
        ids.push(rig.run("behaviour:test/one@1", json!({ "say": word })).await.id);
    }
    assert_eq!(pack_before(&rig, rig.journal.now_ms() + 2 * DAY).await, 3);
    ids.push(rig.run("behaviour:test/one@1", json!({ "say": "damson" })).await.id);
    pack(&rig).await;
    let listed = rig.engine.recent_runs(10, None).await.unwrap();
    let listed: Vec<RunInfo> = listed.into_iter().filter(|run| ids.contains(&run.id)).collect();
    assert_eq!(listed.len(), 4, "{listed:?}");

    let (reads, places) = reads_for(&rig, rig.engine.places(&listed)).await;
    let places = places.unwrap();
    assert_eq!((reads, places.len()), (2, 4), "three are of one part and the fourth of another: {places:?}");
    for run in &listed {
        let (reads, alone) = reads_for(&rig, rig.engine.run(&run.id)).await;
        let alone = alone.unwrap();
        assert_eq!((reads, alone.steps.is_empty()), (1, false), "{alone:?}");
        assert_eq!(places[&run.id], runs::handed::places(&alone));
    }
}
