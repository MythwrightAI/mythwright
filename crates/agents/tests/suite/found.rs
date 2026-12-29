//! An agent found by a name somebody gave it (`agents::found`): one of a
//! project they do not open is answered as a name nobody has, whether this
//! factory starts it or not, and no refusal lists it (decision 0012, card
//! 1888). Grace opens `yard` and not `shop`; Ada owns the factory.

use agents::SlotSpec;
use agents::external::{EXTERNAL, Invite};
use kernel::{Error, ErrorKind, Principal};

use crate::{Rig, ada};

/// The agents of `shop`: one this factory starts, one from outside, and one called what Grace is.
const HIDDEN: [&str; 3] = ["helper", "walls", "grace"];
/// Those Grace is shown: one of `yard` of each sort, and one of no project.
const SHOWN: [&str; 3] = ["digger", "fern", "roamer"];

async fn invited(rig: &Rig, name: &str, project: &str) {
    let asked = Invite {
        name: name.into(),
        project: Some(project.into()),
        scopes: Some(vec!["inbox".into(), "channels".into()]),
        ..Invite::default()
    };
    // It holds what it was given, an inbox with it, once it has joined.
    let invitation = rig.agents.invite(asked, &ada()).await.unwrap().invitation;
    rig.agents.join(&invitation).await.unwrap();
}

/// The factory, with Grace as she is signed in.
async fn played() -> (Rig, Principal) {
    let rig = Rig::holding(crate::kept::walls()).await;
    rig.agent("helper", "fake").await;
    rig.studio.projects.create("Yard", None, &ada()).await.unwrap();
    for (name, project) in [("walls", "shop"), ("grace", "shop"), ("fern", "yard")] {
        invited(&rig, name, project).await;
    }
    for (name, project) in [("digger", Some("yard")), ("roamer", None)] {
        let spec = SlotSpec {
            name: name.into(),
            adapter: Some("fake".into()),
            project: project.map(str::to_string),
            ..SlotSpec::default()
        };
        rig.agents.ensure(spec, &ada()).await.unwrap();
    }
    // The rig has an account of each of its people. What bringing an agent into a channel takes she holds, so that
    // nothing else is what refuses her.
    let mut grace = Principal { opens: kernel::Opens::project("yard"), ..crate::kept::person("grace") };
    grace.scopes.push("agents".into());
    (rig, grace)
}

/// `refused`, said of `name`, as it would be said of a name nobody has.
fn as_nobody(refused: Error, name: &str) -> (ErrorKind, String) {
    let said = refused.message.replace(name, "nobody");
    (refused.kind, said)
}

#[tokio::test]
async fn an_agent_is_found_by_whoever_is_shown_it_and_is_a_name_nobody_has_to_anybody_else() {
    let (rig, grace) = played().await;
    let agents = &rig.agents;
    let mut shown: Vec<String> =
        agents.slots_for(&grace).await.unwrap().into_iter().map(|slot| slot.name).collect();
    shown.sort();
    assert_eq!(shown, SHOWN);
    let missing = agents.slot_for("nobody", &grace).await.unwrap_err();
    assert_eq!(missing.kind, ErrorKind::NotFound);
    for name in HIDDEN {
        assert!(agents.find_for(name, &grace).await.unwrap().is_none(), "{name}");
        let hidden = agents.slot_for(name, &grace).await.unwrap_err();
        assert_eq!(as_nobody(hidden, name), (missing.kind, missing.message.clone()));
        // It is not hidden from itself, whatever it opens.
        let itself =
            Principal { opens: kernel::Opens::nothing(), ..agents.slot(name).await.unwrap().principal() };
        assert_eq!(agents.slot_for(name, &itself).await.unwrap().name, name);
    }
    for name in SHOWN {
        assert_eq!(agents.slot_for(name, &grace).await.unwrap().name, name);
    }
    for name in HIDDEN.iter().chain(&SHOWN) {
        assert_eq!(agents.slot_for(name, &ada()).await.unwrap().name, *name);
    }
    assert_eq!(agents.slot("walls").await.unwrap().adapter, EXTERNAL);
}

#[tokio::test]
async fn a_word_that_names_nobody_is_answered_with_the_agents_whoever_asks_is_shown_and_no_other() {
    let (rig, grace) = played().await;
    let agents = &rig.agents;
    let missing = agents.somebody("nobody", &grace).await.unwrap_err();
    assert_eq!(missing.kind, ErrorKind::Invalid);
    for name in ["helper", "walls"] {
        assert!(!missing.message.contains(name), "{}", missing.message);
        let hidden = agents.somebody(name, &grace).await.unwrap_err();
        assert_eq!(as_nobody(hidden, name), (missing.kind, missing.message.clone()));
    }
    for name in SHOWN {
        assert!(missing.message.contains(name), "{}", missing.message);
        assert_eq!(agents.somebody(name, &grace).await.unwrap(), format!("agent:{name}"));
    }
    // A name a hidden agent shares with a person is the person's; to whoever sees both it is still both.
    assert_eq!(agents.somebody("grace", &grace).await.unwrap(), grace.actor());
    let both = agents.somebody("grace", &ada()).await.unwrap_err();
    assert!(both.message.contains("is the name of an agent and of"), "{}", both.message);
    let missing = agents.somebody("nobody", &ada()).await.unwrap_err();
    assert!(missing.message.contains("helper") && missing.message.contains("walls"), "{}", missing.message);
    // Among every agent only for whoever holds `admin`, however little of the factory they open.
    assert_eq!(agents.somebody_of_all("walls", &grace).await.unwrap_err().kind, ErrorKind::Denied);
    let manager = Principal { scopes: vec!["admin".into()], ..grace };
    assert_eq!(agents.somebody_of_all("walls", &manager).await.unwrap(), "agent:walls");
}

#[tokio::test]
async fn a_word_to_tell_that_names_an_agent_somebody_is_not_shown_names_nobody_or_the_person_who_shares_it() {
    let (rig, grace) = played().await;
    let channels = &rig.studio.channels;
    let whom = async |who: &Principal, word: String| channels.whom(who, &[word]).await;
    for form in ["", "@", "agent:"] {
        let missing = whom(&grace, format!("{form}nobody")).await.unwrap_err();
        for name in ["helper", "walls"] {
            let hidden = whom(&grace, format!("{form}{name}")).await;
            let hidden = hidden.expect_err(name);
            assert_eq!(as_nobody(hidden, name), (missing.kind, missing.message.clone()));
        }
        assert_eq!(whom(&grace, format!("{form}fern")).await.unwrap().told, ["agent:fern"]);
        // One this factory starts has no inbox, which is said of one that is shown.
        for name in ["digger", "roamer"] {
            assert_eq!(
                whom(&grace, format!("{form}{name}")).await.unwrap().passed,
                [format!("agent:{name}")]
            );
        }
        assert_eq!(whom(&ada(), format!("{form}walls")).await.unwrap().told, ["agent:walls"]);
    }
    assert_eq!(whom(&grace, "grace".into()).await.unwrap().told, [grace.actor()]);
    // An agent names itself, and whatever acts for `shop` alone reaches the agents of `shop`.
    let walls = rig.agents.slot("walls").await.unwrap().principal();
    let own = Principal { opens: kernel::Opens::nothing(), ..walls.clone() };
    assert_eq!(whom(&own, "agent:walls".into()).await.unwrap().told, ["agent:walls"]);
    let shops = Principal { opens: kernel::Opens::project("shop"), ..Principal::system() };
    assert_eq!(whom(&shops, "walls".into()).await.unwrap().told, ["agent:walls"]);
}

#[tokio::test]
async fn a_card_given_to_an_agent_somebody_is_not_shown_says_nothing_of_where_it_works() {
    let (rig, grace) = played().await;
    let (board, workspaces) = (&rig.studio.board, &rig.studio.workspaces);
    // `shop` is in another workspace than `yard`, whose agents a card of `yard` is not given to.
    workspaces.settle(Some("Ada")).await.unwrap();
    workspaces.create("Press", &ada()).await.unwrap();
    workspaces.place_project("shop", Some("Press"), &ada()).await.unwrap();
    let columns = studio::board::DEFAULT_COLUMNS.iter().map(|column| column.to_string()).collect();
    board.make("yard", columns, studio::Store::Local, None, &ada()).await.unwrap();
    let card = board.add("yard", "Dig", "", None, Vec::new(), &grace).await.unwrap().id;
    let give = async |to: &str, by: &Principal| {
        let changes = studio::Changes { assignee: Some(Some(format!("agent:{to}"))), ..Default::default() };
        board.update(&card, changes, by).await.map(|item| item.card.assignee.unwrap_or_default())
    };
    assert_eq!(give("nobody", &grace).await.unwrap(), "agent:nobody");
    assert_eq!(give("walls", &grace).await.unwrap(), "agent:walls", "as a name nobody has");
    give("digger", &grace).await.unwrap();
    // To whoever is shown it, and to what runs the project, the rule is as it was.
    let conductor = Principal::conductor(Some("yard"));
    for by in [&ada(), &Principal { scopes: vec!["*".into()], ..conductor }] {
        let refused = give("walls", by).await.unwrap_err();
        assert!(refused.message.contains("`walls` works in `shop`"), "{}", refused.message);
    }
}

#[tokio::test]
async fn an_agent_somebody_is_not_shown_is_brought_into_no_channel_by_them() {
    let (rig, grace) = played().await;
    let channels = &rig.studio.channels;
    channels.create("beds", Some("yard"), "", &grace).await.unwrap();
    let missing = rig.agents.could_be_in(&["nobody".into()], false, false, &grace).await.unwrap_err();
    let unbrought = rig.agents.bring_in("beds", "nobody", &grace).await.unwrap_err();
    assert_eq!((missing.kind, unbrought.kind), (ErrorKind::NotFound, ErrorKind::NotFound));
    for name in HIDDEN {
        for kept in [false, true] {
            let hidden = rig.agents.could_be_in(&[name.into()], kept, false, &grace).await;
            assert_eq!(as_nobody(hidden.expect_err(name), name), (missing.kind, missing.message.clone()));
        }
        let hidden = rig.agents.bring_in("beds", name, &grace).await;
        assert_eq!(as_nobody(hidden.expect_err(name), name), (unbrought.kind, unbrought.message.clone()));
    }
    for name in SHOWN {
        rig.agents.could_be_in(&[name.into()], false, false, &grace).await.unwrap();
        rig.agents.bring_in("beds", name, &grace).await.unwrap();
    }
    let within = channels.get(&crate::own(), "beds").await.unwrap().members;
    let mut within: Vec<&str> = within.iter().filter_map(|one| one.actor.strip_prefix("agent:")).collect();
    within.sort_unstable();
    assert_eq!(within, SHOWN);
}

/// What inviting the agent `name` from outside, again or for the first time, comes to for `by`.
async fn asked_in(rig: &Rig, name: &str, by: &Principal) -> kernel::Result<String> {
    let asked = Invite { name: name.into(), ..Invite::default() };
    rig.agents.invite(asked, by).await.map(|invited| invited.agent.name)
}

#[tokio::test]
async fn inviting_by_the_name_of_an_agent_somebody_is_not_shown_says_nothing_of_which_sort_it_is() {
    let (rig, grace) = played().await;
    let identity = &rig.studio.identity;
    let again = Invite { name: "walls".into(), ..Invite::default() };
    let invitation = rig.agents.invite(again, &ada()).await.unwrap().invitation;
    let key = rig.agents.join(&invitation).await.unwrap().token;
    let before = rig.agents.slots().await.unwrap();

    // One this factory starts, and those from outside: each in the words of a name nobody has.
    let missing = rig.agents.slot_for("nobody", &grace).await.unwrap_err();
    for name in HIDDEN {
        let refused = asked_in(&rig, name, &grace).await.expect_err(name);
        assert_eq!(as_nobody(refused, name), (missing.kind, missing.message.clone()), "{name}");
    }
    assert_eq!(rig.agents.slots().await.unwrap(), before, "none of them is changed");
    assert_eq!(identity.authenticate(&key).await.unwrap().actor(), "agent:walls", "nor is its key");

    // One of her own project is said to be what it is, one from outside is invited again, and a free name is taken.
    let started = asked_in(&rig, "digger", &grace).await.unwrap_err();
    assert_eq!(started.kind, ErrorKind::Conflict);
    assert!(started.message.starts_with("`digger` is an agent this factory starts"), "{}", started.message);
    assert_eq!(asked_in(&rig, "fern", &grace).await.unwrap(), "fern");
    assert_eq!(asked_in(&rig, "mason", &grace).await.unwrap(), "mason");

    // The owner is shown them all, and is answered of each as before.
    for name in ["helper", "digger"] {
        let started = asked_in(&rig, name, &ada()).await.unwrap_err();
        assert!(started.message.contains("is an agent this factory starts"), "{}", started.message);
    }
    for name in ["walls", "fern", "tiler"] {
        assert_eq!(asked_in(&rig, name, &ada()).await.unwrap(), name);
    }
}
