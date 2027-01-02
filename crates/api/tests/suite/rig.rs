//! The rig every test of the suite runs a whole node with, and what waits on it: the node started and stopped,
//! asked over HTTP as the client, the command line and agents ask it, and what it says followed. Apart from the
//! list of modules (`main.rs`), which it shared one file with until that came to a thousand lines (card 1025).

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use api::{Config, Node};
use kernel::Event;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{holding, standin, texted};

pub struct Rig {
    pub node: Option<Node>,
    pub url: String,
    pub dir: PathBuf,
    pub token: String,
    /// What the node was started with, and is started with again.
    pub(crate) config: Config,
    pub(crate) client: reqwest::Client,
}

impl Drop for Rig {
    fn drop(&mut self) {
        // A factory leaves what it hosts running when it stops, on
        // purpose, and a test ends what it started, however it ended: one
        // that failed before it stopped its service, one stopped between
        // starting a program and keeping that it had (which the
        // simulation plays), one that never thought to. Nothing is
        // watched from here on, so nothing ended is started again.
        if let Some(node) = &self.node {
            node.app.hosting.halt();
        }
        ended_with(&self.dir);
        let _ = std::fs::remove_dir_all(&self.dir);
        // A node that is put away without being stopped gives back what
        // it held as it is let go of (`Drop for Begun`): the suite starts
        // hundreds.
        if let Some(node) = &self.node {
            held(node);
        }
    }
}

/// Ends what a test's factory in `dir` started that is still running, and
/// says so, so that what a failed test printed shows what was ended for
/// it (`hosting::end_under`: every program a factory in this process
/// started says how it ended in its factory's folder).
pub fn ended_with(dir: &Path) {
    for pid in hosting::end_under(dir) {
        eprintln!(
            "the test was over with a program its factory started still running; its group {pid} was ended"
        );
    }
}

/// Fails the test whose node emitted an event that is not as this program
/// says its events are (`Node::undeclared`): every node a test starts is
/// asked as it is put away, so that the whole suite holds the program to
/// what behaviours are checked against.
fn held(node: &Node) {
    let undeclared = node.undeclared();
    if !std::thread::panicking() && !undeclared.is_empty() {
        panic!(
            "this node emitted events that are not as it describes them; put the description right where \
             the crate lists its events (`events.rs`), or the event:\n{}",
            undeclared.join("\n")
        );
    }
}

/// How long anything is waited for before the test says it never came.
pub const PATIENCE: Duration = Duration::from_secs(30);

/// How long a node is given to answer a request before the test says it
/// never did. A request may wait for what it asked for to be done (an
/// apply that says `wait`), so this is longer than the wait for an event.
pub(crate) const ANSWERED: Duration = Duration::from_secs(180);

pub use crate::plain::{bare, played};

pub async fn soon<T>(what: &str, work: impl Future<Output = T>) -> T {
    match tokio::time::timeout(PATIENCE, work).await {
        Ok(value) => value,
        Err(_) => panic!("timed out waiting for: {what}"),
    }
}

/// Like [`soon`], for what takes as long as a request may: a node
/// started, or stopped.
pub async fn in_time<T>(what: &str, work: impl Future<Output = T>) -> T {
    match tokio::time::timeout(ANSWERED, work).await {
        Ok(value) => value,
        Err(_) => panic!("timed out waiting for: {what}"),
    }
}

// A stand-in is held, and says it began, at a file the test makes
// (`crates/hosting/standin/holds.rs`): what a pipe with a name was,
// where there are such pipes, and the same on every system.
pub use crate::standin::{Listening, hold, let_go, pass};

/// The stand-in for a program, which the tests here start where they
/// need one that says, reads, writes, waits and ends as they tell it
/// (`crates/hosting/standin`): this crate's own copy, built with this
/// suite, and found by what cargo says of where.
pub const STANDIN: &str = env!("CARGO_BIN_EXE_api-standin");

/// Walls as the system's own program holds them, made by the stand-in in the
/// place of the factory's program, which this one is not. The one way this
/// suite has of them, where a node is not told that it holds the usual ones.
pub fn system_walls() -> api::Walls {
    hosting::wall::opens::opened_by(std::path::Path::new(STANDIN));
    held_here::as_said(api::Walls::system())
}

/// Where the system's walls may not be passed over (`crates/hosting/standin/walls.rs`).
#[path = "../../../hosting/standin/walls.rs"]
mod held_here;

pub(crate) fn config(dir: &std::path::Path) -> Config {
    // A test may have its node hold the usual walls.
    system_walls();
    Config {
        listen: SocketAddr::from(([127, 0, 0, 1], 0)),
        device: Some("test-device".into()),
        // No model in tests: agents are the built-in assistant.
        default_adapter: Some("builtin".into()),
        // A stand-in for a real agent: it reads the work and says it did it.
        adapters: vec![("worker".into(), standin::argv(&["swallow", "say", "I did the work."]))],
        walls: Some(api::Walls::Open),
        // This program is the test's: it cannot be what stands between.
        stands_between: true,
        // What came after what is told across its journals.
        order: Some(Arc::default()),
        // No test here takes the power away, and waiting for the disk
        // was most of what a node's start and stop took.
        disk: journal::Disk::Unwaited,
        // And each database it makes anew is a copy of one of its kind
        // made by the same steps, once the suite has made one: making
        // them was 20 to 25 ms of every node's start and every project's
        // journal (`journal::template`).
        made: journal::Made::Copied,
        // Nor guesses a password: hashed as hard, the owner each test
        // registers was a twentieth of what the suite took.
        hashing: people::Hashing::Least,
        ..Config::new(dir.join("data"))
    }
}

impl Rig {
    /// A node with nobody registered yet.
    pub async fn fresh() -> Rig {
        Rig::with("api", |_, _| {}).await
    }

    /// A node started with something other than the usual configuration;
    /// `change` is given the configuration and the rig's own directory.
    pub async fn with(label: &str, change: impl FnOnce(&mut Config, &std::path::Path)) -> Rig {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("{label}-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&dir).unwrap();
        let mut config = config(&dir);
        change(&mut config, &dir);
        Self::configured(config, dir).await
    }

    async fn configured(config: Config, dir: PathBuf) -> Rig {
        let node = in_time("a node to start", Node::start(config.clone())).await.unwrap();
        Rig { url: node.url(), node: Some(node), dir, token: String::new(), config, client: crate::client() }
    }

    /// A node with its owner, Ada, signed in.
    pub async fn new() -> Rig {
        Rig::owned(Rig::fresh().await).await
    }

    /// Another device: a node that calls itself `name`, with its own owner.
    pub async fn device(name: &str) -> Rig {
        let rig = Rig::with(&format!("api-{name}"), |config, _| config.device = Some(name.into())).await;
        Rig::owned(rig).await
    }

    pub async fn owned(mut rig: Rig) -> Rig {
        let (status, body) = rig
            .post(
                "/api/auth/register",
                json!({ "email": "ada@example.com", "name": "Ada", "password": "correct horse" }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        rig.token = body["token"].as_str().unwrap().to_string();
        rig
    }

    pub fn node(&self) -> &Node {
        self.node.as_ref().expect("the node is running")
    }

    /// The file of the database that keeps `project`'s tables, their
    /// records and what was said of each: its own journal's where that
    /// keeps them, and the factory's otherwise. Asked while the node
    /// runs, by a test that then writes a row there as a daemon that is
    /// away would find it.
    pub fn kept_in(&self, project: &str) -> std::path::PathBuf {
        let journal = &self.node().app.journal;
        match journal.records_of(Some(project)).db().is(journal.db()) {
            true => self.config.data_dir.join("journal.db"),
            false => self.config.data_dir.join("journals").join(format!("{project}.db")),
        }
    }

    /// Where the factory keeps `project`'s own behaviours on the disk
    /// (`@blueprints/` of the project's): a test that writes one as an
    /// editor or a program from before would writes it here.
    pub fn placed(&self, project: &str) -> std::path::PathBuf {
        projects::own::kept_at(&self.config.data_dir, project)
    }

    /// Stops the node and starts another on the same data.
    pub async fn restart(&mut self) {
        self.stop().await;
        self.start().await;
    }

    /// Stops the node; what it was running is left running. It has
    /// stopped when every file of its databases is free: one that is not
    /// is what a node started next on this data is refused by, so a stop
    /// that left one, or never answered, says which and what its thread
    /// was at.
    pub async fn stop(&mut self) {
        let node = self.node.take().expect("the node is running");
        held(&node);
        let journals = node.app.journal.dbs();
        match tokio::time::timeout(ANSWERED, node.stop()).await {
            Ok(left) => {
                assert!(
                    left.is_empty(),
                    "the node stopped with a database not put away:\n{}",
                    left.join("\n")
                );
            }
            Err(_) => {
                let at: Vec<String> = journals.iter().map(journal::Db::standing).collect();
                panic!("timed out waiting for: the node to stop. Its journals' databases:\n{}", at.join("\n"))
            }
        }
    }

    /// Starts a node on the data of the one that was stopped.
    pub async fn start(&mut self) {
        if let Err(why) = self.try_start().await {
            panic!("{why}");
        }
    }

    /// The same, for whoever has more to say where it cannot be: why it
    /// could not, and what has the folder's files open at that moment,
    /// this process and whatever it started that is still alive.
    pub async fn try_start(&mut self) -> Result<(), String> {
        let what = "a node to start on the data of the one that was stopped";
        match in_time(what, Node::start(self.config.clone())).await {
            Ok(node) => {
                self.url = node.url();
                self.node = Some(node);
                Ok(())
            }
            Err(why) => Err(format!(
                "a node could not be started on the data of the one that was stopped: {why}\n{}",
                holding(&self.dir)
            )),
        }
    }

    pub async fn call(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        // What a test wrote as a behaviour's text is applied as a
        // behaviour of its own, loaded first ([`texted`]).
        let mut body = body;
        if path.starts_with("/api/apply")
            && let Some(Value::String(text)) = body.as_ref().and_then(|body| body.get("source")).cloned()
        {
            let (name, script) = match texted::script(&text) {
                Ok(made) => made,
                Err(why) => panic!("{why}:\n{text}"),
            };
            let token = Some(self.token.as_str());
            let (status, loaded) = self
                .sent(Method::POST, "/api/blueprints", token, Some(serde_json::json!({ "source": script })))
                .await;
            if status != StatusCode::OK {
                return (status, loaded);
            }
            let named = format!("{name}@{}", loaded["version"].as_str().unwrap_or_default());
            let asked =
                body.as_mut().and_then(Value::as_object_mut).expect("a body with a text is a mapping");
            asked.remove("source");
            asked.insert("blueprint".into(), Value::String(named));
        }
        // A text a test writes among a project's own is loaded as a
        // behaviour of its name too, for what then names it.
        if method == Method::PUT
            && path.starts_with("/api/projects/")
            && path.ends_with("/file")
            && let Some(written) = body.as_ref().and_then(|body| body.get("path")).and_then(Value::as_str)
            && written.starts_with("@blueprints/")
            && !written.ends_with(".md")
            && let Some(Value::String(text)) = body.as_ref().and_then(|body| body.get("content"))
            && let (name, script) = texted::script(text).unwrap_or_else(|why| panic!("{why}:\n{text}"))
            && !name.contains('/')
        {
            let token = Some(self.token.as_str());
            let (status, loaded) = self
                .sent(Method::POST, "/api/blueprints", token, Some(serde_json::json!({ "source": script })))
                .await;
            if status != StatusCode::OK {
                return (status, loaded);
            }
        }
        self.sent(method, path, token, body).await
    }

    /// What a test wrote as a behaviour's text, loaded as a behaviour of
    /// the suite's own ([`texted`]): the name it is applied by.
    pub async fn loaded(&self, text: &str) -> String {
        let (name, script) = texted::script(text).unwrap_or_else(|why| panic!("{why}:\n{text}"));
        let token = Some(self.token.as_str());
        let (status, loaded) = self
            .sent(Method::POST, "/api/blueprints", token, Some(serde_json::json!({ "source": script })))
            .await;
        assert_eq!(status, StatusCode::OK, "{loaded}");
        format!("{name}@{}", loaded["version"].as_str().unwrap_or_default())
    }

    /// A request as it is sent, and its answer. Refused for want of
    /// elevated access with the owner's session, it is asked again elevated
    /// for that one request, by proving the rig's data folder as the
    /// command line on this machine does (`x-elevate`): nothing of the
    /// product is turned off for the suite. A test of the refusal asks
    /// with [`Rig::unelevated`].
    async fn sent(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let answer = self.sent_with(method.clone(), path, token, body.clone(), None).await;
        let owners = token.is_some_and(|token| token == self.token);
        if answer.0 != StatusCode::FORBIDDEN || answer.1["error"]["kind"] != "elevate" || !owners {
            return answer;
        }
        let proof = self.elevation_proof().await;
        self.sent_with(method, path, token, body, Some(proof)).await
    }

    pub async fn get(&self, path: &str) -> (StatusCode, Value) {
        self.call(Method::GET, path, Some(&self.token), None).await
    }

    pub async fn post(&self, path: &str, body: Value) -> (StatusCode, Value) {
        self.call(Method::POST, path, Some(&self.token), Some(body)).await
    }

    /// A successful GET's body.
    pub async fn read(&self, path: &str) -> Value {
        let (status, body) = self.get(path).await;
        assert_eq!(status, StatusCode::OK, "GET {path}: {body}");
        body
    }

    /// A successful POST's body.
    /// Gives a project a board with the columns the tests speak of, and
    /// nothing on it: what a person does by applying `std/board`.
    pub async fn board(&self, project: &str) {
        let params = serde_json::json!({ "columns": ["draft", "ready", "doing", "review", "done"] });
        let body = serde_json::json!({ "blueprint": "std/board", "project": project, "params": params, "wait": true });
        let applied = self.send("/api/apply", body).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    }

    /// Switches on the discussion of the page `id` (a library's document has none until it is, card 734), so that
    /// what is said on it as a whole is taken.
    pub async fn discussed(&self, id: &str) {
        let fields = serde_json::json!({ "fields": { "discussion": true } });
        let (status, answer) = self
            .call(reqwest::Method::PATCH, &format!("/api/records/{id}"), Some(&self.token), Some(fields))
            .await;
        assert_eq!(status, StatusCode::OK, "{id}: {answer}");
    }

    pub async fn send(&self, path: &str, body: Value) -> Value {
        let (status, answer) = self.post(path, body).await;
        assert_eq!(status, StatusCode::OK, "POST {path}: {answer}");
        answer
    }

    /// The first stored event on `topic` that satisfies `wanted`, waiting
    /// for it if it has not happened yet.
    ///
    /// **Its `seq` is where it came among everything that was written**,
    /// whichever journal keeps it, and not its number (`journal::Order`):
    /// so that one event is after another, or after a [`Rig::mark`], where
    /// its `seq` is the greater, though a project's journal keeps the one
    /// and the factory's own the other. So are those of everything the
    /// rig hands over. The number an event has in its journal, which is
    /// what the node itself answers with, is [`Rig::number`] of that.
    pub async fn event(&self, topic: &str, wanted: impl Fn(&Event) -> bool + Sync) -> Arc<Event> {
        self.wait_for_event(topic, &wanted).await
    }

    // Share the wait and its diagnostics across the many different predicates in this suite.
    async fn wait_for_event(&self, topic: &str, wanted: &(dyn Fn(&Event) -> bool + Sync)) -> Arc<Event> {
        let mut follow = self.follow(topic);
        let waited = tokio::time::timeout(PATIENCE, async {
            loop {
                let event = follow.next().await.unwrap();
                if wanted(&event) {
                    return event;
                }
            }
        })
        .await;
        match waited {
            Ok(event) => event,
            // What did happen is said with what did not: a wait that fails
            // only now and then, on a machine that cannot be looked at, has
            // nothing else to go by.
            Err(_) => panic!(
                "timed out waiting for: an event on `{topic}`\nwhat happened last, the latest first:\n{}",
                self.lately().await
            ),
        }
    }

    /// Waits for the node's journal to shut at the place it was told
    /// (`Journal::shut_after`), which is `place`: a place never come to
    /// fails the test saying so, where the bare wait waited for ever (51
    /// minutes once in the offline gate's run, train 132).
    pub async fn shut(&self, place: &str) {
        let journal = self.node().app.journal.clone();
        if tokio::time::timeout(PATIENCE, journal.shut()).await.is_err() {
            panic!(
                "timed out waiting for: the journal to shut {place}\nwhat happened last, the latest first:\n{}",
                self.lately().await
            );
        }
    }

    pub fn order(&self) -> &Arc<journal::Order> {
        self.config.order.as_ref().expect("a rig's node keeps the order things were written in")
    }

    /// Where the last thing written came: everything said from here on,
    /// in whichever journal, is handed over with a greater `seq`.
    pub fn mark(&self) -> u64 {
        self.order().so_far()
    }

    /// The number an event has in its journal, given the `seq` the rig
    /// handed it over with.
    pub fn number(&self, seq: u64) -> u64 {
        self.order().number(seq).unwrap_or(seq)
    }

    /// Where the event numbered `number` came: the `seq` the rig hands
    /// it over with.
    pub fn came(&self, number: u64) -> u64 {
        self.order().of(number).unwrap_or(0)
    }

    /// Follows what every journal says on `topics`, from the beginning.
    pub fn follow(&self, topics: &str) -> Followed {
        self.follow_after(0, topics)
    }

    /// Follows what every journal says on `topics` that was written
    /// after `mark`: a [`Rig::mark`], or the `seq` of an event the rig
    /// handed over.
    pub fn follow_after(&self, mark: u64, topics: &str) -> Followed {
        let follow = self.order().follow_every(&self.node().app.journal, topics);
        Followed { follow, order: self.order().clone(), after: mark }
    }

    /// Every stored event `query` asks for, of every journal, in the
    /// order they were written (the newest first where that is asked),
    /// each with where it came as its `seq`; `after` and `before` are
    /// marks, as [`Rig::mark`] gives them.
    pub async fn said(&self, query: journal::EventQuery) -> Vec<Event> {
        let limit = if query.limit == 0 { 500 } else { query.limit };
        let all =
            journal::EventQuery { after: 0, before: 0, limit: 100_000, newest_first: false, ..query.clone() };
        let mut events: Vec<(u64, Event)> = Vec::new();
        // What was passed on and not kept with what was kept: what was
        // said, which is what a test holds the daemon to.
        for event in self.order().read_every(&self.node().app.journal, all).await.unwrap() {
            let placed = placed(self.order(), &event);
            if placed.seq > query.after && (query.before == 0 || placed.seq < query.before) {
                events.push((event.seq, placed));
            }
        }
        events.sort_by_key(|(number, event)| (event.seq, *number));
        if query.newest_first {
            events.reverse();
        }
        events.truncate(limit);
        events.into_iter().map(|(_, event)| event).collect()
    }

    /// The last events there were, the latest first, a line each.
    pub async fn lately(&self) -> String {
        let query = journal::EventQuery { limit: 60, newest_first: true, ..Default::default() };
        // A journal that has shut at a place it was told answers nothing:
        // a wait that ran out on such a node says so, and is not kept
        // from failing by asking what happened last.
        let read = tokio::time::timeout(
            Duration::from_secs(5),
            self.order().read_every(&self.node().app.journal, query),
        )
        .await;
        let Ok(events) = read else {
            return "  (the journal answered nothing in five seconds: it has shut, or is held up)"
                .to_string();
        };
        let events = events.unwrap_or_default();
        let lines: Vec<String> = events
            .iter()
            .map(|event| {
                let mut data = event.data.to_string();
                if data.len() > 160 {
                    let cut = (0..=160).rev().find(|at| data.is_char_boundary(*at)).unwrap_or(0);
                    data.truncate(cut);
                    data.push('…');
                }
                format!("  {} {} {}", event.seq, event.topic, data)
            })
            .collect();
        lines.join("\n")
    }

    /// How many events on `topic` there have been so far.
    pub async fn count_of(&self, topic: &str) -> usize {
        let query = journal::EventQuery { topics: topic.to_string(), limit: 10_000, ..Default::default() };
        self.order().read_every(&self.node().app.journal, query).await.unwrap().len()
    }

    /// Waits until `count` events on `topic` have happened.
    pub async fn count(&self, topic: &str, count: usize) {
        let mut follow = self.order().follow_every(&self.node().app.journal, topic);
        soon(&format!("{count} events on `{topic}`"), async {
            for _ in 0..count {
                follow.next().await.unwrap();
            }
        })
        .await;
    }
}

pub use crate::handed::{client, client_builder, own};
pub use crate::kept_ways::{one_journal, one_write};

/// An event as the rig hands it over: with where it came among
/// everything written as its `seq`. One that was not kept has none, and
/// one written before any order was kept comes before everything.
fn placed(order: &journal::Order, event: &Event) -> Event {
    let mut placed = event.clone();
    placed.seq = order.of(event.seq).unwrap_or(0);
    placed
}

/// What every journal says, followed, each event with where it came as
/// its `seq` ([`Rig::event`]).
pub struct Followed {
    follow: journal::Following,
    order: Arc<journal::Order>,
    after: u64,
}

impl Followed {
    /// The next matching event of any journal that was written after
    /// what this follows from. Waits if there is none yet.
    pub async fn next(&mut self) -> kernel::Result<Arc<Event>> {
        loop {
            let event = self.follow.next().await?;
            let placed = placed(&self.order, &event);
            if placed.seq > self.after || !event.is_durable() {
                return Ok(Arc::new(placed));
            }
        }
    }
}
