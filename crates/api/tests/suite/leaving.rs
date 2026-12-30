//! A caller that leaves before its answer: what it sent whole is done all
//! the same (`served::finished`).
//!
//! A caller whose connection closes once it has sent its request cannot
//! tell whether it was done, and the factory said nothing either way: the
//! work was dropped where it stood, with no event, run or row. A request
//! that came whole is done whole, so that a caller that sends again, by
//! the same key, finds it there rather than doing it a second time.
//!
//! The requests here are written out by hand on a connection of their own,
//! so that the test says when the connection closes.
//!
//! And a start that leaves before it is up, by an error or by being
//! dropped: it leaves nothing of itself at work, and no file held.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use api::Node;
use kernel::{ErrorKind, ManualClock};
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

use crate::{Rig, in_time, soon};

/// An instance that keeps what it does and waits to be told to go on: what
/// a daemon started again has to take up.
const WAITS: &str = "blueprint: waits\nsteps:\n  held:\n    do: wait\n    with: { event: shop.go }\n";

/// Sends `body` to `path` as the rig's owner, whole, and closes the
/// connection at once, before anything of the answer is read.
async fn sent_and_left(at: &str, token: &str, path: &str, body: &serde_json::Value) {
    let host = at.trim_start_matches("http://");
    let body = body.to_string();
    let request = format!(
        "POST {path} HTTP/1.1\r\nhost: {host}\r\nauthorization: Bearer {token}\r\n\
         content-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    );
    let mut stream = TcpStream::connect(host).await.expect("the node takes a connection");
    stream.write_all(request.as_bytes()).await.expect("the request is sent whole");
    stream.shutdown().await.expect("the connection is closed");
    drop(stream);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_a_caller_sent_whole_is_done_though_it_left_before_the_answer() {
    let rig = Rig::new().await;
    sent_and_left(&rig.url, &rig.token, "/api/emit/shop.left", &json!({ "said": "once" })).await;
    let said = rig.event("shop.left", |event| event.data["said"] == "once").await;
    assert_eq!(said.topic, "shop.left");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_write_held_while_the_daemon_takes_up_is_done_though_its_caller_left() {
    let mut rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied = rig.send("/api/apply", json!({ "source": WAITS, "project": "shop" })).await;
    let instance = applied["instance"].as_str().unwrap().to_string();
    rig.event("step.waiting", |event| event.source.instance.as_deref() == Some(instance.as_str())).await;
    rig.stop().await;

    // Started again, held as it is about to take up what it was doing; a
    // write sent meanwhile is held at the door, and its caller leaves.
    let held = Arc::new(api::resuming::Held::default());
    let mut config = rig.config.clone();
    config.held = Some(held.clone());
    let starting = tokio::spawn(Node::start(config));
    let at = format!("http://{}", soon("the start to reach its taking up", held.reached()).await);
    sent_and_left(&at, &rig.token, "/api/emit/shop.go", &json!({ "said": "while it took up" })).await;
    soon("the write to be held", held.holds_one()).await;
    held.go();
    let node = in_time("the node to take up what it was doing", starting).await.unwrap().unwrap();
    rig.url = node.url();
    rig.node = Some(node);

    // Done once it was up, as it would have been had its caller waited:
    // said, and heard by the instance taken up, which goes on.
    let said = rig.event("shop.go", |event| event.data["said"] == "while it took up").await;
    let started = rig.event("system.started", |_| true).await;
    assert!(started.seq < said.seq, "the write was done after the daemon said it was up");
    rig.event("instance.finished", |event| event.source.instance.as_deref() == Some(instance.as_str())).await;
}

/// A request to the node answering at `at` as the rig's owner, waited for: its status and what it says.
async fn sent_and_waited(at: String, token: String, path: &'static str) -> (u16, Value) {
    let client = crate::client();
    let sent = client.post(format!("{at}{path}")).bearer_auth(token).json(&json!({ "said": "waited" }));
    let answer = sent.send().await.unwrap();
    (answer.status().as_u16(), answer.json().await.unwrap_or(Value::Null))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn writes_held_by_a_start_that_fails_after_taking_up_are_let_go_of_as_failed_and_do_nothing() {
    let mut rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.stop().await;

    // Started again, held as it is about to take up, and told to fail once it has: as one whose last steps fail.
    let held = Arc::new(api::resuming::Held::default());
    held.fails_late("a step after taking up failed, as the test asked");
    let mut config = rig.config.clone();
    config.held = Some(held.clone());
    let starting = tokio::spawn(Node::start(config));
    let at = format!("http://{}", soon("the start to reach its taking up", held.reached()).await);

    // Two writes held at the door: one whose caller left, one whose caller waits.
    sent_and_left(&at, &rig.token, "/api/emit/shop.left", &json!({ "said": "left" })).await;
    soon("the write whose caller left to be held", held.holds_one()).await;
    let waits = tokio::spawn(sent_and_waited(at.clone(), rig.token.clone(), "/api/emit/shop.waited"));
    soon("the write whose caller waits to be held", held.holds_one()).await;
    held.go();
    let started = in_time("the start to end", starting).await.unwrap();
    assert!(started.is_err(), "the start was to fail after taking up");

    // Both are let go of, and the one waited for is told the start failed.
    soon("both held writes to be let go of", async {
        held.lets_one_go().await;
        held.lets_one_go().await;
    })
    .await;
    let (status, said) = in_time("the waiting caller to be answered", waits).await.unwrap();
    assert_eq!(status, 503, "{said}");
    let message = said["error"]["message"].as_str().unwrap_or_default();
    assert!(message.contains("could not take up what it was doing"), "{said}");

    // Neither did anything: started again on the same data, nothing either asked was said.
    rig.start().await;
    let query = journal::EventQuery { topics: "shop.left,shop.waited".into(), ..Default::default() };
    assert!(rig.said(query).await.is_empty(), "a write held by a start that failed did nothing");
}

/// A route that counts each time it is run, behind the door a start holds (`resuming::holds`), as the node puts it.
fn behind_the_door(resuming: Arc<api::resuming::Resuming>, ran: Arc<AtomicUsize>) -> axum::Router {
    let counted = move || {
        let ran = ran.clone();
        async move {
            ran.fetch_add(1, Ordering::SeqCst);
            "done"
        }
    };
    let door = move |request: axum::extract::Request, next: axum::middleware::Next| {
        let resuming = resuming.clone();
        async move { api::resuming::holds(&resuming, request, next).await }
    };
    axum::Router::new()
        .route("/write", axum::routing::post(counted.clone()).get(counted))
        .layer(axum::middleware::from_fn(door))
}

/// What the door answers `method` with, sent once.
async fn asked_at_the_door(router: axum::Router, method: &str) -> u16 {
    let request =
        axum::extract::Request::builder().method(method).uri("/write").body(axum::body::Body::empty());
    let answer = tower::ServiceExt::oneshot(router, request.unwrap()).await.unwrap();
    answer.status().as_u16()
}

#[tokio::test]
async fn a_write_that_reaches_the_door_after_a_start_failed_is_refused_and_never_run() {
    // Ended as failed, as a step of the start that fails says; and as failed by dropping what settles it, as a start
    // that returns early or is dropped does. A write that comes to the door after either is refused, and not run.
    let said = Arc::new(api::resuming::Resuming::default());
    said.ends(Err("a step failed".to_string()));
    let dropped = Arc::new(api::resuming::Resuming::default());
    drop(dropped.settling());
    for (how, resuming) in [("said failed", said), ("its settling dropped", dropped)] {
        let ran = Arc::new(AtomicUsize::new(0));
        let router = behind_the_door(resuming, ran.clone());
        assert_eq!(asked_at_the_door(router.clone(), "POST").await, 503, "a write after a start {how}");
        assert_eq!(ran.load(Ordering::SeqCst), 0, "a write after a start {how} is never run");
        // What is read is answered as it always was.
        assert_eq!(asked_at_the_door(router, "GET").await, 200, "a read after a start {how}");
        assert_eq!(ran.load(Ordering::SeqCst), 1);
    }

    // A start that is up lets a write through, once.
    let up = Arc::new(api::resuming::Resuming::default());
    up.settling().up();
    let ran = Arc::new(AtomicUsize::new(0));
    assert_eq!(asked_at_the_door(behind_the_door(up, ran.clone()), "POST").await, 200);
    assert_eq!(ran.load(Ordering::SeqCst), 1);
}

// What a start that never comes up leaves behind it (card 1983). A start that failed late gave its error and went on
// working: its runner, its agents and its databases, in a folder the next start had already been given.

/// What a start that failed says it failed for.
const LATE: &str = "a step after taking up failed, as the test asked";

/// A factory that is stopped with an hour of a timer still to run (`std/later`), the clock it runs on, and the timer's
/// instance. Two projects, so that a start opens one journal beside the factory's and then another.
async fn with_a_timer() -> (Rig, ManualClock, String) {
    let clock = ManualClock::new();
    let time = clock.clone();
    let rig = Rig::with("api-leaving", move |config, _| config.clock = Some(Arc::new(time))).await;
    let mut rig = Rig::owned(rig).await;
    for name in ["Attic", "Shop"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    let params = json!({ "after": "1h", "about": "the timer" });
    let timer = json!({ "blueprint": "std/later", "project": "shop", "params": params });
    let applied = rig.send("/api/apply", timer).await;
    let instance = applied["instance"].as_str().unwrap().to_string();
    rig.event("step.waiting", |event| event.source.instance.as_deref() == Some(instance.as_str())).await;
    rig.stop().await;
    (rig, clock, instance)
}

/// Every file of the factory's databases whose name ends so.
fn of_databases(rig: &Rig, ending: &str) -> Vec<PathBuf> {
    let data = &rig.config.data_dir;
    let entries = [data.clone(), data.join("journals")].into_iter().flat_map(std::fs::read_dir).flatten();
    let files = entries.flatten().map(|entry| entry.path());
    files.filter(|file| file.to_string_lossy().ends_with(ending)).collect()
}

/// What is still there of a start on the factory's folder: each file of the folder this process has open (Linux says
/// which), each database's log, which the last to have the database open takes away, and what says where it is served.
/// Whether somebody has the folder is asked apart ([`folder_given_back`]).
fn still_there(rig: &Rig) -> Vec<String> {
    let data = &rig.config.data_dir;
    let open = std::fs::read_dir("/proc/self/fd").into_iter().flatten().flatten();
    let open = open.filter_map(|fd| std::fs::read_link(fd.path()).ok()).filter(|file| file.starts_with(data));
    let mut there: Vec<String> =
        open.chain(of_databases(rig, "-wal")).map(|file| file.display().to_string()).collect();
    if data.join(api::folder::SERVING).exists() {
        there.push("it says where it is served".to_string());
    }
    there
}

/// Waits until nobody has the folder. A lock outlives its holder for an instant in any program that was being started
/// as it was let go of, and the tests beside this one, in the same process, start many: so it is waited for, as a
/// daemon that starts waits for it.
async fn folder_given_back(rig: &Rig) {
    soon("the folder to be given back", async {
        while api::folder::is_held(&rig.config.data_dir) {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

/// The error of a start on the rig's folder that fails once it has taken up what it was doing.
async fn failed_late(rig: &Rig) -> kernel::Error {
    let held = Arc::new(api::resuming::Held::default());
    held.fails_late(LATE);
    held.go();
    let mut config = rig.config.clone();
    config.held = Some(held);
    match in_time("the start to end", Node::start(config)).await {
        Ok(_) => panic!("the start was to fail after taking up"),
        Err(why) => why,
    }
}

/// A number that is another once anything but what asks has written the database.
fn written(database: &rusqlite::Connection) -> i64 {
    database.query_row("PRAGMA data_version", [], |row| row.get(0)).unwrap()
}

#[tokio::test]
async fn a_start_that_failed_late_has_put_everything_away_when_it_gives_its_error() {
    let (rig, clock, _) = with_a_timer().await;
    let why = failed_late(&rig).await;
    // Looked at before anything is waited for: it is put away as the error is given, and not a moment after.
    assert_eq!(still_there(&rig), Vec::<String>::new(), "what is left of a start that gave its error");
    folder_given_back(&rig).await;
    // The error is the step's own, word for word, with its kind.
    assert_eq!((why.kind, why.message.as_str()), (ErrorKind::Internal, LATE));

    // Nothing of it waits for the time the timer is over at, and that time writes nothing.
    soon("nothing of the start to wait on the clock", async {
        while clock.sleeping() > 0 {
            tokio::task::yield_now().await;
        }
    })
    .await;
    let files = of_databases(&rig, ".db");
    assert!(files.len() >= 2, "the factory's journal and what it searches: {files:?}");
    let databases: Vec<_> = files.iter().map(|file| rusqlite::Connection::open(file).unwrap()).collect();
    let before: Vec<i64> = databases.iter().map(written).collect();
    clock.advance(Duration::from_secs(2 * 3600));
    for _ in 0..1_000 {
        tokio::task::yield_now().await;
    }
    assert_eq!(databases.iter().map(written).collect::<Vec<_>>(), before, "written since, of {files:?}");
}

#[tokio::test]
async fn a_timer_left_running_ends_once_when_the_factory_is_started_again_after_a_start_that_failed_late() {
    let (mut rig, clock, instance) = with_a_timer().await;
    failed_late(&rig).await;
    rig.start().await;
    clock.advance(Duration::from_secs(2 * 3600));
    rig.event("instance.finished", |event| event.source.instance.as_deref() == Some(instance.as_str())).await;
    let query = journal::EventQuery { topics: "later.over".into(), ..Default::default() };
    let over = rig.said(query).await;
    assert_eq!(over.iter().filter(|event| event.data["about"] == "the timer").count(), 1, "{over:?}");
    // The start that failed was never up, and so never stopped: only the two that were are said to have been.
    assert_eq!((rig.count_of("system.started").await, rig.count_of("system.stopped").await), (2, 1));
}

#[tokio::test]
async fn a_start_dropped_half_way_leaves_every_file_free() {
    let (mut rig, _, _) = with_a_timer().await;
    let held = Arc::new(api::resuming::Held::default());
    let mut config = rig.config.clone();
    config.held = Some(held.clone());
    let starting = tokio::spawn(Node::start(config));
    soon("the start to reach its taking up", held.reached()).await;
    assert!(!still_there(&rig).is_empty(), "a start that is held has the folder and its databases");
    starting.abort();
    assert!(
        starting.await.is_err_and(|ended| ended.is_cancelled()),
        "the start was dropped where it was held"
    );
    // Nothing waits as it is dropped: its databases' threads let their files go a moment after they are told.
    soon("the start that was dropped to have given back its files", async {
        while !still_there(&rig).is_empty() {
            tokio::task::yield_now().await;
        }
    })
    .await;
    folder_given_back(&rig).await;
    rig.start().await;
}

#[tokio::test]
async fn a_start_that_fails_before_there_is_a_runner_leaves_every_file_free_and_gives_its_own_error() {
    let (mut rig, _, _) = with_a_timer().await;
    let data = rig.config.data_dir.clone();
    // What the system says of a folder that is a file, as an error of ours.
    let file = rig.dir.join("a-file");
    std::fs::write(&file, "no folder").unwrap();
    let system = kernel::Error::from(std::fs::create_dir_all(&file).unwrap_err());
    // What is moved aside, whether a file is put in its place, and how the start is refused then. A file where the
    // agents' folder is fails it once the studio and what hosts are there; and a project's journal that is gone, with
    // the journals before it open.
    let mut cases = vec![(data.join(api::snapshot::SLOTS), true, system.kind, system.message)];
    if !crate::one_journal() {
        let says = "the journal of the project `shop` is not where it was kept";
        let gone = data.join("journals").join("shop.db");
        cases.push((gone, false, ErrorKind::NotFound, says.to_string()));
    }
    for (at, replaced, kind, says) in cases {
        let aside = data.join("aside");
        std::fs::rename(&at, &aside).unwrap();
        if replaced {
            std::fs::write(&at, "no folder").unwrap();
        }
        let ended = in_time("the start to end", Node::start(rig.config.clone())).await;
        assert_eq!(still_there(&rig), Vec::<String>::new(), "left of a start with no {}", at.display());
        folder_given_back(&rig).await;
        let Err(why) = ended else { panic!("a node started with no {}", at.display()) };
        assert!(why.kind == kind && why.message.starts_with(&says), "{why:?}, and not {kind:?}: {says}");
        if replaced {
            std::fs::remove_file(&at).unwrap();
        }
        std::fs::rename(&aside, &at).unwrap();
    }
    rig.start().await;
}
