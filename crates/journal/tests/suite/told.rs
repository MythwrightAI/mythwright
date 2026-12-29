//! Who an event may be handed to, by what it says hearing it takes
//! (`journal::told`): a table of cases, since everything that hands an
//! event to somebody asks this one question.

use std::sync::{Arc, Mutex};

use journal::Journal;
use kernel::{Event, ManualClock, Principal, PrincipalKind, Source};
use serde_json::json;

/// What was asked of whatever answers who is a member: of what, by whom
/// as an actor, holding what.
type Asked = (String, String, Vec<String>);

fn who(id: &str, scopes: &[&str]) -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: id.into(),
        name: id.into(),
        scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    }
}

fn taking(takes: Option<&str>) -> Event {
    let source = Source::actor("user:ada").taking(takes);
    Event { seq: 7, ts: 0, topic: "record.updated".into(), source, data: json!({ "id": "life-moods-1" }) }
}

async fn memory() -> Journal {
    Journal::memory(Arc::new(ManualClock::new())).await.unwrap()
}

#[tokio::test]
async fn an_event_is_handed_to_whoever_holds_what_it_takes_and_one_that_takes_nothing_to_anybody() {
    let journal = memory().await;
    // What the event takes, what somebody holds, and whether they are told.
    let cases: &[(Option<&str>, &[&str], bool)] = &[
        (None, &[], true),
        (None, &["blueprints:read"], true),
        (Some("private:journal"), &["private:journal"], true),
        (Some("private:journal"), &["private"], true),
        (Some("private:journal"), &["*"], true),
        (Some("private:journal"), &["private:letters"], false),
        (Some("private:journal"), &["projects", "records", "blueprints", "admin"], false),
        (Some("private:journal"), &[], false),
        (Some("private"), &["private:journal"], false),
        (Some("private"), &["private"], true),
    ];
    for (takes, holds, told) in cases {
        let (event, asks) = (taking(*takes), who("grace", holds));
        assert_eq!(journal.may_tell(&asks, &event), *told, "{takes:?} to whoever holds {holds:?}");
        // And the same of whoever is known only by what they held.
        assert_eq!(
            journal.may_tell_as("user:grace", &asks.scopes, &event),
            *told,
            "{takes:?} to whoever held {holds:?}"
        );
    }
}

#[tokio::test]
async fn what_is_kept_to_its_members_is_handed_to_nobody_until_something_answers_who_they_are() {
    let journal = memory().await;
    let event = taking(Some("member:ch_1"));
    // Nothing answers: nobody is told, whatever they hold.
    for holds in [&["*"][..], &["member"], &["member:ch_1"], &["private", "admin", "channels"], &[]] {
        assert!(!journal.may_tell(&who("grace", holds), &event), "told to whoever holds {holds:?}");
        assert!(!journal.may_tell(&Principal::system(), &event), "told to the system");
    }

    // Something answers: it is asked with what the thing is, who asks and
    // what they hold, each time, and its answer is the answer.
    let asked: Arc<Mutex<Vec<Asked>>> = Arc::default();
    journal.members_with(Arc::new({
        let asked = asked.clone();
        move |of, actor, held| {
            asked.lock().unwrap().push((of.to_string(), actor.to_string(), held.to_vec()));
            of == "ch_1" && actor == "user:grace"
        }
    }));
    assert!(journal.may_tell(&who("grace", &["channels:read"]), &event));
    assert!(!journal.may_tell(&who("ada", &["*"]), &event), "holding everything is not being a member");
    assert!(!journal.may_tell(&who("grace", &["channels:read"]), &taking(Some("member:ch_2"))));
    assert!(journal.may_tell_as("user:grace", &[], &event));
    assert_eq!(
        asked.lock().unwrap()[..2],
        [
            ("ch_1".to_string(), "user:grace".to_string(), vec!["channels:read".to_string()]),
            ("ch_1".to_string(), "user:ada".to_string(), vec!["*".to_string()]),
        ]
    );
    // It is not asked of what takes a scope, or nothing.
    let before = asked.lock().unwrap().len();
    assert!(journal.may_tell(&who("ada", &["private"]), &taking(Some("private:journal"))));
    assert!(journal.may_tell(&who("ada", &[]), &taking(None)));
    assert_eq!(asked.lock().unwrap().len(), before);

    // Said once: what is said a second time is not taken.
    journal.members_with(Arc::new(|_, _, _| true));
    assert!(!journal.may_tell(&who("ada", &["*"]), &event));
}

#[tokio::test]
async fn every_journal_of_a_factory_asks_the_one_thing_that_answers_who_is_a_member() {
    let factory = memory().await;
    factory.keeps_projects_in_memory().await.unwrap();
    // A project's journal made before anything answers, and one made after.
    let shop = factory.own("shop").await.unwrap();
    factory.members_with(Arc::new(|of, actor, _| of == "ch_1" && actor == "user:grace"));
    let life = factory.own("life").await.unwrap();
    // Each is a journal of its own, but where the suite is played with one
    // journal (`journal::apart`): there `own` gives the factory's, and what
    // is held below is that the one journal there is answers.
    if journal::apart() != Some(false) {
        assert!(!shop.db().is(factory.db()) && !life.db().is(factory.db()));
    }
    let event = taking(Some("member:ch_1"));
    for journal in [&factory, &shop, &life] {
        assert!(journal.may_tell(&who("grace", &[]), &event));
        assert!(!journal.may_tell(&who("ada", &["*"]), &event));
    }
}

#[tokio::test]
async fn whoever_answers_from_what_it_keeps_is_handed_the_one_memory_that_is_asked_however_often_it_says_so()
{
    type Kept = Mutex<Vec<&'static str>>;
    let answer = |kept: Arc<Kept>| -> journal::Members {
        Arc::new(move |_, actor, _| kept.lock().unwrap().contains(&actor))
    };
    let journal = memory().await;
    let event = taking(Some("member:ch_1"));
    let first = journal.members_from(Arc::new(Kept::new(vec!["user:grace"])), answer).unwrap();
    assert!(journal.may_tell(&who("grace", &[]), &event) && !journal.may_tell(&who("ada", &["*"]), &event));
    // Said again, with a memory of its own: what stands is handed back,
    // and what is changed there is what is asked.
    let again = journal.members_from(Arc::new(Kept::new(vec!["user:ada"])), answer).unwrap();
    assert!(Arc::ptr_eq(&first, &again));
    assert!(!journal.may_tell(&who("ada", &["*"]), &event), "the second memory answers nothing");
    again.lock().unwrap().push("user:ada");
    assert!(journal.may_tell(&who("ada", &[]), &event));
    // Nor does a plain saying take its place afterwards.
    journal.members_with(Arc::new(|_, _, _| false));
    assert!(journal.may_tell(&who("grace", &[]), &event));

    // Where something already answers from nothing, or from another kind
    // of thing, whoever asks is told so by being handed nothing.
    let plain = memory().await;
    plain.members_with(Arc::new(|_, _, _| true));
    assert!(plain.members_from(Arc::new(Kept::default()), answer).is_none());
    let other = memory().await;
    other.members_from(Arc::new(7usize), |_| Arc::new(|_, _, _| true)).unwrap();
    assert!(other.members_from(Arc::new(Kept::default()), answer).is_none());
    assert!(other.may_tell(&who("ada", &[]), &event), "what stood still answers");
}

#[tokio::test]
async fn what_is_one_actors_alone_is_handed_to_them_and_nobody_else_with_nothing_installed() {
    let journal = memory().await;
    let event = taking(Some(&kernel::principal::own("user:grace")));
    assert!(journal.may_tell(&who("grace", &[]), &event));
    assert!(journal.may_tell_as("user:grace", &[], &event));
    for (id, holds) in [("ada", &["*"][..]), ("ada", &["member:own:user:grace"]), ("grace-2", &["*"])] {
        assert!(!journal.may_tell(&who(id, holds), &event), "told to {id} holding {holds:?}");
    }
    assert!(!journal.may_tell(&Principal::system(), &event), "told to the system");
    // Whatever answers who is a member is not asked of it, and does not
    // answer for it.
    journal.members_with(Arc::new(|_, _, _| true));
    assert!(!journal.may_tell(&who("ada", &["*"]), &event));
    assert!(journal.may_tell(&who("grace", &[]), &event));
}

/// Somebody of the workspace `lab` and the project `shop`, and of nothing else.
fn of_lab() -> Principal {
    let opens =
        kernel::Opens::Only { projects: ["shop".to_string()].into(), workspaces: ["lab".to_string()].into() };
    Principal { opens, ..who("grace", &["*"]) }
}

fn said(topic: &str, data: serde_json::Value) -> Event {
    Event { seq: 7, ts: 0, topic: topic.into(), source: Source::actor("user:ada"), data }
}

/// Channels as they are said: one of `lab`, one of `home`, one of each of two projects.
async fn with_channels() -> Journal {
    let journal = memory().await;
    let made = journal.write(|writing| {
        for (id, project, workspace) in [
            ("ch_lab", None, Some("lab")),
            ("ch_home", None, Some("home")),
            ("ch_shop", Some("shop"), None),
            ("ch_yard", Some("yard"), None),
        ] {
            let created = json!({ "channel": id, "name": format!("{id}-talk"), "project": project });
            writing.say_here("channel.created", Source::default(), created)?;
            if let Some(workspace) = workspace {
                let placed = json!({ "channel": id, "name": format!("{id}-talk"), "project": null, "workspace": workspace });
                writing.say_here("channel.placed", Source::default(), placed)?;
            }
        }
        Ok(())
    });
    made.await.unwrap();
    journal
}

#[tokio::test]
async fn what_is_said_of_a_channel_is_told_to_whoever_opens_what_the_channel_is_of_now() {
    let journal = with_channels().await;
    let grace = of_lab();
    let heard = |journal: &Journal, channel: &str, project: Option<&str>| {
        let event =
            said("channel.message", json!({ "channel": channel, "project": project, "body": "words" }));
        assert!(journal.may_tell(&who("ada", &[]), &event), "whoever opens everything is told of {channel}");
        journal.may_tell(&grace, &event)
    };
    for (channel, told) in [("ch_lab", true), ("ch_home", false), ("ch_shop", true), ("ch_yard", false)] {
        assert_eq!(heard(&journal, channel, None), told, "{channel}, whose event says no project");
    }
    assert!(!heard(&journal, "ch_nowhere", None), "a channel nobody knows is kept back");
    // Moved, it is asked for as it is now, whatever an event from before says.
    let placed = json!({ "channel": "ch_shop", "name": "talk", "project": null, "workspace": "home" });
    journal.write(|writing| writing.say_here("channel.placed", Source::default(), placed)).await.unwrap();
    assert!(!heard(&journal, "ch_shop", Some("shop")), "said while it was shop's, and it is home's now");
    // One removed is told of for as long as it is remembered, and its name is another's to have.
    let gone = json!({ "channel": "ch_lab", "name": "ch_lab-talk" });
    journal.emit_here("channel.removed", Source::default(), gone.clone()).await.unwrap();
    assert!(journal.may_tell(&grace, &said("channel.removed", gone)));
    // And where nothing remembers it, by the workspace it says it was of.
    journal.channels_are([]);
    for (workspace, told) in [("lab", true), ("home", false)] {
        let gone = json!({ "channel": "ch_lab", "workspace": workspace });
        assert_eq!(journal.may_tell(&grace, &said("channel.removed", gone)), told, "{workspace}");
    }
}

#[tokio::test]
async fn where_a_channel_is_placed_is_known_before_anybody_is_told_of_what_was_said_with_it() {
    let journal = memory().await;
    let mut live = journal.live();
    // As a channel is made: who joined it is said before it is.
    let made = journal.write(|writing| {
        writing.say_here(
            "channel.joined",
            Source::default(),
            json!({ "channel": "ch_1", "member": "user:ada" }),
        )?;
        writing.say_here(
            "channel.created",
            Source::default(),
            json!({ "channel": "ch_1", "name": "one" }),
        )?;
        let placed = json!({ "channel": "ch_1", "name": "one", "workspace": "lab" });
        writing.say_here("channel.placed", Source::default(), placed)
    });
    made.await.unwrap();
    for topic in ["channel.joined", "channel.created", "channel.placed"] {
        let event = live.recv().await.unwrap();
        assert_eq!(event.topic, topic);
        assert!(journal.may_tell(&of_lab(), &event), "{topic}");
    }
    // What is not kept is not known either.
    let lost: kernel::Result<_> = journal
        .write(|writing| {
            let placed = json!({ "channel": "ch_1", "name": "one", "workspace": "home" });
            writing.say_here("channel.placed", Source::default(), placed)?;
            Err::<(), _>(rusqlite::Error::QueryReturnedNoRows)
        })
        .await;
    assert!(lost.is_err());
    assert!(journal.may_tell(&of_lab(), &said("channel.message", json!({ "channel": "ch_1" }))));
}

#[tokio::test]
async fn a_channel_of_no_project_and_no_workspace_is_there_for_whoever_opens_everything_until_it_is_placed() {
    let journal = memory().await;
    let created = json!({ "channel": "ch_1", "name": "one" });
    journal.emit_here("channel.created", Source::default(), created.clone()).await.unwrap();
    for event in [said("channel.message", json!({ "channel": "ch_1" })), said("channel.created", created)] {
        assert!(!journal.may_tell(&of_lab(), &event), "{}: nobody let her in to it", event.topic);
        assert!(journal.may_tell(&who("ada", &[]), &event), "{}", event.topic);
    }
    assert_eq!(journal.opens_channel(&of_lab().opens, "ch_1"), None);
    let placed = json!({ "channel": "ch_1", "name": "one", "workspace": "lab" });
    journal.emit_here("channel.placed", Source::default(), placed).await.unwrap();
    assert!(journal.may_tell(&of_lab(), &said("channel.message", json!({ "channel": "ch_1" }))));
    assert_eq!(journal.opens_channel(&of_lab().opens, "ch_1"), Some(true));
}

#[tokio::test]
async fn a_conversation_is_its_peoples_wherever_it_is_listed_until_it_is_opened_as_a_channel() {
    let journal = memory().await;
    journal.members_with(Arc::new(|of, actor, _| of == "ch_1" && actor == "user:grace"));
    let begun = journal.write(|writing| {
        let created = json!({ "channel": "ch_1", "name": "ch_1", "conversation": true });
        writing.say_here("channel.created", Source::default(), created)?;
        let placed = json!({ "channel": "ch_1", "name": "ch_1", "workspace": "home" });
        writing.say_here("channel.placed", Source::default(), placed)
    });
    begun.await.unwrap();
    let mut event = said("channel.message", json!({ "channel": "ch_1", "body": "words" }));
    event.source = event.source.taking(Some("member:ch_1"));
    let bo = Principal { id: "bo".into(), ..of_lab() };
    assert!(journal.may_tell(&of_lab(), &event), "Grace is in it, and in no workspace it is listed in");
    assert!(!journal.may_tell(&bo, &event), "Bo is not");
    let opened = json!({ "channel": "ch_1", "name": "ch_1", "conversation": false });
    journal.write(|writing| writing.say_here("channel.kept", Source::default(), opened)).await.unwrap();
    assert!(!journal.may_tell(&of_lab(), &event), "a workspace's own channel now, read by its members");
}

#[tokio::test]
async fn an_agents_turn_that_answers_in_a_channel_is_told_to_whoever_opens_the_channel_and_its_project() {
    let journal = with_channels().await;
    // The project its agent is of, the channel it answers in, and whether Grace is told.
    let cases = [
        (None, Some("ch_lab"), true),
        (None, Some("ch_home"), false),
        (None, Some("#ch_home-talk"), false),
        (None, Some("ch_lab-talk"), true),
        (Some("shop"), Some("ch_home"), false),
        (Some("shop"), Some("ch_lab"), true),
        (Some("yard"), Some("ch_lab"), false),
        (Some("shop"), Some("ch_nowhere"), false),
        (Some("shop"), None, true),
        (None, None, true),
    ];
    for topic in ["agent.turn.queued", "agent.output"] {
        for (project, channel, told) in cases {
            let event = said(topic, json!({ "project": project, "channel": channel, "about": "words" }));
            assert_eq!(journal.may_tell(&of_lab(), &event), told, "{topic} of {project:?} in {channel:?}");
            let whose = journal.whose(&event);
            assert_eq!(journal.may_tell_of(&of_lab(), &event, &whose), told, "{topic}, read before");
        }
    }
    // A blueprint's own event may call something `channel` that is none of these.
    let theirs = said("shop.released", json!({ "project": "shop", "channel": "beta" }));
    assert!(journal.may_tell(&of_lab(), &theirs));
}

#[tokio::test]
async fn a_name_said_that_was_an_agents_is_told_to_whoever_opens_where_it_was_said_and_the_agents_project() {
    let journal = with_channels().await;
    // Where it was said, whose the agent is, and whether Grace, who opens `shop` and `lab`, is told.
    let cases = [
        (json!({ "project": "shop", "agent_project": "shop" }), true),
        (json!({ "project": "shop" }), true),
        (json!({ "project": "shop", "agent_project": "yard" }), false),
        (json!({ "project": "yard", "agent_project": "shop" }), false),
        (json!({ "workspace": "lab" }), true),
        (json!({ "workspace": "lab", "agent_project": "yard" }), false),
    ];
    for (data, told) in cases {
        let event = said("agent.named", data.clone());
        assert_eq!(journal.may_tell(&of_lab(), &event), told, "{data}");
        assert_eq!(
            journal.may_tell_of(&of_lab(), &event, &journal.whose(&event)),
            told,
            "{data}, read before"
        );
        assert!(journal.may_tell(&who("ada", &[]), &event), "whoever opens everything is told: {data}");
    }
    // What a blueprint calls so in an event of its own is its own word.
    let theirs = said("shop.released", json!({ "project": "shop", "agent_project": "yard" }));
    assert!(journal.may_tell(&of_lab(), &theirs));
}

#[tokio::test]
async fn an_event_that_says_nothing_of_what_it_is_of_is_kept_back_unless_it_is_listed_as_the_factorys() {
    let journal = memory().await;
    let grace = of_lab();
    let tells = |topic: &str, data| journal.may_tell(&grace, &said(topic, data));
    assert!(tells("system.started", json!({})) && tells("client.updated", json!({})));
    assert!(!tells("channel.message", json!({ "body": "words" })), "it forgot its channel");
    assert!(!tells("deploy.done", json!({ "body": "words" })), "nobody said whose it is");
    assert!(journal.may_tell(&who("ada", &[]), &said("deploy.done", json!({}))));
    // What says a workspace is its members'.
    assert!(tells("workspace.renamed", json!({ "workspace": "lab", "name": "Lab 2" })));
    assert!(!tells("workspace.renamed", json!({ "workspace": "home", "name": "Home 2" })));
    // What is said to somebody alone is theirs, listed or not, and whatever it says.
    let mut hers = said("clock.kept", json!({ "workspace": "home" }));
    hers.source = hers.source.taking(Some(&kernel::principal::own("user:grace")));
    assert!(journal.may_tell(&grace, &hers));
    // And what is kept to those who are of something is told to them, who are asked for, and to nobody else.
    journal.members_with(Arc::new(|of, actor, _| of == "inbox:user:grace" && actor == "user:grace"));
    for (box_of, told) in [("inbox:user:grace", true), ("inbox:user:hal", false)] {
        let mut line = said("inbox.told", json!({ "line": "in_1" }));
        line.source = line.source.taking(Some(&format!("member:{box_of}")));
        assert_eq!(journal.may_tell(&grace, &line), told, "{box_of}");
    }
    // Of what is said in a channel she does not open, her inbox tells her nothing either, but that she is invited.
    let placed = with_channels().await;
    placed.members_with(Arc::new(|of, actor, _| of == "inbox:user:grace" && actor == "user:grace"));
    for (kind, place, channel, told) in [
        ("named", "ch_lab", Some("ch_lab"), true),
        ("named", "ch_home", Some("ch_home"), false),
        ("invited", "ch_home", None, true),
        ("commented", "shop-1", None, true),
    ] {
        let line = json!({ "line": "in_1", "kind": kind, "place": place, "channel": channel });
        let mut line = said("inbox.told", line);
        line.source = line.source.taking(Some("member:inbox:user:grace"));
        assert_eq!(placed.may_tell(&grace, &line), told, "{kind} of {place}");
    }
    // What was kept of an event that is no longer in hand is asked for what hearing it took, and by nothing else.
    let may_take = |takes| placed.may_take("user:grace", &["channels:read".into()], takes);
    assert!(may_take(None) && may_take(Some("channels:read")) && may_take(Some("member:inbox:user:grace")));
    assert!(!may_take(Some("private:hr")) && !may_take(Some("member:inbox:user:hal")));
    // A file taken off a message, or a channel, in the Trash is told as the channel is.
    assert!(!tells("trash.put", json!({ "id": "t", "kind": "channel", "thing": "ch_9", "channel": "ch_9" })));
    assert!(tells("trash.put", json!({ "id": "t", "kind": "emoji", "thing": "shipit" })));
    assert!(!tells("trash.gone", json!({ "id": "t", "channel": "ch_9", "workspace": "home" })));
    assert!(tells("trash.gone", json!({ "id": "t", "channel": "ch_9", "workspace": "lab" })));
    // A process that said it answers for it, where it says nothing itself.
    journal.opened_with(journal::Opened {
        actor: Arc::new(|_| kernel::Opens::nothing()),
        process: Arc::new(|process| match process {
            "in_shop" => Some(Some("shop".into())),
            "in_yard" => Some(Some("yard".into())),
            "of_none" => Some(None),
            _ => None,
        }),
    });
    for (process, told) in [("in_shop", true), ("in_yard", false), ("of_none", true), ("gone", false)] {
        let event = Event { source: Source::process(process), ..said("deploy.done", json!({})) };
        assert_eq!(journal::by_process(&event), Some(process));
        assert_eq!(journal.may_tell(&grace, &event), told, "{process}");
    }
}

#[test]
fn everything_listed_as_the_factorys_says_why_and_no_channel_event_is_but_the_two_that_have_none() {
    for (at, (topic, why)) in journal::FACTORYS.iter().enumerate() {
        assert!(why.len() > 20, "{topic} says why");
        let also = journal::FACTORYS.iter().skip(at + 1).find(|(other, _)| other.starts_with(topic));
        assert!(also.is_none(), "{also:?} is listed under {topic} already");
    }
    let of_channels: Vec<_> = journal::FACTORYS
        .iter()
        .map(|(topic, _)| *topic)
        .filter(|topic| topic.starts_with("channel"))
        .collect();
    assert_eq!(of_channels, ["channel.limits", "channel.speaker_held"]);
    assert!(!journal::factorys("channel.limits.other") && !journal::factorys("systems.started"));
}
