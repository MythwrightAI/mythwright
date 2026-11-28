//! How a stage's approved work is merged, as the behaviour its row's
//! `merges` names: each card as it passes (`std/merge-each`, what the text
//! `std/merge` did), a train gathered and gated once (`std/merge-train`),
//! one written by the team in JavaScript; onto the branch its `into`
//! names, stage after stage; and on to where its `routes` says.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, change, rig_told, shop_with};

use crate::lanes::{git, move_card, moved};

/// A factory whose worker writes a file of the card's own (`<card>.md`),
/// so that the work of cards gathered together never conflicts.
pub(crate) async fn rig() -> (Rig, PathBuf) {
    rig_told(|config| {
        config.adapters.retain(|(name, _)| name != "writer");
        let writes =
            ["read", "pick", "Card ", ":", "write", "%:picked%.md", "changed", "say", "I changed a file."];
        config.adapters.push(("writer".into(), crate::standin::argv(&writes)));
    })
    .await
}

/// A stage that reviews the cards of `column` and merges them, going on to
/// `pass`, with these cells of its own.
pub(crate) fn stage(column: &str, pass: &str, cells: Value) -> Value {
    let mut row = json!({
        "title": column, "column": column, "does": "review", "role": "reviewer", "pass": pass,
        "fail": "draft", "rounds": 1, "merge": true,
    });
    row.as_object_mut().unwrap().extend(cells.as_object().cloned().unwrap_or_default());
    row
}

pub(crate) fn work(pass: &str) -> Value {
    json!({ "title": "work", "column": "ready", "does": "work", "role": "worker", "pass": pass })
}

/// A shop whose board has these columns and whose fleet these stages.
pub(crate) async fn chain(rig: &Rig, columns: &[&str], stages: Value) -> PathBuf {
    shop_with(rig, columns, json!({ "workers": 1, "reviewers": 1, "stages": stages })).await
}

/// Cards added and moved to `ready`, one after another.
pub(crate) async fn cards(rig: &Rig, titles: &[&str]) -> Vec<String> {
    let mut ids = Vec::new();
    for title in titles {
        let id = add(rig, title, &[]).await;
        move_card(rig, &id, "ready", None).await;
        ids.push(id);
    }
    ids
}

/// The files of the cards a branch holds, each `<card>.md`.
pub(crate) fn holds(dir: &Path, branch: &str) -> Vec<String> {
    // One that is not there holds nothing (a branch never made is not a ref).
    let named = branch.strip_prefix("refs/heads/").unwrap_or(branch);
    if !named.chars().all(|c| c.is_ascii_hexdigit())
        && git(dir, &["branch", "--list", named]).trim().is_empty()
    {
        return Vec::new();
    }
    let listed = git(dir, &["ls-tree", "--name-only", branch]);
    let mut held: Vec<String> = listed
        .lines()
        .filter_map(|file| file.strip_suffix(".md"))
        .filter(|file| file.starts_with("shop-"))
        .map(str::to_string)
        .collect();
    held.sort();
    held
}

/// Every place a branch has been, oldest first: no branch is ever at a
/// commit that holds part of a train.
fn places(dir: &Path, branch: &str) -> Vec<Vec<String>> {
    let log = git(dir, &["reflog", "show", "--format=%H", branch]);
    let mut all: Vec<Vec<String>> = log.lines().map(|commit| holds(dir, commit)).collect();
    all.reverse();
    all
}

/// What the train said of each card, in order, by card.
pub(crate) async fn said_of(rig: &Rig) -> std::collections::BTreeMap<String, Vec<String>> {
    let query = journal::EventQuery { topics: "train.*".into(), limit: 10_000, ..Default::default() };
    let mut all: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for event in rig.said(query).await {
        if event.topic != "train.joined" && event.topic != "train.go" {
            let card = event.data["card"].as_str().unwrap_or_default().to_string();
            let at = event.data["train"].as_str().unwrap_or_default();
            all.entry(card).or_default().push(format!("{} {at}", event.topic));
        }
    }
    all
}

/// Says `train.go` for the stage of `column`, as the first card that had
/// waited long enough would.
pub(crate) async fn go(rig: &Rig, column: &str) {
    let source = format!(
        "blueprint: errand\nsteps:\n  go:\n    do: emit\n    with: {{ topic: train.go, project: shop, train: train-{column}, card: \"\" }}\n"
    );
    let went = rig.send("/api/apply", json!({ "project": "shop", "source": source, "wait": true })).await;
    assert_eq!(went["finished"]["status"], "ok", "{went}");
}

#[tokio::test]
async fn a_train_of_four_lands_on_the_projects_branch_at_once_and_each_card_is_done_once() {
    let (rig, _) = rig().await;
    let stages = json!([
        work("review"),
        stage("review", "done", json!({ "merges": "std/merge-train", "size": 4, "wait": "1h" }))
    ]);
    let dir = chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    let ids = cards(&rig, &["One", "Two", "Three", "Four"]).await;
    for id in &ids {
        moved(&rig, id, "done", 0).await;
    }
    // The project's branch went from none of them to all four, in one move.
    let branch = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    let went: Vec<Vec<String>> = places(&dir, &branch).into_iter().filter(|held| !held.is_empty()).collect();
    assert_eq!(went, std::slice::from_ref(&ids), "{went:?}");
    for (card, said) in said_of(&rig).await {
        assert_eq!(said, ["train.landed train-review"], "{card}");
    }
    // Each card's own merge was the train's, and the train stands for the next.
    let instances = rig.read("/api/instances?limit=500").await;
    let keepers: Vec<&Value> = instances["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["key"] == "train-review")
        .collect();
    assert_eq!(keepers.len(), 1, "{instances}");
    assert_eq!(keepers[0]["blueprint"], "std/merge-train-keeper@1");
}

#[tokio::test]
async fn trains_chained_onto_one_branch_after_another_land_every_card_once_a_stage_and_send_back_only_the_one_that_breaks_the_middle()
 {
    let (rig, _) = rig().await;
    let train = |into: &str, gates: &str| json!({ "merges": "std/merge-train", "size": 3, "wait": "1h", "into": into, "gates": gates });
    let stages = json!([
        work("c"),
        stage("c", "b", train("train/c", "")),
        // Its gates fail with the third card's work among what is gathered.
        stage("b", "a", train("train/b", "test ! -e shop-3.md")),
        stage("a", "done", json!({ "merges": "std/merge-train", "size": 2, "wait": "1h" })),
    ]);
    let dir = chain(&rig, &["draft", "ready", "doing", "c", "b", "a", "done"], stages).await;
    let ids = cards(&rig, &["One", "Two", "Three"]).await;
    moved(&rig, &ids[0], "done", 0).await;
    moved(&rig, &ids[1], "done", 0).await;
    moved(&rig, &ids[2], "draft", 0).await;
    let main = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();

    assert_eq!(holds(&dir, "train/c"), ids);
    assert_eq!(holds(&dir, "train/b"), ids[..2]);
    assert_eq!(holds(&dir, &main), ids[..2]);
    // No branch was ever at part of a train: each went from none of a
    // train's cards to all of them.
    assert_eq!(places(&dir, "train/c"), std::slice::from_ref(&ids));
    assert_eq!(places(&dir, "train/b"), [ids[..2].to_vec()]);
    let went: Vec<Vec<String>> = places(&dir, &main).into_iter().filter(|held| !held.is_empty()).collect();
    assert_eq!(went, [ids[..2].to_vec()]);
    // Each card is merged once a stage it reaches, or sent back once.
    let said = said_of(&rig).await;
    assert_eq!(said[&ids[0]], ["train.landed train-c", "train.landed train-b", "train.landed train-a"]);
    assert_eq!(said[&ids[1]], ["train.landed train-c", "train.landed train-b", "train.landed train-a"]);
    assert_eq!(said[&ids[2]], ["train.landed train-c", "train.refused train-b"]);
    let back = card(&rig, &ids[2]).await;
    assert_eq!(back["status"], "draft", "{back}");
}

/// A team's own router: a card labelled `hotfix` skips to the last train,
/// one that changes anything under `core/` goes to the middle one, and
/// any other goes on to the next column.
pub(crate) const ROUTER: &str = r#"
var meta = {
  name: "hotfix-first",
  takes: [
    { name: "project", kind: "text" }, { name: "item", kind: "text" },
    { name: "here", kind: "text", default: "" }, { name: "pass", kind: "text", default: "" },
    { name: "card", kind: "table" }, { name: "stages", kind: "list", default: [] }
  ],
  ends: ["on"]
};
function next(view) {
  var card = view.about.card || {};
  var labels = card.labels || [];
  if (labels.indexOf("hotfix") >= 0) return { end: "on", said: { into: "main-line" } };
  var paths = card.paths || [];
  if (paths.some(function (path) { return path.indexOf("core/") === 0; })) return { end: "on", said: { to: "b" } };
  return { end: "on", said: { to: view.about.pass } };
}
"#;

#[tokio::test]
async fn a_router_the_team_wrote_in_javascript_sends_each_card_where_it_says_and_a_card_is_routed_once() {
    let (rig, _) = rig().await;
    let loaded = rig.send("/api/behaviours", json!({ "source": ROUTER, "file": "hotfix-first.js" })).await;
    assert_eq!(loaded["name"], "hotfix-first", "{loaded}");
    let each = |into: &str| json!({ "merges": "std/merge-each", "into": into });
    let mut first = each("train/c");
    first["routes"] = json!("hotfix-first");
    // The last stage is the one that merges onto the main line, which the
    // router names.
    let stages = json!([
        work("c"),
        stage("c", "b", first),
        stage("b", "a", each("train/b")),
        stage("a", "done", each("main-line")),
    ]);
    let dir = chain(&rig, &["draft", "ready", "doing", "c", "b", "a", "done"], stages).await;
    let hotfix = add(&rig, "Fix the till", &[]).await;
    let labelled = rig
        .call(
            reqwest::Method::PATCH,
            &format!("/api/board/items/{hotfix}"),
            Some(&rig.token),
            Some(json!({ "labels": ["hotfix"] })),
        )
        .await;
    assert!(labelled.0.is_success(), "{labelled:?}");
    move_card(&rig, &hotfix, "ready", None).await;
    moved(&rig, &hotfix, "done", 0).await;
    let plain = cards(&rig, &["Add a shelf"]).await.remove(0);
    moved(&rig, &plain, "done", 0).await;

    let query =
        || journal::EventQuery { topics: "board.item.moved".into(), limit: 10_000, ..Default::default() };
    assert_eq!(rig_moves(&rig, query(), &hotfix).await, ["ready", "doing", "c", "a", "done"]);
    assert_eq!(rig_moves(&rig, query(), &plain).await, ["ready", "doing", "c", "b", "a", "done"]);
    assert_eq!(holds(&dir, "main-line"), [hotfix.clone(), plain.clone()]);
    assert_eq!(holds(&dir, "train/b"), std::slice::from_ref(&plain));
    // Asked once for each card, and only where the row names it.
    let routes: Vec<Value> = rig.read("/api/instances?limit=500").await["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["key"].as_str().unwrap_or_default().starts_with("route-"))
        .cloned()
        .collect();
    assert_eq!(routes.len(), 2, "{routes:?}");
}

pub(crate) async fn rig_moves(rig: &Rig, query: journal::EventQuery, id: &str) -> Vec<String> {
    rig.said(query)
        .await
        .iter()
        .filter(|event| event.data["id"] == id)
        .map(|event| event.data["to"].as_str().unwrap_or_default().to_string())
        .collect()
}

/// A team's own merge, in JavaScript: the card's branch merged into the
/// project's, and the card on or back as that came out.
const OWN_MERGE: &str = r#"
var said = function (name) { return { name: name, kind: "text", default: "" }; };
var meta = {
  name: "merge-quietly",
  takes: [
    { name: "project", kind: "text" }, { name: "item", kind: "text" }, said("title"), said("here"),
    said("pass"), said("fail"), said("by"), said("words"), { name: "person", kind: "flag", default: false },
    { name: "within", kind: "number", default: 14 }, { name: "approved", kind: "number", default: 0 },
    { name: "against", kind: "number", default: 0 }, { name: "looked", kind: "number", default: 1 },
    said("from"), said("to"), said("channel"), said("actor")
  ],
  does: ["place.merge"],
  ends: ["on", "back"]
};
function next(view) {
  var merged = (view.done || []).filter(function (one) { return one.key === "merged"; })[0];
  var item = view.about.item;
  if (!merged) return { do: [{ key: "merged", do: "place.merge", with: { item: item, message: item + ": merged quietly" } }] };
  if (merged.status !== "ended") return { wait: true };
  var came = merged.output.came;
  if (came === "merged" || came === "nothing") {
    return { end: "on", said: { came: "on", merged: came, says: "merged quietly", behind: false } };
  }
  return { end: "back", said: { came: "back", merged: came, says: "it no longer merges", behind: true } };
}
"#;

#[tokio::test]
async fn a_merge_the_team_wrote_in_javascript_merges_the_cards_its_row_names_it_for() {
    let (rig, _) = rig().await;
    let loaded =
        rig.send("/api/behaviours", json!({ "source": OWN_MERGE, "file": "merge-quietly.js" })).await;
    assert_eq!(loaded["name"], "merge-quietly", "{loaded}");
    let stages = json!([work("review"), stage("review", "done", json!({ "merges": "merge-quietly" }))]);
    let dir = chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    let id = cards(&rig, &["Add a cart"]).await.remove(0);
    moved(&rig, &id, "done", 0).await;
    let subject = git(&dir, &["log", "-1", "--format=%s", "HEAD"]);
    assert_eq!(subject.trim(), format!("{id}: merged quietly"));
    assert_eq!(card(&rig, &id).await["status"], "done");
}

#[tokio::test]
async fn a_card_under_way_in_a_train_ends_in_it_when_the_stage_is_switched_to_each_and_the_next_is_merged_at_once()
 {
    let (rig, _) = rig().await;
    let stages = json!([
        work("review"),
        stage("review", "done", json!({ "merges": "std/merge-train", "size": 2, "wait": "1h" }))
    ]);
    let dir = chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    let first = cards(&rig, &["One"]).await.remove(0);
    let in_train = first.clone();
    rig.event("train.joined", move |event| event.data["card"] == in_train.as_str()).await;
    change(&rig, "stages", "review", json!({ "merges": "std/merge-each" })).await;
    let second = cards(&rig, &["Two"]).await.remove(0);
    moved(&rig, &second, "done", 0).await;
    let branch = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    assert_eq!(
        holds(&dir, &branch),
        std::slice::from_ref(&second),
        "the second merged by itself, the first still waiting"
    );
    go(&rig, "review").await;
    moved(&rig, &first, "done", 0).await;
    assert_eq!(holds(&dir, &branch), [first.clone(), second.clone()]);
    let instances = rig.read("/api/instances?limit=500").await;
    let ran = |id: &str| {
        instances["instances"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["key"].as_str().unwrap_or_default().starts_with(&format!("merge-{id}-")))
            .map(|one| one["blueprint"].clone())
    };
    assert_eq!(
        (ran(&first), ran(&second)),
        (Some(json!("std/merge-train@1")), Some(json!("std/merge-each@1")))
    );
}

/// The same cards through a stage that merges with `merges`: where each
/// ended up, its history, and what the project's branch holds.
async fn merged_by(merges: &str) -> Value {
    let (rig, _) = rig().await;
    let stages = json!([work("review"), stage("review", "done", json!({ "merges": merges }))]);
    let dir = chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    let ids = cards(&rig, &["One", "Two", "Three"]).await;
    for id in &ids {
        moved(&rig, id, "done", 0).await;
    }
    let mut came = serde_json::Map::new();
    for id in &ids {
        let history = rig.read(&format!("/api/records/{id}/history")).await;
        // Each line counted as often as it was said: in what order the
        // work stage's own lines fall beside the review's is chance, and so
        // is whether a card waited for the one who works, in two factories.
        let turns = ["card.waiting", "card.taken"];
        let mut lines: Vec<String> = history["history"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|line| !turns.iter().any(|topic| line["topic"] == *topic))
            .map(|line| line["said"].to_string())
            .collect();
        lines.sort();
        came.insert(id.clone(), json!({ "status": card(&rig, id).await["status"], "history": lines }));
    }
    let branch = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    let subjects = git(&dir, &["log", "--first-parent", "--format=%s", &branch]);
    json!({ "cards": came, "branch": subjects.lines().collect::<Vec<_>>() })
}

#[tokio::test]
async fn each_card_merged_by_the_behaviour_comes_to_what_the_text_came_to_on_the_same_cards() {
    let text = merged_by("std/merge@5").await;
    let behaviour = merged_by("std/merge-each").await;
    assert_eq!(behaviour, text);
}

#[tokio::test]
async fn each_and_train_raced_on_one_project_each_card_comes_once_under_the_way_it_was_given_and_the_breaking_card_goes_back()
 {
    let (rig, _) = rig().await;
    // One check, run on what a card's merge left (`after`, taken back where
    // it fails) or on what a train gathered (`gates`): it fails with the
    // fourth card's work there.
    let check = "test ! -e shop-4.md";
    let cells = json!({
        "merges": "std/merge-each", "size": 2, "wait": "1h", "gates": check, "after": check, "after_fail": "revert",
    });
    let stages = json!([work("review"), stage("review", "done", cells)]);
    let dir = chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    let race = json!({
        "name": "merging", "project": "shop", "of": "std/merge-each", "per": "item", "counts": "cards",
        "ways": [
            { "name": "each", "blueprint": "std/merge-each@1" },
            { "name": "train", "blueprint": "std/merge-train@1" },
        ],
    });
    rig.send("/api/comparisons", race).await;
    let ids = cards(&rig, &["One", "Two", "Three", "Four", "Five", "Six"]).await;
    // Each comes to an end, or is kept by the train, waiting for one more:
    // the train's going is asked for only then, since which of two things
    // it hears it takes first is chance.
    for id in &ids {
        let card = id.clone();
        rig.event("**", move |event| {
            let to = event.data["to"].as_str().unwrap_or_default();
            let ended = event.topic == "board.item.moved"
                && event.data["id"] == card.as_str()
                && ["done", "draft"].contains(&to);
            let kept = event.topic == "instance.state"
                && ["waiting", "riding"].iter().any(|list| {
                    event.data[*list]
                        .as_array()
                        .is_some_and(|cards| cards.iter().any(|one| one["card"] == card.as_str()))
                });
            ended || kept
        })
        .await;
    }
    go(&rig, "review").await;
    for id in &ids {
        let card = id.clone();
        rig.event("board.item.moved", move |event| {
            event.data["id"] == card.as_str()
                && ["done", "draft"].contains(&event.data["to"].as_str().unwrap_or_default())
        })
        .await;
    }
    let instances = rig.read("/api/instances?limit=500").await;
    let way_of = |id: &str| {
        instances["instances"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["key"].as_str().unwrap_or_default().starts_with(&format!("merge-{id}-")))
            .map(|one| one["blueprint"].as_str().unwrap_or_default().to_string())
            .unwrap_or_default()
    };
    let mut came: std::collections::BTreeMap<String, std::collections::BTreeMap<String, u64>> =
        Default::default();
    for id in &ids {
        let status = card(&rig, id).await["status"].as_str().unwrap_or_default().to_string();
        let way = if way_of(id).starts_with("std/merge-train") { "train" } else { "each" };
        *came.entry(way.to_string()).or_default().entry(status.clone()).or_default() += 1;
        let meant = if id == "shop-4" { "draft" } else { "done" };
        assert_eq!(status, meant, "{id}, merged by {way}");
    }
    let branch = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    assert!(!holds(&dir, &branch).contains(&"shop-4".to_string()), "{:?}", holds(&dir, &branch));
    let shown = rig.read("/api/comparisons/merging").await;
    eprintln!("RACE came by way: {}", json!(came));
    eprintln!("RACE comparison: {}", shown);
    assert_eq!(came.values().flat_map(|by| by.values()).sum::<u64>(), 6);
}

#[tokio::test]
async fn a_card_moved_away_while_it_waits_in_a_train_is_not_landed_with_it_and_the_next_two_are() {
    let (rig, _) = rig().await;
    let stages = json!([
        work("review"),
        stage("review", "done", json!({ "merges": "std/merge-train", "size": 2, "wait": "1h" }))
    ]);
    let dir = chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    let first = cards(&rig, &["One"]).await.remove(0);
    let waits = first.clone();
    rig.event("train.joined", move |event| event.data["card"] == waits.as_str()).await;
    move_card(&rig, &first, "draft", Some("Not this week.")).await;
    let left = first.clone();
    rig.event("train.left", move |event| event.data["card"] == left.as_str() && event.data["why"] == "moved")
        .await;
    let others = cards(&rig, &["Two", "Three"]).await;
    for id in &others {
        moved(&rig, id, "done", 0).await;
    }
    let branch = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    assert_eq!(holds(&dir, &branch), others);
    assert_eq!(card(&rig, &first).await["status"], "draft");
    let said = said_of(&rig).await;
    assert_eq!(said[&first], ["train.left train-review"]);
}

#[tokio::test]
async fn the_boards_file_says_how_each_stage_merges_applies_a_change_of_it_and_refuses_a_name_of_nothing_with_its_line()
 {
    let (rig, _) = rig().await;
    let cells =
        json!({ "merges": "std/merge-train", "into": "train/c", "routes": "std/next-column", "size": 3 });
    let stages = json!([work("review"), stage("review", "done", cells)]);
    let dir = chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    let shown = rig.send("/api/projects/shop/settings/board/export", json!({})).await;
    let text = shown["text"].as_str().unwrap().to_string();
    for line in
        ["merges = \"std/merge-train\"", "into = \"train/c\"", "routes = \"std/next-column\"", "size = 3"]
    {
        assert!(text.contains(line), "the file says {line}: {text}");
    }
    let file = dir.join(brand::ID).join("boards").join("shop.toml");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), text);

    // A name of nothing is refused, naming its line, and nothing is written.
    let wrong = text.replacen("merges = \"std/merge-train\"", "merges = \"std/merge-tran\"", 1);
    let line = wrong.lines().position(|said| said.contains("std/merge-tran")).unwrap() + 1;
    let (status, refused) = apply_board(&rig, wrong).await;
    assert_eq!(status, reqwest::StatusCode::BAD_REQUEST, "{refused}");
    let why = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(
        why.contains(&format!(
            "line {line}: the row `review` of `stages` says `merges = \"std/merge-tran\"`"
        )),
        "{why}"
    );
    assert_eq!(merges_of_review(&rig).await, "std/merge-train");
    // So is a cell of the wrong kind.
    let (status, refused) = apply_board(&rig, text.replacen("size = 3", "size = \"three\"", 1)).await;
    assert_eq!(status, reqwest::StatusCode::BAD_REQUEST, "{refused}");
    // And a change of strategy is applied, in one write.
    let (status, applied) =
        apply_board(&rig, text.replacen("merges = \"std/merge-train\"", "merges = \"std/merge-each\"", 1))
            .await;
    assert!(status.is_success(), "{applied}");
    assert_eq!(merges_of_review(&rig).await, "std/merge-each");
}

/// Applies `text` as `shop`'s board file.
async fn apply_board(rig: &Rig, text: String) -> (reqwest::StatusCode, Value) {
    let body = json!({ "text": text, "over": false });
    rig.call(reqwest::Method::POST, "/api/projects/shop/settings/board/apply", Some(&rig.token), Some(body))
        .await
}

/// What the review stage's row says merges its cards.
async fn merges_of_review(rig: &Rig) -> Value {
    let rows = rig.read("/api/collections/shop/stages/records").await;
    let row =
        rows["records"].as_array().unwrap().iter().find(|row| row["data"]["title"] == "review").cloned();
    row.map(|row| row["data"]["merges"].clone()).unwrap_or(Value::Null)
}

/// Routes `id` by hand to the stage `to`, saying why: what was answered.
async fn route(rig: &Rig, id: &str, to: &str, why: &str) -> Value {
    rig.send(&format!("/api/board/items/{id}/route"), json!({ "to": to, "why": why })).await
}

fn chained_by_hand(gates: &str, size: u64) -> Value {
    json!([
        work("c"),
        stage(
            "c",
            "b",
            json!({ "merges": "std/merge-train", "size": size, "wait": "1h", "into": "train/c", "gates": gates })
        ),
        stage("b", "a", json!({ "merges": "std/merge-each", "into": "train/b" })),
        stage("a", "done", json!({ "merges": "std/merge-each" })),
    ])
}

#[tokio::test]
async fn a_card_routed_by_hand_while_it_waits_for_a_train_is_moved_at_once_out_of_the_train_saying_who_and_why()
 {
    let (rig, _) = rig().await;
    let dir = chain(&rig, &["draft", "ready", "doing", "c", "b", "a", "done"], chained_by_hand("", 2)).await;
    let id = cards(&rig, &["Fix the till"]).await.remove(0);
    let waits = id.clone();
    rig.event("train.joined", move |event| event.data["card"] == waits.as_str()).await;
    let routed = route(&rig, &id, "a", "the till is down").await;
    assert_eq!(routed["came"], "moved", "{routed}");
    moved(&rig, &id, "done", 0).await;
    assert_eq!(rig_moves(&rig, moves(), &id).await, ["ready", "doing", "c", "a", "done"]);
    let said = said_of(&rig).await;
    assert_eq!(said[&id], ["train.left train-c"]);
    assert!(holds(&dir, "train/c").is_empty(), "{:?}", holds(&dir, "train/c"));
    let branch = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    assert_eq!(holds(&dir, &branch), std::slice::from_ref(&id));
    let history = rig.read(&format!("/api/records/{id}/history")).await;
    let lines: Vec<&str> =
        history["history"].as_array().unwrap().iter().filter_map(|line| line["said"].as_str()).collect();
    assert!(lines.iter().any(|line| line.contains("routed to a: the till is down")), "{lines:?}");
    // Routed to a stage there is none of, it says which there are.
    let (status, refused) = rig
        .call(
            reqwest::Method::POST,
            &format!("/api/board/items/{id}/route"),
            Some(&rig.token),
            Some(json!({ "to": "z" })),
        )
        .await;
    assert_eq!(status, reqwest::StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("has no stage called `z`"), "{refused}");
}

#[tokio::test]
async fn a_card_routed_by_hand_while_its_train_is_gated_is_not_moved_until_the_train_lands_and_then_goes_there()
 {
    let (rig, at) = rig().await;
    let gate = at.join("hold-gates");
    crate::hold(&gate);
    let gates = format!("'{}' held '{}' gates", crate::STANDIN, gate.display());
    let dir =
        chain(&rig, &["draft", "ready", "doing", "c", "b", "a", "done"], chained_by_hand(&gates, 1)).await;
    let id = cards(&rig, &["Fix the till"]).await.remove(0);
    rig.event("step.started", |event| event.data["target"] == "shell").await;
    let routed = route(&rig, &id, "a", "the till is down").await;
    assert_eq!(routed["came"], "held", "{routed}");
    assert_eq!(card(&rig, &id).await["status"], "c", "not moved while its train's gates run");
    crate::let_go("the train's gates to be running", &gate).await;
    moved(&rig, &id, "done", 0).await;
    assert_eq!(rig_moves(&rig, moves(), &id).await, ["ready", "doing", "c", "a", "done"]);
    assert_eq!(holds(&dir, "train/c"), std::slice::from_ref(&id), "it landed with its train first");
    assert!(holds(&dir, "train/b").is_empty());
    // No router was asked for it: it went where it was sent.
    let instances = rig.read("/api/instances?limit=500").await;
    let routes = instances["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["key"] == format!("route-{id}"))
        .count();
    assert_eq!(routes, 0);
}

pub(crate) fn moves() -> journal::EventQuery {
    journal::EventQuery { topics: "board.item.moved".into(), limit: 10_000, ..Default::default() }
}

#[tokio::test]
async fn a_chain_fans_out_by_a_router_and_gathers_two_stages_into_one_train_that_lands_both_at_once() {
    let (rig, _) = rig().await;
    rig.send("/api/behaviours", json!({ "source": ROUTER, "file": "hotfix-first.js" })).await;
    let train = json!({ "merges": "std/merge-train", "size": 2, "wait": "1h", "into": "main-line" });
    let stages = json!([
        work("c"),
        stage("c", "b", json!({ "merges": "std/merge-each", "into": "train/c", "routes": "hotfix-first" })),
        stage("b", "a", json!({ "merges": "std/merge-each", "into": "train/b" })),
        stage("a", "done", train),
    ]);
    let dir = chain(&rig, &["draft", "ready", "doing", "c", "b", "a", "done"], stages).await;
    let hotfix = add(&rig, "Fix the till", &[]).await;
    let labels = json!({ "labels": ["hotfix"] });
    let labelled = rig
        .call(reqwest::Method::PATCH, &format!("/api/board/items/{hotfix}"), Some(&rig.token), Some(labels))
        .await;
    assert!(labelled.0.is_success(), "{labelled:?}");
    move_card(&rig, &hotfix, "ready", None).await;
    let plain = cards(&rig, &["Add a shelf"]).await.remove(0);
    for id in [&hotfix, &plain] {
        moved(&rig, id, "done", 0).await;
    }
    assert_eq!(rig_moves(&rig, moves(), &hotfix).await, ["ready", "doing", "c", "a", "done"]);
    assert_eq!(rig_moves(&rig, moves(), &plain).await, ["ready", "doing", "c", "b", "a", "done"]);
    assert_eq!(holds(&dir, "train/b"), std::slice::from_ref(&plain));
    // The two came to `a` by two ways and landed together, in one move.
    let went = places(&dir, "main-line");
    assert_eq!(went, [vec![hotfix.clone(), plain.clone()]], "{went:?}");
}

#[tokio::test]
async fn a_card_merged_onto_a_branch_of_its_own_says_which_card_it_is_and_what_its_merge_follows_up_is_read_there()
 {
    let (rig, _) = rig().await;
    let stages = json!([
        work("c"),
        stage("c", "b", json!({ "merges": "std/merge-each", "into": "train/c" })),
        stage("b", "done", json!({ "merges": "std/merge-train", "size": 1, "into": "train/b" })),
    ]);
    let dir = chain(&rig, &["draft", "ready", "doing", "c", "b", "done"], stages).await;
    let id = cards(&rig, &["Add a cart"]).await.remove(0);
    moved(&rig, &id, "done", 0).await;
    for (branch, prefix) in [("train/c", format!("merge-{id}-")), ("train/b", format!("merge-{id}-"))] {
        let said = git(&dir, &["log", "--merges", "--format=%H %(trailers:key=Item,valueonly)", branch]);
        let merge = said
            .lines()
            .find(|line| line.trim_end().ends_with(&id))
            .unwrap_or_else(|| panic!("{branch} has no merge that says {id}: {said}"));
        let commit = merge.split_whitespace().next().unwrap().to_string();
        // Each stage's merge of it found its own merge on its own branch.
        let instances = rig.read("/api/instances?limit=500").await;
        let mut found = Vec::new();
        for one in instances["instances"].as_array().unwrap() {
            if one["key"].as_str().unwrap_or_default().starts_with(&prefix) {
                let runs = rig.read(&format!("/api/runs?instance={}", one["id"].as_str().unwrap())).await;
                for run in runs["runs"].as_array().unwrap() {
                    let whole = rig.read(&format!("/api/runs/{}", run["id"].as_str().unwrap())).await;
                    for step in whole["steps"].as_array().unwrap() {
                        if step["step"] == "follows" {
                            found.push(step["output"]["merged"].as_str().unwrap_or_default().to_string());
                        }
                    }
                }
            }
        }
        assert!(found.contains(&commit), "{branch}: {commit} is not among what follows found: {found:?}");
    }
}

#[tokio::test]
async fn a_train_whose_gates_fail_with_on_fail_fix_adds_a_card_for_the_fixer_and_its_cards_wait_for_the_next_train()
 {
    let (rig, _) = rig().await;
    let cells = json!({
        "merges": "std/merge-train", "size": 2, "wait": "1h", "gates": "test ! -e shop-1.md", "on_fail": "fix",
        "fixer": "worker",
    });
    let stages = json!([work("review"), stage("review", "done", cells)]);
    let dir = chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    let ids = cards(&rig, &["One", "Two"]).await;
    let added = rig
        .event("board.item.created", |event| {
            event.data["title"].as_str().unwrap_or_default().starts_with("Put right what the train of")
        })
        .await;
    let fix = card(&rig, added.data["id"].as_str().unwrap()).await;
    assert_eq!(fix["title"], "Put right what the train of shop-1, shop-2 breaks", "{fix}");
    assert_eq!(added.data["status"], "ready", "in the column the fixer works: {:?}", added.data);
    assert_eq!(fix["more"]["fixes"], json!(ids), "{fix}");
    assert!(fix["body"].as_str().unwrap_or_default().contains("test ! -e shop-1.md"), "{fix}");
    // The train's cards wait for the next train, with the fix: neither
    // landed nor sent back, and nothing of them on the project's branch.
    let keeper = rig
        .event("instance.state", |event| {
            event.data["riding"] == json!([])
                && event.data["waiting"].as_array().is_some_and(|all| all.len() == 2)
        })
        .await;
    assert_eq!(keeper.data["waiting"].as_array().unwrap().len(), 2, "{:?}", keeper.data);
    let said = said_of(&rig).await;
    assert!(said.values().all(|said| said.is_empty()), "{said:?}");
    for id in &ids {
        assert_eq!(card(&rig, id).await["status"], "review");
    }
    let branch = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    assert!(holds(&dir, &branch).is_empty());
}
