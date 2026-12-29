//! A seat of a review or a council given to an external agent (card 1336), and a seat kept off the program that
//! did the work (card 1337): `agent.task` told `external` and `program_apart`. Nothing is started for an external
//! agent: its seat waits in its queue, told in its box, until it answers through the command line, its time runs
//! out, or it is called off.

use std::sync::Arc;
use std::time::Duration;

use agents::{Invite, SlotSpec};
use kernel::{ErrorKind, Principal};
use runner::{RunInfo, RunStatus};
use serde_json::{Value, json};

use crate::plan::{Plan, plan, step};
use crate::{FakeAdapter, Rig, ada, soon};

/// A council of `seats` of the role `reviewer`, of whom all have to approve, that an external agent may sit in.
fn seated(name: &str, seats: i64, more: Value) -> Arc<Plan> {
    let mut with = json!({
        "role": "reviewer", "seats": seats, "needed": seats, "thread": "review:shop-1", "asking": "shop-1",
        "prompt": "Look at it.", "external": true, "about": { "card": "shop-1" },
    });
    for (key, value) in more.as_object().cloned().unwrap_or_default() {
        with[key] = value;
    }
    plan(name, &[], vec![step("looked", "agent.task", with)], json!({}))
}

fn looked(run: &RunInfo) -> Value {
    run.steps.iter().find(|step| step.step == "looked").expect("the step that looked").output.clone()
}

/// An agent the factory starts, of the role `reviewer`, on `adapter`.
async fn reviewer(rig: &Rig, name: &str, adapter: &str) {
    let spec = SlotSpec {
        name: name.into(),
        adapter: Some(adapter.into()),
        role: Some("reviewer".into()),
        project: Some("shop".into()),
        ..SlotSpec::default()
    };
    rig.agents.ensure(spec, &ada()).await.unwrap();
}

/// `walls`, an external agent of the project in the role `reviewer`, joined: who it asks as.
async fn walls(rig: &Rig) -> Principal {
    let asked = Invite {
        name: "walls".into(),
        project: Some("shop".into()),
        role: Some("reviewer".into()),
        ..Invite::default()
    };
    let invitation = rig.agents.invite(asked, &ada()).await.unwrap().invitation;
    let token = rig.agents.join(&invitation).await.unwrap().token;
    rig.studio.identity.authenticate(&token).await.unwrap()
}

/// The seat waiting for `walls`, once it is queued.
async fn its_seat(rig: &Rig, walls: &Principal) -> String {
    rig.event("agent.turn.queued", |event| event.data["slot"] == "walls").await;
    let waiting = rig.agents.asked_of(walls).await.unwrap();
    assert_eq!(waiting.len(), 1, "{waiting:?}");
    waiting[0].id.clone()
}

#[tokio::test]
async fn an_external_agent_of_the_role_sits_in_a_council_and_its_answer_counts_as_a_programs_would() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    reviewer(&rig, "reviewer-1", "fake").await;
    let walls = walls(&rig).await;
    rig.fake.will_say("It does what the card asks.\nDECISION: approve");
    let applied = rig.apply(seated("council", 2, json!({})), json!({})).await;
    let seat = its_seat(&rig, &walls).await;

    // It is told in its box, once, a line about its seat that opens the card.
    let told = rig.event("inbox.told", |event| event.data["owner"] == "agent:walls").await;
    assert_eq!(told.data["kind"], "told", "{}", told.data);
    // Its seat is a turn waiting in its queue, which nothing takes up: only the agent beside it was started.
    rig.fake.saw(1).await;
    assert_eq!(rig.agents.turn(&seat).await.unwrap().status, "queued");
    assert_eq!(
        rig.fake.seen.lock().unwrap().iter().map(|seen| seen.slot.clone()).collect::<Vec<_>>(),
        ["reviewer-1"]
    );

    // A choice the seat does not offer, or none, is refused, and changes nothing.
    let wrong = rig.agents.answer_seat(&walls, &seat, "Fine.", Some("maybe")).await.unwrap_err();
    assert!(wrong.message.contains("`approve` or `send_back`"), "{}", wrong.message);
    let none = rig.agents.answer_seat(&walls, &seat, "Fine.", None).await.unwrap_err();
    assert_eq!(none.kind, ErrorKind::Invalid, "{}", none.message);
    // Nobody but the agent itself answers it.
    let other = rig.agents.answer_seat(&ada(), &seat, "Fine.", Some("approve")).await.unwrap_err();
    assert!(other.message.contains("only an external agent"), "{}", other.message);

    let ended = rig.agents.answer_seat(&walls, &seat, "The total is right.", Some("approve")).await.unwrap();
    assert_eq!((ended.status.as_str(), ended.decision.as_deref()), ("done", Some("approve")));
    assert_eq!(ended.reply, "The total is right.", "the line it chose on is the turn's choice");
    let run = soon("the council", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    let out = looked(&run);
    assert_eq!((&out["came"], &out["approved"]), (&json!("passed"), &json!(2)), "{out}");
    let by: Vec<&str> =
        out["votes"].as_array().unwrap().iter().filter_map(|vote| vote["by"].as_str()).collect();
    assert!(by.contains(&"walls"), "{by:?}");
    // No program was started for it, and it is said to have begun as any turn is, with the card it looked at.
    for topic in ["agent.turn.queued", "agent.turn.started", "agent.turn.finished"] {
        let said = rig.event(topic, |event| event.data["turn"] == seat.as_str()).await;
        assert_eq!(said.data["card"], "shop-1", "{topic}: {}", said.data);
    }
    // Answered once, it is not answered again.
    let again = rig.agents.answer_seat(&walls, &seat, "Again.", Some("approve")).await.unwrap_err();
    assert_eq!(again.kind, ErrorKind::Conflict, "{}", again.message);
    assert!(rig.agents.asked_of(&walls).await.unwrap().is_empty());
}

#[tokio::test]
async fn an_external_agent_asked_in_a_channel_by_its_name_is_told_of_it_with_the_channels_id() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    let walls = walls(&rig).await;
    let shop = rig.studio.channels.get(&crate::own(), "shop").await.unwrap().id;
    let asks = json!({ "slot": "walls", "channel": "shop", "prompt": "Look at it.", "external": true });
    rig.apply(plan("asks", &[], vec![step("looked", "agent.task", asks)], json!({})), json!({})).await;
    let seat = its_seat(&rig, &walls).await;
    let told = rig.event("inbox.told", |event| event.data["owner"] == "agent:walls").await;
    assert_eq!(told.data["place"], shop, "{}", told.data);
    assert_eq!(rig.agents.turn(&seat).await.unwrap().channel, Some(shop));
}

#[tokio::test]
async fn an_external_agent_that_never_answers_has_its_seat_called_off_once_its_time_runs_out() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    let walls = walls(&rig).await;
    let applied = rig.apply(seated("council", 1, json!({ "waits": "2h" })), json!({})).await;
    let seat = its_seat(&rig, &walls).await;
    // Not yet: the time it was given has not run out.
    rig.clock.advance(Duration::from_secs(3600));
    assert_eq!(rig.agents.turn(&seat).await.unwrap().status, "queued");
    rig.clock.advance(Duration::from_secs(3600));
    let run = soon("the council", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    let out = looked(&run);
    // The seat chose neither, saying why, as one whose agent could not do it.
    assert_eq!(out["came"], "undecided", "{out}");
    let words = out["words"].as_str().unwrap();
    assert!(words.contains("walls did not answer within 2h"), "{words}");
    let late = rig.agents.answer_seat(&walls, &seat, "Late.", Some("approve")).await.unwrap_err();
    assert_eq!(late.kind, ErrorKind::Conflict, "{}", late.message);
    assert!(rig.fake.seen.lock().unwrap().is_empty(), "nothing was started for it");
}

#[tokio::test]
async fn an_external_agent_is_seated_only_where_the_asker_says_it_may_be() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    walls(&rig).await;
    let run = rig.run(seated("council", 1, json!({ "external": false })), json!({})).await;
    let out = looked(&run);
    assert_eq!(out["came"], "undecided", "{out}");
    let words = out["words"].as_str().unwrap();
    assert!(words.contains("no agent in the role `reviewer` is active"), "{words}");
    // Named, it is refused by name as it always was.
    let run = rig.run(seated("named", 1, json!({ "external": false, "looker": "walls" })), json!({})).await;
    let words = looked(&run)["words"].as_str().unwrap().to_string();
    assert!(words.contains("`walls` is an external agent"), "{words}");
}

#[tokio::test]
async fn a_seat_is_never_given_to_the_program_that_did_the_work_nor_to_its_agent() {
    let rig = Rig::new().await;
    rig.agents.add_adapter("other", Arc::new(FakeAdapter(rig.fake.clone())));
    rig.agent("builder", "fake").await;
    reviewer(&rig, "same", "fake").await;
    reviewer(&rig, "else", "other").await;
    rig.fake.will_say("Right.\nDECISION: approve");
    let apart = json!({ "program_apart": "agent:builder", "external": false });
    let run = rig.run(seated("apart", 1, apart.clone()), json!({})).await;
    assert_eq!(looked(&run)["by"], "else", "{}", looked(&run));
    let seen: Vec<String> = rig.fake.seen.lock().unwrap().iter().map(|seen| seen.slot.clone()).collect();
    assert_eq!(seen, ["else"], "the agent on the worker's program was passed over though it came first");

    // With nobody of another program, nobody sits, and why is said.
    rig.agents.deactivate("else").await.unwrap();
    let run = rig.run(seated("nobody", 1, apart), json!({})).await;
    let out = looked(&run);
    assert_eq!(out["came"], "undecided", "{out}");
    let words = out["words"].as_str().unwrap();
    assert!(
        words.contains("runs on another program than `fake`, the one `builder` worked this on"),
        "{words}"
    );
    assert!(words.contains("same is kept out"), "{words}");
    // Named on that program, it is not given it either.
    let named = json!({ "program_apart": "agent:builder", "looker": "same" });
    let words = looked(&rig.run(seated("named", 1, named), json!({})).await)["words"].clone();
    assert!(words.as_str().unwrap().contains("kept out"), "{words}");
}

#[tokio::test]
async fn an_external_agents_program_is_unknown_so_only_that_agent_is_kept_apart_from_its_own_work() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    reviewer(&rig, "same", "fake").await;
    let walls = walls(&rig).await;
    // Kept off the program `builder` works on, an external agent may sit: its program is none known.
    rig.agents.deactivate("same").await.unwrap();
    let applied =
        rig.apply(seated("outside", 1, json!({ "program_apart": "agent:builder" })), json!({})).await;
    let seat = its_seat(&rig, &walls).await;
    rig.agents.answer_seat(&walls, &seat, "Right.", Some("approve")).await.unwrap();
    let run = soon("the council", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    assert_eq!(looked(&run)["came"], "passed", "{}", looked(&run));

    // Its own work is kept from it, and any program the factory starts may look at it.
    reviewer(&rig, "same", "fake").await;
    rig.fake.will_say("Right.\nDECISION: approve");
    let run = rig
        .run(seated("own", 1, json!({ "program_apart": "agent:walls", "asking": "own" })), json!({}))
        .await;
    assert_eq!(looked(&run)["by"], "same", "{}", looked(&run));
}

#[tokio::test]
async fn a_seat_waiting_for_an_external_agent_waits_across_a_restart_held_to_the_same_time() {
    let mut rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    let walls = walls(&rig).await;
    let applied = rig.apply(seated("council", 1, json!({ "waits": "2h" })), json!({})).await;
    let seat = its_seat(&rig, &walls).await;
    rig.clock.advance(Duration::from_secs(3600));
    rig.restart().await;
    // Still its to answer, and the run goes on with its answer.
    assert_eq!(rig.agents.asked_of(&walls).await.unwrap().len(), 1);
    rig.agents.answer_seat(&walls, &seat, "Right.", Some("approve")).await.unwrap();
    let run = soon("the council", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    assert_eq!(looked(&run)["came"], "passed", "{}", looked(&run));

    // Another, left unanswered past its time while the daemon was down, is called off as the daemon comes back.
    let again = rig.apply(seated("again", 1, json!({ "waits": "2h", "asking": "again" })), json!({})).await;
    rig.event("agent.turn.queued", |event| event.data["slot"] == "walls" && event.data["turn"] != seat).await;
    rig.stop();
    rig.clock.advance(Duration::from_secs(3 * 3600));
    rig.start().await;
    let run = soon("the council again", rig.engine.wait_run(again.run.as_ref().unwrap())).await.unwrap();
    let words = looked(&run)["words"].as_str().unwrap().to_string();
    assert!(words.contains("did not answer within 2h"), "{words}");
}

#[tokio::test]
async fn an_external_agent_stopped_while_its_seat_waits_has_the_seat_called_off_as_anybodys() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    let walls = walls(&rig).await;
    let applied = rig.apply(seated("council", 1, json!({})), json!({})).await;
    let seat = its_seat(&rig, &walls).await;
    rig.agents.deactivate("walls").await.unwrap();
    let run = soon("the council", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    assert_eq!(looked(&run)["came"], "undecided", "{}", looked(&run));
    assert_eq!(rig.agents.turn(&seat).await.unwrap().status, "failed");
}

#[tokio::test]
async fn an_external_agent_that_says_its_program_is_kept_off_that_programs_work_and_that_program_off_its_own()
{
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    // Its invitation says it works with what runs `builder`, written another way (card 1346).
    let asked = Invite {
        name: "walls".into(),
        project: Some("shop".into()),
        role: Some("reviewer".into()),
        program: Some("Fake".into()),
        ..Invite::default()
    };
    let invitation = rig.agents.invite(asked, &ada()).await.unwrap().invitation;
    let joined = rig.agents.join_saying(&invitation, Some("other")).await.unwrap();
    assert_eq!(joined.program.as_deref(), Some("Fake"), "the word whoever invited it gave stands");
    let run = rig.run(seated("kept", 1, json!({ "program_apart": "agent:builder" })), json!({})).await;
    let words = looked(&run)["words"].as_str().unwrap().to_string();
    assert!(
        words.contains("runs on another program than `fake`") && words.contains("walls is kept out"),
        "{words}"
    );

    // And an agent the factory starts on that program is kept off what it worked.
    reviewer(&rig, "same", "fake").await;
    let run = rig
        .run(seated("own", 1, json!({ "program_apart": "agent:walls", "asking": "own" })), json!({}))
        .await;
    let words = looked(&run)["words"].as_str().unwrap().to_string();
    assert!(words.contains("runs on another program than `fake`, the one `walls` worked this on"), "{words}");
    assert!(words.contains("same, walls are kept out"), "{words}");

    // Said by whoever may change agents, and never by the agent itself.
    let walls = rig.studio.identity.authenticate(&joined.token).await.unwrap();
    let refused = rig.agents.works_with("walls", "", &walls).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Denied, "{refused}");
    assert_eq!(rig.agents.works_with("walls", "", &ada()).await.unwrap().program, "");
}
