//! Why a card waits, as its path's `waits` says it, read from where each
//! reason is kept: the project's stop, the cards it is behind and who may
//! read them, what its column holds it for, and the places of its column.

use std::collections::BTreeSet;
use std::sync::Arc;

use behaviour::{Behaviour, Failed, Hears, Meta, Setting, View};
use kernel::{Opens, Principal};
use runner::{Apply, Hold, How, Stands};
use serde_json::{Map, Value, json};
use studio::collections::Spec;

use crate::{Rig, ada, soon};

/// Grace, who opens the project `shop` alone.
fn grace() -> Principal {
    let opens = Opens::Only { projects: BTreeSet::from(["shop".into()]), workspaces: BTreeSet::new() };
    let scopes = ["board:read", "records:read"].map(String::from).to_vec();
    Principal { id: "grace".into(), name: "Grace".into(), scopes, opens, ..ada() }
}

fn cells(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

async fn table(rig: &Rig, project: &str, name: &str, fields: Value, model: Option<&str>) {
    let mut spec = Spec::read(&fields, &Value::Null, None).unwrap();
    spec.model = model.map(str::to_string);
    if name != "board" {
        spec.shown.beside = Some("board".into());
    }
    rig.studio.collections.ensure(project, name, spec, None, &ada()).await.unwrap();
}

/// A project with a board as the fleet's is, a rule that works the cards of
/// Ready, and one worker.
async fn project(rig: &Rig, name: &str) {
    rig.studio.projects.create(name, None, &ada()).await.unwrap();
    let id = kernel::text::slug(name);
    let text = || json!({ "type": "text" });
    let list = || json!({ "type": "list" });
    let columns = ["backlog", "ready", "doing", "review", "done"];
    let board = json!({
        "title": { "type": "text", "required": true }, "body": text(),
        "status": { "type": "choice", "of": columns, "required": true },
        "assignee": { "type": "actor" }, "labels": list(), "moved": list(), "pressed": list(),
        "taken": text(), "question": text(), "asker": text(), "waiting": text(), "again": list(),
        "after": { "type": "records", "of": "board", "reverse": "blocking", "depends": true },
        "blocking": { "type": "records", "of": "board", "reverse": "after" },
    });
    table(rig, &id, "board", board, Some("card")).await;
    let stages = json!({
        "title": text(), "does": text(), "role": text(), "pass": text(), "fail": text(), "next_after": text(),
    });
    table(rig, &id, "stages", stages, None).await;
    table(rig, &id, "agents", json!({ "title": text(), "count": { "type": "number" } }), None).await;
    let work = json!({ "title": "ready", "does": "work", "role": "worker", "pass": "review" });
    rig.studio.records.add(&id, "stages", cells(work), &ada(), None).await.unwrap();
    let worker = json!({ "title": "worker", "count": 1 });
    rig.studio.records.add(&id, "agents", cells(worker), &ada(), None).await.unwrap();
}

async fn card(rig: &Rig, project: &str, column: &str) -> String {
    rig.studio.board.add(project, "A card", "", Some(column), vec![], &ada()).await.unwrap().id
}

/// The cells of the one row of `table`, changed.
async fn row(rig: &Rig, name: &str, changed: Value) {
    let kept = rig.studio.collections.get("shop", name).await.unwrap();
    let id = rig.studio.collections.records(&kept).await.unwrap()[0].id.clone();
    rig.studio.records.update(&id, cells(changed), &ada(), None).await.unwrap();
}

/// The cells of the card `id`, changed.
async fn write(rig: &Rig, id: &str, changed: Value) {
    let changes = studio::board::Changes::of(cells(changed));
    rig.studio.board.update(id, changes, &ada()).await.unwrap();
}

async fn waits(rig: &Rig, id: &str, by: &Principal) -> Value {
    let path = rig.agents.path(id, &Map::new(), &rig.engine, by).await.unwrap();
    path["waits"].clone()
}

#[tokio::test]
async fn a_stopped_project_says_so_on_its_cards_until_it_goes_on_with_nothing_written_on_them() {
    if crate::one_journal() {
        return;
    }
    let rig = Rig::new().await;
    project(&rig, "Shop").await;
    let id = card(&rig, "shop", "ready").await;
    row(&rig, "agents", json!({ "count": 0 })).await;
    let nobody = json!({ "for": "role", "role": "worker", "person": false });
    assert_eq!(waits(&rig, &id, &ada()).await, nobody);

    let written = rig.studio.board.get(&id).await.unwrap().updated;
    let hold = Hold {
        stands: Stands::Holding,
        how: How::Terminate,
        since: 42,
        by: "user:bo".into(),
        by_name: "Bo".into(),
        through: None,
        until: Some(99),
        keeps_services: false,
    };
    rig.engine.hold("shop", hold).await.unwrap();
    assert_eq!(
        waits(&rig, &id, &ada()).await,
        json!({ "for": "stopped", "by": "user:bo", "by_name": "Bo", "since": 42, "until": 99 }),
        "whoever is in the role"
    );
    rig.engine.start_again("shop", ("user:bo", "Bo")).await.unwrap();
    soon("the work to go on", rig.engine.until_held("shop", |stands| stands.is_none())).await;
    assert_eq!(waits(&rig, &id, &ada()).await, nobody);
    assert_eq!(rig.studio.board.get(&id).await.unwrap().updated, written, "nothing was written on the card");
}

#[tokio::test]
async fn the_cards_one_is_behind_are_named_to_whoever_may_read_them_and_counted_to_whoever_may_not() {
    let rig = Rig::new().await;
    project(&rig, "Shop").await;
    project(&rig, "Till").await;
    let (ours, done) = (card(&rig, "shop", "backlog").await, card(&rig, "shop", "done").await);
    let theirs = card(&rig, "till", "ready").await;
    let id = card(&rig, "shop", "ready").await;
    write(&rig, &id, json!({ "after": [ours, theirs, done] })).await;
    let until_done = |id: &str| json!({ "card": id, "until": "done" });
    assert_eq!(
        waits(&rig, &id, &ada()).await,
        json!({ "for": "cards", "cards": [until_done(&ours), until_done(&theirs)], "unread": 0 })
    );
    let path = rig.agents.path(&id, &Map::new(), &rig.engine, &grace()).await.unwrap();
    assert_eq!(path["waits"], json!({ "for": "cards", "cards": [until_done(&ours)], "unread": 1 }));
    assert!(!path["expected"].to_string().contains(&theirs), "nor in the sentence: {}", path["expected"]);

    // Those worked from here before it, where the next is taken only once they are merged.
    write(&rig, &id, json!({ "after": [] })).await;
    let before = card(&rig, "shop", "review").await;
    write(&rig, &before, json!({ "taken": "ready" })).await;
    assert_eq!(waits(&rig, &id, &ada()).await["for"], "turn");
    row(&rig, "stages", json!({ "next_after": "merged" })).await;
    let merged = json!([{ "card": before, "until": "merged" }]);
    assert_eq!(waits(&rig, &id, &ada()).await, json!({ "for": "cards", "cards": merged, "unread": 0 }));
}

#[tokio::test]
async fn a_question_and_what_is_to_be_pressed_wait_for_a_person_who_is_told_which() {
    let rig = Rig::new().await;
    project(&rig, "Shop").await;
    let text = || json!({ "type": "text" });
    let title = json!({ "type": "text", "required": true });
    let flag = || json!({ "type": "flag" });
    let actions = json!({
        "title": title, "name": text(), "column": text(), "who": { "type": "choice", "of": ["anyone", "person"] },
        "scope": text(), "holds": flag(), "again": flag(), "says": text(),
    });
    table(&rig, "shop", "actions", actions, Some("action")).await;
    let signed = json!({ "title": "Signed off", "column": "ready", "holds": true });
    rig.studio.records.add("shop", "actions", cells(signed), &ada(), None).await.unwrap();
    let id = card(&rig, "shop", "ready").await;
    let press = json!([{ "action": "signed-off", "title": "Signed off" }]);
    assert_eq!(waits(&rig, &id, &ada()).await, json!({ "for": "person", "to": "press", "press": press }));

    write(&rig, &id, json!({ "question": "Which door?", "asker": "shop-worker-1" })).await;
    assert_eq!(
        waits(&rig, &id, &ada()).await,
        json!({ "for": "person", "to": "answer", "asked_by": "shop-worker-1" })
    );
    write(&rig, &id, json!({ "question": "", "asker": "", "assignee": "user:grace" })).await;
    let own = waits(&rig, &id, &ada()).await;
    assert_eq!(
        (&own["to"], &own["who"], &own["who_name"]),
        (&json!("own"), &json!("user:grace"), &json!("grace"))
    );
}

/// What the factory's watcher is told of the card `id`: the one word, held to being what the card's path says.
async fn word(rig: &Rig, id: &str) -> Option<&'static str> {
    let card = rig.studio.board.get(id).await.unwrap();
    let asked = rig.agents.waits(&card, &mut agents::Boards::default(), &rig.engine).await.unwrap();
    let said = asked.as_ref().map_or(Value::Null, |waits| waits.value());
    assert_eq!(said, waits(rig, id, &ada()).await, "one judgement of it, whoever asks");
    asked.and_then(|waits| waits.held())
}

#[tokio::test]
async fn what_keeps_a_card_from_its_agent_is_one_word_and_nothing_where_the_agent_has_it_to_do() {
    let rig = Rig::new().await;
    project(&rig, "Shop").await;
    let name = "shop-worker-1";
    let spec = agents::SlotSpec { name: name.into(), project: Some("shop".into()), ..Default::default() };
    rig.agents.ensure(spec, &ada()).await.unwrap();
    let assignee = format!("agent:{name}");
    // In hand, taken from Ready: its agent's to do, until its round leaves it for a person or it asks one.
    let id = card(&rig, "shop", "doing").await;
    write(&rig, &id, json!({ "taken": "ready", "assignee": assignee })).await;
    assert_eq!(word(&rig, &id).await, None);
    write(&rig, &id, json!({ "again": ["left", "The frame is done."] })).await;
    assert_eq!(word(&rig, &id).await, Some("move"));
    write(&rig, &id, json!({ "again": ["answer", "Go on."] })).await;
    assert_eq!(word(&rig, &id).await, None);
    write(&rig, &id, json!({ "question": "Which door?", "asker": name })).await;
    assert_eq!(word(&rig, &id).await, Some("answer"));
    // Waiting to be begun: a worker's to take while a place is free, and not while it is behind another.
    let (before, next) = (card(&rig, "shop", "backlog").await, card(&rig, "shop", "ready").await);
    assert_eq!(word(&rig, &next).await, None);
    write(&rig, &next, json!({ "after": [before] })).await;
    assert_eq!(word(&rig, &next).await, Some("cards"));
    // No rule reviews here, so a card in Review is a person's to move.
    let review = card(&rig, "shop", "review").await;
    assert_eq!(word(&rig, &review).await, Some("move"));
}

/// Asked beside [`word`], since the two answers differ here, and in the name alone.
#[tokio::test]
async fn a_card_given_to_a_person_says_their_name_on_its_path_and_none_is_looked_up_for_the_watcher() {
    let rig = Rig::new().await;
    project(&rig, "Shop").await;
    for (column, more) in [("ready", json!({})), ("doing", json!({ "taken": "ready" }))] {
        let id = card(&rig, "shop", column).await;
        write(&rig, &id, json!({ "assignee": "user:grace" })).await;
        write(&rig, &id, more).await;
        let own =
            |name: Value| json!({ "for": "person", "to": "own", "who": "user:grace", "who_name": name });
        assert_eq!(waits(&rig, &id, &ada()).await, own(json!("grace")), "{column}: its path");
        let card = rig.studio.board.get(&id).await.unwrap();
        let asked = rig.agents.waits(&card, &mut agents::Boards::default(), &rig.engine).await.unwrap();
        let asked = asked.unwrap();
        assert_eq!(asked.held(), Some("own"), "{column}");
        assert_eq!(asked.value(), own(Value::Null), "{column}: the watcher's");
    }
}

/// What keeps a pool's rows as `std/pool` does, and gives no places itself:
/// `std/pool` is of a crate above this one.
struct Pool(Meta);

impl Behaviour for Pool {
    fn meta(&self) -> &Meta {
        &self.0
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        let view: View = serde_json::from_value(view.clone()).map_err(|err| Failed(err.to_string()))?;
        Ok(match view.done("kept") {
            None => json!({ "do": [{ "key": "kept", "do": "set", "with": view.about["keeps"] }] }),
            Some(_) => json!({ "end": "on", "said": {} }),
        })
    }
}

#[tokio::test]
async fn a_card_that_waits_its_turn_says_the_limit_and_which_cards_have_the_places() {
    let rig = Rig::new().await;
    project(&rig, "Shop").await;
    let takes = ["name", "limit", "keeps"].map(|name| Setting {
        name: name.into(),
        kind: "any".into(),
        default: Some(Value::Null),
        sentence: String::new(),
        label: String::new(),
        choices: Vec::new(),
        optional: false,
        offers: None,
        offers_in: Vec::new(),
        words: Default::default(),
    });
    let hears = Hears { name: Some("asked".into()), on: "pool.asked".into(), ..Default::default() };
    rig.planned.add_as(Arc::new(Pool(Meta {
        name: "std/pool".into(),
        version: "11".into(),
        takes: takes.to_vec(),
        hears: vec![hears],
        ends: vec!["on".into()],
        ..Meta::default()
    })));
    let (first, second) = (card(&rig, "shop", "doing").await, card(&rig, "shop", "doing").await);
    write(&rig, &first, json!({ "taken": "ready", "assignee": "agent:shop-worker-1" })).await;
    write(&rig, &second, json!({ "taken": "ready", "assignee": "agent:shop-worker-2" })).await;
    let id = card(&rig, "shop", "ready").await;
    // One asked for its place by its name, and one as an instance that says what it is about.
    let pool = async |keeps: Value| {
        let params = json!({ "name": "shop/ready", "limit": 2, "keeps": keeps });
        let request = Apply {
            params: kernel::fields(params),
            project: Some("shop".into()),
            key: Some("turns".into()),
            ..Apply::new("std/pool@11", ada())
        };
        let applied = rig.engine.apply(request).await.unwrap();
        soon("the pool to stand", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    };
    let held = json!([format!("key:{first}"), "an-instance"]);
    let keeps = |more: Value| {
        let mut keeps = json!({
            "held": held, "waiting": [format!("key:{id}")], "abouts": { "an-instance": second }, "paused": "",
        });
        keeps.as_object_mut().unwrap().extend(cells(more));
        keeps
    };
    pool(keeps(json!({}))).await;
    let behind = json!([
        { "card": first, "agent": "shop-worker-1" }, { "card": second, "agent": "shop-worker-2" },
    ]);
    assert_eq!(
        waits(&rig, &id, &ada()).await,
        json!({ "for": "turn", "role": "worker", "limit": 2, "behind": behind })
    );
    assert_eq!(word(&rig, &id).await, Some("turn"), "both places are taken");

    pool(keeps(json!({ "paused": "the till is counted" }))).await;
    assert_eq!(waits(&rig, &id, &ada()).await, json!({ "for": "no_places", "why": "the till is counted" }));

    // Answered, a card in hand asks for a place again.
    pool(keeps(
        json!({ "held": [format!("key:{first}")], "waiting": [format!("key:{second}")], "abouts": {} }),
    ))
    .await;
    let behind = json!([{ "card": first, "agent": "shop-worker-1" }]);
    let nobodys = json!({ "for": "worker", "role": "worker" });
    assert_eq!(waits(&rig, &second, &ada()).await, nobodys, "its agent is gone, so nobody has it");
    rig.agents
        .ensure(agents::SlotSpec { name: "shop-worker-2".into(), ..Default::default() }, &ada())
        .await
        .unwrap();
    assert_eq!(
        waits(&rig, &second, &ada()).await,
        json!({ "for": "turn", "role": "worker", "limit": 2, "behind": behind })
    );
}
