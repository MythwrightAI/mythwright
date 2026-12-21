//! What a conductor does with a failure it looks after: what had stood is
//! told once, in its project's channel without why and in the inbox of
//! whoever applied it with why; what never stood is let be and said
//! nowhere; what failed before conductors first ran here, with nothing
//! looking after it, is listed and never decided. Played on the factory
//! the program from before the conductors left (`fixtures/conducted`),
//! whose shop runs a package's blueprint that had stood.

use serde_json::{Value, json};

use crate::Rig;
use crate::conducted::taken_up_with;
use crate::conductors::conducted;

/// The shop's live process of a package's blueprint, as the program from before left it: the one
/// at the top whose blueprint is no `std/` one nor the suite's own.
async fn the_packages(rig: &Rig) -> Value {
    let all = rig.read("/api/processes?project=shop&roots=true&limit=0").await;
    let found = all["instances"].as_array().unwrap().iter().find(|one| {
        let name = one["blueprint"].as_str().unwrap_or_default();
        name.contains('/') && !name.starts_with("std/") && one["key"] != "broken"
    });
    found.unwrap_or_else(|| panic!("no package's process: {all}")).clone()
}

/// What the shop's conductor said in its channel since `mark`.
pub(crate) async fn said_in_the_shop(rig: &Rig, mark: u64) -> Vec<Value> {
    let query = journal::EventQuery { topics: "channel.message".into(), limit: 10_000, ..Default::default() };
    let all = rig.said(query).await;
    all.into_iter()
        .filter(|event| event.seq > mark && event.data["author"] == "conductor:shop")
        .filter(|event| {
            event.data["said_by"]["blueprint"].as_str().is_some_and(|by| by.starts_with("std/conductor"))
        })
        .map(|event| event.data)
        .collect()
}

/// The lines of the signed-in owner's inbox about `id`.
async fn told_of(rig: &Rig, id: &str) -> Vec<Value> {
    let inbox = rig.read("/api/inbox?all=true").await;
    inbox["lines"].as_array().unwrap().iter().filter(|line| line["about"] == id).cloned().collect()
}

/// Checks that the failure `id` was told once, and how.
async fn told_once(rig: &Rig, id: &str, mark: u64) {
    rig.event("process.told", |event| event.seq > mark && event.data["process"] == id).await;
    let said = said_in_the_shop(rig, mark).await;
    assert_eq!(said.len(), 1, "said once in the shop's channel: {said:?}");
    let body = said[0]["body"].as_str().unwrap();
    assert!(body.ends_with("failed."), "its name and that it failed: {body}");
    let row = rig.read(&format!("/api/processes/{id}")).await;
    let why = row["instance"]["error"].as_str().unwrap();
    assert!(!body.contains(why), "never why, in the channel: {body}");
    let lines = told_of(rig, id).await;
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0]["says"].as_str().unwrap().contains(why),
        "why, in the inbox of whoever applied it: {lines:?}"
    );
    assert_eq!(
        (row["instance"]["decided"].as_str(), row["instance"]["supervisor"].is_string()),
        (Some("told"), true)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_failed_as_the_upgrade_started_having_stood_is_told_once_and_what_failed_before_is_listed_and_never_told()
 {
    // The package taken away before this program first starts: its process fails as the runner takes
    // everything up, before any conductor is there, and nothing looks after it.
    let (mut rig, _before, _data) = taken_up_with("api-watched-upgrade", false).await;
    conducted(&rig, "shop").await;
    let id = the_packages(&rig).await["id"].as_str().unwrap().to_string();
    told_once(&rig, &id, 0).await;
    // What had failed before conductors first ran here is listed, and decided by nobody.
    let shop = rig.read("/api/conductors/shop").await;
    let before: Vec<&Value> =
        shop["failed_before"].as_array().unwrap().iter().map(|one| &one["key"]).collect();
    assert_eq!(before, [&json!("broken")], "{shop}");
    assert_eq!(rig.count_of("process.let_be").await + rig.count_of("process.told").await, 1);

    // Started again, nothing more is told.
    let mark = rig.mark();
    rig.restart().await;
    let factorys = conducted(&rig, "@").await["process"]["id"].as_str().unwrap().to_string();
    rig.event("run.finished", |event| {
        event.seq > mark
            && event.data["flow"] == "on.started"
            && event.source.instance.as_deref() == Some(factorys.as_str())
    })
    .await;
    let shops = conducted(&rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    rig.event("run.finished", |event| {
        event.seq > mark
            && event.data["flow"] == "on.started"
            && event.source.instance.as_deref() == Some(shops.as_str())
    })
    .await;
    assert!(said_in_the_shop(&rig, mark).await.is_empty());
    assert_eq!(told_of(&rig, &id).await.len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_process_looked_after_that_had_stood_failing_at_a_later_start_is_told_once_by_its_conductor() {
    let (mut rig, _before, data) = taken_up_with("api-watched-later", true).await;
    let shops = conducted(&rig, "shop").await;
    let process = the_packages(&rig).await;
    let id = process["id"].as_str().unwrap().to_string();
    assert_eq!(process["supervisor"], shops["process"]["id"], "looked after as it was taken up");
    // Its package taken away between two starts.
    rig.stop().await;
    let package = process["blueprint"].as_str().unwrap().split('/').next().unwrap().to_string();
    std::fs::remove_dir_all(data.join("extensions").join(package)).unwrap();
    let mark = rig.mark();
    rig.start().await;
    told_once(&rig, &id, mark).await;
    let row = rig.read(&format!("/api/processes/{id}")).await;
    assert_eq!(row["instance"]["supervisor"], shops["process"]["id"], "its own: nothing taken over");
}

#[tokio::test]
async fn a_process_that_failed_on_its_first_run_is_let_be_and_said_nowhere() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    conducted(&rig, "shop").await;
    let mark = rig.mark();
    // It fails on its first run: what only a conductor may do is refused it.
    let broken = "blueprint: broken\nsteps:\n  one: { do: process.owed, with: {} }\n";
    let applied = rig.send("/api/apply", json!({ "source": broken, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "failed", "{applied}");
    let id = applied["instance"].as_str().unwrap().to_string();
    rig.event("process.let_be", |event| event.seq > mark && event.data["process"] == id.as_str()).await;
    let row = rig.read(&format!("/api/processes/{id}")).await;
    assert_eq!(row["instance"]["decided"], "nothing", "{row}");
    assert!(said_in_the_shop(&rig, mark).await.is_empty());
    assert!(told_of(&rig, &id).await.is_empty());
    let listed = rig.read("/api/conductors/shop").await;
    assert!(
        listed["failed_first"].as_array().unwrap().iter().any(|one| one["id"] == id.as_str()),
        "{listed}"
    );
}

/// Takes away the text the instance `id` runs, wherever its row is kept: as a blueprint that is gone, so that at the next start it cannot be read and fails there, before any conductor runs.
pub(crate) fn its_text_gone(data: &std::path::Path, id: &str) {
    let mut files = vec![data.join("journal.db")];
    if let Ok(journals) = std::fs::read_dir(data.join("journals")) {
        files.extend(
            journals
                .filter_map(Result::ok)
                .map(|one| one.path())
                .filter(|one| one.extension().is_some_and(|extension| extension == "db")),
        );
    }
    let mut gone = 0;
    for file in files {
        let connection = journal::copy::Connection::open(&file).unwrap();
        gone += connection
            .execute("UPDATE instances SET source = 'behaviour:std/gone@1', text = NULL WHERE id = ?1", [id])
            .unwrap_or(0);
        let _ = connection.execute(
            "UPDATE instance_versions SET source = 'behaviour:std/gone@1' WHERE instance = ?1",
            [id],
        );
    }
    assert_eq!(gone, 1, "{id} is kept somewhere");
}

const COUNTER: &str = crate::apart::COUNTER;

/// A factory with the project Shop, its conductor a member of its channel, and a counter of it that stood.
async fn shop_with_a_counter(label: &str) -> (Rig, std::path::PathBuf, String) {
    let (rig, data) = crate::apart::rig(label).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    conducted(&rig, "shop").await;
    crate::projectbots::said_by_a_step(&rig, "shop", Some("shop"), "The shop is open.").await;
    let applied = rig.send("/api/apply", json!({ "source": COUNTER, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let counter = applied["instance"].as_str().unwrap().to_string();
    (rig, data, counter)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_failure_written_while_no_conductor_listened_is_decided_by_the_next_sweep_once() {
    let (mut rig, data, counter) = shop_with_a_counter("watched-down").await;
    rig.stop().await;
    its_text_gone(&data, &counter);
    let mark = rig.mark();
    rig.start().await;
    told_once(&rig, &counter, mark).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_projects_conductor_that_fails_is_told_by_the_factorys_across_journals_and_given_a_new_one() {
    let (mut rig, data, _) = shop_with_a_counter("watched-conductor").await;
    let (factory, shop) = (conducted(&rig, "@").await, conducted(&rig, "shop").await);
    let (factorys, shops) = (
        factory["process"]["id"].as_str().unwrap().to_string(),
        shop["process"]["id"].as_str().unwrap().to_string(),
    );
    rig.stop().await;
    its_text_gone(&data, &shops);
    let mark = rig.mark();
    rig.start().await;
    let told =
        rig.event("process.told", |event| event.seq > mark && event.data["process"] == shops.as_str()).await;
    assert_eq!(told.data["conductor"], factorys.as_str(), "{:?}", told.data);
    // Told the owner, as nobody holds what applied it: no channel is the factory's yet.
    assert_eq!(told_of(&rig, &shops).await.len(), 1);
    // And the project is given a conductor again, which takes over what the one that failed looked after.
    let again = conducted(&rig, "shop").await;
    assert_ne!(again["process"]["id"], shop["process"]["id"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_factorys_conductor_failing_at_a_start_is_told_by_the_next_once_and_is_no_notice() {
    let (mut rig, data, _) = shop_with_a_counter("watched-factory").await;
    let was = conducted(&rig, "@").await["process"]["id"].as_str().unwrap().to_string();
    rig.stop().await;
    its_text_gone(&data, &was);
    let mark = rig.mark();
    rig.start().await;
    let told =
        rig.event("process.told", |event| event.seq > mark && event.data["process"] == was.as_str()).await;
    let now = conducted(&rig, "@").await["process"]["id"].as_str().unwrap().to_string();
    assert_ne!(now, was);
    let notice = told_of(&rig, &was).await;
    assert!(notice[0]["says"].as_str().unwrap().contains(&now), "{notice:?}");
    assert_eq!(told.data["conductor"], now.as_str(), "taken over by the one applied anew: {:?}", told.data);
    assert_eq!(told_of(&rig, &was).await.len(), 1);
    let inbox = rig.read("/api/inbox").await;
    let rung = inbox["lines"].as_array().unwrap().iter().filter(|line| line["kind"] == "notice");
    assert!(rung.into_iter().all(|line| !line.to_string().contains(&was)), "no notice at a start: {inbox}");
    // Started again, it is told no more.
    rig.restart().await;
    conducted(&rig, "@").await;
    assert_eq!(rig.count_of("process.told").await, 1);
    assert_eq!(told_of(&rig, &was).await.len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn of_two_projects_kept_in_the_factorys_journal_one_in_the_trash_neither_conductor_takes_the_others_failure()
 {
    let (mut rig, data) = crate::apart::rig("watched-two").await;
    for name in ["Shop", "Yard"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    rig.stop().await;
    // As a program from before listed their journals: each project's rows are kept in the factory's own.
    let factory = journal::copy::Connection::open(data.join("journal.db")).unwrap();
    factory.execute("UPDATE journals SET keeps = 0", []).unwrap();
    drop(factory);
    rig.start().await;
    conducted(&rig, "shop").await;
    let yards = conducted(&rig, "yard").await["process"]["id"].as_str().unwrap().to_string();
    let applied = rig.send("/api/apply", json!({ "source": COUNTER, "project": "yard", "wait": true })).await;
    let counter = applied["instance"].as_str().unwrap().to_string();
    let trashed = rig.call(reqwest::Method::DELETE, "/api/projects/yard", Some(&rig.token), None).await.1;
    assert!(trashed["trash"].is_string(), "{trashed}");
    rig.stop().await;
    its_text_gone(&data, &counter);
    let mark = rig.mark();
    rig.start().await;
    let shops = conducted(&rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    rig.event("run.finished", |event| {
        event.seq > mark
            && event.data["flow"] == "on.started"
            && event.source.instance.as_deref() == Some(shops.as_str())
    })
    .await;
    let row = rig.read(&format!("/api/processes/{counter}")).await;
    let row = &row["instance"];
    assert_eq!(row["status"], "failed", "{row}");
    assert_eq!(
        (row["decided"].is_null(), &row["supervisor"]),
        (true, &json!(yards)),
        "the shop's took nothing: {row}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_conductor_whose_project_is_in_the_trash_decides_nothing_of_what_fails_there_while_it_is_still_live()
 {
    // The same two projects, the daemon stopped before the factory's conductor had stopped the conductor of the
    // one put in the Trash (train 91 came to it once): the yard's conductor is live as the daemon starts, and
    // hears the failure of what it looks after there before the factory's stops it.
    let (mut rig, data) = crate::apart::rig("watched-trashlive").await;
    for name in ["Shop", "Yard"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    rig.stop().await;
    let factory = journal::copy::Connection::open(data.join("journal.db")).unwrap();
    factory.execute("UPDATE journals SET keeps = 0", []).unwrap();
    drop(factory);
    rig.start().await;
    conducted(&rig, "shop").await;
    let yards = conducted(&rig, "yard").await["process"]["id"].as_str().unwrap().to_string();
    let applied = rig.send("/api/apply", json!({ "source": COUNTER, "project": "yard", "wait": true })).await;
    let counter = applied["instance"].as_str().unwrap().to_string();
    let trashed = rig.call(reqwest::Method::DELETE, "/api/projects/yard", Some(&rig.token), None).await.1;
    assert!(trashed["trash"].is_string(), "{trashed}");
    // The factory's conductor stops the yard's as it hears the project go, and has done with it: a run of it
    // the daemon stopped in would stop the yard's again as the daemon starts, before it heard anything.
    let factorys = conducted(&rig, "@").await["process"]["id"].as_str().unwrap().to_string();
    rig.event("run.finished", |event| {
        event.data["flow"] == "on.removed" && event.source.instance.as_deref() == Some(factorys.as_str())
    })
    .await;
    rig.stop().await;
    its_text_gone(&data, &counter);
    // As though the stop had come before the factory's conductor stopped it.
    let factory = journal::copy::Connection::open(data.join("journal.db")).unwrap();
    let again = factory.execute("UPDATE instances SET status = 'active' WHERE id = ?1", [&yards]).unwrap();
    assert_eq!(again, 1, "{yards} is kept in the factory's journal");
    drop(factory);
    let mark = rig.mark();
    rig.start().await;
    // The yard's conductor hears the failure, and is stopped by the factory's as it finds its project gone.
    rig.event("run.finished", |event| {
        event.seq > mark
            && event.data["flow"] == "on.failed"
            && event.source.instance.as_deref() == Some(yards.as_str())
    })
    .await;
    rig.event("instance.stopped", |event| {
        event.seq > mark && event.source.instance.as_deref() == Some(yards.as_str())
    })
    .await;
    let row = rig.read(&format!("/api/processes/{counter}")).await;
    let row = &row["instance"];
    assert_eq!(row["status"], "failed", "{row}");
    assert_eq!(
        (row["decided"].is_null(), &row["supervisor"]),
        (true, &json!(yards)),
        "its conductor, its project in the Trash, decided nothing: {row}"
    );
    assert_eq!(rig.count_of("process.told").await, 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn when_conductors_first_ran_is_read_before_anything_is_taken_up_and_so_before_what_fails_at_that_start()
 {
    // The factory from before, its package taken away, started on a clock the test moves: held where it is
    // about to take up what it was doing, and the clock moved an hour on before it is let go.
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("watched-cutoff-{}", &kernel::id::secret()[..12]));
    std::fs::create_dir_all(&dir).unwrap();
    let mut config = crate::config(&dir);
    crate::conducted::laid(&config.data_dir, &dir, false);
    let clock = kernel::ManualClock::new();
    // From now, which is after anything the fixture holds.
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
    clock.advance(now - std::time::Duration::from_millis(kernel::Clock::now_ms(&clock) as u64));
    config.clock = Some(std::sync::Arc::new(clock.clone()));
    let held = std::sync::Arc::new(api::resuming::Held::default());
    config.held = Some(held.clone());
    let starting = tokio::spawn(api::Node::start(config.clone()));
    crate::soon("the start to reach its taking up", held.reached()).await;
    let read_at = kernel::Clock::now_ms(&clock);
    clock.advance(std::time::Duration::from_secs(3600));
    held.go();
    let node = crate::in_time("the node to take up what it was doing", starting).await.unwrap().unwrap();
    let mut rig =
        Rig { url: node.url(), node: Some(node), dir, token: String::new(), config, client: crate::client() };
    let asked = json!({ "email": "ada@example.invalid", "password": "correct horse battery" });
    let (status, signed) = rig.post("/api/auth/login", asked).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{signed}");
    rig.token = signed["token"].as_str().unwrap().to_string();

    // The cutoff is the time before the clock moved: read late, it would be the hour on, and what failed as
    // the start took everything up (written at the hour on) would be older than it, and never told.
    let since = rig.node().app.journal.kv_get("conductor", "since").await.unwrap();
    assert_eq!(since, Some(json!(read_at)));
    conducted(&rig, "shop").await;
    let id = the_packages(&rig).await["id"].as_str().unwrap().to_string();
    let row = rig.read(&format!("/api/processes/{id}")).await;
    assert_eq!(row["instance"]["updated"], json!(read_at + 3_600_000), "{row}");
    told_once(&rig, &id, 0).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_deciding_run_the_daemon_stopped_in_is_taken_up_and_decides_once() {
    let mut rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let shops = conducted(&rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    // The daemon goes as the shop's conductor is about to write what it decided, in whichever journal keeps it.
    let kept = rig.node().app.journal.of_project("shop").unwrap_or_else(|| rig.node().app.journal.clone());
    let deciding = shops.clone();
    kept.shut_after(move |event| {
        event.topic == "step.started"
            && event.data["target"] == "process.decided"
            && event.source.instance.as_deref() == Some(deciding.as_str())
    });
    let broken = "blueprint: broken\nsteps:\n  one: { do: process.owed, with: {} }\n";
    let applied = rig.send("/api/apply", json!({ "source": broken, "project": "shop" })).await;
    let id = applied["instance"].as_str().unwrap().to_string();
    crate::soon("the daemon to go as the conductor decides", kept.shut()).await;
    rig.restart().await;
    // Taken up, it decides once: its failure is listed as on its first run, let be once.
    rig.event("process.let_be", |event| event.data["process"] == id.as_str()).await;
    let shop = rig.read("/api/conductors/shop").await;
    assert!(shop["undecided"].as_array().unwrap().is_empty(), "{shop}");
    assert_eq!(rig.count_of("process.let_be").await, 1);
}

#[tokio::test]
async fn a_failure_notice_names_what_took_its_place_even_when_it_began_later() {
    let (mut rig, data, counter) = shop_with_a_counter("watched-replaced").await;
    let key = rig.node().app.engine.process(&counter).await.unwrap().key;
    rig.stop().await;
    its_text_gone(&data, &counter);
    rig.start().await;
    told_once(&rig, &counter, 0).await;
    let notice = told_of(&rig, &counter).await;
    assert!(!notice[0]["says"].as_str().unwrap().contains("nothing begins it again"), "{notice:?}");

    let mark = rig.mark();
    let applied = rig
        .send(
            "/api/apply",
            json!({
                "source": COUNTER, "project": "shop", "key": key, "wait": true
            }),
        )
        .await;
    let replacement = applied["instance"].as_str().unwrap();
    rig.event("inbox.told", |event| event.seq > mark && event.data["about"] == replacement).await;
    let follow = told_of(&rig, replacement).await;
    assert_eq!(follow.len(), 1);
    let says = follow[0]["says"].as_str().unwrap();
    assert!(says.contains(&counter) && says.contains(replacement) && says.contains(&key), "{says}");
}
