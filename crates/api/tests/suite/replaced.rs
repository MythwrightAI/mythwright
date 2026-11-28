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
    rig.read(&format!("/api/behaviours/{}/source", name.replace('/', "%2F"))).await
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
    rig.send("/api/behaviours", json!({ "source": source, "file": "own.js", "project": project })).await
}

/// Takes `project`'s own of `name` away: what the daemon answered.
pub(crate) async fn remove_for(rig: &Rig, project: &str, name: &str) -> Value {
    let path = format!("/api/behaviours/{}?project={project}", name.replace('/', "%2F"));
    let (status, answer) = rig.call(reqwest::Method::DELETE, &path, Some(&rig.token), None).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{answer}");
    answer
}

/// What begins in `project` under `name` now: its version and whose it is.
pub(crate) async fn finds(rig: &Rig, project: &str, name: &str) -> (String, String) {
    let shown = rig.read(&format!("/api/behaviours/{}?project={project}", name.replace('/', "%2F"))).await;
    let finds = &shown["finds"];
    (finds["version"].as_str().unwrap_or_default().into(), finds["from"].as_str().unwrap_or_default().into())
}

/// Every instance of the project, live or not, by its key: what each runs.
pub(crate) async fn running(rig: &Rig, project: &str) -> Vec<(String, String)> {
    let all = rig.read(&format!("/api/instances?project={project}&limit=1000")).await;
    let all = all["instances"].as_array().unwrap();
    all.iter()
        .map(|one| (one["key"].as_str().unwrap().to_string(), one["blueprint"].as_str().unwrap().to_string()))
        .collect()
}

/// What runs under `key` in the project, the newest first.
pub(crate) async fn runs_under(rig: &Rig, project: &str, key: &str) -> Vec<String> {
    running(rig, project).await.into_iter().filter(|(of, _)| of == key).map(|(_, what)| what).collect()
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
  decided.push({ key: "shipped", do: "call", with: { blueprint: "std/lane-round@16", with: about } });
  var shipped = found(view, "shipped");
  if (!shipped || shipped.status === "in hand") return { do: decided };
  if (shipped.status === "failed") return { do: decided.concat([{ key: "failed", do: "fail", with: { message: shipped.why } }]) };
  var said = {};
  Object.keys(shipped.output || {}).forEach(function (key) { if (key !== "instance") said[key] = shipped.output[key]; });
  return { end: "on", said: said };
}"#;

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
    rig.send("/api/projects", json!({ "name": "Till" })).await;
    let first = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &first, "ready", None).await;
    rig.event("agent.turn.started", |event| event.data["slot"] == "shop-worker-1").await;

    // Loaded with no restart, for the shop alone, in place of what ships.
    let own = written_from(&rig, "std/lane-round", ROUND).await;
    let loaded = load_for(&rig, "shop", &own).await;
    assert_eq!((loaded["name"].clone(), loaded["replaces"].clone()), (json!("std/lane-round"), json!("16")));
    let version = loaded["version"].as_str().unwrap().to_string();
    assert_eq!(finds(&rig, "shop", "std/lane-round").await, (version.clone(), "project".into()));
    assert_eq!(finds(&rig, "till", "std/lane-round").await, ("16".into(), "program".into()));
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
    assert_eq!(runs_under(&rig, "shop", &format!("round-{first}")).await, ["std/lane-round@16"]);
    assert_eq!(
        runs_under(&rig, "shop", &format!("round-{second}")).await,
        [format!("std/lane-round@{version}")]
    );
    assert_eq!(card(&rig, &second).await["status"], "review");

    // Taken away, the next card is worked by what ships again.
    let removed = remove_for(&rig, "shop", "std/lane-round").await;
    assert_eq!(removed["finds"]["version"], "16", "{removed}");
    assert_eq!(finds(&rig, "shop", "std/lane-round").await, ("16".into(), "program".into()));
    let third = add(&rig, "Add a shelf", &[]).await;
    move_card(&rig, &third, "ready", None).await;
    crate::pass(&hold, 1);
    moved(&rig, &third, "review", 0).await;
    assert!(!said(&rig).await.contains(&format!("Shop's own round has {third}.")));
    assert_eq!(runs_under(&rig, "shop", &format!("round-{third}")).await, ["std/lane-round@16"]);
}
