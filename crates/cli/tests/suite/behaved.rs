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

#[tokio::test(flavor = "multi_thread")]
async fn the_terminal_makes_a_behaviour_that_ships_a_projects_own_says_which_runs_and_gives_it_back() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    let dir = scratch("own-round");

    // What to begin from: for one in Rust, what it says of itself, with
    // its `next` to write, and a word on the side saying so.
    let begun = rig.run(&["behaviour", "show", "std/lane-round", "--source"]).await;
    assert!(
        begun.out.contains("var meta = {") && begun.out.contains("\"name\": \"std/lane-round\""),
        "{}",
        begun.out
    );
    assert!(
        begun.err.contains("ships written in Rust, so there is no JavaScript of it to copy"),
        "{}",
        begun.err
    );
    let cases = rig.run(&["behaviour", "cases", "std/lane-round"]).await.ok();
    assert!(cases.contains("its cases are the program's own suite"), "{cases}");
    // Shown, one in Rust says it is replaced by one written in JavaScript, and what to read as a model.
    let shown = rig.run(&["behaviour", "show", "std/lane-round"]).await.ok();
    assert!(shown.contains("write a behaviour in JavaScript from its interface and its cases"), "{shown}");
    assert!(
        shown.contains("`std/told` and `std/proposal-round` ship as JavaScript, to read as a model"),
        "{shown}"
    );
    let told = rig.run(&["behaviour", "show", "std/told"]).await.ok();
    assert!(!told.contains("It is written in Rust"), "{told}");
    let file = dir.join("round.js");
    let written = begun.out.replace(
        "throw new Error(\"this `std/lane-round` of your own is not written yet\");",
        "return { end: \"on\" };",
    );
    std::fs::write(&file, written).unwrap();

    let said = rig
        .run(&["behaviour", "load", "std/lane-round", file.to_str().unwrap(), "--project", "shop"])
        .await
        .ok();
    assert!(
        said.contains("for shop: what begins there under `std/lane-round` from now on runs it"),
        "{said}"
    );
    assert!(said.contains("in place of version 16 that ships"), "{said}");
    let listed = rig.run(&["behaviour", "list", "--project", "shop"]).await.ok();
    let own = listed.lines().find(|line| line.starts_with("std/lane-round  ")).unwrap_or_default();
    assert!(own.starts_with("std/lane-round  its own "), "{listed}");
    assert!(listed.lines().any(|line| line == "std/working  as it ships 18"), "{listed}");
    let shown = rig.run(&["behaviour", "show", "std/lane-round", "--project", "shop"]).await.ok();
    assert!(shown.contains("what begins in shop runs its own version"), "{shown}");
    let called =
        rig.run(&["behaviour", "load", "std/work", file.to_str().unwrap(), "--project", "shop"]).await;
    assert!(
        called.err.contains("the text calls itself `std/lane-round`, and it was to be loaded as `std/work`"),
        "{}",
        called.err
    );

    // What stands there runs what it ran, and taking it changes nothing.
    let took = rig.run(&["behaviour", "take", "std/working", "--project", "shop"]).await.ok();
    assert_eq!(took.trim_end(), "everything of `std/working` that stands in shop runs version 18 already");

    let removed = rig.run(&["behaviour", "remove", "std/lane-round", "--project", "shop"]).await.ok();
    assert!(removed.contains("what begins there from now on runs as it ships version 16"), "{removed}");
    let listed = rig.run(&["behaviour", "list", "--project", "shop"]).await.ok();
    assert!(!listed.contains("std/lane-round  its own"), "{listed}");
}
