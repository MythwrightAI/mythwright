//! A judge a project writes itself, as JavaScript, loaded while the factory
//! runs and named by a test's `judging`: it is called with the entries as
//! the judges that ship are, asks in its own words, and what it comes to is
//! what the test takes. One that declares only the settings it uses says
//! that it takes more (`takes_more`), and is handed only those.

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, given, says, shop};
use crate::lanes::{move_card, moved};

/// One judge asked in the project's own words, whose pick is taken only
/// where it says why in a line of its own; else a person is asked.
pub(crate) const HOUSE: &str = r#"
var meta = {
  name: "house-judge",
  takes: [
    { name: "project", kind: "text" }, { name: "item", kind: "text" }, { name: "entries", kind: "list" },
    { name: "judge_slot", kind: "text", default: "" }, { name: "judge_role", kind: "text", default: "reviewer" },
    { name: "seats", kind: "number", default: 1 }, { name: "needed", kind: "number", default: 0 },
    { name: "council", kind: "text", default: "votes" }, { name: "stretches", kind: "number", default: 3 },
    { name: "told", kind: "text", default: "" }, { name: "then", kind: "text", default: "person" },
    { name: "scale", kind: "number", default: 10 }, { name: "blind", kind: "flag", default: true },
    { name: "not", kind: "list", default: [] }, { name: "asking", kind: "text", default: "" },
  ],
  does: ["agent.task"],
  ends: ["done"],
};

function next(view) {
  var about = view.about;
  var letters = about.entries.map(function (one) { return one.letter; });
  var asked = {
    slot: about.judge_slot, role: about.judge_role, thread: "judge:" + about.item + ":house",
    not: about.not, options: letters, asking: "house-" + about.asking,
    prompt: "Our house rule: pick the entry a newcomer could read first, and say why on a line that " +
      "begins WHY:. The entries are " + letters.join(", ") + ", each in its place.",
  };
  var done = (view.done || [])[0];
  if (!done || done.status === "in hand") return { do: [{ key: "pick", do: "agent.task", with: asked }] };
  var out = done.output || {};
  var pick = about.entries.filter(function (one) { return one.letter === out.decision; })[0];
  var said = about.entries.map(function (one) {
    return { way: one.way, said: one === pick ? [out.reply || ""] : [] };
  });
  if (!pick || (out.reply || "").indexOf("WHY:") < 0) {
    return { end: "done", said: { judged: "undecided", winner: "", why: "the house judge gave no reason",
      said: said, by: "" } };
  }
  return { end: "done", said: { judged: "won", winner: pick.way, why: "", said: said, by: out.slot || "" } };
}
"#;

/// A judge that declares only what it uses, the entries, and takes the first.
const FIRST: &str = r#"
var meta = {
  name: "first-judge", takes: [{ name: "entries", kind: "list" }], takes_more: true, ends: ["done"],
};
function next(view) {
  var entries = view.about.entries;
  var said = entries.map(function (one) { return { way: one.way, said: [] }; });
  return { end: "done", said: { judged: "won", winner: entries[0].way, why: "", said: said, by: "" } };
}
"#;

/// A shop whose tests are judged by `source`, loaded as `file`; `before`
/// is done once it is loaded and before the card is tested.
async fn judged_by(source: &str, file: &str, before: impl FnOnce(&PathBuf)) -> (Rig, PathBuf, String) {
    let (rig, at) = crate::fleets::rig().await;
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "writer" },
        { "title": "otter", "role": "otter", "count": 1, "adapter": "writer" },
        { "title": "slate", "role": "slate", "count": 1, "adapter": "writer" },
        { "title": "reviewer", "role": "reviewer", "count": 1, "adapter": "critic", "permission": "read" },
        { "title": "judge", "role": "judge", "count": 1, "adapter": "critic", "permission": "read" },
    ]);
    shop(&rig, json!({ "agents": agents })).await;
    let ab =
        json!({ "blueprint": "std/ab", "project": "shop", "params": { "project": "shop" }, "wait": true });
    assert_eq!(rig.send("/api/apply", ab).await["finished"]["status"], "ok");
    // mw behaviour load <file>
    let loaded = rig.send("/api/behaviours", json!({ "source": source, "file": file })).await;
    let name = loaded["name"].as_str().unwrap_or_else(|| panic!("{loaded}")).to_string();
    before(&at);

    let id = add(&rig, "Add a cart", &[]).await;
    let fields = json!({ "card": id, "contenders": ["otter", "slate"], "judges": "judge", "judging": name });
    let before = rig.mark();
    let test = rig.send("/api/collections/shop/contests/records", json!({ "fields": fields })).await;
    let test = test["id"].as_str().unwrap().to_string();
    rig.event("fleet.arranged", move |event| event.seq > before).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "done", 0).await;
    (rig, at, test)
}

/// Each entry's row, by its letter.
async fn entries(rig: &Rig) -> impl Fn(&str) -> Value {
    let all = rig.read("/api/collections/shop/entries/records").await["records"].clone();
    move |letter: &str| -> Value {
        all.as_array().unwrap().iter().find(|row| row["data"]["letter"] == letter).unwrap()["data"].clone()
    }
}

#[tokio::test]
async fn a_judge_the_project_writes_itself_as_javascript_judges_its_test_in_its_own_words() {
    let said =
        |at: &PathBuf| says(at, "shop-judge-1", "B reads plainest.\nWHY: it is the shorter of the two.", "B");
    let (rig, _, test) = judged_by(HOUSE, "house-judge.js", said).await;

    // The judge was asked once, in the house's words, and not in the words of the judges that ship.
    let asked = given(&rig, "shop-judge-1").await;
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(
        asked[0].starts_with("Our house rule: pick the entry a newcomer could read first"),
        "{}",
        asked[0]
    );
    // What it picked is what the test took, and what it said is kept on the winner's row.
    let of = entries(&rig).await;
    assert_eq!((of("A")["verdict"].as_str(), of("B")["verdict"].as_str()), (Some("lost"), Some("won")));
    assert!(of("B")["scores"].to_string().contains("WHY: it is the shorter"), "{}", of("B"));
    let row = rig.read(&format!("/api/records/{test}")).await;
    assert_eq!((row["data"]["state"].as_str(), &row["data"]["winner"]), (Some("came"), &of("B")["way"]));
    // Run as the project's judge, by its own name.
    let instances = rig.read("/api/instances?limit=500").await.to_string();
    assert!(instances.contains("house-judge@"), "{instances}");
}

#[tokio::test]
async fn a_judge_that_declares_only_the_setting_it_uses_is_called_as_the_judges_that_ship_are_and_judges() {
    let (rig, _, test) = judged_by(FIRST, "first-judge.js", |_| {}).await;
    // Handed every setting a judge that ships is, it was shown only the one it names.
    let of = entries(&rig).await;
    assert_eq!((of("A")["verdict"].as_str(), of("B")["verdict"].as_str()), (Some("won"), Some("lost")));
    let row = rig.read(&format!("/api/records/{test}")).await;
    assert_eq!((row["data"]["state"].as_str(), &row["data"]["winner"]), (Some("came"), &of("A")["way"]));
    let judged = rig.read("/api/instances?limit=500").await;
    let judge = judged["instances"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["blueprint"].as_str().is_some_and(|name| name.starts_with("first-judge@")))
        .unwrap_or_else(|| panic!("{judged}"));
    let params: Vec<&String> = judge["params"].as_object().unwrap().keys().collect();
    assert_eq!(params, ["entries"], "{judge}");
}
