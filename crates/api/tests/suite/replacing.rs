//! Every name a project could fork as a text, as a project's own
//! behaviour: each of the 75 texts that shipped (`blueprints/std` at the
//! installed build, `67fab12b`), a row each. Of those, each name a
//! behaviour still answers to can be the project's own, loaded with no
//! restart, and is held to the same, a name at a time:
//!
//! 1. loaded for one project, it is what begins there under the name from
//!    then on, in place of what ships, and every other project goes on
//!    with what ships;
//! 2. what is in hand finishes on the version it began with, a version
//!    loaded since or not;
//! 3. what begins after runs the project's own, at its current version;
//! 4. what stands goes on with what it runs until it is applied again by
//!    hand (`take`), and then takes what the name finds;
//! 5. taken away, what begins in the project finds what ships again, and
//!    what stands keeps the project's own until it is applied again.
//!
//! And what a person begins a fork from loads for each as it is handed
//! out: the text of one that ships as JavaScript, its version taken out;
//! what one that ships in Rust says of itself, with its `next` not yet
//! written. The rest of the 75 are no behaviour now (each was folded into
//! another, is a setting, or was retired), and a behaviour under one is
//! refused.
//!
//! With real work, for the round, a review and a stage: `replaced.rs`.

use serde_json::{Value, json};

use crate::Rig;
use crate::replaced::{begun_from, finds, load_for, remove_for, take};

/// Every text that shipped at the installed build, and what it is now.
const SHIPPED: &[(&str, Now)] = &[
    ("std/ab", Now::Script),
    ("std/agent", Now::Rust),
    ("std/arrangement", Now::Rust),
    ("std/board", Now::Rust),
    ("std/bot", Now::Script),
    ("std/canary-stage", Now::Gone),
    ("std/cards", Now::Rust),
    ("std/chain-wait", Now::Script),
    ("std/chain", Now::Script),
    ("std/cleared", Now::Gone),
    ("std/contended", Now::Script),
    ("std/contest", Now::Script),
    ("std/discuss", Now::Script),
    ("std/discussion-turn", Now::Gone),
    ("std/discussion", Now::Script),
    ("std/dispatch", Now::Gone),
    ("std/docs", Now::Script),
    ("std/due", Now::Gone),
    ("std/entry", Now::Script),
    ("std/environments", Now::Script),
    ("std/feature-round", Now::Gone),
    ("std/feature", Now::Gone),
    ("std/features", Now::Gone),
    ("std/flags-due", Now::Gone),
    ("std/flags", Now::Script),
    ("std/fleet", Now::Rust),
    ("std/judge-scores", Now::Script),
    ("std/judge-seat", Now::Gone),
    ("std/judge-talk", Now::Gone),
    ("std/judge", Now::Script),
    ("std/keep", Now::Rust),
    ("std/lane-round", Now::Rust),
    ("std/later", Now::Rust),
    ("std/log-feed", Now::Script),
    ("std/looked", Now::Gone),
    ("std/merge", Now::Rust),
    ("std/mockups", Now::Script),
    ("std/onward", Now::Gone),
    ("std/owed", Now::Gone),
    ("std/pass-by-hand", Now::Rust),
    ("std/pipeline-at", Now::Script),
    ("std/pipeline-timed", Now::Gone),
    ("std/pipeline", Now::Script),
    ("std/plan", Now::Script),
    ("std/planning", Now::Rust),
    ("std/pool", Now::Rust),
    ("std/profile", Now::Script),
    ("std/project", Now::Rust),
    ("std/proposal-round", Now::Script),
    ("std/proposal", Now::Script),
    ("std/resumed", Now::Gone),
    ("std/review", Now::Rust),
    ("std/reviewing", Now::Rust),
    ("std/role", Now::Rust),
    ("std/rolling-step", Now::Gone),
    ("std/rolling", Now::Script),
    ("std/run", Now::Rust),
    ("std/segments", Now::Gone),
    ("std/send", Now::Rust),
    ("std/signin", Now::Gone),
    ("std/site", Now::Script),
    ("std/slot", Now::Script),
    ("std/snapshot", Now::Script),
    ("std/store", Now::Script),
    ("std/table", Now::Script),
    ("std/through", Now::Gone),
    ("std/timed-card", Now::Gone),
    ("std/timed-table", Now::Gone),
    ("std/timed", Now::Gone),
    ("std/told", Now::Script),
    ("std/topics", Now::Script),
    ("std/turn", Now::Rust),
    ("std/watch", Now::Script),
    ("std/work", Now::Rust),
    ("std/working", Now::Rust),
];

/// What a text that shipped is now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Now {
    /// A behaviour that ships in Rust.
    Rust,
    /// A behaviour that ships as JavaScript.
    Script,
    /// No behaviour: folded into another, a setting, or retired (`behaviours::retired`).
    Gone,
}

/// A project's own of `name` at `version`, which stands, hearing what is
/// said to poke it, and whose main run waits to be told to go on: each
/// says which version it is as it answers. Applied again, it is carried
/// over, as a stage that ships is.
fn own(name: &str, version: &str) -> String {
    format!(
        r#"var meta = {{
  name: "{name}",
  version: "{version}",
  takes_more: true,
  takes: [{{ name: "tag", kind: "text", default: "", sentence: "What it is told apart by." }}],
  hears: [{{ name: "poked", on: "test.poked", where: {{ project: "shop" }} }}],
  ends: ["own"],
  carried: true,
}};

function said(view, key) {{
  return (view.done || []).filter(function (one) {{ return one.key === key; }})[0];
}}

function next(view) {{
  var tag = view.about.tag;
  var by = view.by || "main";
  var decided = [];
  if (by === "main") {{
    decided.push({{ key: "go", do: "wait", with: {{ event: "test.go", where: "event.data.tag == '" + tag + "'" }} }});
    var go = said(view, "go");
    if (!go || go.status === "in hand") return {{ do: decided }};
  }}
  decided.push({{ key: "answered", do: "emit", with: {{ topic: "test.answered", tag: tag, by: by, version: "{version}" }} }});
  var answered = said(view, "answered");
  if (!answered || answered.status === "in hand") return {{ do: decided }};
  return {{ end: "own", said: {{ version: "{version}" }} }};
}}
"#
    )
}

/// The version what ships under `name` is at.
async fn shipped(rig: &Rig, name: &str) -> String {
    let shown = rig.read(&format!("/api/blueprints/{}", name.replace('/', "%2F"))).await;
    let versions = shown["versions"].as_array().unwrap();
    let ships = versions.iter().find(|one| one["shipped"] == true);
    ships.unwrap_or_else(|| panic!("nothing ships as {name}: {shown}"))["version"].as_str().unwrap().into()
}

/// Says `topic` in the shop, as something there would: where the rig had
/// got to before, which what it brings about comes after.
async fn say(rig: &Rig, topic: &str, data: Value) -> u64 {
    let before = rig.mark();
    let journal = rig.node().app.studio.collections.journal_of("shop");
    journal.emit(topic, kernel::Source::default(), data).await.unwrap();
    before
}

/// What the instance tagged `tag` answered after `after`, as which version.
async fn answered(rig: &Rig, tag: &str, by: &str, after: u64) -> String {
    let (tag, by) = (tag.to_string(), by.to_string());
    let event = rig
        .event("test.answered", move |event| {
            event.seq > after && event.data["tag"] == tag.as_str() && event.data["by"] == by.as_str()
        })
        .await;
    event.data["version"].as_str().unwrap().to_string()
}

/// Pokes what stands in the shop: what the one tagged `tag` answered as.
async fn poked(rig: &Rig, tag: &str) -> String {
    let at = say(rig, "test.poked", json!({ "project": "shop" })).await;
    answered(rig, tag, "poked", at).await
}

/// Starts `name` by its name in the shop, tagged `tag`: what it runs.
async fn begun(rig: &Rig, name: &str, tag: &str) -> String {
    let asked =
        json!({ "blueprint": name, "project": "shop", "key": tag, "params": { "tag": tag }, "wait": false });
    let applied = rig.send("/api/apply", asked).await;
    let id = applied["instance"].as_str().unwrap_or_else(|| panic!("{applied}"));
    rig.read(&format!("/api/processes/{id}")).await["instance"]["blueprint"].as_str().unwrap().to_string()
}

/// A factory with a project `shop` and another, `till`.
async fn shop_and_till() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/projects", json!({ "name": "Till", "set_up": false })).await;
    rig
}

/// Holds `name` to all five, as the module says: what each came to, for
/// the table a failure prints.
async fn replaced(rig: &Rig, name: &str) {
    let ships = shipped(rig, name).await;
    let (first, second) = (format!("own-{}-1", name.len()), format!("own-{}-2", name.len()));

    // 1. Loaded for the shop, with no restart, in place of what ships.
    let loaded = load_for(rig, "shop", &own(name, &first)).await;
    assert_eq!(loaded["replaces"], ships.as_str(), "{name}: {loaded}");
    assert_eq!(finds(rig, "shop", name).await, (first.clone(), "project".into()), "{name}");
    assert_eq!(finds(rig, "till", name).await, (ships.clone(), "program".into()), "{name}");

    // 2 and 3. New work is the project's own; one in hand goes on as it
    // began after another version is loaded.
    let named = |version: &str| format!("{name}@{version}");
    assert_eq!(begun(rig, name, "standing").await, named(&first), "{name}");
    load_for(rig, "shop", &own(name, &second)).await;
    assert_eq!(finds(rig, "shop", name).await, (second.clone(), "project".into()), "{name}");
    let go = say(rig, "test.go", json!({ "tag": "standing" })).await;
    assert_eq!(
        answered(rig, "standing", "main", go).await,
        first,
        "{name}: in hand, it finishes as it began"
    );
    assert_eq!(begun(rig, name, "new").await, named(&second), "{name}: what begins after runs the current");

    // 4. What stands keeps its version until applied again by hand.
    assert_eq!(poked(rig, "standing").await, first, "{name}");
    let took = take(rig, "shop", name).await;
    assert_eq!(took["instances"].as_array().unwrap().len(), 1, "{name}: only what runs another: {took}");
    assert_eq!(poked(rig, "standing").await, second, "{name}");

    // 5. Taken away: what begins in the shop finds what ships; what stands
    // keeps the project's own until applied again.
    let removed = remove_for(rig, "shop", name).await;
    assert_eq!(removed["finds"]["version"], ships.as_str(), "{name}: {removed}");
    assert_eq!(finds(rig, "shop", name).await, (ships.clone(), "program".into()), "{name}");
    assert_eq!(poked(rig, "standing").await, second, "{name}");
    let listed = rig.read("/api/projects/shop/blueprints").await;
    let listed = listed["blueprints"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned();
    let listed = listed.unwrap_or_else(|| panic!("{name} is not listed as running in the shop"));
    assert_eq!(listed["finds"]["from"], "program", "{name}: {listed}");
    assert_eq!(listed["from"], "project", "{name}: what runs is the shop's own still: {listed}");

    // Stopped, so that the next name's pokes are not answered by these.
    let live = rig.read("/api/processes?project=shop&live=true&limit=1000").await;
    for one in live["instances"].as_array().unwrap() {
        if one["key"] == "standing" || one["key"] == "new" {
            rig.send(&format!("/api/processes/{}/stop", one["id"].as_str().unwrap()), json!({})).await;
        }
    }
}

/// What a person begins a fork of `name` from, as it is handed out, made
/// loadable: a script's own text with its version taken out, or what one
/// in Rust says of itself as it is (its `next` not yet written).
async fn fork_from(rig: &Rig, name: &str, now: Now) -> String {
    let begun = begun_from(rig, name).await;
    let text = begun["source"].as_str().unwrap_or_else(|| panic!("{name}: {begun}"));
    match now {
        Now::Rust => {
            assert_eq!(begun["written"], "rust", "{name}");
            text.to_string()
        }
        _ => {
            assert_eq!(begun["written"], "javascript", "{name}");
            assert!(text.contains(&format!("name: \"{name}\"")), "{name}: {text}");
            let lines: Vec<&str> = text.lines().collect();
            let at = lines.iter().position(|line| line.starts_with("  version:")).expect("a version line");
            let kept: Vec<&str> =
                lines.iter().enumerate().filter(|(nth, _)| *nth != at).map(|(_, line)| *line).collect();
            kept.join("\n")
        }
    }
}

async fn every(now: Now) {
    let rig = shop_and_till().await;
    rig.send("/api/projects", json!({ "name": "Forks", "set_up": false })).await;
    for (name, _) in SHIPPED.iter().filter(|(_, is)| *is == now) {
        // Begun from what is handed out, it loads as a project's own.
        let fork = fork_from(&rig, name, now).await;
        let loaded = load_for(&rig, "forks", &fork).await;
        assert_eq!(loaded["name"], *name, "{loaded}");
        remove_for(&rig, "forks", name).await;
        replaced(&rig, name).await;
    }
}

#[tokio::test]
async fn every_name_that_ships_in_rust_can_be_a_projects_own_loaded_live_held_to_what_it_began_with_and_given_back()
 {
    every(Now::Rust).await;
}

#[tokio::test]
async fn every_name_that_ships_as_javascript_can_be_a_projects_own_loaded_live_held_to_what_it_began_with_and_given_back()
 {
    every(Now::Script).await;
}

#[tokio::test]
async fn a_text_that_shipped_and_is_no_behaviour_now_is_no_name_a_projects_own_can_take() {
    let rig = shop_and_till().await;
    let gone: Vec<&str> = SHIPPED.iter().filter(|(_, is)| *is == Now::Gone).map(|(name, _)| *name).collect();
    assert_eq!(gone.len(), 23);
    assert_eq!(SHIPPED.len(), 75);
    for name in gone {
        let (status, refused) = rig
            .call(
                reqwest::Method::POST,
                "/api/blueprints",
                Some(&rig.token),
                Some(json!({ "source": own(name, "own-1"), "file": "own.js", "project": "shop" })),
            )
            .await;
        assert_eq!(status, reqwest::StatusCode::BAD_REQUEST, "{name}: {refused}");
        let said = refused["error"]["message"].as_str().unwrap();
        assert!(said.contains(&format!("`{name}` is no blueprint that ships here")), "{said}");
    }
}
