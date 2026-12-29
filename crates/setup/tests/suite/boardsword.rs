//! The board that ships, applied by a small key holding what a brief lends it (`project.brief`), says its own events and
//! nobody comes by a voice that way (decision 0060, card 1806): with the real board, its real part and the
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

use crate::plan::{Planned, plan, step};

struct Rig {
    engine: Engine,
    journal: Journal,
    studio: Studio,
    planned: Arc<Planned>,
    clock: ManualClock,
    dir: PathBuf,
    owner: Principal,
    /// The small key as it is, with what an app's holds.
    key: Principal,
    /// What a brief's step is done as: a small key that may say nothing, with what it is lent.
    small: Principal,
}

/// What a key that begins projects holds, beside what its brief lends it: nothing that says an event. Without
/// `blueprints:read` its board would not hear what a stage asks (`after.asked`), whatever it may say.
const SCOPES: [&str; 6] =
    ["projects", "board", "records", "blueprints:read", "run:std/board", "run:std/cards"];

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

/// The journal in `dir` and a studio over it, opened as a daemon's start opens them.
async fn started(clock: &ManualClock, dir: &std::path::Path) -> (Journal, Studio) {
    let db = Db::open_unwaited(&dir.join("journal.db")).unwrap();
    let journal = Journal::open(db, Arc::new(clock.clone()), "test-device").await.unwrap();
    let studio =
        Studio::open(journal.clone(), Db::memory().unwrap(), dir.join("projects"), dir.join("files"))
            .await
            .unwrap();
    let opener = studio.identity.opener();
    journal.opened_with(journal::Opened {
        actor: Arc::new(move |actor| opener.opens_of_actor(actor)),
        process: Arc::new(|_| None),
    });
    (journal, studio)
}

async fn rig() -> Rig {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    std::fs::create_dir_all(&dir).unwrap();
    let clock = ManualClock::new();
    let (journal, studio) = started(&clock, &dir).await;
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
    Rig { engine, journal, studio, planned, clock, dir, owner, key, small }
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

    /// Two cards, the second in Ready and waiting on the first, asked for by a stage and told no.
    ///
    /// Two looks at the second begin: as what it waits on is written (`after.again`) and as the stage asks
    /// (`after.asked`). Both are over as this ends, whichever came first: one still owed would be taken up by whatever
    /// runs next, and a play that is to have one owed makes it so ([`Left`]).
    async fn waiting(&self) -> (String, String) {
        self.waiting_with(&self.id("cards").await).await
    }

    /// The same, `cards` being the board's part.
    async fn waiting_with(&self, cards: &str) -> (String, String) {
        let (first, second) = (self.card("shop", "Floor").await, self.card("shop", "Cart").await);
        self.moves(&second, "ready").await;
        let mark = self.journal.now();
        self.put(&second, json!({ "after": [first] })).await;
        self.event(mark, "after.again", |event| event.data["card"] == second.as_str()).await;
        self.asks(&second, "shop").await;
        self.all_looked_at(cards).await;
        assert!(self.waits_for(&second).await.contains(&first));
        (first, second)
    }

    /// What the card `id` says it waits for.
    async fn waits_for(&self, id: &str) -> String {
        let row = self.studio.board.get(id).await.unwrap();
        row.more.get("waiting").and_then(Value::as_str).unwrap_or_default().to_string()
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
        self.next_of(&mut follow, topics, wanted).await
    }

    async fn next_of(
        &self,
        follow: &mut journal::FollowEvery,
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
        self.fails(instance, no(topic), done).await;
    }

    /// The same, as one that leaves `topic` to the part of the project's own board.
    async fn left_to_the_first(&self, instance: &str, topic: &str, done: impl Future<Output = ()>) {
        self.fails(instance, behaviour::topics::beside("std/cards", topic), done).await;
    }

    async fn fails(&self, instance: &str, why: String, done: impl Future<Output = ()>) {
        let follow = self.journal.follow_every(self.journal.now(), "run.failed");
        done.await;
        let its = |event: &Event| {
            event.source.instance.as_deref() == Some(instance) && event.data.to_string().contains(&why)
        };
        self.followed(follow, &format!("run.failed that says {why}"), its).await;
    }

    /// Everything ever said of a board's own events, whoever said it.
    async fn said(&self) -> Vec<Event> {
        let topics = behaviours::cards::SAYS.join(",");
        let mut said = Vec::new();
        for journal in self.journal.every() {
            let query = journal::EventQuery { topics: topics.clone(), limit: 1000, ..Default::default() };
            said.extend(journal.read(query).await.unwrap());
        }
        said
    }

    /// The same that the instance `id` said: the topic and the card of each.
    async fn said_by(&self, id: &str) -> Vec<(String, String)> {
        let said = self.said().await.into_iter().filter(|event| event.source.instance.as_deref() == Some(id));
        said.map(|event| (event.topic, event.data["card"].as_str().unwrap_or_default().to_string())).collect()
    }

    /// How often `topic` was said of `card`, whoever said it.
    async fn count(&self, topic: &str, card: &str) -> usize {
        let said = self.said().await;
        said.iter().filter(|event| event.topic == topic && event.data["card"] == card).count()
    }

    /// Waits until the board's part `cards` has looked at every card it was asked to, whatever each look came to.
    async fn all_looked_at(&self, cards: &str) {
        let mut over = self.journal.follow_every(self.journal.now(), "run.finished,run.failed");
        loop {
            let query = journal::EventQuery {
                topics: "after.asked,after.again".into(),
                limit: 1000,
                ..Default::default()
            };
            let asked = self.journal.read(query).await.unwrap();
            let runs = self.engine.runs(cards, 500).await.unwrap();
            let looked = |seq: u64| runs.iter().any(|run| run.event["seq"] == seq && run.finished.is_some());
            if asked.iter().filter(|event| event.data["project"] == "shop").all(|event| looked(event.seq)) {
                return;
            }
            self.next_of(&mut over, "run.finished of a look owed", |_| true).await;
        }
    }

    /// What was said on the card `id`.
    async fn told(&self, id: &str) -> Vec<String> {
        let lines = studio::said::lines(&self.studio.collections.history(id).await.unwrap());
        kernel::parts::discussed(&lines, &[], "").into_iter().map(|line| line.words).collect()
    }

    /// Started again as the program before this one ran it: its version of the board's part, which nothing let speak.
    /// The mark of one told by hand stands in for its want of the rule.
    async fn silent(&mut self) {
        self.started_again(
            "behaviour = 'std/cards@9', source = 'behaviour:std/cards@9', text = NULL, \
             labels = json_set(labels, '$._by_hand', 'before')",
        )
        .await;
    }

    /// The upgrade: the same rows, and a program that has the rule.
    async fn upgraded(&mut self) {
        self.started_again("labels = json_remove(labels, '$._by_hand')").await;
    }

    /// Stops as a daemon does, does `edit` to the row of the instance called `cards`, and starts again on what is
    /// there: its journal opened anew, and its boards looked at by nobody yet. Waits until the board's part has looked
    /// again as the daemon started, however that went.
    async fn started_again(&mut self, edit: &'static str) {
        let cards = self.id("cards").await;
        self.engine.halt();
        self.engine.halted().await;
        let edited = format!("UPDATE instances SET {edit} WHERE key = 'cards'");
        let edited = self.journal.db().call(move |db| db.execute(&edited, [])).await.unwrap();
        assert_eq!(edited, 1);
        for db in self.journal.dbs() {
            db.close();
            db.closed().await;
        }
        self.clock.advance(Duration::from_secs(1));
        (self.journal, self.studio) = started(&self.clock, &self.dir).await;
        self.engine = engine(&self.journal, &self.studio, &self.dir, &self.planned).await;
        let over = self.journal.follow_every(self.journal.now(), "run.finished,run.failed");
        self.engine.resume().await.unwrap();
        // What says that the daemon started is the node's; what looks again hears it.
        self.journal.emit("system.started", Source::actor("system"), json!({})).await.unwrap();
        let its = |event: &Event| {
            event.source.instance.as_deref() == Some(cards.as_str()) && event.data["flow"] == "on.started"
        };
        self.followed(over, "run.finished of the look at a start", its).await;
        self.all_looked_at(&cards).await;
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
    // And they are all that anything that ships declares: whatever comes to declare another is played here too, since
    // whose the record is that an event names is asked only of the fields that are known to name one.
    let declared: std::collections::BTreeSet<String> =
        behaviours::shipped().all().flat_map(|one| one.meta().says.clone()).collect();
    assert_eq!(topics, declared);
    for event in rig.said().await {
        for (field, value) in event.data.as_object().unwrap() {
            let named = value.as_array().cloned().unwrap_or_else(|| vec![value.clone()]);
            for id in named.iter().filter_map(Value::as_str) {
                let known = studio::whosenamed::NAMES.contains(&field.as_str());
                let record = rig.studio.collections.record(id).await.is_ok();
                assert!(
                    known || !record,
                    "`{field}` of `{}` names the record {id}: add it to `NAMES`",
                    event.topic
                );
            }
        }
    }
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
    rig.left_to_the_first(&mine, "card.finished", rig.moves(&first, "done")).await;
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

    // As the card says, whoever applied the board applies it again. A key that was lent what a brief takes no longer
    // holds that, so it is refused with nothing changed, and there it is the owner's to do, as the card says too.
    let again = |who: &Principal| {
        let (engine, board, who) = (rig.engine.clone(), board.clone(), who.clone());
        async move { engine.apply_again_by_caller(&board, who, (true, false), Default::default()).await }
    };
    let refused = again(&rig.key).await.unwrap_err().message;
    assert!(refused.contains("`blueprints`") && refused.contains("nothing was changed"), "{refused}");
    let mark = rig.journal.now();
    let again = again(&rig.small).await.unwrap();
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

/// What becomes of the second card while the board is silent, before the upgrade.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Left {
    /// What it waits on is done, and it was looked at before that alone: it says it waits.
    Waiting,
    /// It is looked at after that too, as where it is moved out of Ready and back: the program before took what it
    /// waits for off it, and was refused the word that it is free.
    Lifted,
    /// What it waits on is emptied: it says it waits, and names nobody.
    Emptied,
    /// Both: it says nothing and names nobody, as any card of Ready.
    EmptiedAndLifted,
}

/// A board begun by a program without the rule, which left the second card as `left` says, and then the upgrade: how
/// often the second card was said to be free since, once whatever looks again as the daemon starts has.
async fn freed_by_the_upgrade(left: Left) -> usize {
    let mut rig = rig().await;
    rig.board().await;
    let (first, second) = rig.waiting().await;
    // Waits on the first too, and nobody began it: in Backlog, saying nothing.
    let third = rig.card("shop", "Shelf").await;
    rig.put(&third, json!({ "after": [first] })).await;
    let cards = rig.id("cards").await;
    rig.all_looked_at(&cards).await;
    rig.silent().await;
    match left {
        Left::Waiting | Left::Lifted => {
            rig.refused(&cards, "card.finished", rig.moves(&first, "done")).await;
        }
        Left::Emptied | Left::EmptiedAndLifted => {
            let emptied = async {
                rig.put(&second, json!({ "after": [] })).await;
            };
            rig.refused(&cards, "after.again", emptied).await;
        }
    }
    let lifted = matches!(left, Left::Lifted | Left::EmptiedAndLifted);
    if lifted {
        rig.refused(&cards, "card.freed", rig.asks(&second, "shop")).await;
    }
    assert_eq!(rig.waits_for(&second).await.is_empty(), lifted, "{left:?}");
    assert_eq!(rig.count("after.clear", &second).await, 0, "{left:?}");

    rig.upgraded().await;
    assert_eq!(rig.engine.process(&cards).await.unwrap().behaviour, "std/cards@9");
    // One nobody began is left where it is, and as it is.
    assert_eq!(rig.count("after.clear", &third).await, 0, "{left:?}");
    let freed = rig.count("after.clear", &second).await;
    assert_eq!(rig.studio.board.get(&second).await.unwrap().status, "ready");
    rig.end().await;
    freed
}

#[tokio::test]
async fn a_board_begun_by_a_program_without_the_rule_speaks_once_one_with_it_starts_and_frees_what_it_left_waiting()
 {
    let mut freed = Vec::new();
    for left in [Left::Waiting, Left::Lifted, Left::Emptied] {
        freed.push((left, freed_by_the_upgrade(left).await));
    }
    assert_eq!(freed, [(Left::Waiting, 1), (Left::Lifted, 1), (Left::Emptied, 1)]);
}

#[tokio::test]
async fn a_card_the_program_before_left_saying_and_naming_nothing_is_a_card_of_ready_like_any_other() {
    // Nothing on its row tells it from one that waits on nobody: the release notes say to move it out and back.
    assert_eq!(freed_by_the_upgrade(Left::EmptiedAndLifted).await, 0);
}

/// How many times each of the board's events was said of each card, where that is more than once.
fn twice(said: &[Event]) -> Vec<(String, String)> {
    let mut counted = std::collections::BTreeMap::new();
    for event in said {
        let card = event.data["card"].as_str().unwrap_or_default().to_string();
        *counted.entry((event.topic.clone(), card)).or_insert(0) += 1;
    }
    counted.into_iter().filter(|(_, times)| *times > 1).map(|(said, _)| said).collect()
}

#[tokio::test]
async fn a_second_board_of_the_project_is_silent_and_writes_nothing_on_a_card_so_each_event_is_said_once() {
    for beside in SECOND {
        a_second_board(beside).await;
    }
}

/// The ways a second board comes to stand beside the project's own.
const SECOND: [&str; 2] = ["under another key", "as a part of a blueprint of one's own"];

async fn a_second_board(beside: &str) {
    let rig = rig().await;
    rig.board().await;
    let own = rig.id("cards").await;
    match beside {
        "under another key" => {
            rig.apply("std/board", "shop", Some("mine"), &rig.small, json!({})).await;
        }
        _ => {
            let starts = json!({ "blueprint": "std/board", "as": "std/board" });
            let above = plan("above", &[], vec![step("board", "call", starts)], json!({}));
            rig.planned.add(above);
            rig.apply("test/above", "shop", None, &rig.small, json!({})).await;
        }
    }
    let shop =
        ProcessFilter { project: Some("shop".into()), live_only: true, limit: 50, ..Default::default() };
    let all = rig.engine.processes(shop).await.unwrap();
    let parts: Vec<&str> = all.iter().filter(|one| one.key == "cards").map(|one| one.id.as_str()).collect();
    assert_eq!(parts.len(), 2, "{beside}: {all:?}");
    let second = *parts.iter().find(|id| **id != own).unwrap();

    // One card waits on another, that one is done, and a question on it is answered.
    let (floor, cart) = rig.waiting_with(&own).await;
    rig.all_looked_at(second).await;
    let mark = rig.journal.now();
    rig.left_to_the_first(second, "card.finished", rig.moves(&floor, "done")).await;
    rig.event(mark, "after.clear", |event| event.data["card"] == cart.as_str()).await;
    rig.put(&cart, json!({ "question": "With tax?", "asker": "worker" })).await;
    // The second hears it as well, and leaves it to the first or finds it answered.
    let mark = rig.journal.now();
    let heard = rig.journal.follow_every(mark.clone(), "run.finished,run.failed");
    rig.studio.records.comment_on(&cart, "Without.", false, None, &rig.owner, None).await.unwrap();
    let its =
        |event: &Event| event.source.instance.as_deref() == Some(second) && event.data["flow"] == "on.said";
    rig.followed(heard, "run.finished of what the second hears", its).await;
    rig.event(mark, "card.answered", |event| event.data["body"] == "Without.").await;
    rig.all_looked_at(&own).await;
    rig.all_looked_at(second).await;

    assert_eq!(rig.said_by(second).await, [], "{beside}");
    // Looked at again is no more than that: a card asked about is asked about as often as something asks.
    let said = twice(&rig.said().await);
    let said: Vec<_> = said.into_iter().filter(|(topic, _)| topic != "after.again").collect();
    assert_eq!(said, [], "{beside}");
    for card in [&floor, &cart] {
        let told = rig.told(card).await;
        assert!(!told.iter().any(|one| one.contains("could not say")), "{beside}: {told:?}");
    }
    rig.end().await;
}

#[tokio::test]
async fn a_board_applied_under_another_key_alone_is_silent_until_one_is_applied_by_its_name() {
    let rig = rig().await;
    rig.apply("std/board", "shop", Some("mine"), &rig.small, json!({})).await;
    let only = rig.id("cards").await;
    let first = rig.card("shop", "Floor").await;
    rig.left_to_the_first(&only, "card.finished", rig.moves(&first, "done")).await;
    assert_eq!(rig.said_by(&only).await, []);
    // The way out: applied by its name with no key, that one is the project's own. The other is stopped, and the
    // project's cards stay as they are.
    rig.board().await;
    rig.engine.stop(&rig.id("mine").await).await.unwrap();
    rig.moves(&first, "backlog").await;
    let mark = rig.journal.now();
    rig.moves(&first, "done").await;
    let said = rig.event(mark, "card.finished", |event| event.data["card"] == first.as_str()).await;
    assert_ne!(said.source.instance.as_deref(), Some(only.as_str()));
    rig.end().await;
}

#[tokio::test]
async fn a_card_of_another_project_that_waits_on_one_of_this_board_stops_none_of_this_boards_being_looked_at()
{
    let rig = rig().await;
    rig.board().await;
    rig.apply("std/board", "yard", None, &rig.owner, json!({})).await;
    let (floor, cart) = rig.waiting().await;
    let till = rig.card("shop", "Till").await;
    let theirs = rig.card("yard", "Theirs").await;
    for (id, project) in [(&theirs, "yard"), (&till, "shop")] {
        let mark = rig.journal.now();
        rig.put(id, json!({ "after": [floor] })).await;
        rig.asks(id, project).await;
        rig.event(mark, "card.waiting", |event| event.data["card"] == id.as_str()).await;
    }
    let mark = rig.journal.now();
    rig.moves(&floor, "done").await;
    for (id, project) in [(&cart, "shop"), (&till, "shop"), (&theirs, "yard")] {
        let clear = rig.event(mark.clone(), "after.clear", |event| event.data["card"] == id.as_str()).await;
        assert_eq!(clear.data["project"], project);
    }
    let cards = rig.id("cards").await;
    let runs = rig.engine.runs(&cards, 100).await.unwrap();
    assert!(runs.iter().all(|run| run.error.is_none()), "{runs:?}");
    rig.end().await;
}
