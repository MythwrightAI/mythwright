//! What a behaviour could say of itself, said by a person's own script:
//! a sentence of what it is for, a setting that is one of a few values,
//! a whole number or a length of time, its settings changed where it
//! stands (a text's `on_update`), and words files beside it held to its
//! version (a text's linked files); each refused, with a sentence, where
//! it is said wrong.

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::Rig;

/// A script with a sentence of its own and three settings a text could
/// have said: one of two words, a whole number and a length of time.
const PACED: &str = r#"
var meta = {
  name: "paced",
  description: "Says how something is paced.",
  takes: [
    { name: "speed", kind: "text", default: "slow", choices: ["slow", "fast"], sentence: "How fast it goes." },
    { name: "count", kind: "int", default: 3, sentence: "How many at once." },
    { name: "every", kind: "duration", default: "5m", sentence: "How often." },
  ],
  ends: ["done"],
};
function next(view) {
  if ((view.done || []).length === 0) {
    var about = view.about;
    return { do: [{ key: "said", do: "emit", with: {
      topic: "paced.said", speed: about.speed, count: about.count, every: about.every,
    } }] };
  }
  return { end: "done" };
}
"#;

/// What a refusal says.
fn message(refused: &Value) -> String {
    refused["error"]["message"].as_str().unwrap_or_default().to_string()
}

fn paced(params: Value) -> Value {
    json!({ "blueprint": "paced", "key": "paced", "params": params, "wait": true })
}

#[tokio::test]
async fn a_script_says_what_it_is_for_and_settings_of_a_few_values_whole_numbers_and_lengths_of_time() {
    let rig = Rig::new().await;
    rig.send("/api/blueprints", json!({ "source": PACED, "file": "paced.js" })).await;
    let shown = rig.read("/api/blueprints/paced").await;
    let meta = &shown["versions"][0]["meta"];
    assert_eq!(meta["description"], "Says how something is paced.", "{shown}");
    assert_eq!(meta["takes"][0]["choices"], json!(["slow", "fast"]), "{shown}");
    assert_eq!((&meta["takes"][1]["kind"], &meta["takes"][2]["kind"]), (&json!("int"), &json!("duration")));

    for (params, says) in [
        (json!({ "speed": "quick" }), "must be one of \"slow\", \"fast\", got \"quick\""),
        (json!({ "count": 2.5 }), "must be int, got 2.5"),
        (json!({ "every": "soon" }), "must be duration, got \"soon\""),
    ] {
        let (status, refused) = rig.post("/api/apply", paced(params.clone())).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{params}: {refused}");
        assert!(message(&refused).contains(says), "{params}: {refused}");
    }
    assert_eq!(rig.count_of("paced.said").await, 0, "nothing refused was begun");

    let applied = rig.send("/api/apply", paced(json!({ "speed": "fast", "count": 4, "every": "90s" }))).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let said = rig.event("paced.said", |_| true).await;
    assert_eq!(said.data["speed"], "fast");
    assert_eq!((&said.data["count"], &said.data["every"]), (&json!(4), &json!("90s")));
}

#[tokio::test]
async fn what_a_script_says_of_itself_wrongly_is_refused_as_it_is_loaded_with_a_sentence() {
    let rig = Rig::new().await;
    for (wrong, says) in [
        (
            PACED.replace(r#"default: "slow""#, r#"default: "steady""#),
            "its setting `speed` may be one of its choices only, and its default \"steady\" is none",
        ),
        (PACED.replace(r#"["slow", "fast"]"#, r#"["slow", 2]"#), "one of its choices, 2, is not one"),
        (
            PACED.replace("default: 3", "default: 3.5"),
            "its setting `count` is an int and its default 3.5 is not one",
        ),
        (PACED.replace(r#"default: "5m""#, r#"default: "a while""#), "its default \"a while\" is not one"),
        (
            PACED.replace(
                "ends: [\"done\"],",
                "ends: [\"done\"], hears: [{ on: \"paced.go\", scope: \"fleat\" }],",
            ),
            "what it hears of `paced.go` is heard in the scope \"fleat\", which is none; one is project, fleet, own, target",
        ),
        (
            PACED.replace("ends: [\"done\"],", "ends: [\"done\"], carried: \"yes\","),
            "its `carried` is \"yes\"",
        ),
    ] {
        let (status, refused) =
            rig.post("/api/blueprints", json!({ "source": wrong, "file": "paced.js" })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(message(&refused).contains(says), "{says}: {refused}");
    }
}

/// A script that stands and hears `<name>.add`, adding its `step` to
/// what it keeps; its main run says it began. `carried` says whether it
/// takes its settings changed where it is.
fn tally(name: &str, carried: bool) -> String {
    format!(
        r#"
var meta = {{
  name: "{name}",
  takes: [{{ name: "step", kind: "int", default: 1, sentence: "What each addition adds." }}],
  hears: [{{ name: "added", on: "{name}.add" }}],
  ends: ["done"],
  carried: {carried},
}};
function found(view, key) {{
  return (view.done || []).filter(function (one) {{ return one.key === key; }})[0];
}}
function next(view) {{
  if (view.by === "added") {{
    if (!found(view, "count")) {{
      return {{ do: [{{ key: "count", do: "set", with: {{ count: (view.kept.count || 0) + view.about.step }} }}] }};
    }}
    if (!found(view, "said")) {{
      return {{ do: [{{ key: "said", do: "emit", with: {{ topic: "{name}.counted", count: view.kept.count }} }}] }};
    }}
    return {{ end: "done" }};
  }}
  if (!found(view, "begun")) {{
    return {{ do: [{{ key: "begun", do: "emit", with: {{ topic: "{name}.begun", step: view.about.step }} }}] }};
  }}
  return {{ end: "done" }};
}}
"#
    )
}

#[tokio::test]
async fn a_script_that_says_carried_takes_its_settings_changed_where_it_stands_and_one_that_does_not_begins_again()
 {
    let rig = Rig::new().await;
    for (name, carried) in [("tally", true), ("recount", false)] {
        rig.send("/api/blueprints", json!({ "source": tally(name, carried), "file": format!("{name}.js") }))
            .await;
        let apply =
            |step: i64| json!({ "blueprint": name, "key": name, "params": { "step": step }, "wait": true });
        let first = rig.send("/api/apply", apply(1)).await;
        assert_eq!(first["finished"]["status"], "ok", "{first}");
        rig.send(&format!("/api/emit/{name}.add"), json!({})).await;
        rig.event(&format!("{name}.counted"), |event| event.data["count"] == json!(1)).await;

        let again = rig.send("/api/apply", apply(5)).await;
        assert_eq!(again["instance"], first["instance"], "the same instance, told otherwise: {again}");
        rig.send(&format!("/api/emit/{name}.add"), json!({})).await;
        let counted = rig.event(&format!("{name}.counted"), |event| event.data["count"] != json!(1)).await;
        assert_eq!(counted.data["count"], json!(6), "{name}: what it kept, and the step it was given since");
        let begun = rig.count_of(&format!("{name}.begun")).await;
        match carried {
            true => assert_eq!(begun, 1, "carried where it stands, its main run is not begun again"),
            false => assert_eq!(begun, 2, "not carried, its main run is asked again"),
        }
    }
    let shown = rig.read("/api/blueprints/tally").await;
    assert_eq!(shown["versions"][0]["meta"]["carried"], json!(true), "{shown}");
}

/// A script that reads a words file of its own, in its view and by
/// `text.put`, and says what it read.
const ASKER: &str = r#"
var meta = { name: "asker", words: ["ask.md"], does: ["text.put"], ends: ["done"] };
function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}
function next(view) {
  var put = found(view, "put");
  if (!put) return { do: [{ key: "put", do: "text.put", with: { parts: [{ from: "ask.md", with: { item: "shop-1" } }] } }] };
  if (put.status === "in hand") return { do: [] };
  if (!found(view, "said")) {
    return { do: [{ key: "said", do: "emit", with: {
      topic: "asker.said", seen: view.words["ask.md"], put: put.output ? put.output.text : put.why,
    } }] };
  }
  return { end: "done" };
}
"#;

fn asking(words: &str) -> Value {
    json!({ "source": ASKER, "file": "asker.js", "words": { "ask.md": words, "other.md": "not read" } })
}

#[tokio::test]
async fn a_script_loaded_with_its_words_files_reads_them_in_its_view_and_by_text_put_held_to_its_version() {
    let mut rig = Rig::new().await;
    let (status, refused) = rig.post("/api/blueprints", json!({ "source": ASKER, "file": "asker.js" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        message(&refused).contains("`asker` reads the words file `ask.md`, which was not handed with it"),
        "{refused}"
    );

    let first = rig.send("/api/blueprints", asking("Look at ${item} closely.")).await;
    let second = rig.send("/api/blueprints", asking("Look at ${item} again.")).await;
    assert_ne!(first["version"], second["version"], "other words are another version");
    let again = rig.send("/api/blueprints", asking("Look at ${item} again.")).await;
    assert_eq!((&again["version"], &again["new"]), (&second["version"], &json!(false)));
    let shown = rig.read("/api/blueprints/asker").await;
    assert_eq!(
        shown["versions"][0]["meta"]["words"],
        json!(["ask.md"]),
        "only what it reads is kept: {shown}"
    );

    let ask = |named: String, key: &str| json!({ "blueprint": named, "key": key, "wait": true });
    let applied = rig.send("/api/apply", ask("asker".to_string(), "asker")).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let said = rig.event("asker.said", |_| true).await;
    assert_eq!(
        (&said.data["seen"], &said.data["put"]),
        (&json!("Look at ${item} again."), &json!("Look at shop-1 again."))
    );

    // Kept with the version, the words are there after the daemon starts again.
    rig.restart().await;
    let older = format!("asker@{}", first["version"].as_str().unwrap());
    let applied = rig.send("/api/apply", ask(older, "older")).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let said = rig.event("asker.said", |event| event.data["put"] != json!("Look at shop-1 again.")).await;
    assert_eq!(
        said.data["put"],
        json!("Look at shop-1 closely."),
        "a version reads the words it was loaded with"
    );
}

/// A behaviour as a project keeps it in its folder: it reads a words file
/// beside it and ends saying it.
const GREETER: &str = r#"
var meta = { name: "greet", words: ["hello.md"], ends: ["said"] };
function next(view) { return { end: "said", said: { words: view.words["hello.md"] } }; }
"#;

/// Applies `greet` in the shop, and gives back what it said.
async fn greeted(rig: &Rig) -> Value {
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "greet", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    applied["finished"]["outputs"]["words"].clone()
}

#[tokio::test]
async fn a_behaviour_saved_in_a_followed_projects_folder_runs_there_and_one_saved_broken_leaves_the_last_good_one()
 {
    let mut rig = Rig::new().await;
    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = std::path::PathBuf::from(project["path"].as_str().unwrap());
    let following = json!({ "on": true });
    let (status, said) = rig
        .call(
            reqwest::Method::PUT,
            "/api/projects/shop/settings/following",
            Some(&rig.token),
            Some(following),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");

    // Saved as an editor saves it, with nobody loading it.
    let folder = dir.join(brand::ID).join("blueprints");
    std::fs::create_dir_all(folder.join("prompts")).unwrap();
    std::fs::write(folder.join("prompts").join("hello.md"), "Hello from the folder.").unwrap();
    let before = rig.mark();
    std::fs::write(folder.join("greet.js"), GREETER).unwrap();
    let loaded =
        rig.event("blueprint.loaded", |event| event.seq > before && event.data["name"] == "greet").await;
    assert_eq!(loaded.data["project"], "shop", "{}", loaded.data);
    assert_eq!(greeted(&rig).await, json!("Hello from the folder."));

    // Saved broken: nothing changes, and why is said where the project talks.
    let before = rig.mark();
    std::fs::write(folder.join("greet.js"), "var meta = { name: \"greet\" }; function next(").unwrap();
    let refused = rig.event("blueprint.refused", |event| event.seq > before).await;
    let why = refused.data["why"].as_str().unwrap_or_default();
    assert!(why.contains("it is not JavaScript the engine reads"), "{}", refused.data);
    assert_eq!(refused.data["path"], format!("{}/blueprints/greet.js", brand::ID));
    // The shop has no channel the bot speaks in, so whoever follows its files is told.
    let told =
        rig.event("inbox.told", |event| event.data["kind"] == "told" && event.data["about"] == "shop").await;
    let lines = rig.read("/api/inbox?all=true").await;
    let line = lines["lines"].as_array().unwrap().iter().find(|line| line["id"] == told.data["line"]);
    let says = line.map(|line| line.to_string()).unwrap_or_default();
    assert!(says.contains("was not loaded as this project's own blueprint"), "{} / {lines}", told.data);
    assert_eq!(greeted(&rig).await, json!("Hello from the folder."), "the last good one runs still");

    // Put right, with other words beside it, it is loaded again.
    let before = rig.mark();
    std::fs::write(folder.join("prompts").join("hello.md"), "Hello again.").unwrap();
    std::fs::write(folder.join("greet.js"), GREETER).unwrap();
    let again =
        rig.event("blueprint.current", |event| event.seq > before && event.data["name"] == "greet").await;
    assert_eq!(greeted(&rig).await, json!("Hello again."));

    // Saved while the daemon was away, it is loaded as the daemon starts.
    rig.stop().await;
    std::fs::write(folder.join("prompts").join("hello.md"), "Hello after a start.").unwrap();
    rig.start().await;
    rig.event("blueprint.current", |event| event.data["was"] == again.data["version"]).await;
    assert_eq!(greeted(&rig).await, json!("Hello after a start."));
}
