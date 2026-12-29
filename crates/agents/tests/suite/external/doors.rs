//! Who may end the place of an agent let in by Allow: whoever opens the project it is in, by each door that changes
//! or ends one. The factory itself is asked nothing.
use std::collections::BTreeSet;

use super::{Rig, SlotSpec, ada, invited_again, local, named, person, plan, scopes, step_of};
use kernel::{Error, ErrorKind, Opens, Principal};
use serde_json::json;

/// Each door by which an agent from outside is changed, or its place ends.
const DOORS: [&str; 10] = [
    "ensure in yard",
    "ensure",
    "give",
    "may ensure",
    "move",
    "stop",
    "leave",
    "look at removing",
    "remove",
    "invite",
];

/// Those that end its place, where whoever asks may.
const ENDS: [&str; 6] = ["ensure in yard", "move", "stop", "leave", "remove", "invite"];

/// Somebody who holds every scope and opens `projects` alone.
fn robin(projects: &[&str]) -> Principal {
    let projects: BTreeSet<String> = projects.iter().map(|project| project.to_string()).collect();
    Principal { opens: Opens::Only { projects, workspaces: BTreeSet::new() }, ..person("Robin", &["*"]) }
}

async fn asks(rig: &Rig, door: &str, by: &Principal) -> kernel::Result<()> {
    let agents = &rig.agents;
    let spec = SlotSpec { name: "fern".into(), ..Default::default() };
    match door {
        "ensure in yard" => {
            agents.ensure(SlotSpec { project: Some("yard".into()), ..spec }, by).await.map(drop)
        }
        "ensure" => agents.ensure(spec, by).await.map(drop),
        "give" => agents.give("fern", scopes(&["channels:read"]), by).await.map(drop),
        "may ensure" => agents.may_ensure(spec, by, true).await,
        "move" => agents.move_to("fern", Some("yard".into()), by, &rig.engine).await.map(drop),
        "stop" => agents.stop_as("fern", None, by).await.map(drop),
        "leave" => agents.leave("fern", by).await.map(drop),
        "look at removing" => agents.remove("fern", by, &rig.engine, true).await.map(drop),
        "remove" => agents.remove("fern", by, &rig.engine, false).await.map(drop),
        _ => agents.invite(named("fern"), by).await.map(drop),
    }
}

/// That `refused` reads as asking for a name that is nobody's does.
async fn as_nobody(rig: &Rig, refused: Error, door: &str) {
    let nobody = rig.agents.slot("nobody").await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::NotFound, "{door}: {}", refused.message);
    assert_eq!(refused.message, nobody.message.replace("nobody", "fern"), "{door}");
}

async fn yard(rig: &Rig) {
    rig.studio.projects.create("Yard", None, &ada()).await.unwrap();
}

#[tokio::test]
async fn whoever_does_not_open_its_project_changes_and_ends_no_place() {
    let mut left = Vec::new();
    for door in DOORS {
        let rig = Rig::new().await;
        let place = local(&rig, true).await;
        yard(&rig).await;
        let row = rig.agents.slot("fern").await.unwrap();
        match asks(&rig, door, &robin(&["yard"])).await {
            Err(refused) if refused.kind == ErrorKind::NotFound => as_nobody(&rig, refused, door).await,
            answered => {
                left.push((door, answered.err().map(|why| why.message)));
                continue;
            }
        }
        assert_eq!(rig.agents.paired("digest").await.unwrap(), place, "{door}");
        assert_eq!(rig.agents.team("shop").await.unwrap()["root"], "fern", "{door}");
        assert_eq!(rig.agents.slot("fern").await.unwrap(), row, "{door}");
        assert!(rig.events("agent.root.ended").await.is_empty(), "{door}");
        let standing = rig.agents.standing(&row).await.unwrap();
        assert!(standing.invited_until.is_none(), "{door}: no invitation was left");
    }
    assert!(left.is_empty(), "these doors did not answer as for nobody: {left:#?}");
}

#[tokio::test]
async fn whoever_opens_its_project_changes_and_ends_it_by_each_door() {
    for door in DOORS {
        let rig = Rig::new().await;
        local(&rig, true).await;
        yard(&rig).await;
        asks(&rig, door, &robin(&["shop", "yard"])).await.unwrap_or_else(|why| panic!("{door}: {why:?}"));
        let ends = ENDS.contains(&door);
        assert_eq!(rig.agents.paired("digest").await.is_err(), ends, "{door}");
        assert_eq!(rig.agents.team("shop").await.unwrap()["root"].is_null(), ends, "{door}");
        assert_eq!(rig.events("agent.root.ended").await.len(), usize::from(ends), "{door}");
        assert_eq!(rig.agents.find("fern").await.unwrap().is_none(), door == "remove", "{door}");
    }
}

#[tokio::test]
async fn one_taken_off_its_project_by_hand_is_invited_again_only_by_whoever_opens_it() {
    let rig = Rig::new().await;
    let place = local(&rig, true).await;
    rig.studio.identity.unname_member("shop", "agent:fern", &ada()).await.unwrap();
    let slot = rig.agents.slot("fern").await.unwrap();
    assert_eq!(slot.project.as_deref(), Some("shop"));
    let refused = rig.agents.invite(named("fern"), &robin(&["yard"])).await.unwrap_err();
    as_nobody(&rig, refused, "invite").await;
    assert_eq!(rig.agents.paired("digest").await.unwrap(), place);
    rig.agents.invite(named("fern"), &robin(&["shop"])).await.unwrap();
}

#[tokio::test]
async fn an_agent_of_no_project_and_one_started_here_are_stopped_by_whoever_may_change_agents() {
    let rig = Rig::new().await;
    rig.agent("helper", "fake").await;
    let by = robin(&["yard"]);
    rig.agents.stop_as("helper", None, &by).await.unwrap();
    assert!(!rig.agents.slot("helper").await.unwrap().active);
    local(&rig, true).await;
    rig.agents.move_to("fern", None, &ada(), &rig.engine).await.unwrap();
    rig.agents.stop_as("fern", None, &by).await.unwrap();
    assert!(!rig.agents.slot("fern").await.unwrap().active);
}

#[tokio::test]
async fn the_factory_stops_and_forgets_one_by_itself() {
    let rig = Rig::new().await;
    local(&rig, true).await;
    rig.agents.deactivate("fern").await.unwrap();
    assert!(rig.agents.paired("digest").await.is_err());

    // Whoever has a project deleted for good is held to that before, and to nothing more of each agent.
    let rig = Rig::new().await;
    local(&rig, true).await;
    let gone = rig.agents.forget_project("shop", &rig.engine, &robin(&["yard"])).await.unwrap();
    assert!(gone.removed.contains(&"fern".to_string()), "{gone:?}");
    assert!(rig.agents.find("fern").await.unwrap().is_none());
}

#[tokio::test]
async fn a_blueprint_stops_one_only_for_somebody_who_opens_its_project() {
    for (projects, stops) in [(vec!["yard"], false), (vec!["shop", "yard"], true)] {
        let rig = Rig::new().await;
        let place = local(&rig, true).await;
        yard(&rig).await;
        for (at, idle) in [true, false].into_iter().enumerate() {
            let stop = step_of("it", "agent.stop", json!({ "name": "fern", "idle": idle }));
            let plan = plan(&format!("stops-{at}"), &[], vec![stop], json!({}));
            let name = plan.named();
            rig.planned.add(plan);
            let project = Some("yard".to_string());
            let asked = runner::Apply { project, ..runner::Apply::new(name, robin(&projects)) };
            let applied = rig.engine.apply(asked).await.unwrap();
            let run = rig.engine.wait_run(applied.run.as_ref().unwrap());
            let run = crate::soon("the run to finish", run).await.unwrap();
            assert_eq!(run.status == runner::RunStatus::Ok, stops, "{idle}: {run:?}");
            if stops {
                // The second finds it stopped already, and only lets go of it.
                assert!(rig.agents.paired("digest").await.is_err());
            } else {
                assert_eq!(rig.agents.paired("digest").await.unwrap(), place);
            }
        }
    }
}

/// What `fern` said in the channel, and whether the architect is asked by a person's reply to it.
async fn architect_answers(rig: &Rig, said: &str) -> bool {
    let reply = rig.studio.channels.post("shop", &ada(), "What did you find?", Some(said)).await.unwrap();
    let last = rig.say("@helper last").await;
    rig.event("agent.turn.queued", |e| e.data["reply_to"] == last.id).await;
    let turns = rig.events("agent.turn.queued").await;
    let asked = turns.iter().filter(|e| e.data["reply_to"] == reply.id).count();
    assert!(asked < 2, "asked twice");
    asked == 1
}

#[tokio::test]
async fn a_reply_to_one_that_cannot_answer_is_the_architects_whatever_its_row_holds() {
    let rig = Rig::new().await;
    local(&rig, true).await;
    let mut fern = rig.agents.slot("fern").await.unwrap().principal();
    fern.scopes = agents::paired::channel_scopes();
    let said = rig.studio.channels.post("shop", &fern, "I will look", None).await.unwrap().id;
    let leaving = |on: bool| {
        rig.journal.db().call(move |c| {
            c.execute("UPDATE slots SET leaving = ?1 WHERE name = 'fern'", [on])?;
            Ok(())
        })
    };
    // What a person gave its row says nothing of whether anybody is there to read it.
    rig.agents.give("fern", scopes(&["channels:read"]), &ada()).await.unwrap();
    let mut answers = vec![("it is there", architect_answers(&rig, &said).await)];
    leaving(true).await.unwrap();
    answers.push(("it is leaving", architect_answers(&rig, &said).await));
    leaving(false).await.unwrap();
    rig.agents.stop_as("fern", None, &ada()).await.unwrap();
    answers.push(("it was stopped", architect_answers(&rig, &said).await));
    rig.agents.ensure(SlotSpec { name: "fern".into(), ..Default::default() }, &ada()).await.unwrap();
    assert!(rig.agents.slot("fern").await.unwrap().active);
    answers.push(("it was brought in by hand", architect_answers(&rig, &said).await));
    rig.agents.invite(named("fern"), &ada()).await.unwrap();
    answers.push(("it was invited", architect_answers(&rig, &said).await));
    invited_again(&rig).await;
    answers.push(("it joined", architect_answers(&rig, &said).await));
    let expected = [
        ("it is there", false),
        ("it is leaving", true),
        ("it was stopped", true),
        ("it was brought in by hand", true),
        ("it was invited", true),
        ("it joined", false),
    ];
    assert_eq!(answers, expected, "whether the architect was asked");
}

/// How `door` answers of `name`: what came, or the kind and words of why not, with the name put aside.
async fn read(rig: &Rig, door: &str, name: &str, by: &Principal) -> Result<String, (ErrorKind, String)> {
    let came = match door {
        "try" => rig.agents.try_program_in(name, None, by).await.map(|tried| format!("{tried:?}")),
        _ => rig.agents.working(name, by).await.map(|working| working.to_string()),
    };
    came.map_err(|why| (why.kind, why.message.replace(name, "<name>")))
}

#[tokio::test]
async fn trying_one_and_reading_what_it_is_at_tell_nobody_that_a_hidden_agent_is_there() {
    let rig = Rig::new().await;
    local(&rig, true).await;
    let helper = SlotSpec {
        name: "helper".into(),
        adapter: Some("fake".into()),
        project: Some("shop".into()),
        ..Default::default()
    };
    rig.agents.ensure(helper, &ada()).await.unwrap();
    yard(&rig).await;
    let may = robin(&["yard"]);
    let may_not = Principal { scopes: scopes(&["channels:read"]), ..may.clone() };
    let mut differ = Vec::new();
    for (door, hidden) in [("try", "fern"), ("working", "fern"), ("working", "helper")] {
        for (by, kind) in [(&may, ErrorKind::NotFound), (&may_not, ErrorKind::Denied)] {
            let there = read(&rig, door, hidden, by).await;
            let missing = read(&rig, door, "nobody", by).await;
            if there != missing || !matches!(&missing, Err((said, _)) if *said == kind) {
                differ.push((door, hidden, there, missing));
            }
        }
    }
    assert!(differ.is_empty(), "these tell a hidden agent from a missing one: {differ:#?}");

    // Whoever opens its project is told what helps them, and the agent itself needs no right to read its own.
    let opens = robin(&["shop"]);
    let (_, why) = read(&rig, "try", "fern", &opens).await.unwrap_err();
    assert!(why.contains("is an external agent"), "{why}");
    read(&rig, "working", "helper", &opens).await.unwrap();
    let itself = rig.agents.slot("fern").await.unwrap().principal();
    assert!(!itself.can("agents:read"));
    read(&rig, "working", "fern", &itself).await.unwrap();
}
