//! A run older than its project keeps runs whole has its steps and its
//! event's data packed into the project's archive (`runs::archive`): read
//! back whole wherever a run is read, its row where it was; a comment's
//! words removed from it however the removal and the packing meet; a stop
//! anywhere in the naming of a part leaving the run whole in the journal or
//! in a part a row names; and a copy of the factory, and a project moved to
//! a journal of its own, carrying it.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use kernel::{Cancel, ManualClock};
use runs::archive::{Archive, Halt};
use serde_json::{Value, json};

use crate::Rig;
use crate::removedwords::{delete, files, said, seq};

const DAY: Duration = Duration::from_secs(24 * 3600);
const DAY_MS: i64 = 86_400_000;

/// A step that prints, and so writes its log.
fn work(project: &str) -> Value {
    let source = format!(
        "blueprint: work\npermissions: [shell]\nsteps:\n  say:\n    do: shell\n    with: {{ cmd: {} }}\n",
        crate::standin::cmd(&["say", "it was done"])
    );
    json!({ "source": source, "project": project, "wait": true })
}

/// Packs what `project`'s span has made due now, as its nightly process does (`runskept.rs` plays that), in the
/// days of UTC.
async fn pack_due(rig: &Rig, project: &str) -> runs::archive::Packed {
    let said = rig.read(&format!("/api/projects/{project}/runs-whole")).await;
    let days = u32::try_from(said["days"].as_u64().unwrap()).unwrap();
    let journal = rig.node().app.journal.clone();
    let utc = runs::archive::Days::utc();
    let cut = utc.cut(journal.now_ms(), days).unwrap();
    Archive::of(&journal).pack(&journal.of(Some(project)), (project, &utc), cut, None).await.unwrap()
}

/// Hears what is said on a card, says it on (`test.heard`), and that is heard again (`test.again`).
pub(crate) const HEARS: &str = r#"
blueprint: passes-on
permissions: [records]
on:
  said:
    event: record.commented
    steps:
      noted: { do: emit, with: { topic: test.heard, words: "${event.data.body}" } }
  heard:
    event: test.heard
    steps:
      again: { do: emit, with: { topic: test.again, words: "It was: ${event.data.words}" } }
"#;

/// The run `applied` began.
async fn run_of(rig: &Rig, applied: &Value) -> String {
    let instance = applied["instance"].as_str().unwrap();
    let runs = rig.read(&format!("/api/runs?instance={instance}")).await;
    runs["runs"][0]["id"].as_str().unwrap().to_string()
}

/// Every run that has ended in `project` (the empty text for none's) packed, whatever its days.
pub(crate) async fn pack_all(rig: &Rig, project: &str) -> runs::archive::Packed {
    let journal = rig.node().app.journal.clone();
    let of = journal.of(Some(project).filter(|one| !one.is_empty()));
    Archive::of(&journal)
        .pack(&of, (project, &runs::archive::Days::utc()), journal.now_ms() + 2 * DAY_MS, None)
        .await
        .unwrap()
}

/// Every file of the factory's archive, each inflated whole: its parts, and its deletions files.
pub(crate) fn parts(dir: &Path) -> Vec<(PathBuf, String)> {
    fn under(folder: &Path, found: &mut Vec<(PathBuf, String)>) {
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                under(&path, found);
                continue;
            }
            let mut text = String::new();
            let file = std::fs::File::open(&path).unwrap();
            flate2::read::MultiGzDecoder::new(file).read_to_string(&mut text).unwrap();
            found.push((path, text));
        }
    }
    let mut found = Vec::new();
    under(&dir.join("data").join("archive").join("runs"), &mut found);
    found
}

/// The parts that hold `words`, inflated.
fn parts_holding(dir: &Path, words: &str) -> Vec<PathBuf> {
    parts(dir).into_iter().filter(|(_, text)| text.contains(words)).map(|(path, _)| path).collect()
}

/// How many steps of `run` the journals keep as rows.
async fn step_rows(rig: &Rig, run: &str) -> i64 {
    let mut count = 0;
    for journal in rig.node().app.journal.every() {
        let run = run.to_string();
        count += journal
            .db()
            .call(move |connection| {
                connection
                    .query_row("SELECT count(*) FROM steps WHERE run = ?1", [run], |row| row.get::<_, i64>(0))
            })
            .await
            .unwrap();
    }
    count
}

/// A run as its page says it, but where its steps are.
pub(crate) fn but_archived(run: &Value) -> Value {
    let mut run = run.clone();
    run.as_object_mut().unwrap().remove("archived");
    run
}

#[tokio::test]
async fn a_run_packed_after_the_days_its_project_keeps_it_whole_reads_back_whole_and_its_row_stays() {
    let clock = ManualClock::new();
    let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    clock.advance(Duration::from_millis((wall - kernel::Clock::now_ms(&clock)).max(0) as u64));
    let ticking = clock.clone();
    let rig =
        Rig::owned(Rig::with("api-packed", move |config, _| config.clock = Some(Arc::new(ticking))).await)
            .await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied = rig.send("/api/apply", work("shop")).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let run = run_of(&rig, &applied).await;
    let before = rig.read(&format!("/api/runs/{run}")).await;
    let log = rig.read(&format!("/api/runs/{run}/steps/say/log")).await;
    assert_eq!(log["lines"][0]["text"], "it was done", "{log}");

    // The owner's span unless said; the project says its own.
    let said = rig.read("/api/system/logs").await;
    assert_eq!(said["runs_whole"], 90, "{said}");
    let said = rig.send("/api/projects/shop/runs-whole", json!({ "days": 1 })).await;
    assert_eq!((said["days"].clone(), said["own"].clone()), (json!(1), json!(1)), "{said}");
    // Not yet a day older than that: nothing of it is packed.
    assert_eq!(pack_due(&rig, "shop").await.runs, 0);
    assert!(rig.read(&format!("/api/runs/{run}")).await.get("archived").is_none());

    // Three days on, it is packed: by this, or by the shop's nightly process before it.
    clock.advance(3 * DAY);
    pack_due(&rig, "shop").await;

    // Its page, `mw run` and its log read it as it was; its steps are no rows.
    let after = rig.read(&format!("/api/runs/{run}")).await;
    assert_eq!(after["archived"]["day"].as_str().unwrap().len(), 10, "{after}");
    assert_eq!(but_archived(&after), before, "{after}");
    assert_eq!(rig.read(&format!("/api/runs/{run}/steps/say/log")).await, log);
    assert_eq!(step_rows(&rig, &run).await, 0);
    let listed = rig.read("/api/runs?limit=500").await;
    assert!(listed.to_string().contains(&run), "its row is listed as any run's is");
    // A part `zcat` reads, a line a run.
    let held = parts(&rig.dir).into_iter().find(|(_, text)| text.contains(&run)).unwrap();
    assert!(held.0.parent().unwrap().ends_with("archive/runs/shop"), "{:?}", held.0);
    let line = held.1.lines().find(|line| line.contains(&run)).unwrap();
    assert_eq!(serde_json::from_str::<Value>(line).unwrap()["steps"][0]["step"], "say");

    // Said always, nothing more is packed.
    let said = rig.send("/api/projects/shop/runs-whole", json!({ "days": "always" })).await;
    assert_eq!((said["days"].clone(), said["own"].clone()), (Value::Null, json!("always")), "{said}");
    let said = rig.send("/api/system/logs", json!({ "runs_whole": 30 })).await;
    assert_eq!(said["runs_whole"], 30, "{said}");
}

/// A factory whose card's comments are heard and said on by a blueprint of
/// its project's, and the card. Removals are done as they come.
pub(crate) async fn talking(label: &str) -> (Rig, String) {
    let rig = Rig::owned(Rig::with(label, |config, _| config.removes = true).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
    let heard = rig.send("/api/apply", json!({ "source": HEARS, "project": "shop", "wait": true })).await;
    assert_eq!(heard["finished"]["status"], "ok", "{heard}");
    let card = rig.send("/api/board/shop/items", json!({ "title": "Mugs", "body": "" })).await;
    (rig, card["id"].as_str().unwrap().to_string())
}

/// Says `body` on the card and waits for it to have been said on and heard
/// again: its number.
pub(crate) async fn comment(rig: &Rig, card: &str, body: &str) -> u64 {
    let mark = rig.mark();
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": body })).await;
    let heard = body.to_string();
    rig.event("test.again", move |event| {
        event.seq > mark && event.data["words"].as_str().is_some_and(|words| words.contains(heard.as_str()))
    })
    .await;
    rig.event("run.finished", |event| event.seq > mark && event.data["flow"] == "on.heard").await;
    // The card's history is written after the comment, so the second comment's line may not be there yet when the
    // first is (train 176's offline gate, under load): waited for by its own words, not by a count already met.
    loop {
        let before = rig.mark();
        let lines = said(rig, card, 1).await;
        if let Some(line) = lines.iter().rev().find(|line| line["data"]["body"] == body) {
            return seq(line);
        }
        rig.event("collection.history", |event| event.seq > before).await;
    }
}

/// The runs whose page shows `words`.
pub(crate) async fn runs_holding(rig: &Rig, words: &str) -> Vec<String> {
    let runs = rig.read("/api/runs?limit=500").await;
    let mut found = Vec::new();
    for run in runs["runs"].as_array().into_iter().flatten() {
        let id = run["id"].as_str().unwrap_or_default();
        if rig.read(&format!("/api/runs/{id}")).await.to_string().contains(words) {
            found.push(id.to_string());
        }
    }
    found
}

/// Every run that has ended but `but`.
async fn ended_but(rig: &Rig, but: &[String]) -> Vec<String> {
    let runs = rig.read("/api/runs?limit=500").await;
    let ended = runs["runs"].as_array().into_iter().flatten().filter(|run| run["status"] != "running");
    let ids = ended.map(|run| run["id"].as_str().unwrap_or_default().to_string());
    ids.filter(|id| !but.contains(id)).collect()
}

/// The pages of `runs`, as they are now.
async fn pages(rig: &Rig, runs: &[String]) -> Vec<Value> {
    let mut found = Vec::new();
    for id in runs {
        found.push(rig.read(&format!("/api/runs/{id}")).await);
    }
    found
}

/// Takes every event housekeeping may take: all but the newest of each journal.
pub(crate) async fn prune(rig: &Rig) {
    for journal in rig.node().app.journal.every() {
        journal.prune_events(journal.now_ms() + 1, 1).await.unwrap();
    }
}

/// Waits for the removal of the comment at `comment` to be owed no more.
pub(crate) async fn settled(rig: &Rig, comment: u64) {
    rig.event("comment.settled", move |event| event.data["comment"] == comment).await;
}

/// That `words` are on no page, in no part of the archive inflated, and,
/// once the factory is stopped, in no file of its data.
async fn nowhere(rig: &mut Rig, words: &str) {
    assert_eq!(runs_holding(rig, words).await, Vec::<String>::new(), "no run's page shows {words}");
    assert_eq!(parts_holding(&rig.dir, words), Vec::<PathBuf>::new(), "no part holds {words}");
    rig.stop().await;
    assert_eq!(files(&rig.dir, words), Vec::<PathBuf>::new(), "{words} is in no file once it is settled");
}

#[tokio::test]
async fn a_comment_removed_after_the_runs_that_kept_it_were_packed_and_its_events_pruned_is_cleared_from_their_parts()
 {
    let (mut rig, card) = talking("api-packed-removed").await;
    let at = comment(&rig, &card, "PACKEDQ said").await;
    let other = comment(&rig, &card, "KEPTQ too").await;
    let holding = runs_holding(&rig, "PACKEDQ").await;
    assert!(holding.len() >= 2, "begun by it, and the one that heard what that said on: {holding:?}");
    let packed = pack_all(&rig, "shop").await;
    assert!(packed.runs >= 4, "{packed:?}");
    let old: Vec<PathBuf> = parts(&rig.dir).into_iter().map(|(path, _)| path).collect();
    assert!(!parts_holding(&rig.dir, "PACKEDQ").is_empty());
    let others = ended_but(&rig, &holding).await;
    let before = pages(&rig, &others).await;
    prune(&rig).await;

    let (status, deleted) = delete(&rig, &rig.token, &card, at, "").await;
    assert_eq!(status, reqwest::StatusCode::OK, "{deleted}");
    settled(&rig, at).await;
    // Every other run of those parts reads back as it was, the other comment's words with it.
    assert_eq!(pages(&rig, &others).await, before);
    assert!(!runs_holding(&rig, "KEPTQ").await.is_empty(), "{other}");
    // The parts it was in are written again, and the old ones gone from the disk.
    assert!(old.iter().any(|path| !path.exists()), "{old:?}");
    nowhere(&mut rig, "PACKEDQ").await;
}

/// How packing and a removal meet.
#[derive(Clone, Copy, PartialEq)]
enum Meet {
    /// The pack has read the runs and written its part as the removal comes.
    PackFirst,
    /// The removal holds the lock and is about to clear a run as the pack comes.
    ClearFirst,
    /// The pack comes between two pieces of the removal's walk of the runs not packed.
    MidWalk,
}

async fn met(label: &str, meet: Meet, skips_lock: bool) {
    let (mut rig, card) = talking(label).await;
    let at = comment(&rig, &card, "MEETQ said").await;
    let held = runs_holding(&rig, "MEETQ").await;
    assert!(held.len() >= 2, "{held:?}");
    prune(&rig).await;
    let archive = Archive::of(&rig.node().app.journal);
    archive.skips_lock(skips_lock);
    let (reached, go) = (Cancel::new(), Cancel::new());
    let point = match meet {
        Meet::PackFirst => "pack.named",
        Meet::ClearFirst => "clear.locked",
        Meet::MidWalk => "holding.piece",
    };
    archive.holds_once(point, reached.clone(), go.clone());
    let packing = |rig: &Rig| {
        let journal = rig.node().app.journal.clone();
        tokio::spawn(async move {
            let of = journal.of(Some("shop"));
            Archive::of(&journal)
                .pack(&of, ("shop", &runs::archive::Days::utc()), journal.now_ms() + 2 * DAY_MS, None)
                .await
        })
    };
    let pack = match meet {
        Meet::PackFirst => {
            let pack = packing(&rig);
            crate::soon("the pack to have written its part", reached.cancelled()).await;
            let (status, deleted) = delete(&rig, &rig.token, &card, at, "").await;
            assert_eq!(status, reqwest::StatusCode::OK, "{deleted}");
            if skips_lock {
                // With nothing to hold it, the removal clears the rows the pack read: its naming write finds them changed.
                crate::soon("the removal to clear the rows", async {
                    while !runs_holding(&rig, "MEETQ").await.is_empty() {
                        tokio::task::yield_now().await;
                    }
                })
                .await;
            }
            go.cancel();
            pack.await.unwrap().unwrap()
        }
        Meet::ClearFirst | Meet::MidWalk => {
            let (status, deleted) = delete(&rig, &rig.token, &card, at, "").await;
            assert_eq!(status, reqwest::StatusCode::OK, "{deleted}");
            crate::soon("the removal to come to where it is held", reached.cancelled()).await;
            let pack = packing(&rig);
            if skips_lock || meet == Meet::MidWalk {
                // Nothing holds it: it packs the runs with the words in them, before they are cleared.
                let packed = pack.await.unwrap().unwrap();
                assert!(!parts_holding(&rig.dir, "MEETQ").is_empty(), "{packed:?}");
                go.cancel();
                packed
            } else {
                go.cancel();
                pack.await.unwrap().unwrap()
            }
        }
    };
    assert!(pack.runs >= 2, "{pack:?}");
    settled(&rig, at).await;
    archive.skips_lock(false);
    nowhere(&mut rig, "MEETQ").await;
}

#[tokio::test]
async fn a_removal_that_comes_as_a_pack_names_its_part_clears_the_run_in_the_part() {
    met("api-packed-pack-first", Meet::PackFirst, false).await;
}

#[tokio::test]
async fn a_removal_that_comes_as_a_pack_names_its_part_with_the_lock_skipped_has_the_pack_find_the_rows_changed()
 {
    met("api-packed-pack-first-unlocked", Meet::PackFirst, true).await;
}

#[tokio::test]
async fn a_pack_that_comes_as_a_removal_clears_a_run_packs_the_run_cleared() {
    met("api-packed-clear-first", Meet::ClearFirst, false).await;
}

#[tokio::test]
async fn a_pack_that_comes_as_a_removal_clears_a_run_with_the_lock_skipped_has_the_removal_clear_its_part() {
    met("api-packed-clear-first-unlocked", Meet::ClearFirst, true).await;
}

#[tokio::test]
async fn a_run_packed_while_a_removal_walks_the_runs_not_packed_is_found_by_what_it_named() {
    met("api-packed-mid-walk", Meet::MidWalk, false).await;
}

/// The files of `shop`'s archive, by name.
fn named_files(rig: &Rig) -> Vec<String> {
    let folder = rig.dir.join("data").join("archive").join("runs").join("shop");
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn a_stop_anywhere_in_naming_a_part_leaves_the_run_whole_in_the_journal_or_in_a_part_a_row_names() {
    let rig = Rig::owned(Rig::with("api-packed-stopped", |_, _| {}).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied = rig.send("/api/apply", work("shop")).await;
    let run = run_of(&rig, &applied).await;
    let before = rig.read(&format!("/api/runs/{run}")).await;
    let (journal, archive) = (rig.node().app.journal.clone(), Archive::of(&rig.node().app.journal));
    let shop = journal.of(Some("shop"));
    let cut = journal.now_ms() + 2 * DAY_MS;

    // Stopped with the part on the disk and nothing named, or with the write that names it lost.
    for halt in [Halt::BeforeNaming, Halt::InNaming] {
        archive.halts_once(halt);
        assert!(archive.pack(&shop, ("shop", &runs::archive::Days::utc()), cut, None).await.is_err());
        assert_eq!(rig.read(&format!("/api/runs/{run}")).await, before, "whole in the journal");
        assert!(step_rows(&rig, &run).await >= 1);
        assert_eq!(named_files(&rig).len(), 1, "one part no row names: {:?}", named_files(&rig));
    }
    // The next pass sweeps it, and packs.
    let packed = archive.pack(&shop, ("shop", &runs::archive::Days::utc()), cut, None).await.unwrap();
    // (A run that ended as it packed may make a part more.)
    assert!(packed.swept == 1 && packed.parts >= 1, "{packed:?}");
    let named: Vec<String> = parts(&rig.dir)
        .into_iter()
        .filter(|(_, text)| text.contains(&run))
        .map(|(path, _)| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(named.len(), 1, "{named:?}");
    let after = rig.read(&format!("/api/runs/{run}")).await;
    assert_eq!(but_archived(&after), before);
    assert_eq!(step_rows(&rig, &run).await, 0);

    // A part written again whose naming write is lost: the old part is still named and read.
    let stem = named[0].trim_end_matches(".gz").to_string();
    archive.halts_once(Halt::InNaming);
    let lock = archive.lock("shop").await;
    let rewritten = archive.rewrite(&shop, "shop", &stem, |_| true, |_, _| Ok(())).await;
    drop(lock);
    assert!(rewritten.is_err());
    let next = format!("{}.gz", runs::archive::Place::next(&stem));
    let there = named_files(&rig);
    assert!(
        there.contains(&named[0]) && there.contains(&next),
        "the old part, and the new one no row names: {there:?}"
    );
    assert_eq!(rig.read(&format!("/api/runs/{run}")).await, after);
    // The next pass sweeps the one no row names.
    let packed = archive.pack(&shop, ("shop", &runs::archive::Days::utc()), cut, None).await.unwrap();
    assert_eq!(packed.swept, 1, "{packed:?}");
    let now = named_files(&rig);
    assert!(
        now.contains(&named[0]) && !now.contains(&format!("{}.gz", runs::archive::Place::next(&stem))),
        "{now:?}"
    );
    // A part that is gone is said: the run reads with its row, and why it has no steps.
    std::fs::remove_file(rig.dir.join("data/archive/runs/shop").join(&named[0])).unwrap();
    let mark = rig.mark();
    let unread = rig.read(&format!("/api/runs/{run}")).await;
    assert!(unread["archived"]["unread"].as_str().unwrap().contains("not in the archive"), "{unread}");
    assert_eq!((unread["status"].clone(), unread.get("steps")), (before["status"].clone(), None));
    rig.event("runs.unread", |event| event.seq > mark).await;
    let stopped = archive.pack(&shop, ("shop", &runs::archive::Days::utc()), cut, None).await.unwrap();
    assert!(stopped.stopped.unwrap().contains("is not there"));
}

#[tokio::test]
async fn a_copy_of_the_factory_carries_the_parts_its_rows_name_and_reads_them_back() {
    let shared = crate::snapshots::Shared::new();
    let prod = shared.factory("prod").await;
    prod.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let run = run_of(&prod, &prod.send("/api/apply", work("shop")).await).await;
    let before = prod.read(&format!("/api/runs/{run}")).await;
    assert!(pack_all(&prod, "shop").await.runs >= 1);
    let packed = prod.read(&format!("/api/runs/{run}")).await;
    // And a file no row names, which no copy takes.
    std::fs::write(prod.dir.join("data/archive/runs/shop/2000-01-01.0.0.gz"), b"no part").unwrap();

    let to = shared.snapshot("prod-copy");
    crate::snapshots::taken(&prod, &to).await;
    let copied: Vec<String> = std::fs::read_dir(to.join("archive/runs/shop"))
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(!copied.is_empty() && !copied.iter().any(|name| name.starts_with("2000-")), "{copied:?}");
    let dev = shared.copy("dev", &to).await;
    let read = dev.read(&format!("/api/runs/{run}")).await;
    // A copy holds no logs, so no step says it printed into one.
    let unlogged = |run: &Value| {
        let mut steps = run["steps"].clone();
        steps
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .for_each(|step| drop(step.as_object_mut().unwrap().remove("logged")));
        steps
    };
    assert_eq!(unlogged(&read), unlogged(&packed), "{read}");
    assert_eq!(unlogged(&read), unlogged(&before));
    assert!(read["archived"]["unread"].is_null(), "{read}");
}

#[tokio::test]
async fn a_project_moved_to_a_journal_of_its_own_reads_its_packed_runs_back_and_takes_what_they_named() {
    if crate::one_journal() {
        return;
    }
    let (mut rig, data) = crate::apart::rig("api-packed-moved").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.stop().await;
    crate::moved::from_before(&data);
    let begun = rig.mark();
    rig.start().await;
    crate::apart::counter(&rig, "shop").await;
    let mark = rig.mark();
    crate::apart::thing(&rig, "shop", 7).await;
    rig.event("run.finished", |event| event.seq > mark && event.data["flow"] == "on.thing").await;
    let runs = rig.read("/api/runs?limit=500&project=shop").await;
    let thing =
        runs["runs"].as_array().unwrap().iter().find(|run| run["flow"] == "on.thing").unwrap().clone();
    let run = thing["id"].as_str().unwrap().to_string();
    let before = rig.read(&format!("/api/runs/{run}")).await;
    assert!(pack_all(&rig, "shop").await.runs >= 1);
    // What the start began for the project's conductor is over too: with any of it under way the project is left where
    // it is, and nothing is refused.
    crate::moved::settled(&rig, "shop", begun, true).await;
    rig.stop().await;
    let factory = data.join("journal.db");
    assert!(crate::apart::rows(&factory, "run_named") >= 1, "the number it heard, named");
    let mut left = Vec::new();
    let moved = api::moved::run(&data, None, None, |asked| {
        left = asked.projects.iter().flat_map(|project| project.in_the_way.clone()).collect();
    });
    assert_eq!(moved.await.unwrap().len(), 1, "what was in the way: {left:?}");
    let own = data.join("journals").join("shop.db");
    assert!(crate::apart::rows(&own, "run_named") >= 1);
    rig.start().await;
    let read = rig.read(&format!("/api/runs/{run}")).await;
    assert_eq!(but_archived(&read), before, "{read}");
}
