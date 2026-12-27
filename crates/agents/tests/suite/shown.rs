//! Whose an agent's turns are to read (`agents::kept`, card 1839): each is shown to whoever opens the project it was
//! asked for, whatever has become of its agent since: taken away, moved to another project, or of none and only asked
//! there. To anybody else it is not there, and nothing tells that there was one.

use std::collections::BTreeSet;

use agents::{Invite, SlotSpec};
use kernel::{Opens, Principal};
use serde_json::json;

use crate::placed::{asked, ended, project, roamer};
use crate::{Rig, ada};

/// Somebody who holds what a person is given and opens `projects` alone.
fn opening(projects: &[&str]) -> Principal {
    let projects: BTreeSet<String> = projects.iter().map(|project| project.to_string()).collect();
    Principal { opens: Opens::Only { projects, workspaces: BTreeSet::new() }, ..crate::kept::person("robin") }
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
    let wrote = rig.journal.db().call(move |connection| {
        connection.execute(
            "INSERT INTO turns (id, slot, kind, thread, prompt, options, status, created, finished, project)
             VALUES (?1, ?2, 'task', 'seat:1', 'the quince', '[]', 'done', 1, 2, ?3)",
            rusqlite::params![id, slot, project],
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
    // To who opens the shop alone it is not listed, and has no turns, as before. Taken away, it is nobody's to hide:
    // what it was asked in each project is that project's.
    assert_eq!(shown(&rig, "helper", &opening(&["shop"])).await, Vec::<String>::new());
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
    let lists = async |by: &Principal| {
        rig.agents.working("roamer", by).await.unwrap()["working"].as_array().unwrap().len()
    };
    // The turn at work and those that wait, by the reading of one agent and by that of several.
    let hand = async |by: &Principal| {
        let one = rig.agents.at_hand("roamer", by).await.unwrap();
        let each = rig.agents.at_hand_of_each(&[&slot], by).await.unwrap().remove("roamer").unwrap();
        assert_eq!(json!(one), json!(each));
        let waiting: Vec<String> = one.waiting.into_iter().map(|held| held.turn).collect();
        (one.working.map(|held| held.turn), waiting)
    };
    let yard = opening(&["yard"]);
    assert_eq!((hand(&yard).await, lists(&yard).await), ((None, vec![yards.clone()]), 0));
    for by in [opening(&["shop", "yard"]), ada()] {
        let all = (Some(at.clone()), vec![shops.clone(), yards.clone()]);
        assert_eq!((hand(&by).await, lists(&by).await), (all, 1));
    }
    // The agent itself reads its own list, whatever it opens by now.
    assert_eq!(lists(&slot.principal()).await, 1);
    rig.fake.open("roamer");
    ended(&rig, &yards).await;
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
