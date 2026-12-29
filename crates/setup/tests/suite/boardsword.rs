//! The board that ships, applied by a small key holding what a brief lends it (`project.brief`), says its own events and
//! nobody comes by a voice that way (proposed decision 0060, card 1806): with the real board, its real part and the
//! real actions, and no stage. The API suite's `firststeps::word` plays the same with a team.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use behaviour::events::{ANYONE, heard};
use behaviour::{ActionSpec, Among, Behaviour, EventSpec, Failed, Meta, ValueType as T, View};
use journal::{Db, Journal, Logs, Places};
use kernel::{Event, ManualClock, Principal, Source};
use runner::{Apply, Engine, ProcessFilter, Registry, RunStatus};
use serde_json::{Value, json};
use studio::board::{Changes, Item};
use studio::{CredentialKind, Studio};

use crate::plan::Planned;

struct Rig {
    engine: Engine,
    journal: Journal,
    studio: Studio,
    planned: Arc<Planned>,
    dir: PathBuf,
    owner: Principal,
    /// What a brief's step is done as: a small key that may say nothing, with what it is lent.
    small: Principal,
}

/// What a key that begins projects holds, beside what its brief lends it: nothing that says an event. Without
/// `blueprints:read` its board would not hear what a stage asks (`after.asked`), whatever it may say.
const SCOPES: [&str; 6] =
    ["projects:begin", "board", "records", "blueprints:read", "run:std/board", "run:std/cards"];

/// An engine on `journal` as a daemon has it, with the board's real actions.
async fn engine(journal: &Journal, studio: &Studio, dir: &std::path::Path, planned: &Arc<Planned>) -> Engine {
    let mut registry = Registry::new();
    acting::register(&mut registry, studio);
    registry.emits(behaviours::events::events());
    // That the daemon started is the node's to say, and anybody's to hear.
    let started = vec![EventSpec::new("system.started", "The daemon started.")];
    registry.emits(heard(started, &[("system.started", ANYONE)]));
    // The agents' own, of a card nobody worked.
    let spec =
        ActionSpec::new("board.measures", "What a card came to.").required("id", T::String, "the card");
    registry.add_fn(spec, |_, _| Box::pin(async { Ok(json!({ "turns": 0 })) }));
    let engine = Engine::new(journal.clone(), Logs::new(dir.to_path_buf()), registry).await.unwrap();
    engine.set_behaviours(Arc::new(Among(vec![planned.clone(), Arc::new(behaviours::shipped())])));
    studio.attach(&engine);
    engine
}

async fn rig() -> Rig {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    let studio =
        Studio::open(journal.clone(), Db::memory().unwrap(), dir.join("projects"), dir.join("files"))
            .await
            .unwrap();
    let opener = studio.identity.opener();
    journal.opened_with(journal::Opened {
        actor: Arc::new(move |actor| opener.opens_of_actor(actor)),
        process: Arc::new(|_| None),
    });
    let planned = Arc::new(Planned::default());
    let engine = engine(&journal, &studio, &dir, &planned).await;
    let people = &studio.identity;
    let owner = people.register("owner@example.org", "Owner", "correct horse", None, true).await.unwrap();
    let scopes = SCOPES.map(str::to_string).to_vec();
    let key = people.issue(CredentialKind::Key, &owner.account.id, "cf", Some(scopes)).await.unwrap();
    let key = people.authenticate(&key).await.unwrap();
    assert!(!key.can("emit:card.finished"));
    let owner = Principal { scopes: vec!["*".into()], held_back: Vec::new(), ..owner.account.principal() };
    for name in ["Shop", "Yard"] {
        studio.projects.create(name, None, &owner).await.unwrap();
    }
    let small = setup::started::holding(&key, "project.brief");
    Rig { engine, journal, studio, planned, dir, owner, small }
}

impl Rig {
    async fn apply(&self, name: &str, project: &str, key: Option<&str>, who: &Principal, params: Value) {
        let request = Apply {
            project: Some(project.into()),
            key: key.map(str::to_string),
            params: kernel::fields(params),
            ..Apply::new(name, who.clone())
        };
        let applied = self.engine.apply(request).await.unwrap();
        let run = self.engine.wait_run(applied.run.as_ref().unwrap()).await.unwrap();
        assert_eq!(run.status, RunStatus::Ok, "{name}: {:?}", run.error);
    }

    /// The shop's board, begun by the small key.
    async fn board(&self) {
        self.apply("std/board", "shop", None, &self.small, json!({})).await;
    }

    async fn card(&self, project: &str, title: &str) -> String {
        self.studio.board.add(project, title, "", None, Vec::new(), &self.owner).await.unwrap().id
    }

    async fn put(&self, id: &str, more: Value) -> Item {
        let changes = Changes { more: kernel::fields(more), ..Changes::default() };
        self.studio.board.update(id, changes, &self.owner).await.unwrap()
    }

    async fn moves(&self, id: &str, to: &str) {
        self.studio.board.move_to(id, to, None, &self.owner).await.unwrap();
    }

    /// Asks after `card` of `project` as a stage that would begin it does.
    async fn asks(&self, card: &str, project: &str) {
        let said = json!({ "card": card, "project": project });
        self.journal.emit("after.asked", Source::actor("system"), said).await.unwrap();
    }

    /// Two cards, the second waiting on the first, asked for by a stage and told no.
    async fn waiting(&self) -> (String, String) {
        let (first, second) = (self.card("shop", "Floor").await, self.card("shop", "Cart").await);
        self.put(&second, json!({ "after": [first] })).await;
        let mark = self.journal.now();
        self.asks(&second, "shop").await;
        self.event(mark, "card.waiting", |event| event.data["card"] == second.as_str()).await;
        let row = self.studio.board.get(&second).await.unwrap();
        assert!(row.more["waiting"].as_str().unwrap().contains(&first), "{:?}", row.more);
        (first, second)
    }

    /// The live instance called `key` of the shop, by its id.
    async fn id(&self, key: &str) -> String {
        let shop =
            ProcessFilter { project: Some("shop".into()), live_only: true, limit: 50, ..Default::default() };
        let all = self.engine.processes(shop).await.unwrap();
        all.iter().find(|one| one.key == key).unwrap_or_else(|| panic!("no {key}: {all:?}")).id.clone()
    }

    /// The first event on `topics` after `mark` that `wanted` takes.
    async fn event(&self, mark: Places, topics: &str, wanted: impl Fn(&Event) -> bool) -> Arc<Event> {
        self.followed(self.journal.follow_every(mark, topics.to_string()), topics, wanted).await
    }

    async fn followed(
        &self,
        mut follow: journal::FollowEvery,
        topics: &str,
        wanted: impl Fn(&Event) -> bool,
    ) -> Arc<Event> {
        let found = async {
            loop {
                let event = follow.next().await.unwrap();
                if wanted(&event) {
                    return event;
                }
            }
        };
        match tokio::time::timeout(Duration::from_secs(20), found).await {
            Ok(event) => event,
            Err(_) => {
                let runs = self.engine.runs(&self.id("cards").await, 50).await.unwrap();
                let runs = runs.iter().map(|run| format!("{} {:?} {:?}", run.flow, run.status, run.error));
                panic!(
                    "nothing came on {topics}; what the board's part ran, the latest first:\n{}",
                    runs.collect::<Vec<_>>().join("\n")
                )
            }
        }
    }

    /// Waits for a run of `instance` to fail once `done` is done, as one that may not say `topic`. That a run failed is
    /// passed on and not kept, so it is followed from before.
    async fn refused(&self, instance: &str, topic: &str, done: impl Future<Output = ()>) {
        let follow = self.journal.follow_every(self.journal.now(), "run.failed");
        done.await;
        let why = no(topic);
        let its = |event: &Event| {
            event.source.instance.as_deref() == Some(instance) && event.data.to_string().contains(&why)
        };
        self.followed(follow, &format!("run.failed that says {why}"), its).await;
    }

    /// Everything the instance `id` said of a board's own events, ever: the topic and the card of each.
    async fn said_by(&self, id: &str) -> Vec<(String, String)> {
        let topics = behaviours::cards::SAYS.join(",");
        let mut said = Vec::new();
        for journal in self.journal.every() {
            let query = journal::EventQuery { topics: topics.clone(), limit: 1000, ..Default::default() };
            said.extend(journal.read(query).await.unwrap());
        }
        said.into_iter()
            .filter(|event| event.source.instance.as_deref() == Some(id))
            .map(|event| (event.topic, event.data["card"].as_str().unwrap_or_default().to_string()))
            .collect()
    }

    /// What was said on the card `id`.
    async fn told(&self, id: &str) -> Vec<String> {
        let lines = studio::said::lines(&self.studio.collections.history(id).await.unwrap());
        kernel::parts::discussed(&lines, &[], "").into_iter().map(|line| line.words).collect()
    }

    /// Stops the engine, does `edit` to the row of the instance called `cards`, and starts another on what is there.
    async fn started_again(&mut self, edit: &'static str) {
        self.engine.halt();
        self.engine.halted().await;
        let edited = format!("UPDATE instances SET {edit} WHERE key = 'cards'");
        let edited = self.journal.db().call(move |db| db.execute(&edited, [])).await.unwrap();
        assert_eq!(edited, 1);
        self.engine = engine(&self.journal, &self.studio, &self.dir, &self.planned).await;
        self.engine.resume().await.unwrap();
    }

    async fn end(self) {
        self.engine.halt();
        self.engine.halted().await;
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn no(topic: &str) -> String {
    behaviour::topics::unsaid("cf", topic)
}

#[tokio::test]
async fn a_board_a_small_key_began_says_a_waiting_card_is_free_and_that_a_question_was_answered() {
    let rig = rig().await;
    rig.board().await;
    let (first, second) = rig.waiting().await;
    let cards = rig.id("cards").await;
    let mark = rig.journal.now();
    rig.moves(&first, "done").await;
    let clear = rig.event(mark, "after.clear", |_| true).await;
    assert_eq!((&clear.data["card"], &clear.data["project"]), (&json!(second), &json!("shop")));

    // The same where what it waits on is emptied.
    rig.moves(&first, "backlog").await;
    let mark = rig.journal.now();
    rig.asks(&second, "shop").await;
    rig.event(mark.clone(), "card.waiting", |event| event.data["card"] == second.as_str()).await;
    rig.put(&second, json!({ "after": [] })).await;
    rig.event(mark, "after.clear", |event| event.data["card"] == second.as_str()).await;

    // And an answer.
    rig.put(&second, json!({ "question": "With tax?", "asker": "worker" })).await;
    let mark = rig.journal.now();
    rig.studio.records.comment_on(&second, "Without.", false, None, &rig.owner, None).await.unwrap();
    let answered = rig.event(mark, "card.answered", |_| true).await;
    assert_eq!((&answered.data["body"], &answered.data["asker"]), (&json!("Without."), &json!("worker")));

    let topics: std::collections::BTreeSet<String> =
        rig.said_by(&cards).await.into_iter().map(|(topic, _)| topic).collect();
    assert_eq!(topics, behaviours::cards::SAYS.map(str::to_string).into(), "each of the seven was said");
    rig.end().await;
}

#[tokio::test]
async fn the_boards_part_applied_by_hand_says_nothing_and_a_setting_changed_by_hand_silences_it_until_the_board_is_applied()
 {
    let rig = rig().await;
    rig.board().await;
    rig.apply("std/cards", "shop", Some("mine"), &rig.small, json!({ "project": "shop" })).await;
    let (first, second) = rig.waiting().await;
    let (board, cards, mine) = (rig.id("std/board").await, rig.id("cards").await, rig.id("mine").await);
    let mark = rig.journal.now();
    rig.refused(&mine, "card.finished", rig.moves(&first, "done")).await;
    // The board's own says it all the same.
    rig.event(mark, "after.clear", |event| event.data["card"] == second.as_str()).await;
    assert_eq!(rig.said_by(&mine).await, []);
    rig.engine.stop(&mine).await.unwrap();

    // The key tells the board's own part that what nobody began is finished: that is the key's word, and not the board's.
    rig.moves(&first, "doing").await;
    let changed = kernel::fields(json!({ "done": "backlog" }));
    rig.engine.apply_again_by_caller(&cards, rig.small.clone(), (false, false), changed).await.unwrap();
    let before = rig.said_by(&cards).await;
    rig.refused(&cards, "card.finished", rig.moves(&first, "backlog")).await;
    assert_eq!(rig.said_by(&cards).await, before);
    let told = rig.told(&first).await;
    let said = |told: &[String]| told.iter().filter(|one| one.contains(&no("card.finished"))).count();
    assert!(told.iter().any(|one| one.contains(&format!("apply --process {board} --force"))), "{told:?}");

    // Refused again, it is not said again.
    rig.moves(&first, "doing").await;
    let once = said(&told);
    rig.refused(&cards, "card.finished", rig.moves(&first, "backlog")).await;
    assert_eq!(said(&rig.told(&first).await), once);

    // Another card comes to wait, and what it waits on is done, with nobody told.
    let third = rig.card("shop", "Till").await;
    let until = rig.card("shop", "Shelf").await;
    rig.moves(&until, "ready").await;
    rig.refused(&cards, "after.again", async {
        rig.put(&third, json!({ "after": [until], "waiting": format!("after {until}, not done yet") })).await;
    })
    .await;
    rig.moves(&until, "done").await;

    // As the card says: whoever may say it applies the board again, and the card left waiting is let go.
    let mark = rig.journal.now();
    let again =
        rig.engine.apply_again_by_caller(&board, rig.owner.clone(), (true, false), Default::default());
    let again = again.await.unwrap();
    rig.engine.wait_run(again.run.as_ref().unwrap()).await.unwrap();
    rig.event(mark, "after.clear", |event| event.data["card"] == third.as_str()).await;
    rig.end().await;
}

/// One of a test's own, by what it says of itself and what it answers.
struct Own(Meta, fn(&View) -> Value);

impl Behaviour for Own {
    fn meta(&self) -> &Meta {
        &self.0
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        let view: View = serde_json::from_value(view.clone()).map_err(|err| Failed(err.to_string()))?;
        Ok((self.1)(&view))
    }
}

/// The meta of what ships as `name`, as somebody's own at a version of theirs: it declares all that the other does.
fn copied(name: &str) -> Meta {
    let ships = behaviour::Behaviours::find(&behaviours::shipped(), name, None).unwrap();
    Meta { version: "mine".into(), ..ships.meta().clone() }
}

#[tokio::test]
async fn a_blueprint_of_ones_own_under_either_name_gives_nobody_a_voice_whatever_it_declares() {
    // In place of the board's part, and saying word for word what that says.
    let rig = rig().await;
    rig.planned.add_as(Arc::new(Own(copied("std/cards"), behaviours::cards::next)));
    rig.board().await;
    let cards = rig.id("cards").await;
    assert_eq!(rig.engine.process(&cards).await.unwrap().behaviour, "std/cards@mine");
    let first = rig.card("shop", "Floor").await;
    rig.refused(&cards, "card.finished", rig.moves(&first, "done")).await;
    assert_eq!(rig.said_by(&cards).await, []);
    rig.end().await;

    // In place of the board, starting the part that ships.
    let rig = self::rig().await;
    rig.planned.add_as(Arc::new(Own(copied("std/board"), behaviours::board::next)));
    rig.board().await;
    let cards = rig.id("cards").await;
    let version = behaviours::cards::VERSION;
    assert_eq!(rig.engine.process(&cards).await.unwrap().behaviour, format!("std/cards@{version}"));
    let first = rig.card("shop", "Floor").await;
    rig.refused(&cards, "card.finished", rig.moves(&first, "done")).await;
    assert_eq!(rig.said_by(&cards).await, []);
    rig.end().await;
}

#[tokio::test]
async fn the_boards_part_says_nothing_of_another_projects_card_and_writes_nothing_on_it() {
    let rig = rig().await;
    rig.board().await;
    rig.apply("std/board", "yard", None, &rig.owner, json!({})).await;
    let (theirs, cards) = (rig.card("yard", "Theirs").await, rig.id("cards").await);
    let mark = rig.journal.now();
    // Somebody who may say so asks after the yard's card as though it were the shop's.
    rig.refused(&cards, "after.clear", rig.asks(&theirs, "shop")).await;
    assert_eq!(rig.said_by(&cards).await, []);
    assert_eq!(rig.told(&theirs).await, Vec::<String>::new());
    // Of its own it says it.
    let ours = rig.card("shop", "Ours").await;
    rig.asks(&ours, "shop").await;
    rig.event(mark, "after.clear", |event| event.data["card"] == ours.as_str()).await;
    rig.end().await;
}

#[tokio::test]
async fn a_board_begun_by_a_program_without_the_rule_speaks_once_one_with_it_starts_and_frees_what_it_left_waiting()
 {
    let mut rig = rig().await;
    rig.board().await;
    let (first, second) = rig.waiting().await;
    // As that program ran it: the version before, which nothing let speak. The mark stands in for its want of the rule.
    rig.started_again(
        "behaviour = 'std/cards@9', source = 'behaviour:std/cards@9', text = NULL, \
         labels = json_set(labels, '$._by_hand', 'before')",
    )
    .await;
    let cards = rig.id("cards").await;
    rig.refused(&cards, "card.finished", rig.moves(&first, "done")).await;

    let mark = rig.journal.now();
    rig.started_again("labels = json_remove(labels, '$._by_hand')").await;
    // What says that the daemon started is the node's; what looks again hears it.
    rig.journal.emit("system.started", Source::actor("system"), json!({})).await.unwrap();
    rig.event(mark, "after.clear", |event| event.data["card"] == second.as_str()).await;
    assert_eq!(rig.engine.process(&cards).await.unwrap().behaviour, "std/cards@9");
    rig.end().await;
}
