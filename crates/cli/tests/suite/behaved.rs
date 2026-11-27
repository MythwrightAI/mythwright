//! `behaviour`, from the terminal: one loaded from a file, listed, shown
//! with its versions, asked once with a view from a file, and refused.

use crate::{Rig, scratch};

const GATE: &str = r#"
var meta = { name: "gate", does: ["board.get"], ends: ["passed"] };
function next(view) {
  if (view.kept && view.kept.go) return { end: "passed" };
  return { do: [{ key: "card", do: "board.get" }] };
}
"#;

#[tokio::test(flavor = "multi_thread")]
async fn the_terminal_loads_a_behaviour_from_a_file_lists_it_and_asks_it_with_a_view() {
    let rig = Rig::signed_in().await;
    let dir = scratch("behaviour");
    let file = dir.join("gate.js");
    std::fs::write(&file, GATE).unwrap();
    let said = rig.run(&["behaviour", "load", file.to_str().unwrap()]).await.ok();
    assert!(said.starts_with("loaded `gate` at version "), "{said}");
    let again = rig.run(&["behaviour", "load", file.to_str().unwrap()]).await.ok();
    assert!(again.contains("with this text already"), "{again}");

    let listed = rig.run(&["behaviour", "list"]).await.ok();
    assert!(listed.starts_with("gate  ") && listed.contains("script  ends passed"), "{listed}");
    let shown = rig.run(&["behaviour", "show", "gate"]).await.ok();
    assert!(shown.contains("(current)"), "{shown}");

    let view = dir.join("view.json");
    std::fs::write(&view, r#"{ "kept": { "go": true } }"#).unwrap();
    let answered = rig.run(&["behaviour", "try", "gate", "--view", view.to_str().unwrap()]).await.ok();
    assert!(answered.contains("\"end\": \"passed\""), "{answered}");
    let asks = rig.run(&["behaviour", "try", "gate"]).await.ok();
    assert!(asks.contains("\"board.get\""), "{asks}");

    let wrong = dir.join("wrong.js");
    std::fs::write(&wrong, "function next(view) { return {} }").unwrap();
    let refused = rig.run(&["behaviour", "load", wrong.to_str().unwrap()]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("it does not say its meta"), "{}", refused.err);
}
