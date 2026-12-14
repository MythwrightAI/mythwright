//! A project's designer (`std/design`, D6): asked for screens or for a
//! change to what is selected, its answer is files, checked as the file
//! route checks a write and held on a card of the project's `designs` until
//! a person accepts them (they land, merged by node id over what the person
//! did meanwhile, the person's change kept where both changed one node),
//! asks for changes (another turn, with their words) or rejects them
//! (nothing is written). A refused file goes back to the designer with its
//! sentence. The designer is the stand-in: no agent's real program is run.

use modules::script::{FUEL, reading};
use reqwest::Method;
use serde_json::{Value, json};

use crate::Rig;

/// A new screen the designer answers with, and the canvas with its frame.
const WELCOME: &str = r#"{"name":"welcome","title":"Welcome","device":"phone","root":{"id":"root","kind":"frame","style":{"padding":"{space.4}","background":"{color.surface}"},"children":[{"id":"hello","kind":"text","props":{"tag":"h1","text":"Welcome"},"style":{"typography":"{type.heading}"}}]}}"#;
const CANVAS: &str = r#"{"pages":[{"id":"screens","name":"Screens","frames":[{"screen":"sign-in","x":0,"y":0},{"screen":"welcome","x":480,"y":0}]}]}"#;
/// The same screen naming a token there is not.
const WRONG: &str = r#"{"name":"welcome","title":"Welcome","device":"phone","root":{"id":"root","kind":"frame","style":{"background":"{color.nope}"}}}"#;
/// The same screen, bigger, as changes asked for make it.
const BIGGER: &str = r#"{"name":"welcome","title":"Welcome","device":"desktop","root":{"id":"root","kind":"frame","style":{"padding":"{space.7}"},"children":[{"id":"hello","kind":"text","props":{"tag":"h1","text":"Welcome"}}]}}"#;

/// What the stand-in says of a file: a block of code marked `json` and its path.
fn block(path: &str, text: &str) -> Vec<String> {
    ["say", &format!("```json {path}"), "say", text, "say", "```"]
        .iter()
        .map(|word| word.to_string())
        .collect()
}

/// A designer that reads what it is asked and answers with `files`, and with `then` where what it was asked holds `part`.
fn designer(part: Option<(&str, Vec<String>)>, files: Vec<String>) -> Vec<String> {
    let mut words = vec!["read".to_string()];
    if let Some((part, then)) = part {
        words.extend(["where".to_string(), part.to_string(), "(".to_string()]);
        words.extend(then);
        words.push(")".into());
    }
    words.extend(["say".to_string(), "Here it is.".to_string()]);
    words.extend(files);
    words
}

/// A factory with a project `shop` that has the library that ships, and a designer that answers as `answers` says.
async fn shop(label: &str, answers: Vec<String>) -> Rig {
    let rig = Rig::with(label, |config, _| {
        let words: Vec<&str> = answers.iter().map(String::as_str).collect();
        config.adapters.push(("drawer".into(), crate::standin::argv(&words)));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let library = rig
        .send("/api/apply", json!({ "blueprint": "std/design-library", "project": "shop", "wait": true }))
        .await;
    assert_eq!(library["finished"]["status"], "ok", "{library}");
    rig.send(
        "/api/agents",
        json!({ "name": "designer", "adapter": "drawer", "project": "shop", "role": "designer" }),
    )
    .await;
    rig
}

/// Applies `std/design` with `params`, waiting for it: what it ended as. Each asking is an instance of its own.
async fn design(rig: &Rig, params: Value) -> Value {
    static ASKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let key = format!("design-{}", ASKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    let body =
        json!({ "blueprint": "std/design", "project": "shop", "key": key, "params": params, "wait": true });
    let applied = rig.send("/api/apply", body).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    applied["finished"].clone()
}

async fn card(rig: &Rig, id: &str) -> Value {
    rig.read(&format!("/api/records/{id}")).await["data"].clone()
}

async fn file(rig: &Rig, path: &str) -> Option<String> {
    let (status, body) = rig.get(&format!("/api/projects/shop/file?path={path}")).await;
    status.is_success().then(|| body["content"].as_str().unwrap_or_default().to_string())
}

fn held(card: &Value) -> Vec<Value> {
    serde_json::from_str(card["files"].as_str().unwrap_or("[]")).unwrap()
}

#[tokio::test]
async fn a_request_makes_a_card_whose_files_pass_the_checks_and_accepting_it_lands_them() {
    let files = [block("design/screens/welcome.json", WELCOME), block("design/canvas.json", CANVAS)].concat();
    let rig = shop("api-designagent-1", designer(None, files)).await;
    let canvas = file(&rig, "design/canvas.json").await;

    design(&rig, json!({ "words": "a welcome screen after signing in", "asked_at": 5 })).await;
    let asked = card(&rig, "shop-designs-1").await;
    assert_eq!(
        (
            asked["status"].as_str(),
            asked["kind"].as_str(),
            asked["title"].as_str(),
            asked["asked_at"].as_f64()
        ),
        (Some("review"), Some("screens"), Some("A welcome screen after signing in"), Some(5.0)),
        "{asked}"
    );
    assert_eq!(asked["agent"], "designer");
    assert_eq!(asked["said"], "Here it is.");
    assert_eq!(asked["screens"], json!(["welcome"]), "the frames it makes, which the canvas marks");
    let files = held(&asked);
    let paths: Vec<&str> = files.iter().filter_map(|one| one["path"].as_str()).collect();
    assert_eq!(paths, ["design/screens/welcome.json", "design/canvas.json"], "held in the order they land");
    assert_eq!(files[0]["before"], Value::Null, "a new screen was nothing before");
    assert_eq!(files[1]["before"].as_str(), canvas.as_deref(), "the canvas held beside what it is now");
    assert_eq!(
        file(&rig, "design/screens/welcome.json").await,
        None,
        "nothing is written until it is accepted"
    );

    let landed = design(&rig, json!({ "verdict": "accept", "ask": "shop-designs-1" })).await;
    assert_eq!(landed["status"], "ok", "{landed}");
    let accepted = card(&rig, "shop-designs-1").await;
    assert_eq!(accepted["status"], "accepted", "{accepted}");
    assert_eq!(accepted["said"], "Landed 2 files.");
    assert_eq!(file(&rig, "design/screens/welcome.json").await.as_deref(), Some(WELCOME));
    assert_eq!(file(&rig, "design/canvas.json").await.as_deref(), Some(CANVAS));
    // The design's history says what landed was the designer's card, accepted by whoever accepted it (D8).
    let history = rig.read("/api/projects/shop/design/history").await;
    let landed = history["changes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["path"] == "design/screens/welcome.json");
    let landed = landed.expect("the screen landed is in the design's history");
    assert_eq!(
        (landed["card"].as_str(), landed["agent"].as_str()),
        (Some("shop-designs-1"), Some("designer")),
        "{landed}"
    );

    // Accepted once, it is no longer in review: a second accept changes nothing.
    design(&rig, json!({ "verdict": "accept", "ask": "shop-designs-1" })).await;
    assert_eq!(card(&rig, "shop-designs-1").await["status"], "accepted");
}

#[tokio::test]
async fn a_refused_file_is_sent_back_once_with_its_sentence_and_what_comes_back_is_held() {
    let good = [block("design/screens/welcome.json", WELCOME), block("design/canvas.json", CANVAS)].concat();
    let mut then = vec!["say".to_string(), "Put right.".to_string()];
    then.extend(good);
    // Asked again with the sentence that refused it, it answers what checks; asked first, what does not.
    let rig = shop(
        "api-designagent-2",
        designer(
            Some(("refers to `color.nope`, which is no token", then)),
            block("design/screens/welcome.json", WRONG),
        ),
    )
    .await;
    design(&rig, json!({ "words": "a welcome screen" })).await;
    let asked = card(&rig, "shop-designs-1").await;
    assert_eq!(asked["status"], "review", "{asked}");
    assert_eq!(asked["turns"].as_f64(), Some(2.0), "one more turn, with the sentence");
    assert_eq!(asked["said"], "Put right.");
    assert_eq!(asked["why"], "", "the refusal is over once what came back checks");
    // How it stood while it was asked again: the refusal, in the file route's sentence, written by the keeper of
    // histories as it reads the journal.
    rig.event("collection.history", |event| {
        event.data["record"] == "shop-designs-1"
            && event.data["said"].as_str().is_some_and(|said| said.contains("Asking again"))
    })
    .await;
    let history = rig.read("/api/records/shop-designs-1/history").await.to_string();
    assert!(history.contains("Asking again: `design/screens/welcome.json` was refused"), "{history}");
    assert!(history.contains("which is no token"), "{history}");
}

#[tokio::test]
async fn asking_for_changes_takes_another_turn_and_rejecting_leaves_every_file_as_it_was() {
    let rig = shop(
        "api-designagent-3",
        designer(
            Some(("Bigger, for a desktop", block("design/screens/welcome.json", BIGGER))),
            block("design/screens/welcome.json", WELCOME),
        ),
    )
    .await;
    design(&rig, json!({ "words": "a welcome screen" })).await;
    assert_eq!(held(&card(&rig, "shop-designs-1").await)[0]["after"], WELCOME);

    design(&rig, json!({ "verdict": "changes", "ask": "shop-designs-1", "words": "Bigger, for a desktop" }))
        .await;
    let changed = card(&rig, "shop-designs-1").await;
    assert_eq!(
        (changed["status"].as_str(), changed["changes"].as_str(), changed["turns"].as_f64()),
        (Some("review"), Some("Bigger, for a desktop"), Some(2.0)),
        "{changed}"
    );
    let files = held(&changed);
    assert_eq!(files[0]["after"], BIGGER, "what the second turn made is held");
    assert_eq!(files[0]["before"], Value::Null, "beside what was there when it was first asked");

    let tree = rig.read("/api/projects/shop/tree").await.to_string();
    design(&rig, json!({ "verdict": "reject", "ask": "shop-designs-1" })).await;
    assert_eq!(card(&rig, "shop-designs-1").await["status"], "rejected");
    assert_eq!(file(&rig, "design/screens/welcome.json").await, None, "nothing of it was written");
    assert_eq!(rig.read("/api/projects/shop/tree").await.to_string(), tree, "every file as it was");
}

#[tokio::test]
async fn accepting_after_a_hand_edit_of_the_same_node_keeps_the_persons_change_and_says_so() {
    let starter =
        design::starter::FILES.iter().find(|(path, _)| *path == "design/screens/sign-in.json").unwrap().1;
    let mut theirs: Value = serde_json::from_str(starter).unwrap();
    // The designer changes the heading and the line under it.
    theirs["root"]["children"][0]["children"][0]["props"]["text"] = json!("Welcome back");
    theirs["root"]["children"][0]["children"][1]["props"]["text"] = json!("Your orders are waiting.");
    let rig =
        shop("api-designagent-4", designer(None, block("design/screens/sign-in.json", &theirs.to_string())))
            .await;

    design(&rig, json!({ "words": "warmer words", "selection": ["design/screens/sign-in.json#heading", "design/screens/sign-in.json#lead"] })).await;
    let asked = card(&rig, "shop-designs-1").await;
    assert_eq!(
        (asked["status"].as_str(), asked["kind"].as_str()),
        (Some("review"), Some("change")),
        "{asked}"
    );
    assert_eq!(asked["screens"], json!(["sign-in"]));

    // Meanwhile the person changes the heading by hand, and moves the form's button first.
    let mut mine: Value =
        serde_json::from_str(&file(&rig, "design/screens/sign-in.json").await.unwrap()).unwrap();
    mine["root"]["children"][0]["children"][0]["props"]["text"] = json!("Log in");
    let body = json!({ "path": "design/screens/sign-in.json", "content": serde_json::to_string_pretty(&mine).unwrap() });
    let (status, said) = rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert!(status.is_success(), "{said}");

    design(&rig, json!({ "verdict": "accept", "ask": "shop-designs-1" })).await;
    let accepted = card(&rig, "shop-designs-1").await;
    assert_eq!(accepted["status"], "accepted", "{accepted}");
    assert_eq!(
        accepted["said"],
        "Landed 1 file. You and the designer both changed `heading` in design/screens/sign-in.json: your change was kept."
    );
    let now: Value = serde_json::from_str(&file(&rig, "design/screens/sign-in.json").await.unwrap()).unwrap();
    let intro = &now["root"]["children"][0]["children"];
    assert_eq!(intro[0]["props"]["text"], "Log in", "the person's change to the node both changed");
    assert_eq!(
        intro[1]["props"]["text"], "Your orders are waiting.",
        "the designer's to the node only it changed"
    );
}

/// A screen of `rows` lines, each a frame with words in it: what a site's worth of screens is like in size.
fn long_screen(name: &str, rows: usize) -> String {
    let children: Vec<String> = (0..rows)
        .map(|row| {
            format!(
                r#"{{"id":"row{row}","kind":"frame","style":{{"padding":"{{space.2}}","background":"{{color.surface}}"}},"children":[{{"id":"words{row}","kind":"text","props":{{"tag":"p","text":"Line {row} of the {name} screen, as long as a product's description is in a shop's listing of what it sells"}}}}]}}"#
            )
        })
        .collect();
    format!(
        r#"{{"name":"{name}","title":"{name}","device":"desktop","root":{{"id":"root","kind":"frame","children":[{}]}}}}"#,
        children.join(",")
    )
}

/// What `count` screens of `rows` lines each come to, as one answer.
fn a_site(count: usize, rows: usize) -> (Vec<String>, Vec<String>) {
    let names: Vec<String> = (0..count).map(|one| format!("shop{one}")).collect();
    let files = names
        .iter()
        .flat_map(|name| block(&format!("design/screens/{name}.json"), &long_screen(name, rows)))
        .collect();
    (names, files)
}

/// The most fuel one asking of `std/design` spent, of the instructions the engine ran.
async fn most_fuel(rig: &Rig) -> f64 {
    rig.node().app.journal.flush_metrics().await.unwrap();
    let measured = rig.read("/api/metrics?name=blueprint.fuel_count&by=blueprint").await;
    let series = measured["series"].as_array().cloned().unwrap_or_default();
    let design = series.iter().find(|one| one.to_string().contains("std/design@2"));
    design.and_then(|one| one["total"]["max"].as_f64()).unwrap_or_else(|| panic!("{measured}"))
}

/// Asks the designer for `count` screens of `rows` lines at once, an answer longer than `bytes`: held for review, and
/// no asking of the blueprint near what it is given of fuel, since what is long is passed on, never carried.
async fn asked_for_a_site(label: &str, count: usize, rows: usize, bytes: usize) {
    let (names, files) = a_site(count, rows);
    let answered: usize = files.iter().map(String::len).sum();
    assert!(answered > bytes, "an answer of {answered} bytes");
    let rig = shop(label, designer(None, files)).await;
    let finished = design(&rig, json!({ "words": "a whole shop" })).await;
    let asked = card(&rig, "shop-designs-1").await;
    assert_eq!(asked["status"], "review", "{}", asked["why"]);
    let files = held(&asked);
    assert_eq!(files.len(), names.len());
    assert!(
        files.iter().all(|file| file["before"].is_null()
            && file["after"].as_str().is_some_and(|after| after.len() > 20_000))
    );
    // Given its own fuel and fuel for reading what it is handed, at least half is left of what the longest asking was given.
    let handed: usize =
        finished["steps"].as_array().unwrap().iter().map(|step| step["output"].to_string().len()).sum();
    let given = (FUEL + reading(handed)) as f64;
    let spent = most_fuel(&rig).await;
    assert!(spent * 2.0 < given, "an asking handed {handed} bytes spent {spent} instructions of {given}");
}

#[tokio::test]
async fn a_site_s_worth_of_screens_in_one_answer_is_taken_and_held_for_review() {
    // Some 400 kB of answer, as a designer asked for a whole shop answers (2 December: one ran the blueprint out of fuel).
    asked_for_a_site("api-designagent-big", 16, 110, 400_000).await;
}

#[tokio::test]
async fn an_answer_twice_as_long_is_taken_as_well() {
    asked_for_a_site("api-designagent-bigger", 30, 120, 800_000).await;
}

/// A blueprint that asks the designer for a shop and then runs out of fuel, as `std/design` 1 did with a long answer.
const SPENT: &str = r#"
var meta = { name: "asks-then-spins", does: ["agent.task"], ends: ["passed"] };
function next(view) {
  var turn = (view.done || []).filter(function (one) { return one.key === "turn-1"; })[0];
  if (!turn) return { do: [{ key: "turn-1", must: true, do: "agent.task", with: { role: "designer", prompt: "A whole shop." } }] };
  if (turn.status !== "ended") return { wait: true };
  for (;;) {}
}
"#;

#[tokio::test]
async fn a_card_whose_asking_failed_after_the_designer_answered_is_taken_up_from_that_answer_without_asking_again()
 {
    let (names, files) = a_site(4, 10);
    let rig = shop("api-designagent-recover", designer(None, files)).await;
    // A card the designer was not asked for (no agent of that name), and an answer it gave that nothing took up.
    design(&rig, json!({ "words": "a whole shop", "agent": "nobody" })).await;
    assert_eq!(card(&rig, "shop-designs-1").await["status"], "failed");
    let loaded = rig.send("/api/blueprints", json!({ "source": SPENT, "file": "spins.js" })).await;
    assert_eq!(loaded["name"], "asks-then-spins", "{loaded}");
    let body = json!({ "blueprint": "asks-then-spins", "project": "shop", "key": "spins", "wait": true });
    let spun = rig.send("/api/apply", body).await;
    assert!(spun["finished"]["error"].as_str().is_some_and(|why| why.contains("ran out of fuel")), "{spun}");
    let turns = rig.read("/api/agents/designer/turns").await["turns"].as_array().cloned().unwrap();
    assert_eq!(turns.len(), 1);
    let turn = turns[0]["id"].as_str().unwrap().to_string();

    // mw design recover shop-designs-1 --turn <turn>
    design(&rig, json!({ "ask": "shop-designs-1", "turn": turn })).await;
    let taken = card(&rig, "shop-designs-1").await;
    assert_eq!((taken["status"].as_str(), taken["why"].as_str()), (Some("review"), Some("")), "{taken}");
    assert_eq!(held(&taken).len(), names.len());
    assert_eq!(taken["said"], "Here it is.");
    let turns = rig.read("/api/agents/designer/turns").await["turns"].as_array().cloned().unwrap();
    assert_eq!(turns.len(), 1, "the designer is not asked again");

    // Taken up once, it is not taken up again over what is held for review.
    let body = json!({ "blueprint": "std/design", "project": "shop", "key": "again", "params": { "ask": "shop-designs-1", "turn": turn }, "wait": true });
    let again = rig.send("/api/apply", body).await;
    assert_eq!(
        again["finished"]["outputs"]["why"], "shop-designs-1 is not waiting for its designer: it is review.",
        "{again}"
    );
}
