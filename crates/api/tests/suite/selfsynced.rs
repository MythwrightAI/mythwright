//! A file kept in sync by itself over HTTP (card 822, `std/synced`): a
//! round each hour as whoever set the pipeline, told in one line of the
//! pipeline's; Pause stopping its timer and Resume beginning it again; a
//! round at a time of day, and one that came while the factory was stopped
//! begun once as it starts, saying so; a file followed, read once a burst
//! of writing settles, one more round after a round under way however
//! often it changed, one changed before it was followed or while its
//! pipeline was paused read as the following begins, and one changed while
//! the factory was stopped read as it starts; when it syncs changed by
//! Edit; and what is refused. With the
//! daemon stopped at each place of a round on a timer and as the file
//! changes.

use std::sync::Arc;
use std::time::Duration;

use kernel::{Event, ManualClock};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::connected::{PROPOSES, ended, waiting};
use crate::simulation::{Came, Place, Play, Scenario, simulate};

const CUSTOMERS: &str = "name,email,joined,plan,age
Ada,ada@example.com,30/11/2026,pro,36
Grace,grace@example.com,01/12/2026,free,n/a
Edsger,edsger@example.com,02/12/2026,pro,72
";

/// Ada older, Barbara new: a round adds one and changes one.
fn changed_customers() -> String {
    format!("{}Barbara,barbara@example.com,03/12/2026,free,51\n", CUSTOMERS.replace("pro,36", "pro,40"))
}

const HOUR: Duration = Duration::from_secs(3600);
const SETTLE: Duration = sources::timed::SETTLE;

/// A factory on a clock the test moves, with a project whose file is to be connected and an agent that proposes.
async fn shop(label: &str, at: Option<&mut Option<std::path::PathBuf>>) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let mut dir = None;
    let rig = Rig::with(label, |config, here| {
        config.adapters.push(("proposer".into(), crate::standin::argv(PROPOSES)));
        config.clock = Some(Arc::new(moved));
        dir = Some(here.to_path_buf());
    })
    .await;
    if let Some(at) = at {
        *at = dir;
    }
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    write(&rig, CUSTOMERS);
    rig.send("/api/agents", json!({ "name": "scout", "adapter": "proposer", "project": "shop" })).await;
    (rig, clock)
}

/// The project's folder, read while its daemon runs.
fn folder(rig: &Rig) -> std::path::PathBuf {
    rig.node().app.studio.projects.dir_of("shop").unwrap()
}

/// The file written whole, in one go, as a program that saves it does.
fn write(rig: &Rig, text: &str) {
    write_in(&folder(rig), text);
}

/// The same in the project's `folder`, where its daemon may be away.
fn write_in(folder: &std::path::Path, text: &str) {
    let dir = folder.join("data");
    std::fs::create_dir_all(&dir).unwrap();
    let writing = dir.join(".customers.csv.new");
    std::fs::write(&writing, text).unwrap();
    std::fs::rename(&writing, dir.join("customers.csv")).unwrap();
}

/// The file connected, kept in sync `when`, its proposal approved as it is, and loaded.
async fn connected(rig: &Rig, when: &str) {
    let body = json!({ "project": "shop", "path": "data/customers.csv", "sync": true, "when": when });
    let id = rig.send("/api/connect", body).await["instance"].as_str().unwrap().to_string();
    waiting(rig, &id).await;
    rig.send(&format!("/api/connect/{id}"), json!({ "approve": true })).await;
    assert_eq!(ended(rig, &id).await.data["ended"], "loaded");
}

/// Once the file is followed, begun after `mark`, and what follows it has
/// done all it does as it is first there. It follows the file from its own
/// first moment (`instance.active`: what is said before then is heard by
/// nobody), and looks then whether the file is other than the last round
/// read; stopped before that is over, that run is taken up as it starts
/// again, beside what a start does.
async fn followed(rig: &Rig, mark: u64) {
    let started = rig
        .event("instance.started", move |event: &Event| {
            event.seq > mark && event.data["key"].as_str().is_some_and(|key| key.starts_with("synced-"))
        })
        .await;
    let synced = started.source.instance.clone().unwrap();
    rig.event("run.finished", move |event: &Event| {
        event.seq > mark
            && event.source.instance.as_deref() == Some(synced.as_str())
            && event.data["flow"] != "main"
    })
    .await;
}

/// The pipeline as the Pipelines page reads it.
async fn pipeline(rig: &Rig) -> Value {
    rig.read("/api/fills?project=shop").await["pipelines"][0].clone()
}

/// Once its timer has begun to wait, written after `mark`: when it wakes.
async fn timer(rig: &Rig, mark: u64) -> i64 {
    let waits = rig
        .event("step.waiting", move |event: &Event| {
            event.seq > mark && event.source.step.as_deref() == Some("waited")
        })
        .await;
    waits.data["until"].as_i64().unwrap()
}

/// The next round begun after `mark`, once it has ended: its id, and what it said.
async fn round_after(rig: &Rig, mark: u64) -> (String, Value) {
    let begun = rig
        .event("instance.started", move |event: &Event| {
            event.seq > mark && event.data["key"].as_str().is_some_and(|key| key.starts_with("sync-"))
        })
        .await;
    let id = begun.source.instance.clone().unwrap();
    let event = ended(rig, &id).await;
    let run = rig.read(&format!("/api/runs/{}", event.source.run.as_deref().unwrap())).await;
    (id, run["outputs"].clone())
}

/// How many rounds of the pipeline there have been, however long ago.
async fn rounds(rig: &Rig) -> usize {
    let listed = rig.read("/api/processes?project=shop&behaviour=std/connect").await;
    let all = listed["instances"].as_array().unwrap_or_else(|| panic!("{listed}"));
    all.iter().filter(|one| one["key"].as_str().is_some_and(|key| key.starts_with("sync-"))).count()
}

/// The lines in the owner's inbox about what connects or syncs the file: each its words, what it is about and count.
async fn lines(rig: &Rig) -> Vec<Value> {
    let (_, inbox) = rig.call(Method::GET, "/api/inbox?all=true", Some(&rig.token), None).await;
    inbox["lines"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|line| line["why"].as_str().is_some_and(|why| why == "connected"))
        .map(|line| json!([line["says"], line["about"], line["count"]]))
        .collect()
}

/// The pipeline's next version, as Edit sets it.
async fn set(rig: &Rig, text: &str) {
    let (status, said) =
        rig.call(Method::PUT, "/api/fills/shop", Some(&rig.token), Some(json!({ "contract": text }))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

/// The pipeline paused (`on` false) or resumed, as Pause and Resume do.
async fn turned(rig: &Rig, on: bool) {
    let (status, said) = rig
        .call(Method::PUT, "/api/fills/shop/Clients/on", Some(&rig.token), Some(json!({ "on": on })))
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

/// Writes the file, moving the clock past each while it waits to be quiet,
/// until its change is said: the event that says so.
async fn changed(rig: &Rig, clock: &ManualClock, text: &str) -> Arc<Event> {
    changed_so(rig, clock, || write(rig, text)).await
}

/// The same, the file changed as `change` changes it.
async fn changed_so(rig: &Rig, clock: &ManualClock, change: impl FnOnce()) -> Arc<Event> {
    let mut follow = rig.follow_after(rig.mark(), "project.connect.changing,project.connect.changed");
    change();
    crate::soon("the file's change to be said", async {
        loop {
            let event = follow.next().await.unwrap();
            if event.topic == "project.connect.changed" {
                return event;
            }
            clock.advance(SETTLE);
        }
    })
    .await
}

#[tokio::test]
async fn a_file_kept_in_sync_every_hour_is_synced_each_hour_as_whoever_set_it_until_it_is_paused() {
    let (mut rig, clock) = shop("api-selfsynced-every", None).await;
    let mark = rig.mark();
    connected(&rig, "every 1h").await;
    let wakes = timer(&rig, mark).await;
    let one = pipeline(&rig).await;
    assert_eq!(one["contract"]["sync"]["when"], "every 1h", "{one}");
    let now = kernel::Clock::now_ms(&clock);
    assert_eq!(one["next"].as_i64().map(|next| (next - now) / 60_000), Some(60), "{one}");
    assert_eq!(wakes, now + 3_600_000);

    // An hour on, the file changed: a round, as the owner, said in one line of the pipeline's.
    write(&rig, &changed_customers());
    let mark = rig.mark();
    clock.advance(HOUR);
    let (_, came) = round_after(&rig, mark).await;
    assert_eq!(
        (came["came"].as_str(), came["added"].as_u64(), came["changed"].as_u64()),
        (Some("synced"), Some(1), Some(1)),
        "{came}"
    );
    assert_eq!(came["began"], "every", "{came}");
    assert!(came.get("late").is_none(), "{came}");
    let id = one["id"].as_str().unwrap();
    let told: Vec<Value> = lines(&rig).await.into_iter().filter(|line| line[1] == json!(id)).collect();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0][0]
            .as_str()
            .unwrap()
            .starts_with("Clients is synced from data/customers.csv on its timer: 1 added, 1 changed"),
        "{told:?}"
    );

    // Another hour, the file as it was: the round writes nothing, and tells nothing.
    timer(&rig, mark).await;
    let mark = rig.mark();
    clock.advance(HOUR);
    let (_, came) = round_after(&rig, mark).await;
    assert_eq!(came["came"], "same", "{came}");
    assert_eq!(
        lines(&rig)
            .await
            .iter()
            .filter(|line| line[1] == json!(id))
            .map(|line| line[2].clone())
            .collect::<Vec<_>>(),
        [json!(1)]
    );

    // Paused, its timer is stopped and nothing says when it next syncs; resumed, it waits an hour from then.
    timer(&rig, mark).await;
    turned(&rig, false).await;
    let paused = pipeline(&rig).await;
    assert!(paused["next"].is_null(), "{paused}");
    let timers = rig.read("/api/processes?project=shop&live=true").await.to_string();
    assert!(!timers.contains("std/later"), "{timers}");
    let mark = rig.mark();
    turned(&rig, true).await;
    let wakes = timer(&rig, mark).await;
    assert_eq!(wakes, kernel::Clock::now_ms(&clock) + 3_600_000);
    assert_eq!(rounds(&rig).await, 2);

    // Stopped over three of its hours: one round as it starts, which says it was late.
    let at = folder(&rig);
    rig.stop().await;
    write_in(&at, &changed_customers().replace("pro,40", "pro,37"));
    clock.advance(3 * HOUR);
    let mark = rig.mark();
    rig.start().await;
    let (_, came) = round_after(&rig, mark).await;
    assert_eq!((came["came"].as_str(), came["changed"].as_u64()), (Some("synced"), Some(1)), "{came}");
    assert_eq!(
        came["late"], "It was due while the factory was stopped, and began as it started again.",
        "{came}"
    );
    timer(&rig, mark).await;
    assert_eq!(rounds(&rig).await, 3);
}

#[tokio::test]
async fn at_a_time_of_day_a_round_begins_then_and_one_that_came_while_the_factory_was_stopped_begins_once_as_it_starts()
 {
    let (mut rig, clock) = shop("api-selfsynced-at", None).await;
    let mark = rig.mark();
    connected(&rig, "at 02:00 UTC").await;
    // What hears the time of day is there before the clock moves: a time come since it was made is heard.
    rig.event("instance.started", move |event: &Event| {
        event.seq > mark
            && event.data["blueprint"].as_str().is_some_and(|it| it.starts_with("std/pipeline-at@"))
    })
    .await;
    let now = kernel::Clock::now_ms(&clock);
    assert_eq!(pipeline(&rig).await["next"].as_i64(), Some(now + 2 * 3_600_000));

    let mark = rig.mark();
    clock.advance(2 * HOUR);
    let (_, came) = round_after(&rig, mark).await;
    assert_eq!((came["came"].as_str(), came["began"].as_str()), (Some("same"), Some("at")), "{came}");

    // Stopped over two of its times: one round as it starts, which says it was late.
    let at = folder(&rig);
    rig.stop().await;
    write_in(&at, &changed_customers());
    clock.advance(2 * 24 * HOUR + HOUR);
    let mark = rig.mark();
    rig.start().await;
    let (_, came) = round_after(&rig, mark).await;
    assert_eq!((came["came"].as_str(), came["added"].as_u64()), (Some("synced"), Some(1)), "{came}");
    assert_eq!(
        came["late"], "It was due while the factory was stopped, and began as it started again.",
        "{came}"
    );
    let told = lines(&rig).await;
    assert!(
        told.iter().any(|line| line[0].as_str().unwrap().ends_with("began as it started again.")),
        "{told:?}"
    );
    assert_eq!(rounds(&rig).await, 2);
}

#[tokio::test]
async fn a_file_followed_is_synced_once_it_settles_and_once_more_after_a_round_under_way_however_often_it_changed()
 {
    let (rig, clock) = shop("api-selfsynced-watch", None).await;
    let mark = rig.mark();
    connected(&rig, "watch").await;
    followed(&rig, mark).await;
    assert!(pipeline(&rig).await["next"].is_null());

    // Written in a burst: one change said, once it is quiet, and one round.
    let mut follow = rig.follow_after(rig.mark(), "project.connect.changing,project.connect.changed");
    let mark = rig.mark();
    write(&rig, &changed_customers().replace("Grace", "Grace H"));
    let first = crate::soon("the burst to be heard", follow.next()).await.unwrap();
    assert_eq!(first.topic, "project.connect.changing", "{first:?}");
    write(&rig, &changed_customers());
    loop {
        let event = crate::soon("the burst to settle", follow.next()).await.unwrap();
        if event.topic == "project.connect.changed" {
            break;
        }
        clock.advance(SETTLE);
    }
    let (_, came) = round_after(&rig, mark).await;
    assert_eq!(
        (came["came"].as_str(), came["added"].as_u64(), came["began"].as_str()),
        (Some("synced"), Some(1), Some("watch")),
        "{came}"
    );
    assert_eq!(rounds(&rig).await, 1);

    // Every round approved first: one waits, and the file changes twice meanwhile. One more round after it, not two.
    let text = rig.read("/api/fills/shop/Clients").await["text"].as_str().unwrap().to_string();
    assert!(text.contains("approve = \"shape\""), "{text}");
    set(&rig, &text.replace("approve = \"shape\"", "approve = \"every\"")).await;
    let mark = rig.mark();
    changed(&rig, &clock, &changed_customers().replace("pro,40", "pro,41")).await;
    let begun = rig
        .event("step.started", move |event: &Event| {
            event.seq > mark && event.source.step.as_deref() == Some("allowed")
        })
        .await;
    let waits = begun.source.instance.clone().unwrap();
    changed(&rig, &clock, &changed_customers().replace("pro,40", "pro,42")).await;
    changed(&rig, &clock, &changed_customers().replace("pro,40", "pro,43")).await;
    let mark = rig.mark();
    rig.send(&format!("/api/connect/{waits}"), json!({ "approve": true })).await;
    let more = rig
        .event("step.started", move |event: &Event| {
            event.seq > mark && event.source.step.as_deref() == Some("allowed")
        })
        .await;
    let more = more.source.instance.clone().unwrap();
    assert_ne!(more, waits);
    rig.send(&format!("/api/connect/{more}"), json!({ "approve": true })).await;
    let came = ended(&rig, &more).await;
    let run = rig.read(&format!("/api/runs/{}", came.source.run.as_deref().unwrap())).await;
    assert_eq!(
        (run["outputs"]["came"].as_str(), run["outputs"]["changed"].as_u64()),
        (Some("synced"), Some(1)),
        "{run}"
    );
    // What heard the third change found it read by the round begun since, and began none.
    let begins = rig.said(journal::EventQuery { topics: "step.finished".into(), ..Default::default() }).await;
    let begins = begins.iter().filter(|event| event.source.step.as_deref() == Some("begin")).count();
    assert_eq!(
        (rounds(&rig).await, begins),
        (3, 5),
        "a round each for the burst, the first change and one more; and the look as it was first there, which began none"
    );
    let ages: Vec<Value> = rig.read("/api/collections/shop/clients/records").await["records"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["data"]["email"] == "ada@example.com")
        .map(|row| row["data"]["age"].clone())
        .collect();
    assert_eq!(ages, [json!(43)]);
}

#[tokio::test]
async fn a_file_followed_written_again_at_its_size_within_one_tick_of_the_system_clock_is_still_synced() {
    let (rig, clock) = shop("api-selfsynced-tick", None).await;
    let mark = rig.mark();
    connected(&rig, "watch").await;
    followed(&rig, mark).await;
    let mark = rig.mark();
    changed(&rig, &clock, &changed_customers()).await;
    round_after(&rig, mark).await;

    // Written again at the same size within the tick of the system's coarse clock the write before was in: the
    // file is given the same time, and only what it holds says it changed. It was taken for no change, and the
    // file left unsynced (a flake of the test above, 3 runs in 80, 2026-12-03).
    let file = folder(&rig).join("data").join("customers.csv");
    let written = std::fs::metadata(&file).unwrap().modified().unwrap();
    let again = changed_customers().replace("pro,40", "pro,41");
    assert_eq!(again.len(), changed_customers().len());
    let mark = rig.mark();
    changed_so(&rig, &clock, || {
        write(&rig, &again);
        std::fs::File::options().write(true).open(&file).unwrap().set_modified(written).unwrap();
    })
    .await;
    let (_, came) = round_after(&rig, mark).await;
    assert_eq!((came["came"].as_str(), came["changed"].as_u64()), (Some("synced"), Some(1)), "{came}");
}

/// The first round begun after `mark` that has ended, what it came to, moving the clock past each wait for the file
/// to be quiet as it is said.
async fn first_round(rig: &Rig, clock: &ManualClock, mark: u64) -> Value {
    let mut follow = rig.follow_after(mark, "project.connect.changing,instance.finished");
    crate::soon("a round to read the file", async {
        loop {
            let event = follow.next().await.unwrap();
            if event.topic == "project.connect.changing" {
                clock.advance(SETTLE);
            } else if event.data["key"].as_str().is_some_and(|key| key.starts_with("sync-")) {
                // What it came to, with how it ended beside.
                let mut came = event.data["outputs"].clone();
                came["ended"] = json!({ "status": event.data["status"], "instance": event.source.instance });
                return came;
            }
        }
    })
    .await
}

/// Ada's age as the table has it.
async fn ada(rig: &Rig) -> Vec<Value> {
    rig.read("/api/collections/shop/clients/records").await["records"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["data"]["email"] == "ada@example.com")
        .map(|row| row["data"]["age"].clone())
        .collect()
}

#[tokio::test]
async fn a_file_followed_changed_as_its_following_begins_is_synced() {
    // Written as the step that follows it ends: in 1 the step was its first run's, and a change said before that run
    // was over and the instance active was heard by nobody (card 891). Now the file is followed from then.
    let (rig, clock) = shop("api-selfsynced-gap", None).await;
    let mark = rig.mark();
    connected(&rig, "watch").await;
    rig.event("step.finished", move |event: &Event| {
        event.seq > mark && event.source.step.as_deref() == Some("follow")
    })
    .await;
    let mark = rig.mark();
    write(&rig, &changed_customers());
    let came = first_round(&rig, &clock, mark).await;
    assert_eq!((came["came"].as_str(), came["added"].as_u64()), (Some("synced"), Some(1)), "{came}");
    assert!(came["late"].as_str().unwrap_or_default().is_empty(), "nothing late: {came}");
    assert_eq!(ada(&rig).await, [json!(40)]);
}

#[tokio::test]
async fn a_file_followed_changed_before_its_following_began_is_synced_as_it_begins() {
    // Written as soon as the file is connected, before anything follows it: the follower's first look took the file
    // as it then was, and the change was never read until it changed again (card 891).
    let (rig, clock) = shop("api-selfsynced-before", None).await;
    connected(&rig, "watch").await;
    let mark = rig.mark();
    write(&rig, &changed_customers());
    let came = first_round(&rig, &clock, mark).await;
    assert_eq!(
        (came["came"].as_str(), came["began"].as_str(), came["added"].as_u64(), came["changed"].as_u64()),
        (Some("synced"), Some("watch"), Some(1), Some(1)),
        "{came}"
    );
    assert_eq!(ada(&rig).await, [json!(40)]);
}

#[tokio::test]
async fn a_file_followed_written_while_its_pipeline_is_paused_is_synced_once_as_it_is_resumed() {
    // Paused, what synced the file is stopped and lets it go: a change then is said by nobody. Resumed, what syncs it
    // is another, which follows the file from its own first moment and finds it other than the last round read. 1
    // followed it in a step of its first run and took the file as it then was, so it began no round until the file
    // changed again (card 891, whose race of 2 against 1 is written down in behaviours.md).
    let (rig, clock) = shop("api-selfsynced-paused", None).await;
    let mark = rig.mark();
    connected(&rig, "watch").await;
    followed(&rig, mark).await;
    let mark = rig.mark();
    changed(&rig, &clock, &changed_customers()).await;
    round_after(&rig, mark).await;

    // Paused: what synced it says it is over only once it has let the file go, so nothing hears what is written next.
    let mark = rig.mark();
    turned(&rig, false).await;
    rig.event("instance.finished", move |event: &Event| {
        event.seq > mark && event.data["key"].as_str().is_some_and(|key| key.starts_with("synced-"))
    })
    .await;
    write(&rig, &changed_customers().replace("pro,40", "pro,42"));

    let mark = rig.mark();
    turned(&rig, true).await;
    let came = first_round(&rig, &clock, mark).await;
    assert_eq!(
        (came["came"].as_str(), came["began"].as_str(), came["added"].as_u64(), came["changed"].as_u64()),
        (Some("synced"), Some("watch"), Some(0), Some(1)),
        "{came}"
    );
    assert!(came["late"].as_str().unwrap_or_default().is_empty(), "nothing late: {came}");
    // One round and no more, once what follows the file now has done all it does as it is first there.
    followed(&rig, mark).await;
    assert_eq!(rounds(&rig).await, 2, "a round for the change it heard, and one as it was resumed");
    assert_eq!(ada(&rig).await, [json!(42)]);
}

#[tokio::test]
async fn a_file_followed_that_changed_while_the_factory_was_stopped_is_synced_once_as_it_starts_and_says_so()
{
    let (mut rig, _clock) = shop("api-selfsynced-away", None).await;
    let mark = rig.mark();
    connected(&rig, "watch").await;
    followed(&rig, mark).await;
    let at = folder(&rig);
    rig.stop().await;
    write_in(&at, &changed_customers());
    let mark = rig.mark();
    rig.start().await;
    let (_, came) = round_after(&rig, mark).await;
    assert_eq!((came["came"].as_str(), came["added"].as_u64()), (Some("synced"), Some(1)), "{came}");
    assert_eq!(
        came["late"],
        "data/customers.csv changed while the factory was stopped: this round began as it started again."
    );
    // Started again with the file as the round left it: nothing more.
    rig.stop().await;
    let mark = rig.mark();
    rig.start().await;
    rig.event("step.finished", move |event: &Event| {
        event.seq > mark && event.source.step.as_deref() == Some("begin")
    })
    .await;
    assert_eq!(rounds(&rig).await, 1);
}

#[tokio::test]
async fn when_a_file_syncs_is_changed_by_edit_and_what_cannot_be_is_refused_in_a_sentence() {
    let (rig, _clock) = shop("api-selfsynced-refused", None).await;
    // Too often, or no time at all: refused at the door.
    for (when, says) in [
        ("every 10s", "more often than once a minute"),
        ("at 02:00", "says no zone"),
        ("hourly", "none of once"),
    ] {
        let body = json!({ "project": "shop", "path": "data/customers.csv", "sync": true, "when": when });
        let (status, said) = rig.post("/api/connect", body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{when}: {said}");
        assert!(said.to_string().contains(says), "{when}: {said}");
    }
    connected(&rig, "asked").await;
    let text = rig.read("/api/fills/shop/Clients").await["text"].as_str().unwrap().to_string();
    // Edit says it syncs as the file changes: followed from then on.
    let mark = rig.mark();
    let watched = text.replace("when = \"asked\"", "when = \"watch\"");
    set(&rig, &watched).await;
    rig.event("step.finished", move |event: &Event| {
        event.seq > mark && event.source.step.as_deref() == Some("follow")
    })
    .await;
    assert_eq!(pipeline(&rig).await["contract"]["sync"]["when"], "watch");
    // Kept in sync, it is not made a table connected once by Edit, nor synced too often.
    for (when, says) in [("once", "stays so"), ("every 5s", "more often than once a minute")] {
        let edited = text.replace("when = \"asked\"", &format!("when = \"{when}\""));
        let (status, said) = rig
            .call(Method::PUT, "/api/fills/shop", Some(&rig.token), Some(json!({ "contract": edited })))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{when}: {said}");
        assert!(said.to_string().contains(says), "{when}: {said}");
    }
}

/// A file kept in sync by itself, changed, with the daemon stopped at each place of what syncs it: at its time of
/// day (`at`, a timer whose wait is no run under way, as a play is judged at rest), or as it changes (`watch`). Each
/// play's factory has a clock of its own, found by its project's folder, with the moment it was set up.
#[derive(Clone)]
struct Itself {
    when: &'static str,
    clocks: Arc<std::sync::Mutex<std::collections::HashMap<std::path::PathBuf, (ManualClock, i64)>>>,
}

impl Itself {
    fn new(when: &'static str) -> Itself {
        Itself { when, clocks: Arc::default() }
    }

    fn clock(&self, rig: &Rig) -> (ManualClock, i64) {
        let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
        self.clocks.lock().unwrap().get(&dir).cloned().expect("a play's clock")
    }
}

impl Scenario for Itself {
    const ACTS: usize = 1;

    async fn stage(&self) -> Play {
        let (mut at, clock) = (None, ManualClock::new());
        let moved = clock.clone();
        let rig = Rig::with("api-selfsynced-played", |config, dir| {
            config.adapters.push(("proposer".into(), crate::standin::argv(PROPOSES)));
            config.clock = Some(Arc::new(moved));
            at = Some(dir.to_path_buf());
        })
        .await;
        let rig = Rig::owned(rig).await;
        rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
        write(&rig, CUSTOMERS);
        rig.send("/api/agents", json!({ "name": "scout", "adapter": "proposer", "project": "shop" })).await;
        let mark = rig.mark();
        connected(&rig, self.when).await;
        // What follows the file, or hears the time of day, is there: a time come since it was made is heard.
        if self.when == "watch" {
            followed(&rig, mark).await;
        } else {
            rig.event("instance.started", move |event: &Event| {
                event.seq > mark
                    && event.data["blueprint"].as_str().is_some_and(|it| it.starts_with("std/pipeline-at@"))
            })
            .await;
        }
        let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
        let now = kernel::Clock::now_ms(&clock);
        self.clocks.lock().unwrap().insert(dir, (clock, now));
        Play::on(rig, &at.unwrap()).await
    }

    /// Looking first: the file changed, and its time come (or its change said, once it has been quiet).
    async fn act(&self, _: usize, play: &mut Play) {
        let rig = &play.rig;
        let (clock, began) = self.clock(rig);
        let text = changed_customers();
        let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
        let written = std::fs::read_to_string(dir.join("data").join("customers.csv")).ok().as_deref()
            == Some(text.as_str());
        if self.when != "watch" {
            if !written {
                write(rig, &text);
            }
            let due = began + 2 * 3_600_000 - kernel::Clock::now_ms(&clock);
            if due > 0 {
                clock.advance(Duration::from_millis(due as u64));
            }
            return;
        }
        // Changed while the daemon was away, it is read as it starts again.
        if written {
            return;
        }
        let mut follow = rig.follow_after(rig.mark(), "project.connect.changing,project.connect.changed");
        write(rig, &text);
        loop {
            // The daemon going in the middle of it: what goes is the act, done again once it is back.
            let Ok(event) = follow.next().await else { return std::future::pending().await };
            if event.topic == "project.connect.changed" {
                return;
            }
            clock.advance(SETTLE);
        }
    }

    fn heard(&self, _: usize, _: &Play, event: &Event) -> bool {
        event.topic == "run.finished" && event.data["ended"] == "synced"
    }

    async fn came_to(&self, play: &Play) -> Came {
        let rig = &play.rig;
        let read = rig.read("/api/collections/shop/clients/records").await;
        let mut table: Vec<Value> = read["records"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|row| json!([row["data"]["email"], row["id"], row["data"]["age"]]))
            .collect();
        table.sort_by_key(|row| row[0].to_string());
        let fills = rig.read("/api/fills?project=shop").await;
        let writes = fills["pipelines"][0]["steps"]["writes"].clone();
        // A round's line says the latest, and why it was late where it was: counted, and its first words.
        let told: Vec<Value> = lines(rig)
            .await
            .into_iter()
            .map(|line| json!([line[0].as_str().unwrap_or_default().split(':').next(), line[2]]))
            .collect();
        Came::default().with("rows", json!(table)).with("writes", writes).with("lines", json!(told))
    }
}

/// Where a round is asked for, begun, read, written and told: whatever its runs say, and what is said of it.
fn in_the_round(place: &Place) -> bool {
    place.topic.starts_with("project.connect")
        || place.behaviour.starts_with("std/connect")
        || place.behaviour.starts_with("std/synced")
        || place.behaviour.starts_with("std/pipeline-at")
        || place.topic == "inbox.told"
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_round_at_its_time_of_day_is_begun_once_written_once_and_told_once_wherever_the_daemon_is_stopped()
{
    let grain = crate::found::Grain::asked_or(crate::found::Grain::Where(in_the_round));
    simulate("a file synced at its time of day", Itself::new("at 02:00 UTC"), grain).await.holds();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_round_as_the_file_changes_is_begun_once_written_once_and_told_once_wherever_the_daemon_is_stopped()
{
    let grain = crate::found::Grain::asked_or(crate::found::Grain::Where(in_the_round));
    simulate("a file synced as it changes", Itself::new("watch"), grain).await.holds();
}
