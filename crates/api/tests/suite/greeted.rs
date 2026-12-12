//! The greeting (card 860): the factory's conductor's own channel, made as
//! the owner and kept to them and it; what it says there once ever, the
//! greeting on a new factory and the note on one from before, with what it
//! offers; and each offer taken, as whoever presses, looked after by the
//! factory's conductor, and found begun when it is pressed again.

use std::sync::Arc;

use kernel::Event;
use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;
use crate::conductors::conducted;

/// A new factory, whose start made its owner, signed in as them.
async fn new_factory(label: &str) -> Rig {
    let mut rig = Rig::with(label, |config, _| {
        config.makes_owner = true;
        config.greets = true;
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    rig
}

/// Whether `event` is what the factory's conductor said once with its offers.
fn offering(event: &Event) -> bool {
    event.data["said_by"]["blueprint"].as_str().is_some_and(|by| by.starts_with("std/conductor"))
        && event.data["offers"].is_array()
}

/// What the factory's conductor said once with its offers, waited for.
async fn offered(rig: &Rig) -> Arc<Event> {
    rig.event("channel.message", offering).await
}

/// How many times it has said anything with offers.
async fn times_offered(rig: &Rig) -> usize {
    let query = journal::EventQuery { topics: "channel.message".into(), limit: 10_000, ..Default::default() };
    rig.said(query).await.iter().filter(|event| offering(event)).count()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_new_factory_is_greeted_once_in_its_conductors_own_kept_channel_with_two_offers() {
    let mut rig = new_factory("api-greeted").await;
    let said = offered(&rig).await;
    let body = said.data["body"].as_str().unwrap();
    assert!(body.contains("I am its conductor"), "the greeting, not the note: {body}");
    assert!(!body.contains("{product}") && !body.contains("{owner}"), "its blanks filled: {body}");
    let keys: Vec<&str> =
        said.data["offers"].as_array().unwrap().iter().filter_map(|one| one["key"].as_str()).collect();
    assert_eq!(keys, ["tutorial", "template"]);
    // Kept to the owner and the factory's conductor, and told to the client as the conductor's.
    let channel = said.data["channel"].as_str().unwrap().to_string();
    let meta = rig.read("/api/meta").await;
    assert_eq!(meta["conductor_channel"], channel.as_str());
    let found = rig.read(&format!("/api/channels/{channel}")).await;
    assert_eq!(found["kept"], true, "{found}");
    let members: Vec<&str> =
        found["members"].as_array().unwrap().iter().filter_map(|one| one["actor"].as_str()).collect();
    assert!(
        members.iter().any(|one| one.starts_with("user:"))
            && members.contains(&said.data["author"].as_str().unwrap()),
        "{members:?}"
    );
    // No line in the inbox, and no bell.
    let inbox = rig.read("/api/inbox?all=true").await;
    assert!(!inbox.to_string().contains(said.data["id"].as_str().unwrap()), "{inbox}");
    // Started again, applied again with its settings as they stand: said no more.
    rig.restart().await;
    rig.send("/api/conductors/@/apply", json!({})).await;
    conducted(&rig, "@").await;
    rig.restart().await;
    conducted(&rig, "@").await;
    assert_eq!(times_offered(&rig).await, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_factory_whose_owner_came_after_its_first_start_is_given_the_note_once_and_never_the_greeting() {
    // As a factory from before, and as a new one whose first start was cut before it said it was new.
    let mut rig = Rig::owned(Rig::with("api-noted", |config, _| config.greets = true).await).await;
    assert_eq!(times_offered(&rig).await, 0, "no owner to make the channel as at its first start");
    rig.restart().await;
    let said = offered(&rig).await;
    let body = said.data["body"].as_str().unwrap();
    assert!(body.contains("this is my channel"), "the note: {body}");
    assert_eq!(said.data["offers"].as_array().unwrap().len(), 2);
    rig.restart().await;
    conducted(&rig, "@").await;
    assert_eq!(times_offered(&rig).await, 1);
}

/// A run of the factory's conductor taken up as the daemon starts reads what it owes only once the start has made
/// its channel (card 953). Read sooner, it owed nothing; and where it was listening only after the start had said it
/// was up, nothing else said the note either, which a test under load once waited for in vain. Here that run is held
/// as it has read what it owes, until the start is over.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_run_of_the_factorys_conductor_taken_up_as_the_daemon_starts_says_the_note_it_owes() {
    // The first start's run held mid-way, so that the next start takes it up.
    let (reached, go) = (kernel::Cancel::new(), kernel::Cancel::new());
    let held = (reached.clone(), go);
    let rig = Rig::with("api-noted-held", |config, _| {
        config.greets = true;
        config.conductor_held = Some(held);
    })
    .await;
    let mut rig = Rig::owned(rig).await;
    let read = tokio::time::timeout(crate::PATIENCE, reached.cancelled()).await;
    assert!(read.is_ok(), "the factory's conductor never read what it owes");
    // Started again, the run taken up is held once it has read what it owes, until the start has said it is up.
    let (reached, go) = (kernel::Cancel::new(), kernel::Cancel::new());
    rig.config.conductor_held = Some((reached.clone(), go.clone()));
    rig.restart().await;
    let read = tokio::time::timeout(crate::PATIENCE, reached.cancelled()).await;
    assert!(read.is_ok(), "the run taken up never read what it owes");
    go.cancel();
    let said = offered(&rig).await;
    assert!(said.data["body"].as_str().unwrap().contains("this is my channel"), "the note: {}", said.data);
    assert_eq!(times_offered(&rig).await, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn each_offer_taken_begins_its_process_as_whoever_pressed_looked_after_by_the_factorys_conductor() {
    let mut rig = new_factory("api-offers").await;
    let greeting = offered(&rig).await.data["id"].as_str().unwrap().to_string();
    let factorys = conducted(&rig, "@").await["process"]["id"].as_str().unwrap().to_string();
    let me = rig.read("/api/me").await["actor"].as_str().unwrap().to_string();

    // What it begins is said before it is.
    let shown = rig.read(&format!("/api/messages/{greeting}/offers/template")).await;
    assert_eq!(shown["begins"], "Starts std/starter as you, with set_up: board, docs, fleet.");
    assert!(shown["process"].is_null());
    let all = rig.read("/api/messages/@/offers").await;
    assert_eq!(all["offers"].as_array().unwrap().len(), 2, "{all}");

    // Taken: a project with a board, a library and a fleet, as the owner, looked after by the factory's conductor.
    let taken = rig.send(&format!("/api/messages/{greeting}/offers/template"), json!({})).await;
    assert_eq!(taken["found"], false, "{taken}");
    let instance = taken["instance"].as_str().unwrap().to_string();
    rig.event("instance.finished", |event| event.source.instance.as_deref() == Some(instance.as_str())).await;
    let row = rig.read(&format!("/api/processes/{instance}")).await;
    assert_eq!(row["instance"]["supervisor"], factorys.as_str(), "{row}");
    let started = rig
        .event("instance.started", |event| event.source.instance.as_deref() == Some(instance.as_str()))
        .await;
    assert_eq!(started.source.actor.as_deref(), Some(me.as_str()), "as whoever pressed");
    let project = rig.read("/api/projects/my-first-project").await;
    assert_eq!(project["id"], "my-first-project", "{project}");
    let taken_said =
        rig.event("message.offer.taken", |event| event.data["process"] == instance.as_str()).await;
    assert_eq!(taken_said.data["found"], false);
    // Pressed again, it is found, and nothing more is begun.
    let again = rig.send(&format!("/api/messages/{greeting}/offers/template"), json!({})).await;
    assert_eq!((again["found"].as_bool(), again["instance"].as_str()), (Some(true), Some(instance.as_str())));
    let (status, _) = rig.call(Method::GET, "/api/projects/my-first-project-2", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // The tour: its first step said under the greeting, and checked off as the owner says something in a channel.
    let tour = rig.send("/api/messages/@/offers/tutorial", json!({})).await;
    let tour = tour["instance"].as_str().unwrap().to_string();
    let under = |event: &Event, words: &str| {
        event.data["thread"] == greeting.as_str()
            && event.data["body"].as_str().is_some_and(|body| body.contains(words))
    };
    rig.event("channel.message", |event| under(event, "Step 1 of 5.")).await;
    // Stopped mid-way, it is taken up where it was: the step it was at is not said again.
    rig.restart().await;
    conducted(&rig, "@").await;
    let general = rig.send("/api/channels", json!({ "name": "general" })).await;
    let general = general["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/channels/{general}/messages"), json!({ "body": "Hello there." })).await;
    rig.event("channel.message", |event| under(event, "Done: you said something in a channel. Step 2 of 5."))
        .await;
    let query = journal::EventQuery { topics: "channel.message".into(), limit: 10_000, ..Default::default() };
    let firsts = rig.said(query).await.into_iter().filter(|event| under(event, "Step 1 of 5.")).count();
    assert_eq!(firsts, 1, "the first step is said once");
    let row = rig.read(&format!("/api/processes/{tour}")).await;
    // Its first run goes on as long as the tour does, waiting on the next step.
    assert_eq!(row["runs"][0]["status"], "running", "the tour waits on the next step: {row}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_offer_is_a_conductors_alone_and_taken_only_by_one_who_may_apply_it() {
    let rig = new_factory("api-offers-held").await;
    let greeting = offered(&rig).await.data["id"].as_str().unwrap().to_string();
    // A person's message carries no offers, whatever is sent with it, and offers nothing.
    let general = rig.send("/api/channels", json!({ "name": "general" })).await;
    let general = general["id"].as_str().unwrap().to_string();
    let offers = json!([{ "key": "x", "title": "X", "blueprint": "std/starter" }]);
    let posted = rig
        .send(&format!("/api/channels/{general}/messages"), json!({ "body": "Press me.", "offers": offers }))
        .await;
    let posted = posted["id"].as_str().unwrap().to_string();
    let (status, answer) = rig
        .call(Method::POST, &format!("/api/messages/{posted}/offers/x"), Some(&rig.token), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert!(answer.to_string().contains("not a conductor's message"), "{answer}");
    // One who may read the channel and may not apply is refused, and nothing is begun.
    let narrow = crate::held::key(&rig, &["channels:read"]).await;
    let (status, answer) = rig
        .call(
            Method::POST,
            &format!("/api/messages/{greeting}/offers/template"),
            Some(&narrow),
            Some(json!({})),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    assert_eq!(rig.count_of(conducting::events::OFFER_TAKEN).await, 0);
    let projects = rig.read("/api/projects").await;
    assert!(!projects.to_string().contains("my-first-project"), "{projects}");

    // One who may apply the tour by its name and nothing else (card 1348): refused the template, saying the scope it
    // takes, before anything is begun; given the tour.
    let tour = crate::behalfrun::applying_only(&rig, &["run:std/tutorial"]).await;
    let (status, answer) = rig
        .call(
            Method::POST,
            &format!("/api/messages/{greeting}/offers/template"),
            Some(&tour),
            Some(json!({})),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    assert_eq!(
        crate::held::said(&answer),
        "narrow is not allowed to apply `std/starter` (needs `run:std/starter`, or `blueprints:run`, which is every \
         blueprint's)"
    );
    assert_eq!(rig.count_of(conducting::events::OFFER_TAKEN).await, 0);
    let (status, answer) =
        rig.call(Method::POST, "/api/messages/@/offers/tutorial", Some(&tour), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["found"], false, "{answer}");
}
