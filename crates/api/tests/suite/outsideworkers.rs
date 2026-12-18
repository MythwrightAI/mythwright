//! Workers the factory does not start, watched (`std/watch-workers`, card 1633): a worker with a card in Ready it can
//! begin and none in Doing, on any board watched, for its while, and a worker on duty with nothing to do for its while,
//! each told once to whoever the watch names, by a line in their inbox that says what was seen. Played on a clock the
//! test moves, with two boards, an outside worker and an outside reader: nothing before the while is out or with
//! nothing given; one line after it, through looks, a read and a restart; Doing begun on the other board, a card given
//! away and a card held by what it waits on each end or keep off an episode; two cards at once are one line.

use std::sync::Arc;
use std::time::Duration;

use kernel::{Clock, Event, ManualClock};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const MINUTE: Duration = Duration::from_secs(60);
const WATCH: &str = "std/watch-workers";

/// A factory on a clock the test moves: the boards of `shop` and `mill`, `box-worker` and `reader` (both agents it
/// does not start), and the watch turned on for the shop, watching both boards and telling the reader.
struct Yard {
    rig: Rig,
    clock: ManualClock,
    /// The reader's own key: its inbox is the test's.
    reader: String,
    /// The watch, by its process.
    instance: String,
}

/// `name`, invited as an agent the factory does not start, and joined: its key.
pub(crate) async fn joined(rig: &Rig, name: &str) -> String {
    let asked = json!({ "name": name, "project": "shop", "template": "helper" });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let join = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(join)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

/// The yard, its watch given `more` over what every play here gives it, once its first look is over.
async fn yard(label: &str, more: Value) -> Yard {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::owned(Rig::with(label, move |config, _| config.clock = Some(Arc::new(moved))).await).await;
    for name in ["Shop", "Mill"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
        rig.board(&name.to_lowercase()).await;
    }
    joined(&rig, "box-worker").await;
    let reader = joined(&rig, "reader").await;
    let mut params =
        json!({ "workers": ["box-worker"], "boards": ["shop", "mill"], "tell": ["agent:reader"] });
    for (name, value) in more.as_object().unwrap() {
        params[name] = value.clone();
    }
    let mark = rig.mark();
    let asked = json!({ "blueprint": WATCH, "project": "shop", "key": "watch-workers", "params": params, "wait": true });
    let applied = rig.send("/api/apply", asked).await;
    let instance = applied["instance"].as_str().unwrap_or_else(|| panic!("{applied}")).to_string();
    let yard = Yard { rig, clock, reader, instance };
    yard.looked(mark, "on.first").await;
    yard
}

impl Yard {
    /// The watch's run of `flow` begun after `mark`, once it ended well: what it said.
    async fn looked(&self, mark: u64, flow: &str) -> Value {
        let (instance, flow) = (self.instance.clone(), flow.to_string());
        let ended = self
            .rig
            .event("run.finished", move |event: &Event| {
                event.seq > mark
                    && event.data["flow"] == flow.as_str()
                    && event.source.instance.as_deref() == Some(instance.as_str())
            })
            .await;
        assert_eq!(ended.data["status"], "ok", "{}", ended.data);
        let run = self.rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap())).await;
        run["outputs"].clone()
    }

    /// Something done to the boards that the watch looks at, and the look after it that found the episodes `open`:
    /// what it said. A look begun before it (for what another blueprint wrote of a card) may end after it, so the
    /// look waited for is the one that says so, and every other is said where none does.
    async fn after<F: std::future::Future>(&self, done: F, open: &[&str]) -> Value {
        let mark = self.rig.mark();
        done.await;
        let mut follow = self.rig.follow_after(mark, "run.finished");
        let mut seen = Vec::new();
        let what = format!("a look that finds {open:?} open");
        let waited = tokio::time::timeout(crate::rig::PATIENCE, async {
            loop {
                let event = follow.next().await.unwrap();
                if event.data["flow"] != "on.board"
                    || event.source.instance.as_deref() != Some(self.instance.as_str())
                {
                    continue;
                }
                assert_eq!(event.data["status"], "ok", "{}", event.data);
                let run = self.rig.read(&format!("/api/runs/{}", event.source.run.as_deref().unwrap())).await;
                if run["outputs"]["open"] == json!(open) {
                    return run["outputs"].clone();
                }
                seen.push(run["outputs"].clone());
            }
        })
        .await;
        waited.unwrap_or_else(|_| panic!("timed out waiting for: {what}; the looks said {seen:?}"))
    }

    /// The timer of an episode armed after `mark`: how long from now it wakes.
    async fn armed(&self, mark: u64) -> i64 {
        let waits = self
            .rig
            .event("step.waiting", move |event: &Event| {
                event.seq > mark && event.source.step.as_deref() == Some("waited")
            })
            .await;
        waits.data["until"].as_i64().unwrap() - self.clock.now_ms()
    }

    /// The clock moved on by `minutes`, where no timer is due.
    fn wait(&self, minutes: u64) {
        self.clock.advance(MINUTE * minutes as u32);
    }

    /// The clock moved on by `minutes`, waking a timer: what the look it began said.
    async fn due(&self, minutes: u64) -> Value {
        let mark = self.rig.mark();
        self.wait(minutes);
        self.looked(mark, "on.due").await
    }

    /// A card added to `project`'s Draft, given to nobody: its id. A card in Draft is no business of the watch's.
    async fn card(&self, project: &str, title: &str) -> String {
        let added = self.rig.send(&format!("/api/board/{project}/items"), json!({ "title": title })).await;
        added["id"].as_str().unwrap().to_string()
    }

    /// Changes a card as the owner does.
    async fn change(&self, id: &str, body: Value) {
        let path = format!("/api/board/items/{id}");
        let (status, changed) = self.rig.call(Method::PATCH, &path, Some(&self.rig.token), Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{changed}");
    }

    async fn give(&self, id: &str, to: Value) {
        self.change(id, json!({ "assignee": to })).await;
    }

    async fn put(&self, id: &str, column: &str) {
        self.change(id, json!({ "status": column })).await;
    }

    /// Every telling the reader's inbox was told, in order: what each said.
    async fn told(&self) -> Vec<String> {
        let query = journal::EventQuery { topics: "inbox.told".into(), limit: 1000, ..Default::default() };
        let all = self.rig.said(query).await;
        let mine = all.into_iter().filter(|event| event.data["owner"] == "agent:reader");
        let mut said = Vec::new();
        for event in mine {
            let path = format!("/api/inbox/{}", event.data["line"].as_str().unwrap());
            let (status, line) = self.rig.call(Method::GET, &path, Some(&self.reader), None).await;
            assert_eq!(status, StatusCode::OK, "{line}");
            said.push(format!(
                "{} ({}): {}",
                line["why"].as_str().unwrap(),
                event.data["count"],
                line["says"].as_str().unwrap()
            ));
        }
        said
    }

    /// The reader's inbox: its lines, and how many wait unread.
    async fn inbox(&self) -> (Vec<Value>, u64) {
        let (status, whole) = self.rig.call(Method::GET, "/api/inbox", Some(&self.reader), None).await;
        assert_eq!(status, StatusCode::OK, "{whole}");
        (whole["lines"].as_array().cloned().unwrap_or_default(), whole["unread"].as_u64().unwrap_or_default())
    }
}

const READY_16: &str = "ready (1): box-worker has a card in Ready (shop-1) and none in Doing for 16 minutes.";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_worker_with_a_card_ready_and_none_begun_is_told_once_after_its_while_through_looks_a_read_and_a_restart()
 {
    let mut yard = yard("api-outsideworkers-ready", json!({})).await;
    // Nothing given to a watched worker: a card in Ready that is nobody's, and as long as anybody likes, tells nothing.
    let gate = yard.card("shop", "Oil the gate").await;
    yard.after(yard.put(&gate, "ready"), &[]).await;
    yard.wait(60);
    assert!(yard.told().await.is_empty());

    // Given to the worker in Ready, with nothing of theirs in Doing: an episode, waited out for fifteen minutes.
    let mark = yard.rig.mark();
    yard.after(yard.give(&gate, json!("agent:box-worker")), &["ready box-worker"]).await;
    assert_eq!(yard.armed(mark).await, 15 * 60_000);
    yard.wait(14);
    assert!(yard.told().await.is_empty(), "nothing before its while is out");
    let looked = yard.due(2).await;
    assert_eq!(looked["told"], json!(["ready box-worker"]), "{looked}");
    assert_eq!(yard.told().await, [READY_16]);
    let (lines, unread) = yard.inbox().await;
    let line =
        lines.iter().find(|line| line["why"] == "ready").unwrap_or_else(|| panic!("{lines:?}")).clone();
    assert_eq!(
        (&line["about"], &line["place"], unread),
        (&json!("agent:box-worker"), &json!(gate), 1),
        "{line}"
    );

    // However often it looks after: the clock on, other cards moved on a board it watches, nothing more.
    yard.wait(45);
    let other = yard.card("mill", "Sweep the floor").await;
    let looked = yard.after(yard.put(&other, "ready"), &["ready box-worker"]).await;
    assert_eq!(looked["told"], json!([]), "{looked}");
    // Read, nothing is armed again.
    let path = format!("/api/inbox/{}/read", line["id"].as_str().unwrap());
    let (status, read) = yard.rig.call(Method::POST, &path, Some(&yard.reader), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    let looked = yard.after(yard.put(&other, "doing"), &["ready box-worker"]).await;
    assert_eq!(looked["told"], json!([]), "{looked}");
    yard.wait(30);
    // Nor as the daemon starts again, with the episode as it was.
    let mark = yard.rig.mark();
    yard.rig.restart().await;
    let looked = yard.looked(mark, "on.started").await;
    assert_eq!((&looked["open"], &looked["told"]), (&json!(["ready box-worker"]), &json!([])), "{looked}");
    assert_eq!(yard.told().await, [READY_16]);
    assert_eq!(yard.inbox().await.1, 0, "the line read stays read");

    // Its card begun on the other board, the episode is over; put back, it is another, told again in the same line.
    yard.after(yard.give(&other, json!("agent:box-worker")), &[]).await;
    let mark = yard.rig.mark();
    yard.after(yard.put(&other, "review"), &["ready box-worker"]).await;
    assert_eq!(yard.armed(mark).await, 15 * 60_000);
    yard.due(16).await;
    assert_eq!(yard.told().await, [READY_16.to_string(), READY_16.replace("(1)", "(2)")]);
    let (lines, unread) = yard.inbox().await;
    assert_eq!((lines.iter().filter(|line| line["why"] == "ready").count(), unread), (1, 1), "{lines:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn doing_begun_elsewhere_a_card_given_away_or_held_by_what_it_waits_on_keep_it_quiet_and_two_cards_are_one_line()
 {
    let yard = yard("api-outsideworkers-quiet", json!({})).await;
    let gate = yard.card("shop", "Oil the gate").await;
    yard.after(yard.give(&gate, json!("agent:box-worker")), &[]).await;
    let mark = yard.rig.mark();
    yard.after(yard.put(&gate, "ready"), &["ready box-worker"]).await;
    yard.armed(mark).await;
    yard.wait(10);

    // Doing begun on the other board before the while is out: nothing, however long it is begun.
    let floor = yard.card("mill", "Sweep the floor").await;
    yard.after(yard.give(&floor, json!("agent:box-worker")), &["ready box-worker"]).await;
    yard.after(yard.put(&floor, "doing"), &[]).await;
    yard.wait(30);
    assert!(yard.told().await.is_empty());

    // Done there, the card in Ready is waiting again; given away before its while is out, nothing.
    let mark = yard.rig.mark();
    yard.after(yard.put(&floor, "done"), &["ready box-worker"]).await;
    yard.armed(mark).await;
    yard.wait(5);
    yard.after(yard.give(&gate, Value::Null), &[]).await;
    yard.wait(30);
    assert!(yard.told().await.is_empty());

    // A card in Ready that waits on a card not done is no work waiting.
    let walls = yard.card("shop", "Paint the walls").await;
    let shelves = yard.card("shop", "Hang the shelves").await;
    yard.change(&shelves, json!({ "fields": { "after": [walls] } })).await;
    yard.after(yard.give(&shelves, json!("agent:box-worker")), &[]).await;
    yard.after(yard.put(&shelves, "ready"), &[]).await;
    yard.wait(30);
    assert!(yard.told().await.is_empty());
    // What it waits on done, it is work waiting; and a second card given at once is the same episode.
    let mark = yard.rig.mark();
    yard.after(yard.put(&walls, "done"), &["ready box-worker"]).await;
    yard.armed(mark).await;
    let shed = yard.card("mill", "Fix the shed").await;
    yard.after(yard.give(&shed, json!("agent:box-worker")), &["ready box-worker"]).await;
    yard.after(yard.put(&shed, "ready"), &["ready box-worker"]).await;
    yard.due(16).await;
    let said = format!(
        "ready (1): box-worker has 2 cards in Ready ({shelves}, {shed}) and none in Doing for 16 minutes."
    );
    assert_eq!(yard.told().await, [said]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_worker_on_duty_with_nothing_to_do_is_told_once_through_a_restart_and_a_card_given_ends_it() {
    let mark = 0;
    let mut yard =
        yard("api-outsideworkers-idle", json!({ "on_duty": ["box-worker"], "idle_for": "20m" })).await;
    assert_eq!(yard.armed(mark).await, 20 * 60_000, "on duty with nothing, from its first look");
    yard.wait(19);
    assert!(yard.told().await.is_empty());
    let looked = yard.due(2).await;
    assert_eq!(looked["told"], json!(["idle box-worker"]), "{looked}");
    let idle = "idle (1): box-worker is on duty and has no card in Ready or Doing for 21 minutes.";
    assert_eq!(yard.told().await, [idle]);

    let mark = yard.rig.mark();
    yard.rig.restart().await;
    yard.looked(mark, "on.started").await;
    assert_eq!(yard.told().await, [idle]);

    // Given a card in Ready, it is no longer idle, and that card begun, nothing waits either.
    let gate = yard.card("shop", "Oil the gate").await;
    yard.after(yard.give(&gate, json!("agent:box-worker")), &["idle box-worker"]).await;
    yard.after(yard.put(&gate, "ready"), &["ready box-worker"]).await;
    yard.after(yard.put(&gate, "doing"), &[]).await;
    yard.wait(60);
    assert_eq!(yard.told().await, [idle]);
}
