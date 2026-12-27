//! A local root replaces the ordinary listener only while it holds the place.
use super::{Rig, SlotSpec, ada, invited_again, listener, local, own};
use agents::paired::{Place, channel_scopes};

/// Each way a root agent goes.
const WAYS: [&str; 6] = ["leave", "stop", "remove", "invite", "move", "ensure"];

async fn move_fern(rig: &Rig, ensure: bool, project: &str) -> kernel::Result<agents::Slot> {
    let project = Some(project.to_owned());
    if ensure {
        rig.agents.ensure(SlotSpec { name: "fern".into(), project, ..Default::default() }, &ada()).await
    } else {
        rig.agents.move_to("fern", project, &ada(), &rig.engine).await
    }
}

async fn goes(rig: &Rig, how: &str, place: Place) {
    let who = rig.agents.slot("fern").await.unwrap().principal();
    match how {
        "leave" => rig.agents.change_team(place, "digest".into(), &who, "leave").await.unwrap(),
        "stop" => drop(rig.agents.stop_as("fern", None, &ada()).await.unwrap()),
        "remove" => drop(rig.agents.remove("fern", &ada(), &rig.engine, false).await.unwrap()),
        "invite" => drop(invited_again(rig).await),
        "move" => drop(rig.agents.move_to("fern", None, &ada(), &rig.engine).await.unwrap()),
        _ => {
            rig.studio.projects.create("Yard", None, &ada()).await.unwrap();
            move_fern(rig, true, "yard").await.unwrap();
        }
    }
    assert!(rig.agents.paired("digest").await.is_err(), "{how}");
}

/// `moss` let in to the project beside whoever was there, and made its root.
async fn succeeds(rig: &Rig, was: Place) {
    let next = Place { name: "moss".into(), revision: 2, root: false, ..was };
    rig.agents.change_team(next, "new".into(), &ada(), "join").await.unwrap();
    let next = Place { root: true, ..rig.agents.paired("new").await.unwrap() };
    rig.agents.change_team(next, "new".into(), &ada(), "promote").await.unwrap();
}

/// Waits until everything said so far was heard, by naming the architect.
async fn heard(rig: &Rig) {
    let last = rig.say("@helper last").await;
    rig.event("agent.turn.queued", |e| e.data["reply_to"] == last.id).await;
}

/// Whether the architect was given a turn for `message`.
async fn asked(rig: &Rig, message: &str) -> usize {
    rig.events("agent.turn.queued").await.iter().filter(|e| e.data["reply_to"] == message).count()
}

/// The one line that says `fern` has gone.
async fn notice(rig: &Rig) -> String {
    let lines = rig.transcript().await;
    let mut said = lines.iter().filter(|line| line.contains("fern is no longer this project's root agent"));
    let first = said.next().unwrap_or_else(|| panic!("{lines:?}"));
    assert!(said.next().is_none(), "{lines:?}");
    first.clone()
}

async fn architect(rig: &Rig) {
    let role = Some("architect".to_string());
    rig.agents.ensure(SlotSpec { name: "helper".into(), role, ..Default::default() }, &ada()).await.unwrap();
}

#[tokio::test]
async fn moving_back_cannot_restore_a_place() {
    for ensure in [false, true] {
        for root in [true, false] {
            let rig = Rig::new().await;
            let place = local(&rig, root).await;
            assert!(move_fern(&rig, ensure, "missing").await.is_err());
            move_fern(&rig, ensure, "shop").await.unwrap();
            assert_eq!(rig.agents.paired("digest").await.unwrap(), place);
            assert!(rig.events("agent.root.ended").await.is_empty());
            rig.studio.projects.create("Yard", None, &ada()).await.unwrap();
            for project in ["yard", "shop"] {
                move_fern(&rig, ensure, project).await.unwrap();
                assert!(rig.agents.paired("digest").await.is_err());
                let team = rig.agents.team("shop").await.unwrap();
                assert!(team["root"].is_null() && team["scopes"].is_null());
                assert_eq!(team["revision"], 2);
                assert_eq!(rig.events("agent.root.ended").await.len(), usize::from(root));
            }
        }
    }
}

#[tokio::test]
async fn an_invitation_credential_survives_a_move() {
    let rig = Rig::new().await;
    rig.agent("helper", "fake").await;
    let token = invited_again(&rig).await;
    rig.studio.projects.create("Yard", None, &ada()).await.unwrap();
    for (ensure, project) in [(true, "shop"), (false, "yard")] {
        move_fern(&rig, ensure, project).await.unwrap();
        assert_eq!(rig.studio.identity.authenticate(&token).await.unwrap().id, "fern");
    }
}

#[tokio::test]
async fn the_architect_hears_once_after_each_way_a_root_goes() {
    for how in WAYS {
        let mut rig = Rig::new().await;
        let place = local(&rig, true).await;
        architect(&rig).await;
        let before = rig.journal.now().kept();
        goes(&rig, how, place).await;
        listener(&rig, true).await;
        rig.turns_finished(2).await;
        // Replay from before the notice as if the daemon stopped before saving its cursor.
        rig.stop();
        rig.journal.kv_set("agents", "cursor", &before).await.unwrap();
        rig.start().await;
        heard(&rig).await;
        assert_eq!(rig.events("agent.turn.queued").await.len(), 3, "{how}");
        let said = notice(&rig).await;
        assert!(said.contains("The architect, helper, answers"), "{how}: {said}");
        // What is there to run first, the button only where a client has it.
        let command = format!("`{} agent root shop <name>`", brand::CLI);
        let (runs, button) = (said.find(&command), said.find("**Make root agent**"));
        assert!(runs.is_some() && runs < button, "{how}: {said}");
    }
}

#[tokio::test]
async fn a_thread_with_a_root_that_has_gone_is_the_architects() {
    for how in WAYS {
        let rig = Rig::new().await;
        let place = local(&rig, true).await;
        let mut fern = rig.agents.slot("fern").await.unwrap().principal();
        fern.scopes = channel_scopes();
        let said = rig.studio.channels.post("shop", &fern, "I will look", None).await.unwrap();
        let under = studio::Place { thread: Some(&said.id), ..Default::default() };
        // While it is there, what is said under its words is for it alone.
        let mine = rig.studio.channels.post_at("shop", &ada(), "Thank you", under).await.unwrap();
        heard(&rig).await;
        assert_eq!(asked(&rig, &mine.id).await, 0, "{how}");
        goes(&rig, how, place).await;
        let under = studio::Place { thread: Some(&said.id), ..Default::default() };
        let threaded = rig.studio.channels.post_at("shop", &ada(), "And now?", under).await.unwrap();
        let answering = rig.studio.channels.post("shop", &ada(), "What did you find?", Some(&said.id)).await;
        heard(&rig).await;
        for message in [threaded.id, answering.unwrap().id] {
            assert_eq!(asked(&rig, &message).await, 1, "{how}");
        }
    }
}

#[tokio::test]
async fn the_notice_says_when_nobody_listens() {
    let rig = Rig::new().await;
    local(&rig, true).await;
    rig.studio.channels.leave(&own(), "shop", "agent:helper").await.unwrap();
    rig.agents.stop_as("fern", None, &ada()).await.unwrap();
    listener(&rig, false).await;
    assert!(notice(&rig).await.contains("No agent answers"));
}

#[tokio::test]
async fn a_root_that_goes_while_nothing_hears_is_said_once_as_the_daemon_starts() {
    for chosen in [false, true] {
        let mut rig = Rig::new().await;
        let place = local(&rig, true).await;
        rig.stop();
        goes(&rig, "stop", place.clone()).await;
        if chosen {
            succeeds(&rig, place).await;
        }
        for _ in 0..2 {
            rig.start().await;
            heard(&rig).await;
            let said = notice(&rig).await;
            assert_eq!(said.contains("helper answers"), !chosen, "{said}");
            assert_eq!(said.contains("moss is now"), chosen, "{said}");
            rig.stop();
        }
    }
}

#[tokio::test]
async fn a_root_whose_card_is_in_the_trash_is_listened_for_by_the_architect_until_it_is_back() {
    let rig = Rig::new().await;
    rig.agent("helper", "fake").await;
    let card = rig.studio.board.add("shop", "One", "", None, vec![], &ada()).await.unwrap();
    let place = Place {
        name: "fern".into(),
        project: "shop".into(),
        channel: None,
        card: Some(card.id.clone()),
        root: false,
        revision: 0,
        created: 0,
        scopes: vec!["board:read".into()],
    };
    rig.agents.change_team(place, "digest".into(), &ada(), "join").await.unwrap();
    let channel = Some(rig.studio.channels.get(&own(), "shop").await.unwrap().id);
    let place = rig.agents.paired("digest").await.unwrap();
    let place = Place { root: true, channel, scopes: channel_scopes(), ..place };
    rig.agents.change_team(place, "digest".into(), &ada(), "promote").await.unwrap();
    let trash = trash::Trash::of(&rig.studio, &rig.journal);
    let id = rig.studio.board.remove(&card.id, &ada()).await.unwrap().trash.unwrap();
    for (restored, turns) in [(false, 1), (true, 0)] {
        if restored {
            trash.restore(&id, false, &ada()).await.unwrap();
        }
        let question = rig.say("Who is here?").await;
        heard(&rig).await;
        assert_eq!(asked(&rig, &question.id).await, turns, "{restored}");
    }
    assert!(rig.events("agent.root.ended").await.is_empty());
}

#[tokio::test]
async fn a_chosen_successor_alone_hears_the_next_message() {
    let rig = Rig::new().await;
    let place = local(&rig, true).await;
    listener(&rig, false).await;
    rig.agents.stop_as("fern", None, &ada()).await.unwrap();
    let question = rig.say("Before promotion [gate:answer]").await;
    heard(&rig).await;
    assert_eq!(asked(&rig, &question.id).await, 1);
    rig.fake.saw(2).await;
    succeeds(&rig, place).await;
    let after = rig.say("After promotion").await;
    heard(&rig).await;
    assert_eq!(asked(&rig, &after.id).await, 0);
    assert_eq!(rig.events("agent.turn.queued").await.len(), 4);
    // What the architect had in hand is finished by it.
    rig.fake.open("answer");
    assert!(rig.turns_finished(4).await.iter().all(|turn| turn.data["ok"] == true));
    let mut who = rig.agents.slot("moss").await.unwrap().principal();
    who.scopes = channel_scopes();
    let lines = rig.studio.channels.inbox.list(&who, false).await.unwrap();
    let told: Vec<_> = lines.iter().filter(|line| line.why == "heard").map(|line| &line.about).collect();
    assert_eq!(told, [&after.id]);
}
