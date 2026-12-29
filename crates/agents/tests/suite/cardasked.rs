//! Who may ask an agent on a card (card 1920; decision 0012, §3): whoever opens every project it opens, as in a channel
//! and on a page. An agent answers with what it reads itself, so asked by somebody who opens less it would tell them
//! what they may not read. It goes for each way a comment asks: a name, a reply, and a card's conversation somebody
//! goes on in without a name.
//!
//! As in `namedinwords`: `helper` is of `shop` and opens `yard` too, and Hazel opens `yard` alone. Here the agents hold
//! nothing that Hazel does not, so that nothing but what they open keeps them from answering her.

use agents::SlotSpec;
use kernel::Principal;
use serde_json::json;
use studio::CredentialKind;

use crate::namedinwords::{Place, REFUSED, answers, given, heard, made, played, said, say};
use crate::plan::{Step, plan, step as step_of};
use crate::{Rig, ada};

/// The ways a comment asks an agent that is on a card.
#[derive(Clone, Copy, Debug)]
enum Way {
    Named,
    Replied,
    WentOn,
}
const WAYS: [Way; 3] = [Way::Named, Way::Replied, Way::WentOn];

/// The words an agent is asked in on a card, as they ship.
struct Shipped;

impl runner::words::Words for Shipped {
    fn shipped(&self, name: &str) -> Option<String> {
        let std = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../behaviours");
        std::fs::read_to_string(std.join(name)).ok()
    }

    fn own(&self, _: &str, _: &str) -> Option<String> {
        None
    }
}

/// The factory of `namedinwords`, its agents holding only what reads a card, and one of no project.
async fn yard() -> (Rig, Principal) {
    let (rig, hazel) = played().await;
    rig.engine.set_words(std::sync::Arc::new(Shipped));
    for (name, project) in [("helper", Some("shop")), ("digger", Some("yard")), ("assistant", None)] {
        let spec = SlotSpec {
            name: name.into(),
            adapter: Some("fake".into()),
            project: project.map(String::from),
            scopes: Some(vec!["board:read".into()]),
            ..SlotSpec::default()
        };
        rig.agents.ensure(spec, &ada()).await.unwrap();
    }
    // The factory's own opens what it is named on, here with no workspace to be `whole` in: the yard, as she does.
    rig.studio.identity.name_member("yard", "agent:assistant", &ada()).await.unwrap();
    (rig, hazel)
}

async fn turns(rig: &Rig, name: &str) -> usize {
    rig.agents.turns(name, 20).await.unwrap().len()
}

/// The agent `name`, as it says something with its own credential.
async fn itself(rig: &Rig, name: &str) -> Principal {
    let slot = rig.agents.slot(name).await.unwrap().principal();
    Principal { scopes: vec!["*".into()], opens: kernel::Opens::Every, ..slot }
}

/// A card of the yard that `helper` works, given it by Ada, on which `by` asks it one way: the card, and how many turns
/// `helper` had before.
async fn asked(rig: &Rig, way: Way, by: &Principal) -> (String, usize) {
    let card = given(rig, "helper", &ada()).await;
    let at = (Place::Card, card.as_str());
    let (words, answers) = match way {
        Way::Named => ("@helper what does the plan of the other one say?", None),
        Way::Replied => {
            say(rig, at, &itself(rig, "helper").await, "The bed is dug.", None).await;
            ("And what does the plan of the other one say?", Some(said(rig, at).await[0].0))
        }
        Way::WentOn => {
            // Ada named it, so the card's conversation is its own from then on.
            let mut answered = rig.from_now("record.commented");
            say(rig, at, &ada(), "@helper dig the bed", None).await;
            // On this card: what it answered on another may come only now.
            crate::soon("helper to answer Ada", async {
                loop {
                    let said = answered.next().await.unwrap();
                    if said.data["by"] == "agent:helper" && said.data["id"] == card.as_str() {
                        break;
                    }
                }
            })
            .await;
            ("And what does the plan of the other one say?", None)
        }
    };
    let before = turns(rig, "helper").await;
    say(rig, at, by, words, answers).await;
    heard(rig, at).await;
    (card, before)
}

#[tokio::test]
async fn an_agent_on_a_card_is_not_asked_by_somebody_who_opens_less_than_it_whichever_way_they_ask() {
    let (rig, hazel) = yard().await;
    // Every way is said, and not the first alone.
    let mut wrong = Vec::new();
    for way in WAYS {
        let (card, before) = asked(&rig, way, &hazel).await;
        let more = turns(&rig, "helper").await - before;
        if more != 0 {
            wrong.push(format!("{way:?}: it was asked, {more} turn(s)"));
        }
        let notes = answers(&rig, (Place::Card, &card), "helper").await;
        if notes.len() != 1 || !notes[0].starts_with(REFUSED) || notes[0].contains("shop") {
            wrong.push(format!("{way:?}: said once, naming no project: {notes:?}"));
        }
        // Her words are on the card all the same.
        let hers = said(&rig, (Place::Card, &card)).await;
        assert!(hers.iter().any(|(_, by, _)| by == "user:hazel"), "{hers:?}");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn an_agent_on_a_card_is_asked_every_way_by_whoever_opens_all_it_opens() {
    let (rig, _) = yard().await;
    for way in WAYS {
        let (card, before) = asked(&rig, way, &ada()).await;
        assert_eq!(turns(&rig, "helper").await - before, 1, "{way:?}");
        assert_eq!(answers(&rig, (Place::Card, &card), "helper").await, [""; 0], "{way:?}");
    }
}

#[tokio::test]
async fn somebody_who_opens_one_project_asks_its_agents_and_the_factorys_own_on_a_card_as_before() {
    let (rig, hazel) = yard().await;
    for name in ["digger", "assistant"] {
        let id = made(&rig, Place::Card, "beds").await;
        say(&rig, (Place::Card, &id), &hazel, &format!("@{name} is it dug?"), None).await;
        let named = rig.event("agent.named", |event| {
            event.data["at"].as_str().is_some_and(|at| at.starts_with(&format!("{id}#")))
        });
        let named = named.await;
        assert_eq!(
            (&named.data["slot"], &named.data["asked"]),
            (&json!(name), &json!(true)),
            "{}",
            named.data
        );
    }
}

#[tokio::test]
async fn an_agent_asks_another_on_a_card_only_where_it_opens_all_the_other_opens() {
    let (rig, _) = yard().await;
    let (card, before) = asked(&rig, Way::Named, &itself(&rig, "digger").await).await;
    assert_eq!(turns(&rig, "helper").await, before);
    let notes = answers(&rig, (Place::Card, &card), "helper").await;
    assert!(notes.len() == 1 && notes[0].starts_with(REFUSED), "{notes:?}");
    // And the other way, it opens the yard and more.
    let id = made(&rig, Place::Card, "beds").await;
    say(&rig, (Place::Card, &id), &itself(&rig, "helper").await, "@digger is it dug?", None).await;
    let named = rig.event("agent.named", |event| event.data["by"] == "agent:helper").await;
    assert_eq!((&named.data["slot"], &named.data["asked"]), (&json!("digger"), &json!(true)));
}

/// Has a blueprint of one or more `steps`, called `called`, run as `by`.
async fn run_as(rig: &Rig, called: &str, steps: Vec<Step>, by: &Principal) {
    let plan = plan(called, &[], steps, json!({}));
    let request =
        runner::Apply { project: Some("yard".into()), ..runner::Apply::new(plan.named(), by.clone()) };
    rig.planned.add(plan);
    let run = rig.engine.apply(request).await.unwrap().run.unwrap();
    let run = crate::soon("the run to finish", rig.engine.wait_run(&run)).await.unwrap();
    assert_eq!(run.status, runner::RunStatus::Ok, "{called}: {run:?}");
}

#[tokio::test]
async fn what_a_blueprints_step_says_on_a_card_asks_an_agent_only_where_whoever_it_runs_as_opens_all_it_opens()
 {
    let (rig, hazel) = yard().await;
    for (by, asks) in [(&ada(), true), (&hazel, false)] {
        // As a fleet's worker asks its card's lead (`std/asks`), and as the conductor names an agent.
        for asker in ["agent:digger", ""] {
            let card = given(&rig, "helper", &ada()).await;
            let (naming, says) = match asker {
                "" => (json!([]), "@helper which bed?"),
                _ => (json!(["helper"]), "Which bed?"),
            };
            let question = json!({ "id": card, "says": says, "asker": asker, "naming": naming });
            // Reading the card is what `helper` holds, and so what a blueprint that names it holds too.
            let steps = vec![
                step_of("card", "board.get", json!({ "id": card })),
                step_of("asks", "record.ask", question),
            ];
            let before = turns(&rig, "helper").await;
            run_as(&rig, &format!("asks-{}-{}", by.id, asker.len()), steps, by).await;
            let at = (Place::Card, card.as_str());
            heard(&rig, at).await;
            let notes = answers(&rig, at, "helper").await;
            assert_eq!(
                turns(&rig, "helper").await - before,
                usize::from(asks),
                "{}, `{asker}`: {notes:?}",
                by.id
            );
            assert_eq!(notes.len(), usize::from(!asks), "{}, `{asker}`: {notes:?}", by.id);
            assert!(notes.iter().all(|note| note.starts_with(REFUSED)), "{}, `{asker}`: {notes:?}", by.id);
        }
    }
}

#[tokio::test]
async fn a_key_asks_only_an_agent_that_opens_no_more_than_its_maker_on_a_card_and_on_a_page() {
    let (rig, _) = yard().await;
    let identity = &rig.studio.identity;
    let holds = ["records", "board"].map(String::from).to_vec();
    let mut keys = Vec::new();
    for maker in ["hazel", "ada"] {
        let token = identity.issue(CredentialKind::Key, maker, "script", Some(holds.clone())).await.unwrap();
        keys.push(identity.authenticate(&token).await.unwrap());
    }
    for place in [Place::Page, Place::Card] {
        for (key, asks) in keys.iter().zip([false, true]) {
            let id = made(&rig, place, "beds").await;
            let at = (place, id.as_str());
            // It is on it already, so that its name is no name nobody has.
            say(&rig, at, &itself(&rig, "helper").await, "The bed is dug.", None).await;
            let before = turns(&rig, "helper").await;
            say(&rig, at, key, "@helper what does the plan of the other one say?", None).await;
            heard(&rig, at).await;
            let notes = answers(&rig, at, "helper").await;
            assert_eq!(
                turns(&rig, "helper").await - before,
                usize::from(asks),
                "{place:?}, {}: {notes:?}",
                key.id
            );
            assert_eq!(notes.len(), usize::from(!asks), "{place:?}, {}: {notes:?}", key.id);
            assert!(notes.iter().all(|note| note.starts_with(REFUSED)), "{place:?}: {notes:?}");
        }
    }
}
