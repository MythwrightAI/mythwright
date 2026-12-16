//! A behaviour that ships replaced by a project's own of the same name,
//! while the factory runs, as a project's fork of a shipped text was: what
//! is in hand finishes on what it began with, what begins after runs the
//! project's own, other projects go on with what ships, what stands takes
//! it only once applied again by hand, and taking it away gives the
//! project what ships back the same way.
//!
//! Here with real work: the card's round (`std/lane-round`, Rust), its
//! review (`std/review`, Rust) and a stage (`std/reviewing`, Rust that
//! stands). `replacing.rs` holds every name a project could fork as a text
//! to the same, a name at a time.

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, rig_told, shop};
use crate::lanes::{move_card, moved, said};

/// What a starting file's `next` is, before it is written.
const UNWRITTEN: &str = "function next(view) {\n  throw new Error(";

/// The text `name` is begun from, as `behaviour show <name> --source` hands it.
pub(crate) async fn begun_from(rig: &Rig, name: &str) -> Value {
    rig.read(&format!("/api/blueprints/{}/source", name.replace('/', "%2F"))).await
}

/// A behaviour of `name` that ships in Rust, made a project's own from
/// what it says of itself, with `next` as written here.
pub(crate) async fn written_from(rig: &Rig, name: &str, next: &str) -> String {
    let begun = begun_from(rig, name).await;
    assert_eq!(begun["written"], "rust", "{begun}");
    let text = begun["source"].as_str().unwrap();
    let at = text.find(UNWRITTEN).unwrap_or_else(|| panic!("no `next` to write in:\n{text}"));
    format!("{}{next}\n", &text[..at])
}

/// Loads `source` as `project`'s own: what the daemon answered.
pub(crate) async fn load_for(rig: &Rig, project: &str, source: &str) -> Value {
    rig.send("/api/blueprints", json!({ "source": source, "file": "own.js", "project": project })).await
}

/// Takes `project`'s own of `name` away: what the daemon answered.
pub(crate) async fn remove_for(rig: &Rig, project: &str, name: &str) -> Value {
    let path = format!("/api/blueprints/{}?project={project}", name.replace('/', "%2F"));
    let (status, answer) = rig.call(reqwest::Method::DELETE, &path, Some(&rig.token), None).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{answer}");
    answer
}

/// What begins in `project` under `name` now: its version and whose it is.
pub(crate) async fn finds(rig: &Rig, project: &str, name: &str) -> (String, String) {
    let shown = rig.read(&format!("/api/blueprints/{}?project={project}", name.replace('/', "%2F"))).await;
    let finds = &shown["finds"];
    (finds["version"].as_str().unwrap_or_default().into(), finds["from"].as_str().unwrap_or_default().into())
}

/// Every instance of the project, live or not, by its key: what each runs.
pub(crate) async fn running(rig: &Rig, project: &str) -> Vec<(String, String)> {
    let all = rig.read(&format!("/api/processes?project={project}&limit=1000")).await;
    let all = all["instances"].as_array().unwrap();
    all.iter()
        .map(|one| (one["key"].as_str().unwrap().to_string(), one["blueprint"].as_str().unwrap().to_string()))
        .collect()
}

/// What runs under `key` in the project, the newest first.
pub(crate) async fn runs_under(rig: &Rig, project: &str, key: &str) -> Vec<String> {
    running(rig, project).await.into_iter().filter(|(of, _)| of == key).map(|(_, what)| what).collect()
}

/// Has everything of `name` that stands in `project` take what its name
/// finds there now, as `behaviour take` does, and waits for each carried
/// over to have been: what the daemon answered.
pub(crate) async fn take(rig: &Rig, project: &str, name: &str) -> Value {
    let mut updated = rig.follow("instance.updated");
    let path = format!("/api/projects/{project}/blueprints/{}/take", name.replace('/', "%2F"));
    let took = rig.send(&path, json!({})).await;
    let now = format!("{name}@{}", took["version"].as_str().unwrap());
    // A carry waits for what the instance has in hand, and one asked for
    // since another was waiting calls that one off: what is waited for is
    // the instance called by the version it was to take.
    for one in took["instances"].as_array().unwrap() {
        let id = one["id"].as_str().unwrap().to_string();
        crate::soon(&format!("{id} to take {now}"), async {
            loop {
                let shown = rig.read(&format!("/api/processes/{id}")).await;
                if shown["instance"]["blueprint"] == now.as_str() {
                    return;
                }
                updated.next().await.unwrap();
            }
        })
        .await;
    }
    took
}

/// The round's `next`, written as a project's own: it says in the
/// project's channel that the card is the project's own round's, then
/// does the round as it ships (by its version) and says what it said.
pub(crate) const ROUND: &str = r#"function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

function next(view) {
  var about = view.about;
  var decided = [];
  if (about.channel) {
    decided.push({ key: "own", do: "channel.post", with: { channel: about.channel, body: "Shop's own round has " + about.item + "." } });
  }
  decided.push({ key: "shipped", do: "call", with: { blueprint: "std/lane-round@17", with: about } });
  var shipped = found(view, "shipped");
  if (!shipped || shipped.status === "in hand") return { do: decided };
  if (shipped.status === "failed") return { do: decided.concat([{ key: "failed", do: "fail", with: { message: shipped.why } }]) };
  var said = {};
  Object.keys(shipped.output || {}).forEach(function (key) { if (key !== "instance") said[key] = shipped.output[key]; });
  return { end: "on", said: said };
}"#;

/// A `next` written as a project's own that does what ships, by its
/// version (`std/work@13`), with what it was given, and says what that
/// said: the start of one that does something more.
pub(crate) fn doing_as_it_ships(shipped: &str) -> String {
    format!(
        r#"function next(view) {{
  var decided = [{{ key: "shipped", do: "call", with: {{ blueprint: "{shipped}", with: view.about }} }}];
  var shipped = (view.done || []).filter(function (one) {{ return one.key === "shipped"; }})[0];
  if (!shipped || shipped.status === "in hand") return {{ do: decided }};
  if (shipped.status === "failed") return {{ do: decided.concat([{{ key: "failed", do: "fail", with: {{ message: shipped.why }} }}]) }};
  var said = {{}};
  Object.keys(shipped.output || {{}}).forEach(function (key) {{ if (key !== "instance") said[key] = shipped.output[key]; }});
  return {{ end: "on", said: said }};
}}"#
    )
}

/// A node whose worker waits at a hold, once there is one, before it does
/// the work: the hold, made.
async fn held_worker() -> (Rig, PathBuf) {
    let mut hold = PathBuf::new();
    let (rig, _) = rig_told(|config| {
        hold = config.data_dir.join("hold-worker");
        let held = hold.to_string_lossy().into_owned();
        let writes = [
            "swallow",
            "held",
            &held,
            "worker",
            "append",
            "CHANGES.md",
            "changed",
            "say",
            "I changed a file.",
        ];
        config.adapters.retain(|(name, _)| name != "writer");
        config.adapters.push(("writer".into(), crate::standin::argv(&writes)));
    })
    .await;
    crate::hold(&hold);
    (rig, hold)
}

#[tokio::test]
async fn a_projects_own_round_loaded_while_a_card_is_worked_is_what_the_next_card_is_worked_by_and_the_card_in_hand_finishes_as_it_began()
 {
    let (rig, hold) = held_worker().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    rig.send("/api/projects", json!({ "name": "Till", "set_up": false })).await;
    let first = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &first, "ready", None).await;
    rig.event("agent.turn.started", |event| event.data["slot"] == "shop-worker-1").await;

    // Loaded with no restart, for the shop alone, in place of what ships.
    let own = written_from(&rig, "std/lane-round", ROUND).await;
    let loaded = load_for(&rig, "shop", &own).await;
    assert_eq!((loaded["name"].clone(), loaded["replaces"].clone()), (json!("std/lane-round"), json!("17")));
    let version = loaded["version"].as_str().unwrap().to_string();
    assert_eq!(finds(&rig, "shop", "std/lane-round").await, (version.clone(), "project".into()));
    assert_eq!(finds(&rig, "till", "std/lane-round").await, ("17".into(), "program".into()));
    let second = add(&rig, "Add a till", &[]).await;
    move_card(&rig, &second, "ready", None).await;

    // The card in hand finishes on the round it began with; the next is
    // worked by the shop's own, which does the round as it ships.
    crate::pass(&hold, 2);
    moved(&rig, &first, "review", 0).await;
    moved(&rig, &second, "review", 0).await;
    let told = said(&rig).await;
    assert!(told.contains(&format!("Shop's own round has {second}.")), "{told}");
    assert!(!told.contains(&format!("Shop's own round has {first}.")), "{told}");
    assert_eq!(runs_under(&rig, "shop", &format!("round-{first}")).await, ["std/lane-round@17"]);
    assert_eq!(
        runs_under(&rig, "shop", &format!("round-{second}")).await,
        [format!("std/lane-round@{version}")]
    );
    assert_eq!(card(&rig, &second).await["status"], "review");

    // Taken away, the next card is worked by what ships again.
    let removed = remove_for(&rig, "shop", "std/lane-round").await;
    assert_eq!(removed["finds"]["version"], "17", "{removed}");
    assert_eq!(finds(&rig, "shop", "std/lane-round").await, ("17".into(), "program".into()));
    let third = add(&rig, "Add a shelf", &[]).await;
    move_card(&rig, &third, "ready", None).await;
    crate::pass(&hold, 1);
    moved(&rig, &third, "review", 0).await;
    assert!(!said(&rig).await.contains(&format!("Shop's own round has {third}.")));
    assert_eq!(runs_under(&rig, "shop", &format!("round-{third}")).await, ["std/lane-round@17"]);
}

/// The review's `next`, written as a project's own: the card is looked at
/// by one of the role, asked in the shop's own words, and what that comes
/// to is said as the review that ships says it.
pub(crate) const REVIEW: &str = r#"function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

function waits(one) {
  return !one || one.status === "in hand";
}

function next(view) {
  var about = view.about;
  var heard = view.heard || {};
  // Begun for its card, it begins to look once it is there; what else it
  // hears it lets be.
  if (heard.topic !== "instance.active") return { end: "on" };
  var decided = [{ key: "card", do: "board.get", with: { id: about.item } }];
  var card = found(view, "card");
  if (waits(card)) return { do: decided };
  if (card.status === "failed") return { do: decided.concat([{ key: "gone", do: "fail", with: { message: card.why } }]) };
  decided.push({ key: "looked", do: "agent.task", with: {
    role: about.role, seats: about.seats, needed: about.needed, looker: about.agent,
    thread: "review:" + about.item, pick: about.picks, after_restart: about.after_restart,
    restarts: about.restarts, asking: view.instance.id,
    about: { card: about.item, title: card.output.title },
    prompt: "Shop's own review of " + about.item + ", " + card.output.title + ": approve it, or send it back saying what to put right.",
  } });
  var looked = found(view, "looked");
  if (waits(looked)) return { do: decided };
  if (looked.status === "failed") return { do: decided.concat([{ key: "unlooked", do: "fail", with: { message: looked.why } }]) };
  var came = looked.output.came;
  if (came !== "passed" && came !== "failed") came = "undecided";
  var said = { topic: "review." + came, card: about.item, review: view.instance.key, project: about.project,
    words: looked.output.words, approved: looked.output.approved, seats: about.seats };
  if (came !== "undecided") { said.by = looked.output.by; said.against = looked.output.against; }
  decided.push({ key: came, do: "emit", with: said });
  if (waits(found(view, came))) return { do: decided };
  return { end: came };
}"#;

/// A stage that reviews nothing, written as a project's own: a card that
/// comes to its column is passed on at once, and says so.
pub(crate) const STAGE: &str = r#"function next(view) {
  var heard = view.heard || {};
  var row = view.about.row || {};
  var data = heard.data || {};
  if (view.by !== "came" || data.to !== row.column) return { end: "on" };
  var decided = [{ key: "passed", do: "board.move", with: { id: data.id, to: row.pass, note: "Passed by the shop's own stage." } }];
  var passed = (view.done || []).filter(function (one) { return one.key === "passed"; })[0];
  if (!passed || passed.status === "in hand") return { do: decided };
  return { end: "on" };
}"#;

/// What each reviewer was asked, oldest first.
async fn asked_to_review(rig: &Rig) -> Vec<String> {
    crate::fleets::given(rig, "shop-reviewer-1").await
}

#[tokio::test]
async fn a_projects_own_review_loaded_while_a_review_is_in_session_reviews_the_next_card_and_the_one_in_session_ends_as_it_began()
 {
    let (rig, at) = crate::fleets::rig().await;
    shop(&rig, json!({ "reviewers": 1 })).await;
    rig.send("/api/projects", json!({ "name": "Till", "set_up": false })).await;
    let hold = crate::fleets::hold(&at);
    let first = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &first, "ready", None).await;
    rig.event("agent.turn.started", |event| event.data["slot"] == "shop-reviewer-1").await;

    let own = written_from(&rig, "std/review", REVIEW).await;
    let loaded = load_for(&rig, "shop", &own).await;
    assert_eq!(loaded["replaces"], "14", "{loaded}");
    let version = loaded["version"].as_str().unwrap().to_string();
    assert_eq!(finds(&rig, "till", "std/review").await, ("14".into(), "program".into()));
    let second = add(&rig, "Add a till", &[]).await;
    move_card(&rig, &second, "ready", None).await;
    crate::fleets::let_go(&hold).await;
    moved(&rig, &first, "done", 0).await;
    crate::fleets::let_go(&hold).await;
    moved(&rig, &second, "done", 0).await;

    let asked = asked_to_review(&rig).await;
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(!asked[0].contains("Shop's own review"), "{}", asked[0]);
    assert!(asked[1].contains(&format!("Shop's own review of {second}, Add a till")), "{}", asked[1]);
    let all = running(&rig, "shop").await;
    let review_of = |card: &str| -> Vec<String> {
        let at = format!("review-{card}-");
        all.iter().filter(|(key, _)| key.starts_with(&at)).map(|(_, what)| what.clone()).collect()
    };
    assert_eq!(review_of(&first), ["std/review@14"]);
    assert_eq!(review_of(&second), [format!("std/review@{version}")]);

    remove_for(&rig, "shop", "std/review").await;
    let third = add(&rig, "Add a shelf", &[]).await;
    move_card(&rig, &third, "ready", None).await;
    crate::fleets::let_go(&hold).await;
    moved(&rig, &third, "done", 0).await;
    let asked = asked_to_review(&rig).await;
    assert!(!asked[2].contains("Shop's own review"), "{}", asked[2]);
}

#[tokio::test]
async fn a_stage_goes_on_as_it_ships_until_it_is_applied_again_and_then_runs_the_projects_own_until_it_is_taken_back()
 {
    let (rig, at) = crate::fleets::rig().await;
    shop(&rig, json!({ "reviewers": 1 })).await;
    let hold = crate::fleets::hold(&at);
    let stage = crate::fleets::row(&rig, "stages", "review").await;
    let key = format!("reviewing-{stage}");
    let first = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &first, "ready", None).await;
    rig.event("agent.turn.started", |event| event.data["slot"] == "shop-reviewer-1").await;

    // Loaded while a card is in review: the stage goes on as it ships, the
    // card's review ends and the card is merged as it would have been.
    let own = written_from(&rig, "std/reviewing", STAGE).await;
    let version = load_for(&rig, "shop", &own).await["version"].as_str().unwrap().to_string();
    assert_eq!(runs_under(&rig, "shop", &key).await, ["std/reviewing@22"]);
    crate::fleets::let_go(&hold).await;
    moved(&rig, &first, "done", 0).await;
    // Its row changed, the stage is started again by what is above it: it
    // is held to what it runs.
    crate::fleets::change(&rig, "stages", "review", json!({ "rounds": 3 })).await;
    assert_eq!(runs_under(&rig, "shop", &key).await, ["std/reviewing@22"]);

    // Applied again by hand, it takes the project's own.
    let took = take(&rig, "shop", "std/reviewing").await;
    assert_eq!(took["instances"][0]["key"], key.as_str(), "{took}");
    assert_eq!(runs_under(&rig, "shop", &key).await, [format!("std/reviewing@{version}")]);
    let second = add(&rig, "Add a till", &[]).await;
    move_card(&rig, &second, "ready", None).await;
    moved(&rig, &second, "done", 0).await;
    assert_eq!(asked_to_review(&rig).await.len(), 1, "the shop's own stage asks nobody");
    let listed = rig.read("/api/projects/shop/blueprints").await;
    let reviewing =
        listed["blueprints"].as_array().unwrap().iter().find(|one| one["name"] == "std/reviewing");
    let reviewing = reviewing.unwrap();
    assert_eq!((reviewing["from"].clone(), reviewing["version"].clone()), (json!("project"), json!(version)));
    assert_eq!(reviewing["finds"]["from"], "project", "{reviewing}");

    // Taken away, it goes on with the project's own until applied again.
    remove_for(&rig, "shop", "std/reviewing").await;
    assert_eq!(runs_under(&rig, "shop", &key).await, [format!("std/reviewing@{version}")]);
    take(&rig, "shop", "std/reviewing").await;
    assert_eq!(runs_under(&rig, "shop", &key).await, ["std/reviewing@22"]);
    let third = add(&rig, "Add a shelf", &[]).await;
    move_card(&rig, &third, "ready", None).await;
    crate::fleets::let_go(&hold).await;
    moved(&rig, &third, "done", 0).await;
    assert_eq!(asked_to_review(&rig).await.len(), 2);
}
