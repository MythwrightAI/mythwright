//! A project of a factory from before is moved to a journal of its own
//! when its owner asks (`api::moved`): while the factory is stopped, at
//! rest, with everything that was running for it taken up afterwards by
//! a conductor of the project's own; left where it is, and said why,
//! while something of it is under way; and cut off anywhere it is as it
//! was or it is moved, with what the cut left taken away by the daemon
//! as it starts.

use std::path::Path;

use api::moved::Stop;
use serde_json::{Value, json};

use crate::Rig;
use crate::apart::{COUNTER, counter, heard, ids, rig, rows, thing};

/// Waits, in its steps, for something nobody says: a run under way for
/// as long as it is there.
const WAITS: &str = r#"
blueprint: waits
steps:
  for_it: { do: wait, with: { event: s.never } }
"#;

/// Makes every project there is one of a factory from before: no row
/// says it has a journal, and no file is kept for one.
pub(crate) fn from_before(data: &Path) {
    let connection = journal::copy::Connection::open(data.join("journal.db")).unwrap();
    connection.execute("DELETE FROM journals", []).unwrap();
    let _ = std::fs::remove_dir_all(data.join("journals"));
}

/// Has the journal of `project` keep only `keeps` of it
/// (`journal::keeps`), as a program before this one listed or made it:
/// its row says so, and its file holds nothing of the tables such a
/// journal does not keep, which a file made now was given a few rows of
/// as the project was added. Below what is run, that is the runner's
/// rows, what is kept beside them and what was said: a start stopped
/// just after the project was added has the project's conductor applied
/// there under load, and a start after this one, which reads none of
/// it, gives the project another (card 1354's crowd).
pub(crate) fn kept_less(data: &Path, project: &str, keeps: i64) {
    let connection = journal::copy::Connection::open(data.join("journal.db")).unwrap();
    let said = connection.execute("UPDATE journals SET keeps = ?1 WHERE project = ?2", (keeps, project));
    assert_eq!(said.unwrap(), 1, "`{project}` has a journal of its own");
    let own = journal::copy::Connection::open(data.join("journals").join(format!("{project}.db"))).unwrap();
    let above = studio::apart::KEPT_APART.iter().chain(agents::apart::KEPT_APART);
    for (table, _) in above.filter(|(_, level)| keeps < *level) {
        own.execute(&format!("DELETE FROM {table}"), []).unwrap();
    }
    if keeps < journal::keeps::RUNS {
        // The deepest first, as a move takes them out; a file made with no run in it yet has none of them.
        let there = |table: &str| {
            let asked = "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)";
            own.query_row(asked, [table], |row| row.get::<_, bool>(0)).unwrap()
        };
        for (table, _) in runs::apart::TABLES.iter().rev().filter(|(table, _)| there(table)) {
            own.execute(&format!("DELETE FROM {table}"), []).unwrap();
        }
        for (name, _, _) in runs::beside::KEPT {
            own.execute("DELETE FROM kv WHERE namespace = ?1", [name]).unwrap();
        }
        own.execute("DELETE FROM events", []).unwrap();
    }
}

/// The rows of `journals`, as (project, file, keeps, whether it was
/// moved).
pub(crate) fn listed(data: &Path) -> Vec<(String, String, i64, bool)> {
    let connection = journal::copy::Connection::open(data.join("journal.db")).unwrap();
    let listed = journal::listed(&connection).unwrap();
    listed.into_iter().map(|one| (one.project, one.file, one.keeps, one.moved.is_some())).collect()
}

/// Says a thing of `project` and waits until its counter has heard it
/// and is at rest again: the run of its handler over, which is when a
/// project may be moved.
async fn told(rig: &Rig, project: &str, n: u64) {
    let mark = rig.mark();
    thing(rig, project, n).await;
    rig.event("run.finished", |event| event.seq > mark && event.data["flow"] == "on.thing").await;
}

/// Waits until what a start since `mark` began for the conductor of `project` is over, and for what keeps its runs:
/// each is work a move waits for (`in_the_way`), which a factory stopped just after it started may have under way.
/// One applied by that start (`fresh`) runs its steps, which apply what keeps its runs, whose own first steps run
/// beside; then it listens, and runs again for that. Listening by the time the start said `system.started`, or taken
/// up from before, it runs again for that too (K1, its runs kept at each start; train 132's crowd found each of them
/// under way at a stop).
pub(crate) async fn settled(rig: &Rig, project: &str, mark: u64, fresh: bool) {
    let said = rig.event("system.started", |event| event.seq > mark).await.seq;
    let finished = |id: String, flow: &'static str, after: u64| {
        rig.event("run.finished", move |event| {
            event.seq > after
                && event.source.instance.as_deref() == Some(id.as_str())
                && event.data["flow"] == flow
        })
    };
    let id = match fresh {
        true => {
            let applied = |key: &'static str| {
                rig.event("instance.started", move |event| {
                    event.seq > mark && event.data["project"] == project && event.data["key"] == key
                })
            };
            let id =
                applied("conductor").await.source.instance.clone().expect("an instance says which it is");
            let mine = id.clone();
            let active = rig
                .event("instance.active", move |event| {
                    event.seq > mark && event.source.instance.as_deref() == Some(mine.as_str())
                })
                .await;
            finished(id.clone(), "on.listening", mark).await;
            let kept =
                applied("runs-kept").await.source.instance.clone().expect("an instance says which it is");
            rig.event("instance.active", move |event| {
                event.seq > mark && event.source.instance.as_deref() == Some(kept.as_str())
            })
            .await;
            if active.seq > said {
                return;
            }
            id
        }
        false => {
            let filter = runner::ProcessFilter {
                live_only: true,
                project: Some(project.to_string()),
                limit: 100,
                ..runner::ProcessFilter::default()
            };
            let live = rig.node().app.engine.processes(filter).await.unwrap();
            let conductor = live.into_iter().find(|one| one.key == "conductor");
            conductor.expect("the project has its conductor").id
        }
    };
    finished(id, "on.started", said).await;
}

/// Holds the stopped factory at `data` to having nothing of its one project in the way of a move, saying what is
/// where there is: a move cut off is only a move begun.
fn at_rest(data: &Path) {
    let asked = api::moved::look(data, None).unwrap();
    for project in &asked.projects {
        assert!(project.moves(), "`{}` is in the way: {}", project.id, project.in_the_way.join("; "));
    }
}

/// How often the counter of `project` said it heard something.
async fn heard_times(rig: &Rig, project: &str) -> usize {
    let query = journal::EventQuery { topics: "s.heard".into(), limit: 10_000, ..Default::default() };
    let instances = ids(&rig.read(&format!("/api/processes?project={project}")).await);
    let all = rig.said(query).await;
    all.iter().filter(|event| event.source.instance.as_ref().is_some_and(|id| instances.contains(id))).count()
}

#[tokio::test]
async fn a_project_from_before_is_moved_to_a_journal_of_its_own_and_goes_on_from_where_it_was() {
    if crate::one_journal() {
        return;
    }
    let (mut rig, data) = rig("moved").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.stop().await;
    from_before(&data);
    let begun = rig.mark();
    rig.start().await;
    // Something of the project from before, alive and at rest, which
    // has heard one thing; a project added by this program beside it;
    // and something that is nobody's.
    let (shop, run) = counter(&rig, "shop").await;
    told(&rig, "shop", 1).await;
    rig.send("/api/projects", json!({ "name": "Yard", "set_up": false })).await;
    let (yard, _) = counter(&rig, "yard").await;
    let asked = json!({ "source": COUNTER.replace("counter", "nobodys"), "wait": true });
    let nobodys = rig.send("/api/apply", asked).await["instance"].as_str().unwrap().to_string();
    let (factory, own) = (data.join("journal.db"), data.join("journals").join("shop.db"));
    assert_eq!(rows(&factory, "instances"), 2, "the project's from before, and nobody's");

    // It is asked of a factory that is stopped, and of no other.
    let running = api::moved::look(&data, None).expect_err("a factory that is running");
    assert!(running.message.contains("is running"), "{}", running.message);
    // What the start began for the project's conductor is over too: a project is moved only at rest.
    settled(&rig, "shop", begun, true).await;
    rig.stop().await;
    // What looks after it and what was decided of it are on its row, and go with it.
    let looked_after = |file: &Path| {
        let connection = journal::copy::Connection::open(file).unwrap();
        let read = "SELECT supervisor, decided FROM instances WHERE id = ?1";
        connection
            .query_row(read, [&shop], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
            .unwrap()
    };
    {
        let connection = journal::copy::Connection::open(&factory).unwrap();
        let written = "UPDATE instances SET supervisor = 'watcher', decided = 'kept' WHERE id = ?1";
        assert_eq!(connection.execute(written, [&shop]).unwrap(), 1);
    }

    // Asked first, it says what there is and changes nothing.
    let asked = api::moved::look(&data, None).unwrap();
    let said: Vec<_> = asked
        .projects
        .iter()
        .map(|project| (project.id.as_str(), project.moves(), project.apart()))
        .collect();
    assert_eq!(said, [("shop", true, false), ("yard", false, true)]);
    assert!(asked.projects[0].held() >= 4, "an instance, its version, its runs and their steps");
    assert!(!own.exists());
    assert!(
        api::moved::look(&data, Some("nothing")).unwrap_err().message.contains("has no project `nothing`")
    );

    let mut shown = Vec::new();
    let moved = api::moved::run(&data, None, None, |asked| {
        shown = asked.projects.iter().map(|project| project.id.clone()).collect();
    })
    .await
    .unwrap();
    assert_eq!(shown, ["shop", "yard"]);
    assert_eq!(moved.len(), 1);
    assert_eq!((moved[0].project.as_str(), moved[0].file.as_str()), ("shop", "shop.db"));
    // Every row of it is in its own file, and the factory's keeps what
    // is nobody's.
    assert_eq!((rows(&factory, "instances"), rows(&own, "instances")), (1, 1));
    assert!(rows(&own, "runs") >= 2 && rows(&own, "steps") >= 2 && rows(&own, "places") >= 1);
    assert_eq!(looked_after(&own), ("watcher".to_string(), "kept".to_string()));
    assert_eq!(
        listed(&data),
        [
            ("shop".to_string(), "shop.db".to_string(), journal::keeps::MADE_AT, true),
            ("yard".to_string(), "yard.db".to_string(), journal::keeps::MADE_AT, false)
        ]
    );
    // Asked again there is nothing to do.
    assert!(api::moved::look(&data, None).unwrap().projects.iter().all(|project| project.apart()));
    assert!(api::moved::run(&data, None, None, |_| {}).await.unwrap().is_empty());

    // The daemon that next starts says it was done, once, and takes up
    // what was running for the project in the project's own conductor:
    // the same instance, which goes on hearing from where it had got to.
    rig.start().await;
    let said = rig.event("system.moved_apart", |_| true).await;
    assert_eq!(
        (said.data["moved"].as_str(), said.data["journal"].as_str()),
        (Some("shop"), Some("project:shop"))
    );
    // The counter, and the project's conductor and what keeps its runs, which go with it.
    assert_eq!(said.data["rows"]["instances"], json!(3), "{}", said.data);
    assert_eq!(said.data["at"], json!(moved[0].at));
    assert_eq!(rig.count_of("system.move_cleared").await, 0);
    let one = rig.read(&format!("/api/processes/{shop}")).await;
    assert_eq!(
        (&one["instance"]["status"], &one["instance"]["state"]["heard"]),
        (&json!("active"), &json!(1))
    );
    thing(&rig, "shop", 2).await;
    thing(&rig, "shop", 3).await;
    assert_eq!(heard(&rig, &shop).await, json!(3));
    assert_eq!(heard_times(&rig, "shop").await, 3, "each thing heard once, before the move and after");
    // What ran before it was moved is read as ever, and what is applied
    // for it now is the one there is.
    assert_eq!(rig.read(&format!("/api/runs/{run}")).await["instance"], json!(shop));
    let again = rig.send("/api/apply", json!({ "source": COUNTER, "project": "shop", "wait": true })).await;
    assert_eq!((again["instance"].as_str(), again["created"].as_bool()), (Some(shop.as_str()), Some(false)));
    assert_eq!(ids(&rig.read("/api/processes?project=shop").await), std::slice::from_ref(&shop));
    // What it does from now on is written in its own file.
    let runs = rows(&own, "runs");
    told(&rig, "shop", 4).await;
    assert!(rows(&own, "runs") > runs);
    // The others are as they were.
    told(&rig, "yard", 1).await;
    assert_eq!(heard(&rig, &yard).await, json!(1));
    assert_eq!(rig.read(&format!("/api/processes/{nobodys}")).await["instance"]["status"], "active");

    // Said once: a daemon started again says nothing of it.
    rig.restart().await;
    assert_eq!(rig.count_of("system.moved_apart").await, 1);
    thing(&rig, "shop", 5).await;
    assert_eq!(heard(&rig, &shop).await, json!(5));
}

#[tokio::test]
async fn a_project_with_something_under_way_is_left_where_it_is_and_whoever_asked_is_told_what() {
    if crate::one_journal() {
        return;
    }
    let (mut rig, data) = rig("moved-under-way").await;
    for name in ["Shop", "Yard"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    rig.stop().await;
    from_before(&data);
    let mark = rig.mark();
    rig.start().await;
    // One project at rest, its conductor's own work that the start began over too, and one with a run of its steps
    // waiting.
    for project in ["yard", "shop"] {
        settled(&rig, project, mark, true).await;
    }
    let (yard, _) = counter(&rig, "yard").await;
    let waits = rig.send("/api/apply", json!({ "source": WAITS, "project": "shop" })).await;
    let waits = waits["instance"].as_str().unwrap().to_string();
    rig.event("step.started", |event| event.source.instance.as_deref() == Some(waits.as_str())).await;
    rig.stop().await;

    let asked = api::moved::look(&data, Some("shop")).unwrap();
    assert!(!asked.projects[0].moves());
    let why = asked.projects[0].in_the_way.join("; ");
    assert!(why.contains("`waits`") && why.contains(&waits) && why.contains("under way"), "{why}");
    // Asked for by name it is refused, saying what is in the way and
    // what to do; asked for with the rest, the rest are moved.
    let refused = api::moved::run(&data, Some("shop"), None, |_| {}).await.expect_err("something under way");
    assert!(refused.message.contains("is moved only at rest"), "{}", refused.message);
    assert!(
        refused.message.contains(&waits) && refused.message.contains("Nothing was moved"),
        "{}",
        refused.message
    );
    assert!(listed(&data).is_empty());
    // A turn of one of a project's agents that is waiting, or running
    // (its program may be going on without the daemon), is in the way
    // as a run is.
    let turn = |sql: &str| {
        let connection = journal::copy::Connection::open(data.join("journal.db")).unwrap();
        connection.execute_batch(sql).unwrap();
    };
    turn(
        "INSERT INTO slots (name, adapter, project, instructions, scopes, permission_mode, active, created, updated)
             VALUES ('yard-worker-1', 'builtin', 'yard', '', '[]', 'edit', 1, 1, 1);
         INSERT INTO turns (id, slot, kind, thread, prompt, options, status, created)
             VALUES ('turn_1', 'yard-worker-1', 'task', 'lane:yard-1', 'do it', '{}', 'running', 2);",
    );
    let asked = api::moved::look(&data, Some("yard")).unwrap();
    assert_eq!(asked.projects[0].in_the_way, ["a turn of the agent `yard-worker-1` is running (turn_1)"]);
    assert!(api::moved::run(&data, None, None, |_| {}).await.unwrap().is_empty());
    turn("DELETE FROM turns WHERE id = 'turn_1'; DELETE FROM slots WHERE name = 'yard-worker-1';");
    let moved = api::moved::run(&data, None, None, |_| {}).await.unwrap();
    assert_eq!(moved.iter().map(|moved| moved.project.as_str()).collect::<Vec<_>>(), ["yard"]);
    assert_eq!(listed(&data), [("yard".to_string(), "yard.db".to_string(), journal::keeps::MADE_AT, true)]);

    // What was under way goes on where it was, with the factory's own
    // conductor; stopped, and the factory stopped, it is moved.
    let begun = rig.mark();
    rig.start().await;
    let one = rig.read(&format!("/api/processes/{waits}")).await;
    assert_ne!(one["instance"]["status"], "stopped", "{one}");
    told(&rig, "yard", 1).await;
    assert_eq!(heard(&rig, &yard).await, json!(1));
    // Stopped, and the run it had under way over, which is said a
    // moment after the stopping is answered.
    let mark = rig.mark();
    rig.send(&format!("/api/processes/{waits}/stop"), json!({})).await;
    rig.event("run.finished", |event| {
        event.seq > mark && event.source.instance.as_deref() == Some(waits.as_str())
    })
    .await;
    settled(&rig, "shop", begun, false).await;
    rig.stop().await;
    let moved = api::moved::run(&data, Some("shop"), None, |_| {}).await.unwrap();
    assert_eq!(moved.len(), 1);
    rig.start().await;
    assert_eq!(rows(&data.join("journals").join("shop.db"), "instances"), 1);
    assert_eq!(rig.count_of("system.moved_apart").await, 2);
}

#[tokio::test]
async fn a_move_cut_off_leaves_the_project_as_it_was_or_moved_and_the_daemon_clears_what_it_left() {
    if crate::one_journal() {
        return;
    }
    let (mut rig, data) = rig("moved-cut").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.stop().await;
    // As a program from before this one listed a journal: a file that
    // keeps nothing of what is run.
    kept_less(&data, "shop", journal::keeps::NOTHING);
    let mark = rig.mark();
    rig.start().await;
    let (shop, _) = counter(&rig, "shop").await;
    told(&rig, "shop", 1).await;
    // The project's conductor, which the factory's gives it as this start takes up what the last left, at rest: one
    // of its runs under way at the stop keeps the project from being moved (`in_the_way`), which is no move cut off.
    // Under load it was still listening here once in a few runs (card 953's crowd). The one this start gave, applied
    // since the mark: one the start before applied, in the file that keeps nothing now, is never run again (card 1354).
    settled(&rig, "shop", mark, true).await;
    rig.stop().await;
    let (factory, journals) = (data.join("journal.db"), data.join("journals"));
    let files = |journals: &Path| -> Vec<String> {
        let mut files: Vec<String> = std::fs::read_dir(journals)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".db"))
            .collect();
        files.sort();
        files
    };

    // Cut off with the project's file written and nothing decided: the
    // project is as it was, and the daemon takes the file away as it
    // starts, and says so.
    at_rest(&data);
    let moved = api::moved::run(&data, None, Some(Stop::Written), |_| {}).await.unwrap();
    assert!(moved.is_empty());
    assert_eq!(files(&journals), ["shop.2.db", "shop.db"]);
    assert_eq!(listed(&data), [("shop".to_string(), "shop.db".to_string(), 0, false)]);
    assert_eq!(rows(&factory, "instances"), 1);
    let mark = rig.mark();
    rig.start().await;
    let cleared = rig.event("system.move_cleared", |_| true).await;
    assert_eq!(cleared.data["files"], json!(1), "{}", cleared.data);
    assert_eq!(files(&journals), ["shop.db"]);
    assert_eq!(rig.count_of("system.moved_apart").await, 0);
    told(&rig, "shop", 2).await;
    assert_eq!(heard(&rig, &shop).await, json!(2));
    // The project's conductor, taken up by this start, runs again for it, as what keeps its runs does: under way at
    // the stop, either keeps the project from being moved (card 1354's crowd, once in forty).
    settled(&rig, "shop", mark, false).await;
    rig.stop().await;

    // Cut off with the move decided and the file it had before not yet
    // taken away: the project is moved, into the file its row names,
    // and the one no row names is cleared.
    at_rest(&data);
    let moved = api::moved::run(&data, None, Some(Stop::Decided), |_| {}).await.unwrap();
    assert!(moved.is_empty());
    assert_eq!(files(&journals), ["shop.2.db", "shop.db"]);
    assert_eq!(listed(&data), [("shop".to_string(), "shop.2.db".to_string(), journal::keeps::MADE_AT, true)]);
    assert_eq!((rows(&factory, "instances"), rows(&journals.join("shop.2.db"), "instances")), (0, 1));
    rig.start().await;
    assert_eq!(files(&journals), ["shop.2.db"]);
    assert_eq!(rig.count_of("system.move_cleared").await, 2);
    let said = rig.event("system.moved_apart", |_| true).await;
    assert_eq!(said.data["moved"], "shop");
    thing(&rig, "shop", 3).await;
    assert_eq!(heard(&rig, &shop).await, json!(3));
    let _: Value = rig.read(&format!("/api/processes/{shop}")).await;
}

const WAKES: &str = r#"
blueprint: wakes
steps:
  for_it: { do: wait, with: { event: s.thing, scope: fleet } }
  woke: { do: emit, with: { topic: s.woke } }
"#;

/// The numbers of the events in the database `file` that are of
/// `project`: those whose data names it.
fn said_of(file: &Path, project: &str) -> Vec<i64> {
    let connection = journal::copy::Connection::open(file).unwrap();
    let mut statement = connection
        .prepare("SELECT seq FROM events WHERE json_extract(data, '$.project') = ?1 ORDER BY seq")
        .unwrap();
    statement.query_map([project], |row| row.get(0)).unwrap().map(Result::unwrap).collect()
}

/// The numbers of the events in the database `file` that are of
/// `project` and the factory's for good (`journal::HERE`): what is said
/// of a channel of it, that it was made and put in a workspace, each
/// kept where its row is.
fn said_in_channels(file: &Path, project: &str) -> Vec<i64> {
    let connection = journal::copy::Connection::open(file).unwrap();
    let mut statement = connection
        .prepare(
            "SELECT seq FROM events WHERE (topic LIKE 'channel.%' OR topic LIKE 'identity.member.%' OR topic IN ('project.placed', 'project.created', 'project.removed'))
             AND json_extract(data, '$.project') = ?1 ORDER BY seq",
        )
        .unwrap();
    statement.query_map([project], |row| row.get(0)).unwrap().map(Result::unwrap).collect()
}

fn holed(file: &Path) -> bool {
    let connection = journal::copy::Connection::open(file).unwrap();
    connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM kv WHERE namespace = 'journal' AND key = 'holes')",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

#[tokio::test]
async fn what_was_said_of_a_project_is_moved_with_it_heard_once_by_whoever_follows_and_kept_through_a_repack_and_a_copy()
 {
    if crate::one_journal() {
        return;
    }
    let (mut rig, data) = rig("moved-said").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.stop().await;
    from_before(&data);
    let mark = rig.mark();
    rig.start().await;
    settled(&rig, "shop", mark, true).await;
    // A handler of the project that has heard two things; something of
    // nobody's that waits for the next thing said anywhere, begun after
    // them; and a page that read as far as the first.
    let (shop, _) = counter(&rig, "shop").await;
    told(&rig, "shop", 1).await;
    let page = rig.read("/api/events/recent?topics=s.thing").await;
    let cursor = page["cursor"].as_str().unwrap_or_else(|| panic!("a place, as text: {page}")).to_string();
    told(&rig, "shop", 2).await;
    // And something is said in a channel of the project's, which is the
    // factory's for good whatever project the channel says.
    rig.send("/api/channels", json!({ "name": "shopfloor", "project": "shop" })).await;
    rig.send("/api/channels/shopfloor/messages", json!({ "body": "the till is in" })).await;
    let waits = rig.send("/api/apply", json!({ "source": WAKES })).await;
    assert!(waits["instance"].is_string(), "{waits}");
    rig.event("step.started", |event| event.data["target"] == "wait").await;
    let (factory, own) = (data.join("journal.db"), data.join("journals").join("shop.db"));
    rig.stop().await;
    let before = said_of(&factory, "shop");
    assert!(before.len() >= 2, "the two things said of it, at least: {before:?}");
    let in_channels = said_in_channels(&factory, "shop");
    assert!(
        in_channels.len() >= 3,
        "that it was put in a workspace, who opens it, a channel made and a thing said there: {in_channels:?}"
    );
    let its_own: Vec<i64> = before.iter().copied().filter(|seq| !in_channels.contains(seq)).collect();

    // Moved, what was said of it is in its own journal, each event
    // under the number it had, and the factory's keeps none of it; both
    // say that their events have holes now.
    let moved = api::moved::run(&data, None, None, |_| {}).await.unwrap();
    assert_eq!(moved.len(), 1);
    assert_eq!(
        moved[0].rows.iter().find(|counted| counted.table == "events").map(|counted| counted.moves),
        Some(rows(&own, "events") as u64)
    );
    // What was said of its channels, that it was made, that it was put
    // in a workspace and who opens it, stay in the factory's journal,
    // where their rows are.
    assert_eq!((said_of(&factory, "shop"), said_of(&own, "shop")), (in_channels.clone(), its_own.clone()));
    assert!(holed(&factory) && holed(&own));
    assert_eq!(listed(&data), [("shop".to_string(), "shop.db".to_string(), journal::keeps::MADE_AT, true)]);

    rig.start().await;
    // Nothing is heard again for having been moved: not by the handler,
    // whose place was in the factory's journal, and not by what waits.
    assert_eq!(heard(&rig, &shop).await, json!(2));
    assert_eq!(heard_times(&rig, "shop").await, 2);
    // What was said in its channel is read there as before.
    let there = rig.read("/api/channels/shopfloor/messages").await;
    assert_eq!(there["messages"].as_array().map(Vec::len), Some(1), "{there}");
    let woke = journal::EventQuery { topics: "s.woke".into(), ..Default::default() };
    // The next thing is heard once by each.
    let mark = rig.mark();
    told(&rig, "shop", 3).await;
    assert_eq!(heard(&rig, &shop).await, json!(3));
    assert_eq!(heard_times(&rig, "shop").await, 3);
    let woken = rig.event("s.woke", |_| true).await;
    assert!(woken.seq > mark, "it woke for the thing said since, and not for one moved");
    assert_eq!(rig.said(woke).await.len(), 1);
    // The page that read as far as the first thing is handed the second
    // and the third, the newest first as it asks, and not the first.
    let read = rig.read(&format!("/api/events/recent?topics=s.thing&after={cursor}")).await;
    let read: Vec<_> =
        read["events"].as_array().unwrap().iter().map(|event| event["data"]["n"].clone()).collect();
    assert_eq!(read, [json!(3), json!(2)]);
    rig.stop().await;

    // Asked to be written out again, each file is looked at and what was
    // said is where it was moved to afterwards, under the same numbers.
    let said = said_of(&own, "shop");
    assert!(said.len() > its_own.len(), "what was said before the move, and since: {said:?}");
    let at = data.clone();
    tokio::task::spawn_blocking(move || api::repack::run(&at, |_| {})).await.unwrap().unwrap();
    assert_eq!((said_of(&factory, "shop"), said_of(&own, "shop")), (in_channels.clone(), said.clone()));
    rig.start().await;
    told(&rig, "shop", 4).await;
    assert_eq!((heard(&rig, &shop).await, heard_times(&rig, "shop").await), (json!(4), 4));

    // A copy takes the project's file with the factory's: what was said
    // of the project before it was moved is in the copy's file for it.
    let to = data.parent().unwrap().join("copy");
    let taken = crate::snapshots::snapshot(&rig, &to).await;
    assert_eq!(taken["status"], "ok", "{taken}");
    let copied: Vec<i64> = said_of(&to.join("journals").join("shop.db"), "shop");
    assert_eq!(copied[..said.len()], said[..]);
    rig.stop().await;

    // The newest so many of each journal are counted over the holes: of
    // the project's journal the newest three are kept and no more.
    let clock = std::sync::Arc::new(kernel::ManualClock::new());
    let journals = journal::moved::made(&own, "project:shop", clock).await.unwrap();
    let all = rows(&own, "events");
    let gone = journals.prune_events(i64::MAX, 3).await.unwrap();
    assert_eq!((gone as i64, rows(&own, "events")), (all - 3, 3));
}
