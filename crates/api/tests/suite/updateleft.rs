//! What an update stopped, told the factory's owner once (card 1918): a text somebody loaded finds what its own project
//! finds since card 1892, so one that names another project's version, a process on such a text, and a row handed to
//! one, stop as they are next run. The first start after the update looks for them once its door is open, says one line
//! in the owner's inbox that names nothing, and keeps that it said so; the list is read by the owner alone, and says
//! what is so when it is asked. A row that what ships reads goes on, and is not on it.
//!
//! The setup: `yard` has `recipe@2`. `shop`, with the fleet that ships, has a text of its own that calls it, and a row
//! of its segments that names it. `mill` has its own `std/fleet`, which calls what each of its stages says, and a stage
//! that says that version. An update is played by forgetting that the list was told, as a factory that ran the program
//! from before has never kept it, and starting again.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, add_row, shop};
use crate::kept::{asked, elevated, key, person, reads_none};
use crate::lanes::{move_card, moved};
use crate::ownhidden::{shop_and_yard, text};
use crate::replaced::{finds, load_for, running};

/// The list, as it is read.
const LIST: &str = "/api/updates/blueprints";
/// What no line of the owner's inbox says, nor anything somebody else is answered.
const NAMES: [&str; 6] = ["shop", "yard", "mill", "recipe", "cook", "std/fleet"];
/// What the refusal of a version nobody has says, for the yard's.
const NONE: &str = "there is no blueprint called `recipe@2`";

/// The yard's, which takes whatever it is handed.
const RECIPE: &str = r#"var meta = { name: "recipe", version: "2", takes_more: true, ends: ["on"] };
function next(view) { return { end: "on", said: { word: "Zanzibar" } }; }
"#;

/// The shop's own, which calls it by its number.
const COOK: &str = r#"var meta = { name: "cook", version: "own-1", ends: ["on"] };
function next(view) {
  var soup = (view.done || []).filter(function (one) { return one.key === "soup"; })[0];
  if (!soup || soup.status === "in hand") {
    return { do: [{ key: "soup", do: "call", with: { blueprint: "recipe@2", as: "soup" } }] };
  }
  var out = soup.output || {};
  return { end: "on", said: { why: soup.why || out.why || "", word: out.word || "" } };
}
"#;

/// The mill's own fleet, which calls what each row of its stages says is done.
const FLEET: &str = r#"var meta = {
  name: "std/fleet", version: "own-1", does: ["rows.read"], ends: ["on"],
  takes: [{ name: "project", kind: "text" }],
};
function next(view) {
  function found(key) {
    var one = (view.done || []).filter(function (one) { return one.key === key; })[0];
    return one && one.status !== "in hand" ? one : null;
  }
  var read = { key: "rows", do: "rows.read", must: true, with: { project: view.about.project, collection: "stages" } };
  var rows = found("rows");
  if (!rows) return { do: [read] };
  var steps = rows.output.rows.map(function (row, nth) {
    return { key: "row" + nth, do: "call", with: { blueprint: row.does, as: "row" + nth } };
  });
  var came = steps.map(function (step) { return found(step.key); });
  if (came.some(function (one) { return !one; })) return { do: steps };
  return { end: "on", said: { whys: came.map(function (one) { return one.why || ""; }) } };
}
"#;

/// One that stands, and as it is asked calls what it was told to and what it writes out.
const STANDS: &str = r#"var meta = {
  name: "stands", version: "own-1", ends: ["on"], takes: [{ name: "named", kind: "text", default: "" }],
  hears: [{ name: "asked", on: "test.ask", scope: "fleet" }],
};
function next(view) {
  function found(key) {
    var one = (view.done || []).filter(function (one) { return one.key === key; })[0];
    return one && one.status !== "in hand" ? one : null;
  }
  if (view.by !== "asked") return { end: "on" };
  var steps = [
    { key: "told", do: "call", with: { blueprint: view.about.named, as: "told" } },
    { key: "written", do: "call", with: { blueprint: "recipe@2", as: "written" } },
  ];
  var told = found("told"), written = found("written");
  if (!told || !written) return { do: steps };
  var says = { topic: "test.stood", told: told.why || "", written: written.why || "" };
  if (!found("said")) return { do: [{ key: "said", do: "emit", with: says }] };
  return { end: "on" };
}
"#;

/// Waits until this start has looked for what will stop and told what it had to: whether it kept that there was any.
async fn looked(rig: &Rig) -> bool {
    let journal = &rig.node().app.journal;
    crate::soon("a start to have looked for what an update stopped", async {
        loop {
            if let Some(kept) = journal.kv_get("conductor", "left.blueprints").await.unwrap() {
                return kept["any"].as_bool().unwrap_or_else(|| panic!("{kept}"));
            }
            tokio::task::yield_now().await;
        }
    })
    .await
}

/// Forgets that a start looked, as a factory that ran the program from before never kept it.
async fn forgotten(rig: &Rig) {
    looked(rig).await;
    let forgot = rig.node().app.journal.db().call(|connection| {
        connection.execute("DELETE FROM kv WHERE namespace = 'conductor' AND key = 'left.blueprints'", [])
    });
    assert_eq!(forgot.await.unwrap(), 1);
}

/// Starts the factory as the first start after an update does: whether it found anything for the owner.
async fn updated(rig: &mut Rig) -> bool {
    forgotten(rig).await;
    rig.restart().await;
    looked(rig).await
}

/// The commands of the list's line that is in `project` and stops at `version`.
async fn commands(rig: &Rig, project: Value, version: &str) -> Vec<String> {
    let list = rig.read(LIST).await;
    let lines = list["lines"].as_array().unwrap();
    let line = lines.iter().find(|line| line["project"] == project && line["version"] == version);
    let line = line.unwrap_or_else(|| panic!("no line in {project} of {version}: {list}"));
    assert!(line.get("load").is_none() && line.get("text").is_none(), "{line}");
    serde_json::from_value(line["commands"].clone()).unwrap_or_else(|_| panic!("no commands: {line}"))
}

/// Does what `command` asks the daemon for, as `mw` sends it.
async fn give(rig: &Rig, command: &str) {
    let words: Vec<&str> = command.split_whitespace().collect();
    let path = |name: &str| format!("/api/blueprints/{}", name.replace('/', "%2F"));
    let (method, path, body) = match words[1..] {
        ["blueprint", "current", name, version, "--project", project] => {
            let body = json!({ "version": version, "project": project });
            (Method::PUT, format!("{}/current", path(name)), Some(body))
        }
        ["blueprint", "remove", name, "--project", project] => {
            (Method::DELETE, format!("{}?project={project}", path(name)), None)
        }
        _ => panic!("no such command: {command}"),
    };
    assert_eq!(words[0], brand::CLI);
    let (status, said) = rig.call(method, &path, Some(&rig.token), body).await;
    assert_eq!(status, StatusCode::OK, "{command}: {said}");
}

/// Loads `source` for the factory.
async fn load_for_all(rig: &Rig, source: &str) {
    rig.send("/api/blueprints", json!({ "source": source, "file": "own.js" })).await;
}

/// A factory with these projects, and nothing set up in them.
async fn plain(names: &[&str]) -> Rig {
    let rig = Rig::new().await;
    for name in names {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    rig
}

/// The lines of `token`'s inbox that say there is such a list.
async fn told(rig: &Rig, token: &str) -> Vec<Value> {
    let (status, inbox) = rig.call(Method::GET, "/api/inbox?all=true", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{inbox}");
    let mut lines = inbox["lines"].as_array().unwrap().clone();
    lines.retain(|line| line["says"].as_str().unwrap_or_default().contains("--stopped"));
    lines
}

/// Each line of the list, as the project it is in, what it is, where, and the version with whose it is.
async fn listed(rig: &Rig) -> Vec<Value> {
    let list = rig.read(LIST).await;
    let lines = list["lines"].as_array().unwrap_or_else(|| panic!("{list}"));
    let short = |one: &Value| json!([one["project"], one["what"], one["at"], one["version"], one["whose"]]);
    lines.iter().map(short).collect()
}

/// The three projects, and the id of the mill's row. The owner signed in is Ada.
async fn three() -> (Rig, String) {
    let (rig, _at) = crate::fleets::rig().await;
    assert!(!looked(&rig).await, "a factory started new has nothing left it");
    shop(&rig, json!({})).await;
    for name in ["Yard", "Mill"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    load_for(&rig, "yard", RECIPE).await;
    load_for(&rig, "shop", COOK).await;
    load_for(&rig, "mill", FLEET).await;
    let row = json!({ "title": "Soup", "stage": "review", "order": 5, "does": "recipe@2" });
    add_row(&rig, "segments", row).await;
    let id = staged(&rig, "mill", "recipe@2").await;
    (rig, id)
}

/// Makes `project` a table of stages with one row, which says that `does` is done: the row's id.
pub(crate) async fn staged(rig: &Rig, project: &str, does: &str) -> String {
    // Guarded as a fleet's own is, which anything applied as `std/fleet` is asked for.
    let table = "blueprint: tables-of-mine\npermissions: [projects, records, agents]\nsteps:\n  stages:\n    \
                 do: collection.ensure\n    \
                 with: { name: stages, takes: \"agents:write\", fields: { title: { type: text }, does: { type: text } } }\n";
    let made = rig.send("/api/apply", json!({ "source": table, "project": project, "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let row = json!({ "fields": { "title": "grind", "does": does } });
    let row = rig.send(&format!("/api/collections/{project}/stages/records"), row).await;
    row["id"].as_str().unwrap_or_else(|| panic!("{row}")).to_string()
}

/// The list's line for the shop's text, and the one for the mill's row.
fn both_lines() -> [Value; 2] {
    [
        json!(["mill", "row", "stages.does", "recipe@2", ["yard"]]),
        json!(["shop", "text", "", "recipe@2", ["yard"]]),
    ]
}

/// What `blueprint` gave out, applied in `project` by the owner.
async fn came(rig: &Rig, project: &str, blueprint: &str, params: Value) -> Value {
    let body = json!({
        "blueprint": blueprint, "project": project, "params": params, "wait": true,
        "key": format!("play-{}", kernel::id::secret()),
    });
    let applied = rig.send("/api/apply", body).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    applied["finished"]["outputs"].clone()
}

#[tokio::test]
async fn the_owner_is_told_once_what_an_update_stopped_and_the_list_has_that_alone() {
    let (mut rig, row) = three().await;
    assert_eq!(told(&rig, &rig.token).await, Vec::<Value>::new(), "a factory started new says nothing");
    assert!(updated(&mut rig).await);

    let lines = told(&rig, &rig.token).await;
    assert_eq!(lines.len(), 1, "{lines:?}");
    let says = lines[0]["says"].as_str().unwrap();
    assert!(!says.contains(|one: char| one.is_ascii_digit()), "it says how many there are: {says}");
    assert!(says.contains(&format!("`{} blueprint list --stopped`", brand::CLI)), "{says}");
    reads_none("of the line", &lines[0].to_string(), &NAMES);

    let list = rig.read(LIST).await;
    assert_eq!(listed(&rig).await, both_lines(), "{list}");
    assert_eq!((&list["unread"], &list["lines"][0]["id"]), (&json!([]), &json!(row)), "{list}");
    assert_eq!(list["lines"][1]["id"], "cook@own-1", "{list}");
    // The name alone finds nothing in either, so there is nothing to put back.
    let mill = commands(&rig, json!("mill"), "recipe@2").await;
    let shop = commands(&rig, json!("shop"), "recipe@2").await;
    assert_eq!(shop, [format!("{} blueprint current recipe 2 --project shop", brand::CLI)], "{list}");
    assert!(list["note"].as_str().unwrap().contains("puts together as it runs"), "{list}");

    // Told already, a start says nothing more, whatever becomes of the list.
    rig.restart().await;

    // It is true: what is on it is refused as it is run, and the row the shipped fleet reads is not on it and goes on.
    let cooked = came(&rig, "shop", "cook", json!({})).await;
    assert!(cooked["why"].as_str().unwrap().contains(NONE), "{cooked}");
    let milled = came(&rig, "mill", "std/fleet", json!({ "project": "mill" })).await;
    assert!(milled["whys"][0].as_str().unwrap().contains(NONE), "{milled}");
    let id = add(&rig, "Make soup", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "done", 0).await;
    let soups = running(&rig, "shop").await.into_iter().filter(|(_, what)| what == "recipe@2").count();
    assert_eq!(soups, 1, "the row's own was begun, and nothing else's");

    // Mended as its line says, it is gone from the list and goes on; the other is there still.
    give(&rig, &shop[0]).await;
    assert_eq!(listed(&rig).await.len(), 1);
    assert_eq!(listed(&rig).await[0][0], "mill");
    assert_eq!(came(&rig, "shop", "cook", json!({})).await["word"], "Zanzibar");
    give(&rig, &mill[0]).await;
    assert_eq!(listed(&rig).await, Vec::<Value>::new());
    assert_eq!(told(&rig, &rig.token).await.len(), 1, "it was said again");
}

#[tokio::test]
async fn nobody_but_the_owner_is_shown_the_list_or_learns_whether_anything_is_on_it() {
    // Grace opens the yard alone, whose own text calls the shop's version; Odo opens both.
    let (mut rig, grace) = shop_and_yard().await;
    load_for(&rig, "yard", &COOK.replace("recipe@2", "recipe@soup-1")).await;
    let (odo, kay) = (person(&rig, "Odo").await, person(&rig, "Kay").await);
    // Kay manages the factory, and has confirmed it is them.
    let id = kay.actor.trim_start_matches("user:");
    for scope in ["admin", "elevated:grant"] {
        let path = format!("/api/accounts/{id}/given/{scope}");
        let (status, said) = rig.call(Method::PUT, &path, Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
    let confirmed = Some(json!({ "password": "correct horse" }));
    let (status, said) = rig.call(Method::POST, "/api/me/elevate", Some(&kay.token), confirmed).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // And a key the owner made, which holds all that a key may.
    elevated(&rig).await;
    let keyed = key(&rig, &rig.token, &["admin", "blueprints", "projects", "records", "agents"]).await;
    // What the line says is told Grace in the owner's place, whom it names nothing to.
    let whom = Some(json!({ "whom": [grace.actor] }));
    let (status, said) = rig.call(Method::PUT, "/api/inbox/kinds/update.left", Some(&rig.token), whom).await;
    assert_eq!(status, StatusCode::OK, "{said}");

    let everybody = [&grace.token, &odo.token, &kay.token, &keyed];
    let mut refusals = Vec::new();
    for token in everybody {
        refusals.push(asked(&rig, token, Method::GET, LIST, None).await);
    }
    assert_eq!(refusals[0].0, StatusCode::FORBIDDEN, "{refusals:?}");
    reads_none("of the refusal", &refusals[0].1, &NAMES);

    let mark = rig.mark();
    assert!(updated(&mut rig).await);
    let lines = told(&rig, &grace.token).await;
    assert_eq!(lines.len(), 1, "{lines:?}");
    reads_none("of the line told somebody else", &lines[0].to_string(), &NAMES);
    for token in [&odo.token, &kay.token, &rig.token] {
        assert_eq!(told(&rig, token).await, Vec::<Value>::new());
    }
    // Nothing of it is said anywhere others hear: the one event is that Grace's inbox has a line.
    let all = rig.said(journal::EventQuery { after: mark, limit: 100_000, ..Default::default() }).await;
    let of_it: Vec<&str> = all
        .iter()
        .filter(|event| event.data.to_string().contains("--stopped"))
        .map(|event| event.topic.as_str())
        .collect();
    assert!(of_it.iter().all(|topic| *topic == "inbox.told"), "{of_it:?}");

    // With nothing left on it they are refused in the very same words.
    load_for(&rig, "yard", &text("recipe", "soup-1", "Zanzibar")).await;
    assert_eq!(listed(&rig).await, Vec::<Value>::new());
    for (token, was) in everybody.into_iter().zip(&refusals) {
        assert_eq!((was, &refusals[0]), (&asked(&rig, token, Method::GET, LIST, None).await, was));
    }
}

#[tokio::test]
async fn a_factory_with_nothing_that_stops_says_nothing_and_one_whose_owner_turned_it_off_says_it_nowhere() {
    // `shop` has three texts of its own here, none of which names another project's.
    let (mut rig, _) = shop_and_yard().await;
    assert!(!looked(&rig).await, "a factory started new");
    assert!(!updated(&mut rig).await);
    assert_eq!(told(&rig, &rig.token).await, Vec::<Value>::new());
    assert_eq!(rig.read(LIST).await["lines"], json!([]));

    load_for(&rig, "yard", &COOK.replace("recipe@2", "recipe@soup-1")).await;
    let off = Some(json!({ "told": false }));
    let (status, said) = rig.call(Method::PUT, "/api/inbox/kinds/update.left", Some(&rig.token), off).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert!(updated(&mut rig).await);
    assert_eq!(told(&rig, &rig.token).await, Vec::<Value>::new());
    assert_eq!(listed(&rig).await, [json!(["yard", "text", "", "recipe@soup-1", ["shop"]])]);
}

#[tokio::test]
async fn a_process_on_a_text_from_before_is_listed_by_what_it_names_and_a_text_not_read_is_said() {
    let rig = Rig::new().await;
    for name in ["Shop", "Yard"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    load_for(&rig, "yard", RECIPE).await;
    load_for(&rig, "shop", STANDS).await;
    let body = json!({
        "blueprint": "stands", "project": "shop", "key": "stands", "params": { "named": "recipe@2" }, "wait": true,
    });
    let applied = rig.send("/api/apply", body).await;
    let id = applied["instance"].as_str().unwrap_or_else(|| panic!("{applied}")).to_string();
    // The text of its name names nothing any more, and it stands on the one before.
    load_for(&rig, "shop", &text("stands", "own-2", "on")).await;
    // One whose brackets are deeper than are read, which runs as any other.
    let deep =
        format!("{}var deep = {}1{};\n", text("deep", "own-1", "on"), "[".repeat(200), "]".repeat(200));
    load_for(&rig, "shop", &deep).await;

    let list = rig.read(LIST).await;
    assert_eq!(
        listed(&rig).await,
        [
            json!(["shop", "process", "stands@own-1", "recipe@2", ["yard"]]),
            json!(["shop", "setting", "named", "recipe@2", ["yard"]]),
        ],
        "{list}"
    );
    for line in list["lines"].as_array().unwrap() {
        assert_eq!(line["id"], id, "{list}");
    }
    let unread = &list["unread"];
    assert_eq!(
        (unread.as_array().map(Vec::len), &unread[0]["id"]),
        (Some(1), &json!("deep@own-1")),
        "{list}"
    );

    // Both are refused as it is asked.
    let mark = rig.mark();
    rig.send("/api/emit/test.ask", json!({ "project": "shop" })).await;
    let stood = rig.event("test.stood", |event| event.seq > mark).await;
    for how in ["told", "written"] {
        assert!(stood.data[how].as_str().unwrap().contains(NONE), "{how}: {}", stood.data);
    }
}

#[tokio::test]
async fn a_version_named_by_its_number_is_looked_through_whatever_is_current_and_one_nobody_names_is_not() {
    let rig = plain(&["Shop", "Yard"]).await;
    load_for(&rig, "yard", RECIPE).await;
    // Each has been followed by one that names nothing. The row says the first by its number, which calls the
    // second by its number; nobody says the others.
    let calls = |name: &str, what: &str| {
        COOK.replace("name: \"cook\"", &format!("name: \"{name}\"")).replace("recipe@2", what)
    };
    for (name, what) in
        [("pot", "cook@own-1"), ("cook", "recipe@2"), ("stew", "recipe@2"), ("brew", "recipe@2")]
    {
        load_for(&rig, "shop", &calls(name, what)).await;
        load_for(&rig, "shop", &text(name, "own-2", "on")).await;
    }
    staged(&rig, "shop", "pot@own-1").await;
    let short = |line: &Value| json!([line["project"], line["what"], line["id"], line["version"]]);
    let ids = |list: &Value| list["lines"].as_array().unwrap().iter().map(short).collect::<Vec<_>>();
    let cook = json!(["shop", "text", "cook@own-1", "recipe@2"]);
    let list = rig.read(LIST).await;
    assert_eq!(ids(&list), std::slice::from_ref(&cook), "{list}");
    // As it runs, it is refused; and the one that is current goes on.
    let cooked = came(&rig, "shop", "cook@own-1", json!({})).await;
    assert!(cooked["why"].as_str().unwrap().contains(NONE), "{cooked}");
    assert_eq!(came(&rig, "shop", "cook", json!({})).await["word"], "on");

    // So is one that what stands was told, by the setting it was told it in.
    load_for(&rig, "shop", &STANDS.replace("recipe@2", "cook")).await;
    let body = json!({
        "blueprint": "stands", "project": "shop", "key": "stands", "params": { "named": "brew@own-1" }, "wait": true,
    });
    rig.send("/api/apply", body).await;
    let list = rig.read(LIST).await;
    let brew = json!(["shop", "text", "brew@own-1", "recipe@2"]);
    assert_eq!(ids(&list), [brew.clone(), cook.clone()], "{list}");

    // What ships begins the yard's own where a row says it, and that then runs in the shop, whose it is not.
    load_for(&rig, "yard", &calls("stock", "recipe@2")).await;
    let row = json!({ "fields": { "title": "boil", "does": "stock@own-1" } });
    rig.send("/api/collections/shop/stages/records", row).await;
    let list = rig.read(LIST).await;
    assert_eq!(ids(&list), [brew, cook, json!(["shop", "text", "stock@own-1", "recipe@2"])], "{list}");
}

#[tokio::test]
async fn a_step_that_names_one_in_the_word_from_before_is_listed_and_is_refused() {
    let rig = plain(&["Shop", "Yard"]).await;
    load_for(&rig, "yard", RECIPE).await;
    load_for(&rig, "shop", &COOK.replace("blueprint: \"recipe@2\"", "behaviour: \"recipe@2\"")).await;
    let cooked = came(&rig, "shop", "cook", json!({})).await;
    assert!(cooked["why"].as_str().unwrap().contains(NONE), "{cooked}");
    assert_eq!(listed(&rig).await, [json!(["shop", "text", "", "recipe@2", ["yard"]])]);
}

#[tokio::test]
async fn what_a_text_says_of_itself_that_it_begins_as_its_run_fails_is_listed() {
    let rig = plain(&["Shop", "Yard"]).await;
    load_for(&rig, "yard", RECIPE).await;
    let fails = "var meta = {\n  name: \"cook\", version: \"own-1\", ends: [\"on\"], does: [\"instance.start\"],\n  \
                 on_fail: [{ do: \"instance.start\", with: { blueprint: \"recipe@2\" } }],\n};\n\
                 function next(view) { return { do: [{ key: \"no\", do: \"fail\", with: { message: \"burnt\" } }] }; }\n";
    load_for(&rig, "shop", fails).await;
    let mut failed = rig.follow_after(rig.mark(), "hook.failed");
    let body = json!({ "blueprint": "cook", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", body).await["finished"]["status"], "failed");
    let why = crate::soon("what is done as the run ends to have failed", async {
        loop {
            let event = failed.next().await.unwrap();
            if event.data["action"] == "instance.start" {
                return event.data["error"].as_str().unwrap_or_default().to_string();
            }
        }
    });
    let why = why.await;
    assert!(why.contains(NONE), "{why}");
    assert_eq!(listed(&rig).await, [json!(["shop", "text", "", "recipe@2", ["yard"]])]);
}

#[tokio::test]
async fn a_lines_commands_have_the_step_go_on_and_give_the_name_alone_back_what_it_found() {
    let rig = plain(&["Shop", "Yard"]).await;
    load_for(&rig, "yard", RECIPE).await;
    // The yard has moved on since, and the shop has one of its own under the name.
    load_for(&rig, "yard", &text("recipe", "3", "later")).await;
    load_for(&rig, "shop", &text("recipe", "5", "the shop's")).await;
    load_for(&rig, "shop", COOK).await;

    let commands = commands(&rig, json!("shop"), "recipe@2").await;
    let cli = brand::CLI;
    let says = [
        format!("{cli} blueprint current recipe 2 --project shop"),
        format!("{cli} blueprint current recipe 5 --project shop"),
    ];
    assert_eq!(commands, says);
    for command in &commands {
        give(&rig, command).await;
    }
    assert_eq!(listed(&rig).await, Vec::<Value>::new());
    assert_eq!(came(&rig, "shop", "cook", json!({})).await["word"], "Zanzibar");
    assert_eq!(finds(&rig, "shop", "recipe").await, ("5".into(), "project".into()));
    assert_eq!(finds(&rig, "yard", "recipe").await, ("3".into(), "project".into()));
}

#[tokio::test]
async fn a_text_of_the_factorys_is_mended_in_each_project_it_stops_in_and_in_no_other() {
    let rig = plain(&["Barn", "Mill", "Shop", "Yard"]).await;
    // The factory has one under the name, which all of them find; the barn runs a `cook` of its own.
    load_for_all(&rig, &text("recipe", "1", "everybody's")).await;
    load_for(&rig, "yard", RECIPE).await;
    load_for(&rig, "barn", &text("cook", "barns-1", "on")).await;
    load_for_all(&rig, COOK).await;

    let list = rig.read(LIST).await;
    assert_eq!(listed(&rig).await, [json!([null, "text", "", "recipe@2", ["yard"]])], "{list}");
    assert_eq!(list["lines"][0]["stops_in"], json!(["mill", "shop"]), "{list}");
    let commands = commands(&rig, Value::Null, "recipe@2").await;
    let cli = brand::CLI;
    let of = |project: &str| {
        [
            format!("{cli} blueprint current recipe 2 --project {project}"),
            format!("{cli} blueprint remove recipe --project {project}"),
        ]
    };
    assert_eq!(commands, [of("mill"), of("shop")].concat());
    for command in &commands {
        give(&rig, command).await;
    }
    assert_eq!(listed(&rig).await, Vec::<Value>::new());
    for project in ["mill", "shop"] {
        assert_eq!(came(&rig, project, "cook", json!({})).await["word"], "Zanzibar", "{project}");
        assert_eq!(finds(&rig, project, "recipe").await, ("1".into(), "factory".into()), "{project}");
    }
    // To a third it is hidden still.
    load_for(&rig, "barn", &COOK.replace("own-1", "barns-2")).await;
    let barns = json!(["barn", "text", "", "recipe@2", ["yard", "mill", "shop"]]);
    assert_eq!(listed(&rig).await, [barns]);
    let cooked = came(&rig, "barn", "cook", json!({})).await;
    assert!(cooked["why"].as_str().unwrap().contains(NONE), "{cooked}");
}

/// A WebAssembly module that is a blueprint, whose names nothing here reads.
fn module() -> String {
    let (meta, ends) = (r#"{"name":"gate","version":"1","ends":["on"]}"#, r#"{"end":"on"}"#);
    let data = |at: usize, said: &str| format!("(data (i32.const {at}) \"{}\")", said.replace('"', "\\\""));
    format!(
        "(module (memory (export \"memory\") 1) {} {}\n  \
         (func (export \"alloc\") (param i32) (result i32) (i32.const 4096))\n  \
         (func (export \"meta\") (result i64) (i64.const {}))\n  \
         (func (export \"next\") (param i32 i32) (result i64) (i64.const {})))",
        data(0, meta),
        data(512, ends),
        meta.len(),
        (512_u64 << 32) | ends.len() as u64,
    )
}

#[tokio::test]
async fn a_text_that_cannot_be_read_has_the_owner_told_only_where_something_is_hidden_from_its_project() {
    let mut rig = plain(&["Shop", "Yard"]).await;
    let gate = json!({ "source": module(), "kind": "module", "project": "shop" });
    rig.send("/api/blueprints", gate).await;
    // What the shop has of its own is hidden from the yard, and nothing is from the shop, where the module runs.
    load_for(&rig, "shop", &text("recipe", "soup-1", "on")).await;
    assert!(!updated(&mut rig).await);
    assert_eq!(told(&rig, &rig.token).await, Vec::<Value>::new());

    load_for(&rig, "yard", RECIPE).await;
    assert!(updated(&mut rig).await);
    assert_eq!(told(&rig, &rig.token).await.len(), 1);
    let list = rig.read(LIST).await;
    assert_eq!((&list["lines"], &list["unread"][0]["id"]), (&json!([]), &json!("gate@1")), "{list}");
}

/// How many looks for the list were measured as failed.
async fn failed(rig: &Rig) -> u64 {
    let measured = rig.read("/api/metrics?name=update.looked.blueprints").await;
    measured["series"][0]["total"]["errors"].as_u64().unwrap_or_default()
}

/// Writes what the one row of the shop's stages holds: as it is written, or as bytes that are no text.
pub(crate) async fn holds(rig: &Rig, broken: bool) {
    let db = rig.node().app.journal.records_of(Some("shop")).db().clone();
    let how = if broken { "BLOB" } else { "TEXT" };
    let write = format!(
        "UPDATE records SET data = CAST(data AS {how}) WHERE project = 'shop' AND collection = 'stages'"
    );
    assert_eq!(db.call(move |connection| connection.execute(&write, [])).await.unwrap(), 1);
}

#[tokio::test]
async fn a_table_that_cannot_be_read_as_the_start_looks_is_kept_as_nothing_and_looked_through_at_the_next() {
    let mut rig = plain(&["Shop", "Yard"]).await;
    load_for(&rig, "yard", RECIPE).await;
    load_for(&rig, "shop", COOK).await;
    staged(&rig, "shop", "cook").await;
    forgotten(&rig).await;
    holds(&rig, true).await;
    let before = failed(&rig).await;
    rig.restart().await;
    crate::soon("the look of this start to have failed", async {
        while failed(&rig).await == before {
            tokio::task::yield_now().await;
        }
    })
    .await;
    // Asked by the owner, it says what it could read and names the table that it could not.
    let list = rig.read(LIST).await;
    assert_eq!(listed(&rig).await, [json!(["shop", "text", "", "recipe@2", ["yard"]])], "{list}");
    assert_eq!((&list["unread"][0]["project"], &list["unread"][0]["id"]), (&json!("shop"), &json!("stages")));
    assert_eq!(told(&rig, &rig.token).await, Vec::<Value>::new());

    holds(&rig, false).await;
    rig.restart().await;
    assert!(looked(&rig).await, "it was kept as looked for");
    assert_eq!(told(&rig, &rig.token).await.len(), 1);
}
