//! An agent named in words by somebody who is not shown it (`agents::found`, card 1904): in a channel, on a page and on
//! a card, it is taken for a name nobody has. Nothing is said back, nobody is brought in, no box holds anything and no
//! turn is asked for. And what a card shows of one that is on it (`agents::seenon`).
//!
//! Hazel opens `yard` alone. `helper`, which this factory starts, and `walls`, from outside, are of `shop`, and open
//! `yard` too, so that nothing but whose they are is what keeps them from her. Ada owns the factory.

use agents::SlotSpec;
use agents::external::Invite;
use kernel::Principal;
use serde_json::{Map, Value, json};
use studio::{Changes, PARENT};

use crate::plan::{plan, step as step_of};
use crate::{Rig, ada, own};

const HIDDEN: [&str; 2] = ["helper", "walls"];
const NOBODY: &str = "nobody";
/// What says that `helper` was refused her, in words that name nothing she does not open.
pub(crate) const REFUSED: &str = "helper was not asked: `helper` opens projects you do not open, and is asked only \
                                  by whoever opens everything it does";

/// The places somebody names an agent in words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Place {
    Channel,
    Page,
    Card,
}
const PLACES: [Place; 3] = [Place::Channel, Place::Page, Place::Card];

/// The factory, with Hazel as she is signed in.
pub(crate) async fn played() -> (Rig, Principal) {
    let rig = Rig::holding(crate::kept::walls()).await;
    rig.agent("helper", "fake").await;
    let (studio, identity) = (&rig.studio, &rig.studio.identity);
    studio.projects.create("Yard", None, &ada()).await.unwrap();
    let columns = studio::board::DEFAULT_COLUMNS.iter().map(|column| column.to_string()).collect();
    studio.board.make("yard", columns, studio::Store::Local, None, &ada()).await.unwrap();
    let asked = Invite {
        name: "walls".into(),
        project: Some("shop".into()),
        scopes: Some(["inbox", "channels", "board", "records"].map(String::from).to_vec()),
        ..Invite::default()
    };
    let invitation = rig.agents.invite(asked, &ada()).await.unwrap().invitation;
    rig.agents.join(&invitation).await.unwrap();
    let digger = SlotSpec {
        name: "digger".into(),
        adapter: Some("fake".into()),
        project: Some("yard".into()),
        ..SlotSpec::default()
    };
    rig.agents.ensure(digger, &ada()).await.unwrap();
    // The rig's people own the factory: Hazel is a member of it, named on the yard.
    let made = "INSERT INTO accounts (id, email, name, role, tier, created) \
                VALUES ('hazel', 'hazel@example.com', 'Hazel', 'member', 'free', 0)";
    rig.journal.db().call(move |connection| connection.execute(made, [])).await.unwrap();
    for member in ["user:hazel", "agent:helper", "agent:walls"] {
        identity.name_member("yard", member, &ada()).await.unwrap();
    }
    // What is told in a box, and what an event is of, go by who opens what, as in a factory.
    let opener = identity.opener();
    rig.journal.opened_with(journal::Opened {
        actor: std::sync::Arc::new(move |actor| opener.opens_of_actor(actor)),
        process: std::sync::Arc::new(|_| None),
    });
    topics::Topics::open(&rig.journal, studio).await.unwrap();
    let fields = json!({
        "title": { "type": "text", "required": true }, "body": { "type": "document" },
        "status": { "type": "choice", "of": ["open", "answered", "closed", "standing"] },
        "answer": { "type": "text", "quiet": true }, "summary": { "type": "document" }, "followers": { "type": "list", "quiet": true, "hidden": true },
        "workspace": { "type": "text", "quiet": true, "hidden": true },
        "project": { "type": "text", "quiet": true, "hidden": true },
    });
    let spec = studio::collections::Spec::read(&fields, &Value::Null, None).unwrap().modelled(Some("topic"));
    let spec = spec.with_history(&json!(["record.*", "topic.*"])).unwrap();
    studio.collections.ensure("@", "topics", spec, None, &ada()).await.unwrap();
    let hazel = identity.holder("user:hazel").await.unwrap().unwrap();
    assert!(hazel.opens("yard") && !hazel.opens("shop"));
    (rig, hazel)
}

/// A place of the yard made anew: its id.
pub(crate) async fn made(rig: &Rig, place: Place, title: &str) -> String {
    let studio = &rig.studio;
    match place {
        Place::Channel => studio.channels.create(title, Some("yard"), "", &ada()).await.unwrap().id,
        Place::Page => {
            let topics = topics::Topics::new(rig.journal.clone(), studio.clone(), None);
            let page = topics.make(title, "", (None, Some("yard")), (None, true), &ada()).await.unwrap();
            page["id"].as_str().unwrap().to_string()
        }
        Place::Card => studio.board.add("yard", title, "", None, Vec::new(), &ada()).await.unwrap().id,
    }
}

pub(crate) async fn say(
    rig: &Rig,
    (place, id): (Place, &str),
    by: &Principal,
    words: &str,
    answers: Option<u64>,
) {
    match place {
        Place::Channel => drop(rig.studio.channels.post(id, by, words, None).await.unwrap()),
        _ => drop(rig.studio.records.reply(id, words, answers, by, None).await.unwrap()),
    }
}

/// What was said in a place, each by whom, and as an answer to what.
pub(crate) async fn said(rig: &Rig, (place, id): (Place, &str)) -> Vec<(u64, String, String)> {
    if place == Place::Channel {
        let all = rig.studio.channels.messages(&own(), id, None, 100).await.unwrap();
        return all.into_iter().map(|one| (0, one.author, one.body)).collect();
    }
    let lines = rig.studio.record_history(id).await.unwrap().into_iter();
    let lines = lines.filter(|line| line.topic == studio::records::COMMENTED);
    let text =
        |line: &studio::history::Line, key: &str| line.data[key].as_str().unwrap_or_default().to_string();
    lines.map(|line| (line.seq, text(&line, "by"), text(&line, "body"))).collect()
}

/// Has everything said in a place so far heard: Ada names an agent of the yard there, and what comes of it is waited
/// for, since what is said in one place is heard in the order it was said.
pub(crate) async fn heard(rig: &Rig, (place, id): (Place, &str)) {
    let mut named = rig.from_now("agent.named");
    say(rig, (place, id), &ada(), "@digger is it dug?", None).await;
    crate::soon("what names digger to be heard", async {
        while named.next().await.unwrap().data["slot"] != "digger" {}
    })
    .await;
}

/// The bodies of what the factory said in a place of the agent `name`.
pub(crate) async fn answers(rig: &Rig, at: (Place, &str), name: &str) -> Vec<String> {
    let all = said(rig, at).await.into_iter().map(|(_, _, body)| body);
    all.filter(|body| body.starts_with(&format!("{name} "))).collect()
}

/// Everything that came of `name` being named: what was said of it, who is in the channel, what its box holds, its turns
/// and what is kept of its being named.
async fn came(rig: &Rig, at: (Place, &str), name: &str) -> Value {
    let boxed = Principal {
        scopes: vec!["*".into()],
        opens: kernel::Opens::Every,
        id: name.into(),
        kind: kernel::PrincipalKind::Agent,
        ..ada()
    };
    let members = match at.0 {
        Place::Channel => {
            let members = rig.studio.channels.get(&own(), at.1).await.unwrap().members;
            members.into_iter().filter(|one| one.actor == format!("agent:{name}")).count()
        }
        _ => 0,
    };
    let named =
        rig.events("agent.named").await.into_iter().filter(|event| event.data["slot"] == name).count();
    json!({
        "said": answers(rig, at, name).await,
        "in it": members,
        "boxed": rig.studio.channels.inbox.list(&boxed, true).await.unwrap().len(),
        "turns": rig.agents.turns(name, 10).await.unwrap().len(),
        "kept": named,
    })
}

#[tokio::test]
async fn an_agent_somebody_is_not_shown_named_in_words_is_a_name_nobody_has_wherever_it_is_written() {
    let (rig, hazel) = played().await;
    for place in PLACES {
        for name in [NOBODY, "helper", "walls"] {
            let id = made(&rig, place, &format!("beds-{name}")).await;
            let at = (place, id.as_str());
            say(&rig, at, &hazel, &format!("@{name} who has the till?"), None).await;
            heard(&rig, at).await;
            let none = json!({ "said": [], "in it": 0, "boxed": 0, "turns": 0, "kept": 0 });
            assert_eq!(came(&rig, at, name).await, none, "{name}, {place:?}");
            // Hazel's words, Ada's, and what came of Ada's.
            let others = said(&rig, at).await.into_iter().filter(|(_, by, body)| {
                !["user:hazel", "user:ada", "agent:digger"].contains(&by.as_str())
                    && !body.starts_with("digger ")
            });
            assert_eq!(others.count(), 0, "{name}, {place:?}");
        }
    }
}

#[tokio::test]
async fn whoever_is_shown_an_agent_names_it_as_before_and_what_came_of_it_is_said() {
    let (rig, hazel) = played().await;
    for place in PLACES {
        let id = made(&rig, place, "beds").await;
        let at = (place, id.as_str());
        for name in HIDDEN {
            say(&rig, at, &ada(), &format!("@{name} who has the till?"), None).await;
        }
        heard(&rig, at).await;
        let (helper, walls) = (came(&rig, at, "helper").await, came(&rig, at, "walls").await);
        assert!(helper["kept"].as_u64() > Some(0) && walls["boxed"].as_u64() > Some(0), "{helper} {walls}");
        if place == Place::Channel {
            assert_eq!((&helper["in it"], &helper["turns"]), (&json!(1), &json!(1)), "{helper}");
        }
    }
    // And Hazel an agent of her own project.
    let id = made(&rig, Place::Channel, "hers").await;
    say(&rig, (Place::Channel, &id), &hazel, "@digger is it dug?", None).await;
    let asked = rig.event("agent.named", |event| event.data["by"] == "user:hazel").await;
    assert_eq!((&asked.data["slot"], &asked.data["asked"]), (&json!("digger"), &json!(true)));
}

#[tokio::test]
async fn an_agent_in_the_channel_already_is_named_there_by_anybody_and_refused_in_words_that_name_no_project()
{
    let (rig, hazel) = played().await;
    let id = made(&rig, Place::Channel, "beds").await;
    let at = (Place::Channel, id.as_str());
    for name in HIDDEN {
        rig.agents.bring_in(&id, name, &ada()).await.unwrap();
    }
    say(&rig, at, &hazel, "@helper @walls who has the till?", None).await;
    heard(&rig, at).await;
    let helper = came(&rig, at, "helper").await;
    assert_eq!((&helper["in it"], &helper["turns"]), (&json!(1), &json!(0)), "it stays, and is not asked");
    let note = helper["said"][0].as_str().unwrap();
    assert!(note.starts_with(REFUSED) && !note.contains("shop"), "{note}");
    let walls = came(&rig, at, "walls").await;
    assert_eq!((&walls["in it"], &walls["boxed"]), (&json!(1), &json!(1)), "it is told, as anybody there is");
    // What is said of its being named says whose it is, and is heard by whoever opens that.
    let named =
        rig.events("agent.named").await.into_iter().find(|event| event.data["slot"] == "helper").unwrap();
    assert_eq!(named.data["agent_project"], "shop");
    assert!(rig.journal.may_tell(&ada(), &named) && !rig.journal.may_tell(&hazel, &named));
}

#[tokio::test]
async fn an_agent_that_said_something_on_a_page_or_a_card_is_named_there_by_whoever_reads_its_name() {
    let (rig, hazel) = played().await;
    let helper = rig.agents.slot("helper").await.unwrap().principal();
    let helper = Principal { scopes: vec!["*".into()], opens: kernel::Opens::Every, ..helper };
    for place in [Place::Page, Place::Card] {
        let id = made(&rig, place, "beds").await;
        let at = (place, id.as_str());
        say(&rig, at, &helper, "I have the till.", None).await;
        let its = said(&rig, at).await[0].0;
        say(&rig, at, &hazel, "@helper where is it?", Some(its)).await;
        heard(&rig, at).await;
        let notes = answers(&rig, at, "helper").await;
        assert_eq!(notes.len(), 1, "{place:?}: {notes:?}");
        assert!(notes[0].starts_with(REFUSED) && !notes[0].contains("shop"), "{notes:?}");
    }
}

#[tokio::test]
async fn a_person_called_what_a_hidden_agent_is_is_not_answered_as_that_agent() {
    let (rig, hazel) = played().await;
    let called = "UPDATE accounts SET name = 'helper' WHERE id = 'hazel'";
    rig.journal.db().call(move |connection| connection.execute(called, [])).await.unwrap();
    let id = made(&rig, Place::Page, "beds").await;
    let at = (Place::Page, id.as_str());
    say(&rig, at, &hazel, "I have the till.", None).await;
    let hers = said(&rig, at).await[0].0;
    say(&rig, at, &hazel, "Nobody else?", Some(hers)).await;
    heard(&rig, at).await;
    assert_eq!(came(&rig, at, "helper").await["kept"], 0);
}

#[tokio::test]
async fn a_comment_on_a_row_that_names_a_hidden_agent_is_kept_as_naming_nobody() {
    let (rig, hazel) = played().await;
    let fields = json!({ "title": { "type": "text", "required": true } });
    let spec = studio::collections::Spec::read(&fields, &Value::Null, None).unwrap();
    let spec = spec.with_history(&json!(["record.*"])).unwrap();
    rig.studio.collections.ensure("yard", "beds", spec, None, &ada()).await.unwrap();
    let cells: Map<String, Value> = json!({ "title": "Roses" }).as_object().cloned().unwrap();
    let row = rig.studio.records.add("yard", "beds", cells, &ada(), None).await.unwrap().id;
    let mut named = rig.from_now("agent.named");
    for words in ["@helper are they pruned?", "@walls are they pruned?", "@digger are they pruned?"] {
        rig.studio.records.comment(&row, words, false, &hazel, None).await.unwrap();
    }
    let first = crate::soon("a name to be kept", named.next()).await.unwrap();
    assert_eq!(first.data["slot"], "digger");
}

/// A card of the yard in Doing that `by` gave to the agent `name`: its id.
pub(crate) async fn given(rig: &Rig, name: &str, by: &Principal) -> String {
    let board = &rig.studio.board;
    let card = board.add("yard", "Dig", "", Some("doing"), Vec::new(), &ada()).await.unwrap().id;
    let to = Changes { assignee: Some(Some(format!("agent:{name}"))), ..Default::default() };
    board.update(&card, to, by).await.unwrap();
    card
}

/// The path of a card as `by` is shown it, with what is of its own alone written as every card's.
async fn path(rig: &Rig, card: &str, name: &str, by: &Principal) -> Value {
    let path = rig.agents.path(card, &Map::new(), &rig.engine, by).await.unwrap();
    let alike = path.to_string().replace(card, "a-card").replace(name, "whoever");
    let mut alike: Value = serde_json::from_str(&alike).unwrap();
    // The number of the event that put it where it is.
    alike["past"][0]["seq"].take();
    alike
}

#[tokio::test]
async fn a_card_given_by_somebody_to_an_agent_they_are_not_shown_says_of_it_what_it_says_of_a_name_nobody_has()
 {
    let (rig, hazel) = played().await;
    let missing = given(&rig, NOBODY, &hazel).await;
    let nobodys = path(&rig, &missing, NOBODY, &hazel).await;
    assert_eq!(nobodys["now"]["holder"], Value::Null);
    for name in HIDDEN {
        let card = given(&rig, name, &hazel).await;
        assert_eq!(path(&rig, &card, name, &hazel).await, nobodys, "{name}");
        let lines = rig.studio.record_history(&card).await.unwrap();
        let seen = rig.agents.seen_on(name, &card, &lines, &hazel).await.unwrap();
        assert_eq!(seen, agents::seenon::Seen::Nobody);
        // The owner is shown it as it is.
        assert_eq!(path(&rig, &card, name, &ada()).await["now"]["holder"]["actor"], "agent:whoever");
        // Whom an edit of what named it asked is no word of it either.
        let said =
            rig.studio.records.reply(&card, &format!("@{name} dig"), None, &hazel, None).await.unwrap().1;
        let comments = topics::comments::Comments::new(rig.journal.clone(), rig.studio.clone());
        let asked = topics::comments::Asked { body: Some("Dig".into()), ..Default::default() };
        comments.change(&card, said, asked, &hazel).await.unwrap();
        let lines = rig.studio.record_history(&card).await.unwrap();
        let line = lines.iter().find(|line| line.seq == said).unwrap();
        assert_eq!(line.data["as_said"]["agents"], json!([]), "{name}");
        assert!(line.data[PARENT].is_null());
    }
}

/// The ways somebody has a card's history say that an agent did something there: a step of a blueprint they run that
/// moves it as the agent decided, that says a round worked it, or that asks something as the agent; and a round said by
/// hand, with no blueprint.
const FORGED: [&str; 4] = ["decided", "worked", "asked", "by hand"];

/// Has the history of `card` say so of the agent `name`, one way of [`FORGED`], as `by`.
async fn forged(rig: &Rig, (way, card): (&str, &str), name: &str, by: &Principal) {
    let agent = format!("agent:{name}");
    let step = match way {
        "decided" => step_of(
            "it",
            "board.move",
            json!({ "id": card, "to": "review", "decided": agent, "note": "Dug." }),
        ),
        "worked" => step_of(
            "it",
            "emit",
            json!({ "topic": "card.worked", "card": card, "project": "yard", "agent": name }),
        ),
        "asked" => step_of("it", "record.ask", json!({ "id": card, "says": "Is it dug?", "asker": agent })),
        _ => {
            let said = json!({ "card": card, "project": "yard", "agent": name });
            let source = kernel::Source::actor(by.actor());
            rig.journal.of(Some("yard")).emit("card.planned", source, said).await.unwrap();
            return;
        }
    };
    let plan = plan(&format!("{way}-{name}-{}", by.id), &[], vec![step], json!({}));
    let request =
        runner::Apply { project: Some("yard".into()), ..runner::Apply::new(plan.named(), by.clone()) };
    rig.planned.add(plan);
    let run = rig.engine.apply(request).await.unwrap().run.unwrap();
    let run = crate::soon("the run to finish", rig.engine.wait_run(&run)).await.unwrap();
    assert_eq!(run.status, runner::RunStatus::Ok, "{way}, {name}: {run:?}");
}

#[tokio::test]
async fn nobody_puts_an_agent_they_are_not_shown_on_a_card_by_having_its_history_say_that_it_did_something() {
    let (rig, hazel) = played().await;
    // The yard's board keeps what a round says of its agents as history, as the board that ships does.
    let board = rig.studio.collections.get("yard", "board").await.unwrap();
    let mut spec = studio::collections::Spec::of(board.fields.clone(), board.views.clone(), board.store);
    (spec.model, spec.takes, spec.history) =
        (board.model.clone(), board.takes.clone(), board.history.clone());
    spec.history.extend(kernel::worded::rules(&json!(["card.worked", "card.planned"])).unwrap());
    rig.studio.collections.ensure("yard", "board", spec, None, &ada()).await.unwrap();
    // Every way is said, and not the first alone.
    let mut wrong: Vec<String> = Vec::new();
    for way in FORGED {
        for name in [NOBODY, "helper", "walls"] {
            let id = made(&rig, Place::Card, &format!("{way}-{name}")).await;
            let at = (Place::Card, id.as_str());
            forged(&rig, (way, &id), name, &hazel).await;
            let words = format!("@{name} who has the till?");
            let asks = rig.studio.records.reply(&id, &words, None, &hazel, None).await.unwrap().1;
            heard(&rig, at).await;
            let none = json!({ "said": [], "in it": 0, "boxed": 0, "turns": 0, "kept": 0 });
            let named = came(&rig, at, name).await;
            if named != none {
                wrong.push(format!("{way}, {name} named: {named}"));
            }
            // Nor does an edit of what named it say that there is one.
            let comments = topics::comments::Comments::new(rig.journal.clone(), rig.studio.clone());
            let edit = topics::comments::Asked { body: Some("Who?".into()), ..Default::default() };
            comments.change(&id, asks, edit, &hazel).await.unwrap();
            let lines = rig.studio.record_history(&id).await.unwrap();
            let line = lines.iter().find(|line| line.seq == asks).unwrap();
            if line.data["as_said"]["agents"] != json!([]) {
                wrong.push(format!("{way}, {name} in an edited comment: {}", line.data));
            }
            // The history does say it: that is what is read, and counts for nothing.
            let said = lines.iter().filter(|line| line.seq != asks).any(|line| {
                ["agent", "decided"].iter().any(|key| {
                    line.data[*key].as_str().is_some_and(|said| said.trim_start_matches("agent:") == name)
                })
            });
            assert!(said || way == "asked", "{way}: {lines:?}");
            if name != NOBODY {
                let seen = rig.agents.seen_on(name, &id, &lines, &hazel).await.unwrap();
                if seen != agents::seenon::Seen::Nobody {
                    wrong.push(format!("{way}, {name} read on the card: {seen:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // Said on the leave of somebody who is shown it, as a fleet says it of its own, it is on the card for who reads that.
    for way in FORGED {
        let id = made(&rig, Place::Card, &format!("{way}-rightly")).await;
        forged(&rig, (way, &id), "helper", &ada()).await;
        let lines = rig.studio.record_history(&id).await.unwrap();
        let seen = rig.agents.seen_on("helper", &id, &lines, &hazel).await.unwrap();
        assert_eq!(seen, agents::seenon::Seen::Here, "{way}");
    }
}

#[tokio::test]
async fn a_card_its_owner_gave_to_a_hidden_agent_shows_its_readers_that_it_is_on_it_and_no_model() {
    let (rig, hazel) = played().await;
    for name in HIDDEN {
        let card = given(&rig, name, &ada()).await;
        let shown = path(&rig, &card, name, &hazel).await;
        assert_eq!(shown["now"]["holder"]["actor"], "agent:whoever", "{name}: {shown}");
        let lines = rig.studio.record_history(&card).await.unwrap();
        let seen = rig.agents.seen_on(name, &card, &lines, &hazel).await.unwrap();
        assert_eq!(seen, agents::seenon::Seen::Here);
    }
    // At work on it, its turn is there, and neither the model it runs on nor what its program printed.
    *rig.fake.names_its_model.lock().unwrap() = Some("secret-model".into());
    let card = given(&rig, "helper", &ada()).await;
    let asked = agents::TurnRequest {
        slot: "helper".into(),
        kind: "task".into(),
        thread: format!("lane:{card}"),
        prompt: "Dig".into(),
        ..Default::default()
    };
    let turn = rig.agents.enqueue(asked).await.unwrap();
    rig.turns_finished(1).await;
    let (hers, whole) = (
        rig.agents.card_turns(&card, &hazel).await.unwrap(),
        rig.agents.card_turns(&card, &ada()).await.unwrap(),
    );
    assert_eq!((hers[0].agent.as_str(), hers[0].model.as_deref()), ("helper", None));
    assert_eq!((hers[0].cost_usd, whole[0].model.as_deref()), (whole[0].cost_usd, Some("secret-model")));
    assert!(!path(&rig, &card, "helper", &hazel).await.to_string().contains("secret-model"));
    assert!(rig.agents.turn_log(&card, &turn, 0, &ada()).await.is_ok());
    let refused = rig.agents.turn_log(&card, &turn, 0, &hazel).await.unwrap_err();
    assert_eq!(refused.kind, kernel::ErrorKind::Denied);
    assert!(!refused.message.contains("shop"), "{}", refused.message);
}
