//! A judge a project writes itself, as JavaScript, loaded while the factory
//! runs and named by a test's `judging`: it is called with the entries as
//! the judges that ship are, asks in its own words, and what it comes to is
//! what the test takes.

use serde_json::{Value, json};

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

#[tokio::test]
async fn a_judge_the_project_writes_itself_as_javascript_judges_its_test_in_its_own_words() {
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
    // mw behaviour load house-judge.js
    let loaded = rig.send("/api/behaviours", json!({ "source": HOUSE, "file": "house-judge.js" })).await;
    assert_eq!(loaded["name"], "house-judge", "{loaded}");
    says(&at, "shop-judge-1", "B reads plainest.\nWHY: it is the shorter of the two.", "B");

    let id = add(&rig, "Add a cart", &[]).await;
    let fields =
        json!({ "card": id, "contenders": ["otter", "slate"], "judges": "judge", "judging": "house-judge" });
    let before = rig.mark();
    let test = rig.send("/api/collections/shop/contests/records", json!({ "fields": fields })).await;
    let test = test["id"].as_str().unwrap().to_string();
    rig.event("fleet.arranged", move |event| event.seq > before).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "done", 0).await;

    // The judge was asked once, in the house's words, and not in the words of the judges that ship.
    let asked = given(&rig, "shop-judge-1").await;
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(
        asked[0].starts_with("Our house rule: pick the entry a newcomer could read first"),
        "{}",
        asked[0]
    );
    // What it picked is what the test took, and what it said is kept on the winner's row.
    let all = rig.read("/api/collections/shop/entries/records").await["records"].clone();
    let of = |letter: &str| -> Value {
        all.as_array().unwrap().iter().find(|row| row["data"]["letter"] == letter).unwrap()["data"].clone()
    };
    assert_eq!((of("A")["verdict"].as_str(), of("B")["verdict"].as_str()), (Some("lost"), Some("won")));
    assert!(of("B")["scores"].to_string().contains("WHY: it is the shorter"), "{}", of("B"));
    let row = rig.read(&format!("/api/records/{test}")).await;
    assert_eq!((row["data"]["state"].as_str(), &row["data"]["winner"]), (Some("came"), &of("B")["way"]));
    // Run as the project's judge, by its own name.
    let instances = rig.read("/api/instances?limit=500").await.to_string();
    assert!(instances.contains("house-judge@"), "{instances}");
}
