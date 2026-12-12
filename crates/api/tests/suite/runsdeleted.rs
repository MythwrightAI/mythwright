//! A packed run past the days its project keeps it is deleted, through the
//! Trash (`runs::archive::deleted`, card 1042): its row and every row kept
//! by run go, and its logs, into a deletions file of its project's archive;
//! what something live still needs stays; only the factory's owner sees the
//! night in the Trash, and gives it back as runs that open with their logs,
//! except those the spans said now would delete again; a stop anywhere in a
//! batch leaves no deleted run's line in a part a row names; and a comment
//! removed after its runs were deleted, and after they were given back, is
//! in no file of the factory.

use std::collections::BTreeSet;
use std::path::Path;

use reqwest::{Method, StatusCode};
use runs::archive::{Archive, Halt};
use serde_json::{Value, json};

use crate::Rig;
use crate::packed::{but_archived, comment, pack_all, parts, prune, runs_holding, settled, talking};
use crate::removedwords::delete;

const DAY_MS: i64 = 86_400_000;

/// A process that prints as it is applied, and again each time it is poked: one instance, many runs.
const POKED: &str = "blueprint: poked\npermissions: [shell]\nsteps:\n  ready: { do: noop }\non:\n  poke:\n    event: s.poke\n    steps:\n      say: { do: shell, with: { cmd: CMD } }\n";

/// The shop, with `poked` applied in it: its instance.
pub(crate) async fn poked(rig: &Rig) -> String {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    poking(rig).await
}

/// `poked` applied in the shop: its instance.
pub(crate) async fn poking(rig: &Rig) -> String {
    let source = POKED.replace("CMD", &crate::standin::cmd(&["say", "it was poked"]));
    let applied = rig.send("/api/apply", json!({ "source": source, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    applied["instance"].as_str().unwrap().to_string()
}

/// Pokes `instance` once: the run that began, once it has ended.
pub(crate) async fn poke(rig: &Rig, instance: &str) -> String {
    let mark = rig.mark();
    rig.send("/api/emit/s.poke", json!({ "project": "shop" })).await;
    let own = instance.to_string();
    let ended = rig
        .event("run.finished", |event| {
            event.seq > mark
                && event.data["flow"] == "on.poke"
                && event.source.instance.as_deref() == Some(&own)
        })
        .await;
    ended.source.run.clone().unwrap()
}

/// Deletes every packed run of `project` that is not held, as a night does once they are past its days.
pub(crate) async fn delete_all(rig: &Rig, project: &str) -> runs::archive::deleted::Deleted {
    let journal = rig.node().app.journal.clone();
    let logs = rig.node().app.engine.logs().clone();
    let cut = journal.now_ms() + 2 * DAY_MS;
    Archive::of(&journal)
        .delete((&journal.of(Some(project)), &logs), (project, "2027-01-02"), (cut, &[]), None)
        .await
        .unwrap()
}

/// The same, stopped where `halt` says: the error it stopped with.
async fn delete_halted(rig: &Rig, project: &str, halt: Halt) -> String {
    let journal = rig.node().app.journal.clone();
    let logs = rig.node().app.engine.logs().clone();
    let archive = Archive::of(&journal);
    archive.halts_once(halt);
    let cut = journal.now_ms() + 2 * DAY_MS;
    let stopped =
        archive.delete((&journal.of(Some(project)), &logs), (project, "2027-01-02"), (cut, &[]), None).await;
    stopped.unwrap_err().message
}

/// How many rows of `table` name `run`, in every journal.
pub(crate) async fn rows_naming(rig: &Rig, table: &str, column: &str, run: &str) -> i64 {
    let mut count = 0;
    for journal in rig.node().app.journal.every() {
        let (asked, run) = (format!("SELECT count(*) FROM {table} WHERE {column} = ?1"), run.to_string());
        count += journal
            .db()
            .call(move |connection| connection.query_row(&asked, [run], |row| row.get::<_, i64>(0)))
            .await
            .unwrap();
    }
    count
}

/// Every part a row names, each inflated, and every file of the archive that is not one, each inflated.
async fn named_and_not(rig: &Rig) -> (Vec<String>, Vec<String>) {
    let mut named = BTreeSet::new();
    for journal in rig.node().app.journal.every() {
        let stems: Vec<String> = journal
            .db()
            .call(|connection| {
                connection
                    .prepare("SELECT DISTINCT substr(archived, 1, instr(archived, '@') - 1) FROM runs WHERE archived IS NOT NULL")?
                    .query_map([], |row| row.get(0))?
                    .collect()
            })
            .await
            .unwrap();
        named.extend(stems.into_iter().map(|stem| format!("{stem}.gz")));
    }
    let (mut inside, mut outside) = (Vec::new(), Vec::new());
    for (path, text) in parts(&rig.dir) {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let in_part = !path.parent().unwrap().ends_with("deleted") && named.contains(&name);
        if in_part { inside.push(text) } else { outside.push(text) }
    }
    (inside, outside)
}

/// The deletions files of `project`, each inflated.
pub(crate) fn deletions(dir: &Path, project: &str) -> Vec<String> {
    let folder = dir.join("data/archive/runs").join(project).join("deleted");
    parts(dir).into_iter().filter(|(path, _)| path.starts_with(&folder)).map(|(_, text)| text).collect()
}

/// The Trash as whoever `token` is reads it: its nights of runs deleted.
pub(crate) async fn nights(rig: &Rig, token: &str) -> Vec<Value> {
    let (status, listed) = rig.call(Method::GET, "/api/trash", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    listed["trash"].as_array().unwrap().iter().filter(|one| one["kind"] == "runs").cloned().collect()
}

#[tokio::test]
async fn runs_past_their_days_go_into_the_trash_for_the_owner_alone_and_come_back_with_their_logs() {
    let rig = Rig::owned(Rig::with("api-runsdeleted-trash", |_, _| {}).await).await;
    let instance = poked(&rig).await;
    let mut runs = Vec::new();
    for _ in 0..3 {
        runs.push(poke(&rig, &instance).await);
    }
    let main = rig.read(&format!("/api/runs?instance={instance}&limit=10")).await["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|run| run["flow"] == "main")
        .map(|run| run["id"].as_str().unwrap().to_string())
        .unwrap();
    let mut before = Vec::new();
    for run in &runs {
        let log = rig.read(&format!("/api/runs/{run}/steps/say/log")).await;
        assert_eq!(log["lines"][0]["text"], "it was poked", "{log}");
        before.push((rig.read(&format!("/api/runs/{run}")).await, log));
    }
    assert!(pack_all(&rig, "shop").await.runs >= 4);

    let deleted = delete_all(&rig, "shop").await;
    assert!(
        deleted.runs >= 3 && deleted.batches == 1,
        "its pokes, and what else of the shop ended: {deleted:?}"
    );
    assert!(deleted.held >= 1, "its process's latest main run is held: {deleted:?}");
    // Each is gone, and so is every row kept by it and its log; its process's latest main run stays.
    for run in &runs {
        let (status, _) = rig.get(&format!("/api/runs/{run}")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        for (table, column) in
            [("runs", "id"), ("steps", "run"), ("step_elements", "run"), ("under_way", "run")]
        {
            assert_eq!(rows_naming(&rig, table, column, run).await, 0, "{table} names {run}");
        }
        assert_eq!(rows_naming(&rig, "runs_gone", "run", run).await, 1);
        let log = rig.read(&format!("/api/runs/{run}/steps/say/log")).await;
        assert_eq!(log["lines"].as_array().map_or(0, Vec::len), 0, "{log}");
    }
    assert!(rig.read(&format!("/api/runs/{main}")).await.get("archived").is_some());
    // Each is whole in its deletions file, with its row and its log; no part a row names holds it.
    let kept = deletions(&rig.dir, "shop").join("\n");
    for run in &runs {
        assert!(kept.contains(run.as_str()), "{run} in its deletions file");
    }
    assert!(kept.contains("it was poked"), "its log is kept with it");
    let (inside, _) = named_and_not(&rig).await;
    assert!(runs.iter().all(|run| inside.iter().all(|part| !part.contains(run.as_str()))));

    // The owner sees the night, and nobody else does, nor gives it back.
    let listed = nights(&rig, &rig.token).await;
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert_eq!((listed[0]["project"].as_str(), listed[0]["may"].as_bool()), (Some("shop"), Some(true)));
    assert!(
        listed[0]["called"].as_str().unwrap().starts_with(&format!("{} runs", deleted.runs)),
        "{listed:?}"
    );
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let nell = crate::kept::person(&rig, "Nell").await;
    assert!(nights(&rig, &nell.token).await.is_empty());
    let id = listed[0]["id"].as_str().unwrap().to_string();
    let (status, said) =
        rig.call(Method::POST, &format!("/api/trash/{id}/restore"), Some(&nell.token), Some(json!({}))).await;
    assert!(status.is_client_error(), "{said}");

    // Given back, each opens as it was, with its log; nothing of the night is left.
    let back = rig.send(&format!("/api/trash/{id}/restore"), json!({})).await;
    assert_eq!(back["said"], format!("{} runs given back", deleted.runs), "{back}");
    for (run, (page, log)) in runs.iter().zip(&before) {
        let now = rig.read(&format!("/api/runs/{run}")).await;
        assert_eq!(but_archived(&now), *page, "{now}");
        assert_eq!(rig.read(&format!("/api/runs/{run}/steps/say/log")).await, *log);
        assert_eq!(rows_naming(&rig, "runs_gone", "run", run).await, 0);
    }
    assert!(nights(&rig, &rig.token).await.is_empty());
    assert!(deletions(&rig.dir, "shop").is_empty(), "its deletions file is removed");
}

#[tokio::test]
async fn a_night_given_back_while_the_spans_would_delete_it_again_is_refused_saying_so() {
    let clock = kernel::ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::owned(
        Rig::with("api-runsdeleted-refused", move |config, _| {
            config.clock = Some(std::sync::Arc::new(moved))
        })
        .await,
    )
    .await;
    let instance = poked(&rig).await;
    let run = poke(&rig, &instance).await;
    pack_all(&rig, "shop").await;
    assert!(delete_all(&rig, "shop").await.runs >= 1);
    // The factory keeps runs two days now, counted in the days of its zone (UTC here): what ended on the first of
    // the month is due again by the night of the fourth, and not by the night of the second.
    let said = rig.send("/api/system/logs", json!({ "runs_whole": 1, "runs_deleted": 2 })).await;
    assert_eq!((said["runs_whole"].as_u64(), said["runs_deleted"].as_u64()), (Some(1), Some(2)), "{said}");
    let id = nights(&rig, &rig.token).await[0]["id"].as_str().unwrap().to_string();
    let (status, back) = rig.post(&format!("/api/trash/{id}/restore"), json!({})).await;
    assert!(status.is_success(), "the next night would not delete it: {back}");
    assert!(delete_all(&rig, "shop").await.runs >= 1);
    // On the third, the next night is the fourth's.
    clock.advance(std::time::Duration::from_secs(2 * 24 * 3600));
    let id = nights(&rig, &rig.token).await[0]["id"].as_str().unwrap().to_string();
    let (status, refused) = rig.post(&format!("/api/trash/{id}/restore"), json!({})).await;
    assert!(status.is_client_error(), "{refused}");
    assert!(refused.to_string().contains("would be deleted again the next night"), "{refused}");
    assert_eq!(rows_naming(&rig, "runs_gone", "run", &run).await, 1);
    // Said longer, it comes back.
    rig.send("/api/system/logs", json!({ "runs_deleted": "usual", "runs_whole": "usual" })).await;
    let back = rig.send(&format!("/api/trash/{id}/restore"), json!({})).await;
    assert!(back["said"].as_str().unwrap().ends_with("given back"), "{back}");
    assert_eq!(rig.read(&format!("/api/runs/{run}")).await["id"], run.as_str());
}

#[tokio::test]
async fn deleting_stopped_at_each_point_of_a_batch_leaves_no_deleted_run_in_a_part_a_row_names() {
    for (at, halt) in [Halt::BeforeNaming, Halt::InNaming, Halt::AfterNaming].into_iter().enumerate() {
        let mut rig = Rig::owned(Rig::with(&format!("api-runsdeleted-stop-{at}"), |_, _| {}).await).await;
        let instance = poked(&rig).await;
        let mut runs = Vec::new();
        for _ in 0..2 {
            runs.push(poke(&rig, &instance).await);
        }
        pack_all(&rig, "shop").await;
        let stopped = delete_halted(&rig, "shop", halt).await;
        assert!(stopped.contains("stopped") || stopped.contains("lost"), "{stopped}");
        let gone = halt == Halt::AfterNaming;
        for run in &runs {
            assert_eq!(rows_naming(&rig, "runs", "id", run).await, i64::from(!gone), "{run} after {at}");
            assert_eq!(rows_naming(&rig, "runs_gone", "run", run).await, i64::from(gone), "{run} after {at}");
        }
        // Whatever the stop, no part a row names holds a deleted run's line.
        let (inside, _) = named_and_not(&rig).await;
        if gone {
            assert!(runs.iter().all(|run| inside.iter().all(|part| !part.contains(run.as_str()))));
        }
        // The daemon started again, the next pass finishes it: the old files swept, the logs taken.
        rig.stop().await;
        rig.start().await;
        let again = delete_all(&rig, "shop").await;
        assert!(if gone { again.runs == 0 } else { again.runs >= 2 }, "after {at}: {again:?}");
        if gone {
            assert!(again.swept >= 1 && again.forgotten >= 1, "after {at}: {again:?}");
        }
        let (inside, outside) = named_and_not(&rig).await;
        let kept = deletions(&rig.dir, "shop");
        for run in &runs {
            assert!(
                inside.iter().all(|part| !part.contains(run.as_str())),
                "{run} in a named part after {at}"
            );
            assert_eq!(outside.iter().filter(|file| file.contains(run.as_str())).count(), 1, "after {at}");
            assert_eq!(kept.iter().filter(|file| file.contains(run.as_str())).count(), 1, "after {at}");
            let log = rig.read(&format!("/api/runs/{run}/steps/say/log")).await;
            assert_eq!(log["lines"].as_array().map_or(0, Vec::len), 0, "the log of {run} after {at}: {log}");
        }
    }
}

#[tokio::test]
async fn a_comment_removed_after_its_runs_were_deleted_and_after_they_were_given_back_is_in_no_file() {
    let (mut rig, card) = talking("api-runsdeleted-removed").await;
    let first = comment(&rig, &card, "GONEQ said").await;
    let second = comment(&rig, &card, "BACKQ said").await;
    assert!(runs_holding(&rig, "GONEQ").await.len() >= 2);
    pack_all(&rig, "shop").await;
    let deleted = delete_all(&rig, "shop").await;
    assert!(deleted.runs >= 2, "{deleted:?}");
    assert!(deletions(&rig.dir, "shop").iter().any(|file| file.contains("GONEQ")));
    prune(&rig).await;

    // Removed while they are deleted: cleared in their deletions file, logs and all.
    let (status, said) = delete(&rig, &rig.token, &card, first, "").await;
    assert_eq!(status, StatusCode::OK, "{said}");
    settled(&rig, first).await;
    assert!(
        parts(&rig.dir).iter().all(|(_, text)| !text.contains("GONEQ")),
        "GONEQ in no file of the archive"
    );
    assert!(
        deletions(&rig.dir, "shop").iter().any(|file| file.contains("BACKQ")),
        "the other comment's stay"
    );
    // The next night keeps the file written again, and they are given back.
    let again = delete_all(&rig, "shop").await;
    assert_eq!(again.runs, 0, "{again:?}");
    assert!(
        deletions(&rig.dir, "shop").iter().any(|file| file.contains("BACKQ")),
        "the file written again is kept"
    );
    let id = nights(&rig, &rig.token).await[0]["id"].as_str().unwrap().to_string();
    let back = rig.send(&format!("/api/trash/{id}/restore"), json!({})).await;
    assert!(back["said"].as_str().unwrap().ends_with("given back"), "{back}");

    // Removed once they are back: cleared in their new parts; and neither is in any file.
    let (status, said) = delete(&rig, &rig.token, &card, second, "").await;
    assert_eq!(status, StatusCode::OK, "{said}");
    settled(&rig, second).await;
    for words in ["GONEQ", "BACKQ"] {
        assert_eq!(runs_holding(&rig, words).await, Vec::<String>::new(), "no page shows {words}");
        assert!(
            parts(&rig.dir).iter().all(|(_, text)| !text.contains(words)),
            "{words} in no file of the archive"
        );
    }
    rig.stop().await;
    for words in ["GONEQ", "BACKQ"] {
        assert_eq!(crate::removedwords::files(&rig.dir, words), Vec::<std::path::PathBuf>::new(), "{words}");
    }
}

#[tokio::test]
async fn a_project_says_a_longer_span_and_a_shorter_one_counts_only_where_the_owner_said_it() {
    use typed::runs_kept::Deleted;
    let rig = Rig::owned(Rig::with("api-runsdeleted-spans", |_, _| {}).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let said = rig.read("/api/projects/shop/runs-deleted").await;
    assert_eq!(
        (said["deleted"]["days"].as_u64(), said["deleted"]["factory"].as_u64()),
        (Some(365), Some(365))
    );
    let said = rig.send("/api/projects/shop/runs-deleted", json!({ "days": 400 })).await;
    assert_eq!(said["deleted"]["days"], 400, "{said}");
    // The owner said it, so a shorter one counts too.
    let said = rig.send("/api/projects/shop/runs-deleted", json!({ "days": 120 })).await;
    assert_eq!(said["deleted"]["days"], 120, "{said}");
    let said = rig.send("/api/projects/shop/runs-deleted", json!({ "days": "never" })).await;
    assert_eq!((said["deleted"]["own"].as_str(), said["deleted"]["days"].as_u64()), (Some("never"), None));
    // Somebody else's shorter span is the factory's; their longer one is theirs.
    let (owner, other) = (Some("user:owner"), "user:other".to_string());
    assert_eq!(Deleted::Days(30, Some(other.clone())).days(Some(365), owner), Some(365));
    assert_eq!(Deleted::Days(400, Some(other.clone())).days(Some(365), owner), Some(400));
    assert_eq!(Deleted::Days(30, Some(other)).days(None, owner), None);
    assert_eq!(Deleted::Days(30, owner.map(str::to_string)).days(Some(365), owner), Some(30));
    // Not more than the days a run is kept whole is refused, the factory's and a project's.
    let (status, refused) = rig.post("/api/system/logs", json!({ "runs_deleted": 60 })).await;
    assert!(status.is_client_error() && refused.to_string().contains("is not more than 90"), "{refused}");
    let (status, refused) = rig.post("/api/projects/shop/runs-whole", json!({ "days": 500 })).await;
    assert!(status.is_success(), "never deleted: any span whole is taken: {refused}");
    let (status, refused) = rig.post("/api/projects/shop/runs-deleted", json!({ "days": 100 })).await;
    assert!(status.is_client_error() && refused.to_string().contains("deleted_days"), "{refused}");
}

#[tokio::test]
async fn a_copy_of_the_factory_carries_its_runs_deleted_and_gives_them_back_with_their_logs() {
    let shared = crate::snapshots::Shared::new();
    let prod = shared.factory("prod").await;
    let instance = poked(&prod).await;
    let run = poke(&prod, &instance).await;
    let log = prod.read(&format!("/api/runs/{run}/steps/say/log")).await;
    pack_all(&prod, "shop").await;
    assert!(delete_all(&prod, "shop").await.runs >= 1);

    let to = shared.snapshot("prod-copy");
    crate::snapshots::taken(&prod, &to).await;
    let dev = shared.copy("dev", &to).await;
    let listed = nights(&dev, &dev.token).await;
    assert_eq!(listed.len(), 1, "{listed:?}");
    let id = listed[0]["id"].as_str().unwrap().to_string();
    let back = dev.send(&format!("/api/trash/{id}/restore"), json!({})).await;
    assert!(back["said"].as_str().unwrap().ends_with("given back"), "{back}");
    assert_eq!(dev.read(&format!("/api/runs/{run}")).await["id"], run.as_str());
    assert_eq!(dev.read(&format!("/api/runs/{run}/steps/say/log")).await, log, "its log came with it");
}

/// A child that does nothing, each time it is called with another `n`; and goes on listening once it has, so that
/// a call of it again finds it there and runs it again.
const INNER: &str = "blueprint: inner\nparams:\n  n: {}\nsteps:\n  one: { do: noop }\non:\n  never:\n    event: s.never\n    steps:\n      one: { do: noop }\n";

/// What calls it each time it is poked, with what the poke says.
const CALLS: &str = "blueprint: parent\npermissions: [blueprints]\nsteps:\n  ready: { do: noop }\non:\n  poke:\n    event: s.poke\n    steps:\n      child: { call: inner, with: { n: \"${ event.data.n }\" } }\n";

#[tokio::test]
async fn the_runs_of_a_process_a_comparison_under_way_counts_are_held_until_it_ends() {
    let rig = Rig::owned(Rig::with("api-runsdeleted-compared", |_, _| {}).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let saved = json!({ "path": "@blueprints/inner.bp", "content": INNER });
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(saved)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let asked = json!({ "name": "ways", "project": "shop", "of": "inner", "ways": [{ "name": "one" }, { "name": "other" }] });
    rig.send("/api/comparisons", asked).await;
    let applied = rig.send("/api/apply", json!({ "source": CALLS, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let parent = applied["instance"].as_str().unwrap().to_string();
    // Called three times with something new: the child runs again each time, in the one instance.
    let mut child = String::new();
    for n in 1..=3 {
        let mark = rig.mark();
        rig.send("/api/emit/s.poke", json!({ "project": "shop", "n": n.to_string() })).await;
        let own = parent.clone();
        let ended = rig
            .event("run.finished", |event| {
                event.seq > mark
                    && event.data["flow"] == "on.poke"
                    && event.source.instance.as_deref() == Some(&own)
            })
            .await;
        let run = rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap())).await;
        child = run["steps"][0]["output"]["instance"].as_str().unwrap_or_else(|| panic!("{run}")).to_string();
    }
    let shown = rig.read(&format!("/api/processes/{child}")).await;
    assert_eq!(shown["instance"]["measured"]["compared"], "ways", "{shown}");
    let mut again: Vec<String> =
        shown["runs"].as_array().unwrap().iter().map(|run| run["id"].as_str().unwrap().to_string()).collect();
    assert!(again.len() >= 3, "{shown}");
    // Its latest run is held whatever else holds it; the ones before it are what the comparison holds.
    again.sort();
    again.pop();
    pack_all(&rig, "shop").await;
    let engine = rig.node().app.engine.clone();
    let (journal, logs) = (rig.node().app.journal.clone(), engine.logs().clone());
    let night = |held: Vec<(String, String)>| {
        let (journal, logs) = (journal.clone(), logs.clone());
        async move {
            let cut = journal.now_ms() + 2 * DAY_MS;
            let of = journal.of(Some("shop"));
            Archive::of(&journal)
                .delete((&of, &logs), ("shop", "2027-01-02"), (cut, &held), None)
                .await
                .unwrap()
        }
    };

    // While it is under way, what the comparison counts is held, as the night's caller says it.
    let held = comparisons::Comparisons::under_way(&engine, Some("shop")).await;
    assert_eq!(held, vec![("compared".to_string(), "ways".to_string())]);
    let first = night(held).await;
    assert!(first.held >= 2, "{first:?}");
    for run in &again {
        assert_eq!(rows_naming(&rig, "runs", "id", run).await, 1, "{run} is held");
    }
    // Ended, they go.
    rig.send("/api/comparisons/ways/end", json!({})).await;
    let held = comparisons::Comparisons::under_way(&engine, Some("shop")).await;
    assert!(held.is_empty(), "{held:?}");
    let second = night(held).await;
    assert!(second.runs >= 2, "{second:?}");
    for run in &again {
        assert_eq!(rows_naming(&rig, "runs_gone", "run", run).await, 1, "{run} is deleted");
    }
}
