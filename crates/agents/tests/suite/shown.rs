//! Whose an agent's turns are to read (`agents::kept`, card 1839): each is shown to whoever opens the project it was
//! asked for, whatever has become of its agent since: taken away, moved to another project, or of none and only asked
//! there. One of no project is shown to whoever reads the channel it was asked in. To anybody else a turn is not there,
//! to read or to stop, and nothing tells that there was one.

use std::collections::BTreeSet;

use agents::{Invite, SlotSpec, TurnInfo, TurnRequest};
use kernel::{Error, ErrorKind, Opens, Principal};
use runner::Apply;
use serde_json::json;

use crate::kept::said;
use crate::placed::{asked, ended, project, roamer};
use crate::plan::{plan, tolerated};
use crate::{Rig, ada};

/// Somebody who holds what a person is given and opens `projects` alone.
fn opening(projects: &[&str]) -> Principal {
    let projects: BTreeSet<String> = projects.iter().map(|project| project.to_string()).collect();
    Principal { opens: Opens::Only { projects, workspaces: BTreeSet::new() }, ..crate::kept::person("robin") }
}

/// The same, who opens the workspace `lab` and no project.
fn in_the_lab() -> Principal {
    let workspaces = BTreeSet::from(["lab".to_string()]);
    Principal { opens: Opens::Only { projects: BTreeSet::new(), workspaces }, ..crate::kept::person("wren") }
}

/// The open channel `lounge` of the workspace `lab`, by its id, with `roamer`, an agent of no project, in it.
async fn lounge(rig: &Rig) -> String {
    rig.studio.workspaces.create("Lab", &ada()).await.unwrap();
    let made = rig.studio.channels.create("lounge", None, "", &ada()).await.unwrap();
    let lab = studio::Belongs::Workspace("lab");
    rig.studio.workspaces.place_channel(&made.id, lab, &ada()).await.unwrap();
    roamer(rig, "roamer", None, Some("lounge")).await;
    made.id
}

/// Work asked of `roamer` in `channel`.
fn asked_in(channel: &str, prompt: &str) -> TurnRequest {
    TurnRequest { channel: Some(channel.into()), ..asked("roamer", None, prompt) }
}

/// What `slot` has in hand and what waits for it, as `by` is shown it: the same by the reading of one agent and by that
/// of several.
async fn hand(rig: &Rig, slot: &str, by: &Principal) -> (Option<String>, Vec<String>) {
    let one = rig.agents.at_hand(slot, by).await.unwrap();
    let agent = rig.agents.slot(slot).await.unwrap();
    let each = rig.agents.at_hand_of_each(&[&agent], by).await.unwrap().remove(slot).unwrap();
    assert_eq!(json!(one), json!(each));
    let waiting = one.waiting.into_iter().map(|held| held.turn).collect();
    (one.working.map(|held| held.turn), waiting)
}

/// How many lists of what it is at `slot` shows `by`.
async fn lists(rig: &Rig, slot: &str, by: &Principal) -> usize {
    rig.agents.working(slot, by).await.unwrap()["working"].as_array().unwrap().len()
}

/// What `by`, who may stop agents where `may` says so, is told on calling off the turn `id`, which is refused.
async fn refused(rig: &Rig, id: &str, by: &Principal, may: bool) -> (ErrorKind, String) {
    let error: Error = rig.agents.call_off(id, by, "Robin", may).await.unwrap_err();
    said(&error, id)
}

/// An agent of `project` called `helper`.
async fn helper(rig: &Rig, project: &str) {
    let spec = SlotSpec {
        name: "helper".into(),
        adapter: Some("fake".into()),
        project: Some(project.into()),
        ..SlotSpec::default()
    };
    rig.agents.ensure(spec, &ada()).await.unwrap();
}

/// The shop and the yard, which everything here is asked of.
async fn both() -> Rig {
    let rig = Rig::new().await;
    project(&rig, "Shop").await;
    project(&rig, "Yard").await;
    rig
}

/// Asks `slot` something about something of `place`, and waits for its answer: the turn.
async fn worked(rig: &Rig, slot: &str, place: Option<&str>, prompt: &str) -> String {
    let id = rig.agents.enqueue(asked(slot, place, prompt)).await.unwrap();
    assert_eq!(ended(rig, &id).await.status, "done");
    id
}

/// The turns of `slot` that `by` is shown, newest first.
async fn shown(rig: &Rig, slot: &str, by: &Principal) -> Vec<String> {
    let turns = rig.agents.turns_for(slot, 50, by).await.unwrap();
    turns.into_iter().map(|turn| turn.id).collect()
}

/// A turn of `slot` that ended, in the factory's own file, saying `project`, or nothing of whose it is as one from
/// before does.
async fn planted(rig: &Rig, id: &'static str, slot: &'static str, project: Option<&'static str>) {
    planted_in(rig, id, slot, project, None, None).await;
}

/// The same, asked in `channel`, and of the channel kept to its members `kept`.
async fn planted_in(
    rig: &Rig,
    id: &'static str,
    slot: &'static str,
    project: Option<&'static str>,
    channel: Option<&str>,
    kept: Option<&str>,
) {
    let (channel, kept) = (channel.map(str::to_string), kept.map(str::to_string));
    let wrote = rig.journal.db().call(move |connection| {
        connection.execute(
            "INSERT INTO turns (id, slot, kind, thread, prompt, options, status, created, finished, project,
                                channel, kept)
             VALUES (?1, ?2, 'task', 'seat:1', 'the quince', '[]', 'done', 1, 2, ?3, ?4, ?5)",
            rusqlite::params![id, slot, project, channel, kept],
        )
    });
    wrote.await.unwrap();
}

#[tokio::test]
async fn the_turns_of_an_agent_taken_away_are_shown_to_whoever_opens_its_project_and_are_not_there_for_others()
 {
    let rig = both().await;
    helper(&rig, "shop").await;
    let first = worked(&rig, "helper", None, "count the quince").await;
    let second = worked(&rig, "helper", None, "and the medlar").await;
    let all = [second, first];
    rig.agents.remove("helper", &ada(), &rig.engine, false).await.unwrap();
    // Not a row, with or without its words: as of a name nobody ever had.
    assert_eq!(shown(&rig, "helper", &opening(&["yard"])).await, Vec::<String>::new());
    assert_eq!(shown(&rig, "nobody", &opening(&["yard"])).await, Vec::<String>::new());
    for by in [opening(&["shop"]), opening(&["shop", "yard"]), ada()] {
        assert_eq!(shown(&rig, "helper", &by).await, all);
    }
    let whole = rig.agents.turns_for("helper", 50, &opening(&["shop"])).await.unwrap();
    assert_eq!((whole[1].prompt.as_str(), whole[1].reply.as_str()), ("count the quince", "done"));

    // A later agent of the name shows none of them as its own, whoever asks.
    helper(&rig, "yard").await;
    for by in [opening(&["yard"]), opening(&["shop", "yard"]), ada()] {
        assert_eq!(shown(&rig, "helper", &by).await, Vec::<String>::new());
    }
    // To who opens the shop alone the later one is not there, and what was the shop's is as it was before it was made.
    assert_eq!(shown(&rig, "helper", &opening(&["shop"])).await, all);
}

#[tokio::test]
async fn an_agent_moved_to_another_project_shows_who_opens_that_one_only_what_it_was_asked_since() {
    let rig = both().await;
    helper(&rig, "shop").await;
    let before = worked(&rig, "helper", None, "count the quince").await;
    rig.agents.move_to("helper", Some("yard".into()), &ada(), &rig.engine).await.unwrap();
    assert_eq!(shown(&rig, "helper", &opening(&["yard"])).await, Vec::<String>::new());
    let since = worked(&rig, "helper", None, "rake the yard").await;
    assert_eq!(shown(&rig, "helper", &opening(&["yard"])).await, std::slice::from_ref(&since));
    for by in [opening(&["shop", "yard"]), ada()] {
        assert_eq!(shown(&rig, "helper", &by).await, [since.clone(), before.clone()]);
    }
    // To who opens the shop alone it is not listed, and is as a name nobody has: what it was asked in the shop is there
    // still, nothing of the yard is, and once it is taken away the same is, which tells them nothing of it.
    assert_eq!(shown(&rig, "helper", &opening(&["shop"])).await, std::slice::from_ref(&before));
    assert_eq!(shown(&rig, "helper", &opening(&[])).await, Vec::<String>::new());
    rig.agents.remove("helper", &ada(), &rig.engine, false).await.unwrap();
    assert_eq!(shown(&rig, "helper", &opening(&["shop"])).await, [before]);
    assert_eq!(shown(&rig, "helper", &opening(&["yard"])).await, [since]);
}

#[tokio::test]
async fn what_an_agent_of_no_project_was_asked_in_one_is_shown_to_whoever_opens_that_one() {
    let rig = both().await;
    roamer(&rig, "roamer", None, None).await;
    let nobodys = worked(&rig, "roamer", None, "sharpen the pencils").await;
    let shops = worked(&rig, "roamer", Some("shop"), "count the quince").await;
    let yards = worked(&rig, "roamer", Some("yard"), "rake the yard").await;
    assert_eq!(shown(&rig, "roamer", &opening(&["yard"])).await, [yards.clone(), nobodys.clone()]);
    assert_eq!(shown(&rig, "roamer", &opening(&["shop"])).await, [shops.clone(), nobodys.clone()]);
    assert_eq!(shown(&rig, "roamer", &opening(&[])).await, std::slice::from_ref(&nobodys));
    for by in [opening(&["shop", "yard"]), ada()] {
        assert_eq!(shown(&rig, "roamer", &by).await, [yards.clone(), shops.clone(), nobodys.clone()]);
    }
    // Taken away, what was nobody's is shown to whoever opens every project.
    rig.agents.remove("roamer", &ada(), &rig.engine, false).await.unwrap();
    assert_eq!(shown(&rig, "roamer", &opening(&["yard"])).await, std::slice::from_ref(&yards));
    assert_eq!(shown(&rig, "roamer", &opening(&["shop", "yard"])).await, [yards.clone(), shops.clone()]);
    assert_eq!(shown(&rig, "roamer", &ada()).await, [yards, shops, nobodys]);
}

#[tokio::test]
async fn the_last_fifty_are_the_last_fifty_whoever_asks_may_see() {
    let rig = both().await;
    roamer(&rig, "roamer", None, None).await;
    let first = worked(&rig, "roamer", Some("yard"), "rake the yard").await;
    let mut newest = Vec::new();
    for _ in 0..51 {
        newest.push(worked(&rig, "roamer", Some("shop"), "count the quince").await);
    }
    newest.reverse();
    // Behind more that is hidden than is ever listed.
    assert_eq!(shown(&rig, "roamer", &opening(&["yard"])).await, [first]);
    // And whoever opens both is shown fifty, the newest, as before.
    for by in [opening(&["shop", "yard"]), ada()] {
        assert_eq!(shown(&rig, "roamer", &by).await, newest[..50]);
    }
}

#[tokio::test]
async fn a_turn_that_says_no_project_goes_by_its_agent_and_once_that_is_gone_by_opening_every_project() {
    let rig = both().await;
    planted(&rig, "turn_unsaid", "bygone", None).await;
    planted(&rig, "turn_nobodys", "bygone", Some("")).await;
    planted(&rig, "turn_shops", "bygone", Some("shop")).await;
    assert_eq!(shown(&rig, "bygone", &opening(&["yard"])).await, Vec::<String>::new());
    assert_eq!(shown(&rig, "bygone", &opening(&["shop", "yard"])).await, ["turn_shops"]);
    assert_eq!(shown(&rig, "bygone", &ada()).await, ["turn_shops", "turn_nobodys", "turn_unsaid"]);
    // Of one that is there, by whoever it is listed to.
    helper(&rig, "yard").await;
    planted(&rig, "turn_from_before", "helper", None).await;
    planted(&rig, "turn_of_none", "helper", Some("")).await;
    assert_eq!(shown(&rig, "helper", &opening(&["yard"])).await, ["turn_of_none", "turn_from_before"]);
    assert_eq!(shown(&rig, "helper", &opening(&["shop"])).await, Vec::<String>::new());
}

#[tokio::test]
async fn what_an_agent_is_at_in_a_project_and_what_waits_there_is_told_to_nobody_who_does_not_open_it() {
    let rig = both().await;
    let slot = roamer(&rig, "roamer", None, None).await;
    let at = rig.agents.enqueue(asked("roamer", Some("shop"), "Count. [gate:slot]")).await.unwrap();
    rig.fake.saw(1).await;
    let shops = rig.agents.enqueue(asked("roamer", Some("shop"), "And the medlar.")).await.unwrap();
    let yards = rig.agents.enqueue(asked("roamer", Some("yard"), "Rake.")).await.unwrap();
    let list = json!({ "action": "set", "lines": ["Count the quince"] });
    rig.agents.say_working(&slot.principal(), list).await.unwrap();
    let yard = opening(&["yard"]);
    let told = async |by: &Principal| (hand(&rig, "roamer", by).await, lists(&rig, "roamer", by).await);
    assert_eq!(told(&yard).await, ((None, vec![yards.clone()]), 0));
    for by in [opening(&["shop", "yard"]), ada()] {
        assert_eq!(told(&by).await, ((Some(at.clone()), vec![shops.clone(), yards.clone()]), 1));
    }
    // The agent itself reads its own list, whatever it opens by now.
    assert_eq!(lists(&rig, "roamer", &slot.principal()).await, 1);
    rig.fake.open("roamer");
    ended(&rig, &yards).await;
}

#[tokio::test]
async fn a_turn_is_stopped_by_nobody_it_is_not_there_for_and_they_are_told_what_is_said_of_an_id_nobody_has()
{
    let rig = both().await;
    roamer(&rig, "roamer", None, None).await;
    let over = worked(&rig, "roamer", Some("shop"), "Sweep.").await;
    let at = rig.agents.enqueue(asked("roamer", Some("shop"), "Count. [gate:held]")).await.unwrap();
    rig.fake.saw(2).await;
    let waits = rig.agents.enqueue(asked("roamer", Some("shop"), "And the medlar.")).await.unwrap();
    // Whether or not they may stop agents, and whether it waits, is in hand or has ended.
    let yard = opening(&["yard"]);
    for may in [true, false] {
        let nobodys = refused(&rig, "turn_none", &yard, may).await;
        assert_eq!(nobodys, (ErrorKind::NotFound, "there is no turn `<it>`".to_string()));
        for (id, status) in [(&over, "done"), (&at, "running"), (&waits, "queued")] {
            assert_eq!(refused(&rig, id, &yard, may).await, nobodys, "{status}");
            let turn = rig.agents.turn(id).await.unwrap();
            assert_eq!((turn.status.as_str(), turn.error), (status, None));
        }
    }
    // Whoever opens the shop is told of rights and of its having ended, as before, and stops them.
    let shop = opening(&["shop"]);
    assert_eq!(refused(&rig, &waits, &shop, false).await.0, ErrorKind::Denied);
    assert_eq!(refused(&rig, &over, &shop, true).await.0, ErrorKind::Conflict);
    for id in [&waits, &at] {
        rig.agents.call_off(id, &shop, "Robin", true).await.unwrap();
        assert_eq!(ended(&rig, id).await.error.as_deref(), Some("Robin called it off"));
    }
}

#[tokio::test]
async fn what_an_agent_of_no_project_was_asked_in_a_workspaces_channel_is_there_for_whoever_reads_the_channel()
 {
    let rig = both().await;
    let lounge = lounge(&rig).await;
    let first = rig.agents.enqueue(asked_in(&lounge, "count the quince")).await.unwrap();
    ended(&rig, &first).await;
    let elsewhere = worked(&rig, "roamer", Some("yard"), "rake the yard").await;
    // As one from before turns said whose they are, of an agent of no project.
    planted_in(&rig, "turn_from_before", "roamer", None, Some(&lounge), None).await;
    let theirs = ["turn_from_before".to_string(), first.clone()];
    assert_eq!(shown(&rig, "roamer", &opening(&["yard"])).await, std::slice::from_ref(&elsewhere));
    assert_eq!(shown(&rig, "roamer", &in_the_lab()).await, theirs);
    let all = [theirs[0].clone(), elsewhere.clone(), first.clone()];
    assert_eq!(shown(&rig, "roamer", &ada()).await, all);

    // At work there, and waiting.
    let at = rig.agents.enqueue(asked_in(&lounge, "Count. [gate:held]")).await.unwrap();
    rig.fake.saw(3).await;
    let waits = rig.agents.enqueue(asked_in(&lounge, "And the medlar.")).await.unwrap();
    let itself = rig.agents.slot("roamer").await.unwrap().principal();
    let list = json!({ "action": "set", "lines": ["Count the quince"] });
    rig.agents.say_working(&itself, list).await.unwrap();
    let yard = opening(&["yard"]);
    assert_eq!(hand(&rig, "roamer", &yard).await, (None, Vec::new()));
    assert_eq!(lists(&rig, "roamer", &yard).await, 0);
    for by in [in_the_lab(), ada()] {
        assert_eq!(hand(&rig, "roamer", &by).await, (Some(at.clone()), vec![waits.clone()]));
        assert_eq!(lists(&rig, "roamer", &by).await, 1);
    }
    let nobodys = refused(&rig, "turn_none", &yard, true).await;
    for id in [&first, &at, &waits] {
        assert_eq!(refused(&rig, id, &yard, true).await, nobodys);
    }
    rig.agents.call_off(&waits, &in_the_lab(), "Wren", true).await.unwrap();
    rig.fake.open("held");
    assert_eq!(ended(&rig, &at).await.status, "done");

    // The same once the agent is gone; and once the channel is, for whoever opens every project.
    rig.agents.remove("roamer", &ada(), &rig.engine, false).await.unwrap();
    let theirs = [waits.clone(), at.clone(), theirs[0].clone(), first.clone()];
    let all = [waits, at, all[0].clone(), elsewhere.clone(), first];
    assert_eq!(shown(&rig, "roamer", &in_the_lab()).await, theirs);
    assert_eq!(shown(&rig, "roamer", &yard).await, std::slice::from_ref(&elsewhere));
    assert_eq!(shown(&rig, "roamer", &ada()).await, all);
    rig.studio.channels.remove(&lounge, &ada()).await.unwrap();
    assert_eq!(shown(&rig, "roamer", &in_the_lab()).await, Vec::<String>::new());
    assert_eq!(shown(&rig, "roamer", &ada()).await, all);
}

/// Takes `lounge` away and makes another channel of its name in the workspace `den`: the new one's id.
async fn remade(rig: &Rig, lounge: &str) -> String {
    rig.studio.channels.remove(lounge, &ada()).await.unwrap();
    rig.studio.workspaces.create("Den", &ada()).await.unwrap();
    let made = rig.studio.channels.create("lounge", None, "", &ada()).await.unwrap().id;
    assert_ne!(made, lounge);
    rig.studio.workspaces.place_channel(&made, studio::Belongs::Workspace("den"), &ada()).await.unwrap();
    made
}

/// The turn a step of no project is given that asks `prompt` of `roamer` and names `lounge` by its name.
async fn asked_by_name(rig: &Rig, step: &str, prompt: &str) -> TurnInfo {
    let task = json!({ "slot": "roamer", "channel": "lounge", "prompt": prompt });
    let asks = plan(step, &[], vec![tolerated("ask", "agent.task", task)], json!({}));
    let name = asks.named();
    rig.planned.add(asks);
    let mut queued = rig.from_now("agent.turn.queued");
    rig.engine.apply(Apply::new(name, ada())).await.unwrap();
    crate::soon("the step to ask", queued.next()).await.unwrap();
    let turns = rig.agents.turns("roamer", 10).await.unwrap();
    turns.into_iter().find(|turn| turn.prompt.contains(prompt)).unwrap()
}

/// That `at`, which `roamer` has in hand, and `waits`, asked in a `lounge` that has gone, are not there for who opens
/// the workspace of another channel of the name, and are for whoever opens every project.
async fn not_there_by_name(rig: &Rig, at: &str, waits: &str) {
    let workspaces = BTreeSet::from(["den".to_string()]);
    let den = Principal { opens: Opens::Only { projects: BTreeSet::new(), workspaces }, ..in_the_lab() };
    assert!(rig.studio.channels.may_read("lounge", &den).await.is_ok(), "they read the new one");
    let itself = rig.agents.slot("roamer").await.unwrap().principal();
    let list = json!({ "action": "set", "lines": ["Count the quince"] });
    rig.agents.say_working(&itself, list).await.unwrap();
    assert_eq!(shown(rig, "roamer", &den).await, Vec::<String>::new());
    assert_eq!(hand(rig, "roamer", &den).await, (None, Vec::new()));
    assert_eq!(lists(rig, "roamer", &den).await, 0);
    let nobodys = refused(rig, "turn_none", &den, true).await;
    for id in [at, waits] {
        assert_eq!(refused(rig, id, &den, true).await, nobodys);
    }
    assert_eq!(shown(rig, "roamer", &ada()).await, [waits, at]);
    assert_eq!(hand(rig, "roamer", &ada()).await, (Some(at.to_string()), vec![waits.to_string()]));
    assert_eq!(lists(rig, "roamer", &ada()).await, 1);
}

#[tokio::test]
async fn a_turn_a_step_asked_in_a_channel_by_its_name_is_that_channels_and_never_a_later_one_of_the_names() {
    let rig = both().await;
    let lounge = lounge(&rig).await;
    let at = asked_by_name(&rig, "first", "Count. [gate:held]").await;
    rig.fake.saw(1).await;
    let waits = asked_by_name(&rig, "second", "And the medlar.").await;
    for turn in [&at, &waits] {
        assert_eq!(turn.channel.as_deref(), Some(lounge.as_str()), "kept by its id");
    }
    assert_eq!(shown(&rig, "roamer", &in_the_lab()).await, [waits.id.clone(), at.id.clone()]);
    let other = remade(&rig, &lounge).await;
    not_there_by_name(&rig, &at.id, &waits.id).await;
    // Nor is what either answers said in the later one.
    rig.fake.open("held");
    for turn in [&at, &waits] {
        assert_eq!(ended(&rig, &turn.id).await.status, "done");
    }
    assert_eq!(rig.studio.channels.messages(&crate::own(), &other, None, 10).await.unwrap(), []);
}

#[tokio::test]
async fn a_turn_from_before_that_keeps_its_channels_name_is_there_by_that_name_for_nobody() {
    let rig = both().await;
    let first = lounge(&rig).await;
    // As a step's was kept: by the word the step said.
    let at = rig.agents.enqueue(asked_in("lounge", "Count. [gate:held]")).await.unwrap();
    rig.fake.saw(1).await;
    let waits = rig.agents.enqueue(asked_in("lounge", "And the medlar.")).await.unwrap();
    // Not even while the channel it was is there still, for nothing says that it is that one.
    assert_eq!(shown(&rig, "roamer", &in_the_lab()).await, Vec::<String>::new());
    remade(&rig, &first).await;
    not_there_by_name(&rig, &at, &waits).await;
    rig.fake.open("held");
    ended(&rig, &waits).await;
}

#[tokio::test]
async fn a_turn_from_before_that_keeps_its_channels_name_is_given_the_id_as_the_channel_is_renamed() {
    let rig = both().await;
    let lounge = lounge(&rig).await;
    let id = rig.agents.enqueue(asked_in("lounge", "count the quince")).await.unwrap();
    ended(&rig, &id).await;
    assert_eq!(shown(&rig, "roamer", &in_the_lab()).await, Vec::<String>::new());
    rig.agents.rename_channel(&lounge, "parlour", &ada()).await.unwrap();
    assert_eq!(rig.agents.turn(&id).await.unwrap().channel, Some(lounge));
    assert_eq!(shown(&rig, "roamer", &in_the_lab()).await, [id]);
}

#[tokio::test]
async fn a_projects_turn_from_before_that_keeps_its_channels_name_shows_what_its_message_said_as_before() {
    let rig = both().await;
    helper(&rig, "shop").await;
    rig.studio.channels.create("shop", Some("shop"), "", &ada()).await.unwrap();
    let message = rig.studio.channels.post("shop", &ada(), "how much quince?", None).await.unwrap();
    let from_before = TurnRequest {
        channel: Some("shop".into()),
        reply_to: Some(message.id),
        ..asked("helper", None, "count the quince")
    };
    let id = rig.agents.enqueue(from_before).await.unwrap();
    ended(&rig, &id).await;
    for by in [opening(&["shop"]), ada()] {
        let turns = rig.agents.turns_for("helper", 50, &by).await.unwrap();
        assert_eq!(turns[0].channel.as_deref(), Some("shop"));
        assert_eq!(turns[0].asked.as_deref(), Some("how much quince?"));
    }
}

#[tokio::test]
async fn the_last_fifty_leave_out_those_asked_in_a_channel_whoever_asks_does_not_read() {
    let rig = both().await;
    let lounge = lounge(&rig).await;
    let first = worked(&rig, "roamer", Some("yard"), "rake the yard").await;
    let mut newest = Vec::new();
    for _ in 0..51 {
        let id = rig.agents.enqueue(asked_in(&lounge, "count the quince")).await.unwrap();
        ended(&rig, &id).await;
        newest.push(id);
    }
    newest.reverse();
    assert_eq!(shown(&rig, "roamer", &opening(&["yard"])).await, [first]);
    for by in [in_the_lab(), ada()] {
        assert_eq!(shown(&rig, "roamer", &by).await, newest[..50]);
    }
}

#[tokio::test]
async fn a_turn_of_a_channel_kept_to_its_members_is_shown_without_its_words_where_its_agent_is_there_as_before()
 {
    let rig = both().await;
    lounge(&rig).await;
    // Wren's own, in the workspace Wren opens.
    let wren = in_the_lab();
    let kept = rig.studio.channels.create_kept("Pay review", None, "", &wren).await.unwrap().id;
    let lab = studio::Belongs::Workspace("lab");
    let owner = Principal { scopes: vec!["*".into()], opens: Opens::Every, ..wren.clone() };
    rig.studio.workspaces.place_channel(&kept, lab, &owner).await.unwrap();
    planted_in(&rig, "turn_kept", "roamer", Some(""), Some(&kept), Some(&kept)).await;
    let words = async |by: &Principal| {
        let turns = rig.agents.turns_for("roamer", 50, by).await.unwrap();
        turns.into_iter().map(|turn| turn.prompt).collect::<Vec<_>>()
    };
    assert_eq!(words(&wren).await, ["the quince"]);
    assert_eq!(words(&opening(&["yard"])).await, [""]);
    // Once it is gone, to who reads the channel, and with no words to whoever opens every project.
    rig.agents.remove("roamer", &ada(), &rig.engine, false).await.unwrap();
    assert_eq!(words(&wren).await, ["the quince"]);
    assert_eq!(words(&opening(&["yard"])).await, Vec::<String>::new());
    assert_eq!(words(&crate::kept::person("nell")).await, [""]);
}

#[tokio::test]
async fn the_list_an_outside_agent_keeps_on_a_card_is_not_read_through_the_project_it_was_moved_to() {
    let rig = Rig::new().await;
    // The shop, with its board.
    rig.agent("helper", "fake").await;
    rig.studio.projects.create("Yard", None, &ada()).await.unwrap();
    let asked = Invite { name: "walls".into(), project: Some("shop".into()), ..Invite::default() };
    let invitation = rig.agents.invite(asked, &ada()).await.unwrap().invitation;
    rig.agents.join(&invitation).await.unwrap();
    let card = rig.studio.board.add("shop", "Hang the gate", "", None, Vec::new(), &ada()).await.unwrap();
    let given = studio::board::Changes { assignee: Some(Some("agent:walls".into())), ..Default::default() };
    rig.studio.board.update(&card.id, given, &ada()).await.unwrap();
    rig.studio.board.move_to(&card.id, "doing", None, &ada()).await.unwrap();
    let itself = rig.agents.slot("walls").await.unwrap().principal();
    let list = json!({ "action": "set", "lines": ["Count the quince"] });
    rig.agents.say_working(&itself, list).await.unwrap();
    rig.agents.move_to("walls", Some("yard".into()), &ada(), &rig.engine).await.unwrap();
    let lists = async |by: &Principal| rig.agents.working("walls", by).await.unwrap()["working"].clone();
    assert_eq!(lists(&opening(&["yard"])).await, json!([]));
    for by in [opening(&["shop", "yard"]), ada(), itself] {
        assert_eq!(lists(&by).await.as_array().unwrap().len(), 1, "{}", by.name);
    }
}
