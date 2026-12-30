//! `behaviour`, from the terminal: one loaded from a file, listed, shown
//! with its versions and whether what it uses only where it is is here,
//! asked once with a view from a file, and refused.

use crate::{Rig, scratch};

const GATE: &str = r#"
var meta = { name: "gate", does: ["board.get", "elsewhere.thing?"], ends: ["passed"] };
function next(view) {
  if (view.kept && view.kept.go) return { end: "passed" };
  return { do: [{ key: "card", do: "board.get" }] };
}
"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_terminal_loads_a_behaviour_from_a_file_lists_it_and_asks_it_with_a_view() {
    let rig = Rig::signed_in().await;
    let dir = scratch("blueprint");
    let file = dir.join("gate.js");
    std::fs::write(&file, GATE).unwrap();
    let said = rig.run(&["blueprint", "load", file.to_str().unwrap()]).await.ok();
    assert!(said.starts_with("loaded `gate` at version "), "{said}");
    let again = rig.run(&["blueprint", "load", file.to_str().unwrap()]).await.ok();
    assert!(again.contains("with this text already"), "{again}");

    let listed = rig.run(&["blueprint", "list"]).await.ok();
    assert!(listed.starts_with("gate  ") && listed.contains("script  ends passed"), "{listed}");
    let shown = rig.run(&["blueprint", "show", "gate"]).await.ok();
    assert!(shown.contains("(current)"), "{shown}");
    // What it uses only where it is is said with whether it is here.
    assert!(shown.contains("may do only where it is here elsewhere.thing (not here)"), "{shown}");

    let view = dir.join("view.json");
    std::fs::write(&view, r#"{ "kept": { "go": true } }"#).unwrap();
    let answered = rig.run(&["blueprint", "try", "gate", "--view", view.to_str().unwrap()]).await.ok();
    assert!(answered.contains("\"end\": \"passed\""), "{answered}");
    let asks = rig.run(&["blueprint", "try", "gate"]).await.ok();
    assert!(asks.contains("\"board.get\""), "{asks}");

    let wrong = dir.join("wrong.js");
    std::fs::write(&wrong, "function next(view) { return {} }").unwrap();
    let refused = rig.run(&["blueprint", "load", wrong.to_str().unwrap()]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("it does not say its meta"), "{}", refused.err);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_terminal_makes_a_behaviour_that_ships_a_projects_own_says_which_runs_and_gives_it_back() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    let dir = scratch("own-round");

    // What to begin from: for one in Rust, what it says of itself, with
    // its `next` to write, and a word on the side saying so.
    let begun = rig.run(&["blueprint", "show", "std/lane-round", "--source"]).await;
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
    let cases = rig.run(&["blueprint", "cases", "std/lane-round"]).await.ok();
    assert!(cases.contains("its cases are the program's own suite"), "{cases}");
    // Shown, one in Rust says it is replaced by one written in JavaScript, and what to read as a model.
    let shown = rig.run(&["blueprint", "show", "std/lane-round"]).await.ok();
    assert!(shown.contains("write a blueprint in JavaScript from its interface and its cases"), "{shown}");
    assert!(
        shown.contains("`std/told` and `std/proposal-round` ship as JavaScript, to read as a model"),
        "{shown}"
    );
    let told = rig.run(&["blueprint", "show", "std/told"]).await.ok();
    assert!(!told.contains("It is written in Rust"), "{told}");
    let file = dir.join("round.js");
    let written = begun.out.replace(
        "throw new Error(\"this `std/lane-round` of your own is not written yet\");",
        "return { end: \"on\" };",
    );
    std::fs::write(&file, written).unwrap();

    let said = rig
        .run(&["blueprint", "load", "std/lane-round", file.to_str().unwrap(), "--project", "shop"])
        .await
        .ok();
    assert!(
        said.contains("for shop: what begins there under `std/lane-round` from now on runs it"),
        "{said}"
    );
    assert!(said.contains("in place of version 18 that ships"), "{said}");
    let listed = rig.run(&["blueprint", "list", "--project", "shop"]).await.ok();
    let own = listed.lines().find(|line| line.starts_with("std/lane-round  ")).unwrap_or_default();
    assert!(own.starts_with("std/lane-round  its own "), "{listed}");
    assert!(listed.lines().any(|line| line == "std/working  as it ships 27"), "{listed}");
    let shown = rig.run(&["blueprint", "show", "std/lane-round", "--project", "shop"]).await.ok();
    assert!(shown.contains("what begins in shop runs its own version"), "{shown}");
    let called =
        rig.run(&["blueprint", "load", "std/work", file.to_str().unwrap(), "--project", "shop"]).await;
    assert!(
        called.err.contains("the text calls itself `std/lane-round`, and it was to be loaded as `std/work`"),
        "{}",
        called.err
    );

    // What stands there runs what it ran, and taking it changes nothing.
    let took = rig.run(&["blueprint", "take", "std/working", "--project", "shop"]).await.ok();
    assert_eq!(took.trim_end(), "everything of `std/working` that stands in shop runs version 27 already");

    let removed = rig.run(&["blueprint", "remove", "std/lane-round", "--project", "shop"]).await.ok();
    assert!(removed.contains("what begins there from now on runs as it ships version 18"), "{removed}");
    let listed = rig.run(&["blueprint", "list", "--project", "shop"]).await.ok();
    assert!(!listed.contains("std/lane-round  its own"), "{listed}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_terminal_lists_to_the_owner_what_names_another_projects_version_with_the_command_that_mends_it()
{
    let rig = Rig::signed_in().await;
    let dir = scratch("blueprint-stopped");
    for project in ["shop", "yard"] {
        rig.run(&["project", "create", project]).await.ok();
    }
    let stopped = ["blueprint", "list", "--stopped"];
    let none = rig.run(&stopped).await.ok();
    assert!(none.starts_with("nothing written out here names another project's version"), "{none}");
    assert!(none.contains("Only what is written out is found."), "{none}");

    let recipe = "var meta = { name: \"recipe\", version: \"2\", ends: [\"on\"] };\n\
                  function next(view) { return { end: \"on\" }; }\n";
    let cook = "var meta = { name: \"cook\", version: \"1\", ends: [\"on\"] };\n\
                function next(view) { return { do: [{ key: \"soup\", do: \"call\", with: { blueprint: \"recipe@2\" } }] }; }\n";
    for (name, text, project) in [("recipe", recipe, "yard"), ("cook", cook, "shop")] {
        let file = dir.join(format!("{name}.js"));
        std::fs::write(&file, text).unwrap();
        rig.run(&["blueprint", "load", name, file.to_str().unwrap(), "--project", project]).await.ok();
    }
    let listed = rig.run(&stopped).await.ok();
    let (cli, lines) = (brand::CLI, listed.lines().collect::<Vec<_>>());
    assert_eq!(lines[0], "in shop: the blueprint cook@1 names recipe@2, which is of yard", "{listed}");
    // The shop finds nothing under the name alone, so there is nothing to put back.
    assert_eq!(lines[1].trim(), format!("{cli} blueprint current recipe 2 --project shop"), "{listed}");
    assert_eq!(lines[2], "", "{listed}");
    assert!(
        listed.contains("change the row or the text, so that it names a version its own project has"),
        "{listed}"
    );
    // With one of its own under it, the line has the command that gives the shop that back.
    let own = dir.join("shops.js");
    std::fs::write(&own, recipe.replace("\"2\"", "\"5\"")).unwrap();
    rig.run(&["blueprint", "load", own.to_str().unwrap(), "--project", "shop"]).await.ok();
    let listed = rig.run(&stopped).await.ok();
    let commands: Vec<&str> = listed.lines().skip(1).take_while(|line| !line.is_empty()).collect();
    assert_eq!(
        commands,
        [2, 5].map(|version| format!("    {cli} blueprint current recipe {version} --project shop")),
        "{listed}"
    );
    // Given as they are printed, the line is gone.
    for command in commands {
        rig.run(&command.split_whitespace().skip(1).collect::<Vec<_>>()).await.ok();
    }
    assert_eq!(rig.run(&stopped).await.ok(), none);
    let shown = rig.run(&["blueprint", "list", "--project", "shop"]).await.ok();
    assert!(shown.lines().any(|line| line.starts_with("recipe  its own 5")), "{shown}");
    // What a project's own says is had as it is kept, to load elsewhere.
    let text = rig.run(&["blueprint", "show", "recipe", "--source", "--project", "yard"]).await.ok();
    assert_eq!(text, recipe);

    let refused = rig.run(&["blueprint", "list", "--stopped", "--project", "shop"]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("is of the whole factory"), "{}", refused.err);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_terminal_says_of_what_runs_in_no_project_that_its_command_lets_everybody_read_the_text() {
    let rig = Rig::signed_in().await;
    let dir = scratch("blueprint-nowhere");
    for project in ["shop", "yard"] {
        rig.run(&["project", "create", project]).await.ok();
    }
    let recipe = "var meta = { name: \"recipe\", version: \"2\", ends: [\"on\"] };\n\
                  function next(view) { return { end: \"on\" }; }\n";
    let stands = "var meta = { name: \"stands\", version: \"1\", ends: [\"on\"], hears: [{ on: \"test.ask\", scope: \"fleet\" }] };\n\
                  function next(view) {\n  if (!view.by || view.by === \"main\") return { end: \"on\" };\n  \
                  return { do: [{ key: \"soup\", do: \"call\", with: { blueprint: \"recipe@2\" } }] };\n}\n";
    let (yards, factorys) = (dir.join("recipe.js"), dir.join("stands.js"));
    std::fs::write(&yards, recipe).unwrap();
    std::fs::write(&factorys, stands).unwrap();
    rig.run(&["blueprint", "load", yards.to_str().unwrap(), "--project", "yard"]).await.ok();
    rig.run(&["blueprint", "load", factorys.to_str().unwrap()]).await.ok();
    let applied = rig.run(&["apply", "stands", "--json"]).await.ok();
    let applied: serde_json::Value = serde_json::from_str(&applied).unwrap();
    let id = applied["instance"].as_str().unwrap_or_else(|| panic!("{applied}"));

    let stopped = ["blueprint", "list", "--stopped"];
    let (listed, cli) = (rig.run(&stopped).await.ok(), brand::CLI);
    let lines: Vec<&str> = listed.lines().take_while(|line| !line.is_empty()).collect();
    assert_eq!(
        lines,
        [
            format!("in no project: the process {id} (stands@1) names recipe@2, which is of yard"),
            "    what is in no project finds only what the factory keeps, so this lets everybody read that text:"
                .to_string(),
            format!("    {cli} blueprint current recipe 2"),
            "the factory's, in shop: the blueprint stands@1 names recipe@2, which is of yard".to_string(),
            format!("    {cli} blueprint current recipe 2 --project shop"),
        ],
        "{listed}"
    );
    rig.run(&["blueprint", "current", "recipe", "2"]).await.ok();
    let none = rig.run(&stopped).await.ok();
    assert!(none.starts_with("nothing written out here names another project's version"), "{none}");
}

/// A behaviour that reads a words file of its own and says it as it ends.
const READER: &str = r#"
var meta = { name: "reader", words: ["ask.md"], ends: ["read"] };
function next(view) { return { end: "read", said: { words: view.words["ask.md"] } }; }
"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_terminal_hands_the_words_files_beside_a_behaviour_with_it_and_its_version_goes_by_them() {
    let rig = Rig::signed_in().await;
    let dir = scratch("blueprint-words");
    let file = dir.join("reader.js");
    std::fs::write(&file, READER).unwrap();
    let refused = rig.run(&["blueprint", "load", file.to_str().unwrap()]).await;
    assert_ne!(refused.code, 0);
    assert!(
        refused.err.contains("reads the words file `ask.md`, which was not handed with it"),
        "{}",
        refused.err
    );

    std::fs::create_dir_all(dir.join("prompts")).unwrap();
    std::fs::write(dir.join("prompts").join("ask.md"), "Look closely.").unwrap();
    let first = rig.run(&["blueprint", "load", file.to_str().unwrap()]).await.ok();
    assert!(first.starts_with("loaded `reader` at version "), "{first}");
    std::fs::write(dir.join("prompts").join("ask.md"), "Look again.").unwrap();
    let second = rig.run(&["blueprint", "load", file.to_str().unwrap()]).await.ok();
    assert!(second.starts_with("loaded `reader` at version ") && second != first, "{first} / {second}");

    let applied = rig.run(&["apply", "reader", "--key", "reader", "--json"]).await.ok();
    assert!(
        applied.contains("Look again."),
        "the current version reads the words it was loaded with: {applied}"
    );
}
