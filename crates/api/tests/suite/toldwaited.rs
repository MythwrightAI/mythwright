//! A run whose step waited for something and heard it is handed whole
//! only to whoever may be told what it heard (card 1845).
//!
//! A `wait` with an `event` gives the whole event: a message of a channel
//! kept to its members, a row of a table kept private. It hears as whoever
//! applied its blueprint, who may; whoever reads the project's runs may
//! not. So what it heard is asked of the reader as what set a run off is,
//! by every way a run is read: alone, listed, on its process's page, and by
//! its steps' logs; as it ended, after the daemon started again, and once
//! the run is packed away.
//!
//! And the two ways past that (card 1855): a wait that could not test what
//! it heard, whose error says no word of it; and a run whose part of the
//! archive cannot be read, kept from everybody but the owner, elevated. A
//! run that reads, of a step that heard what does not, is kept from them too.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{person, say};
use crate::packedread::packed;

/// A table kept to those who hold `private:journal`, which no member does.
const TABLE: &str = r#"
blueprint: moods
permissions: [projects, records]
steps:
  moods:
    do: collection.ensure
    with:
      name: moods
      reads: private:journal
      fields: { title: { type: text, required: true } }
"#;

/// Waits for what it is told to, prints what it heard in a step after, and ends saying it: so what was heard is in
/// what one step gave, in what the next was handed and printed, and in what the run came to.
const HEARS: &str = r#"
var meta = {
  name: "hears",
  takes: [
    { name: "topic", kind: "text" },
    { name: "where", kind: "text", default: "" },
    { name: "timeout", kind: "text", default: "" },
  ],
  ends: ["heard"],
};
function next(view) {
  var about = view.about || {};
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  var waits = { event: about.topic };
  if (about.where) waits.where = about.where;
  if (about.timeout) waits.timeout = about.timeout;
  var steps = [{ key: "answer", do: "wait", must: true, with: waits }];
  if (!done.answer || done.answer.status === "in hand") return { do: steps };
  var event = (done.answer.output || {}).event;
  var words = event ? JSON.stringify(event.data) : "nothing";
  steps.push({ key: "noted", do: "log", must: true, with: { message: words } });
  if (!done.noted || done.noted.status === "in hand") return { do: steps };
  return { end: "heard", said: { words: words } };
}
"#;

/// One run: what it waited for, the word it heard there and nobody said anywhere else (none for one that heard
/// nothing), and who of the readers may be told it.
struct Heard {
    what: &'static str,
    word: Option<&'static str>,
    run: String,
    instance: String,
    whole_to: &'static [&'static str],
}

/// Applies `hears` as the owner, and gives its instance and run once its step waits.
async fn waits(rig: &Rig, key: &str, params: Value) -> (String, String) {
    let body = json!({ "blueprint": "hears", "project": "shop", "key": key, "params": params });
    let applied = rig.send("/api/apply", body).await;
    let run = applied["run"].as_str().unwrap_or_else(|| panic!("{key} runs: {applied}")).to_string();
    rig.event("step.waiting", |event| event.source.run.as_deref() == Some(run.as_str())).await;
    (applied["instance"].as_str().unwrap().to_string(), run)
}

/// Waits until `run` has ended.
async fn over(rig: &Rig, run: &str) {
    rig.event("run.finished", |event| event.source.run.as_deref() == Some(run)).await;
}

#[tokio::test]
async fn a_run_that_waited_for_what_its_reader_may_not_hear_is_kept_from_them_by_every_way_it_is_read() {
    let mut rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let made = rig.send("/api/apply", json!({ "source": TABLE, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    rig.send("/api/collections/shop/moods/records", json!({ "fields": { "title": "Saturday" } })).await;
    let loaded = rig.send("/api/blueprints", json!({ "source": HEARS, "file": "hears.js" })).await;
    assert_eq!(loaded["name"], "hears", "{loaded}");

    // Ada, who applies it, and Ben are in the channel; Grace opens the shop and may read its runs, and is not.
    let (ben, grace) = (person(&rig, "Ben").await, person(&rig, "Grace").await);
    let few = rig.send("/api/channels", json!({ "name": "Few", "project": "shop", "kept": true })).await;
    let few = few["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/channels/{few}/members"), json!({ "actor": ben.actor })).await;
    let yard = rig.send("/api/channels", json!({ "name": "yard", "project": "shop" })).await;
    let yard = yard["id"].as_str().unwrap().to_string();

    let bens = |channel: &str| {
        let filter = format!("event.data.channel == '{channel}' && event.source.actor == '{}'", ben.actor);
        json!({ "topic": "channel.message", "where": filter })
    };
    let mut every = Vec::new();
    let (instance, run) = waits(&rig, "few", bens(&few)).await;
    say(&rig, &ben.token, &few, json!({ "body": "a quince" })).await;
    let (what, word) = ("a message of a kept channel", Some("quince"));
    every.push(Heard { what, word, run, instance, whole_to: &["Ada", "Ben"] });

    let (instance, run) = waits(&rig, "moods", json!({ "topic": "record.updated" })).await;
    let change = json!({ "fields": { "title": "medlar" } });
    let (status, changed) =
        rig.call(Method::PATCH, "/api/records/shop-moods-1", Some(&rig.token), Some(change)).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let (what, word) = ("a row of a private table", Some("medlar"));
    every.push(Heard { what, word, run, instance, whole_to: &["Ada"] });

    // The other way: what was said openly, and a wait that heard nothing in its time.
    let (instance, run) = waits(&rig, "yard", bens(&yard)).await;
    say(&rig, &ben.token, &yard, json!({ "body": "a greengage" })).await;
    let (what, word) = ("a message of an open channel", Some("greengage"));
    every.push(Heard { what, word, run, instance, whole_to: &["Ada", "Ben", "Grace"] });

    let quiet = json!({ "topic": "shop.never", "timeout": "300ms" });
    let (instance, run) = waits(&rig, "quiet", quiet).await;
    let what = "nothing in its time";
    every.push(Heard { what, word: None, run, instance, whole_to: &["Ada", "Ben", "Grace"] });
    for one in &every {
        over(&rig, &one.run).await;
    }

    let owner = rig.token.clone();
    let readers = [("Ada", owner.as_str()), ("Ben", ben.token.as_str()), ("Grace", grace.token.as_str())];
    for when in ["as it ended", "after the daemon started again", "packed away"] {
        match when {
            "after the daemon started again" => rig.restart().await,
            "packed away" => assert!(packed(&rig, "shop").await.runs >= every.len()),
            _ => {}
        }
        for one in &every {
            for (name, token) in readers {
                let of = format!("{} read by {name}, {when}", one.what);
                read(&rig, token, one, one.whole_to.contains(&name), &of).await;
            }
        }
    }
}

/// Calls `hears` with what it is told to wait for, and fails as it does.
const ASKS_FOR_IT: &str = r#"
var meta = {
  name: "asks-for-it",
  takes: [{ name: "topic", kind: "text" }, { name: "where", kind: "text", default: "" }],
  ends: ["heard"],
};
function next(view) {
  var with_ = { blueprint: "hears", as: "kid", with: view.about || {} };
  var steps = [{ key: "child", do: "call", must: true, with: with_ }];
  var over = (view.done || []).some(function (one) { return one.key === "child" && one.status !== "in hand"; });
  return over ? { end: "heard" } : { do: steps };
}
"#;

/// Every way a run of `instance` is read, but its steps' logs.
fn ways(run: &str, instance: &str) -> [String; 5] {
    [
        format!("/api/runs/{run}"),
        format!("/api/runs?instance={instance}"),
        "/api/runs?project=shop&limit=100".to_string(),
        "/api/runs?limit=100".to_string(),
        format!("/api/processes/{instance}"),
    ]
}

/// The run `run` in what one of [`ways`] answered.
fn shown(answer: &Value, run: &str) -> Value {
    match answer["runs"].as_array() {
        Some(runs) => runs.iter().find(|one| one["id"] == run).cloned(),
        None => Some(answer.clone()),
    }
    .unwrap_or_else(|| panic!("the run is there: {answer}"))
}

#[tokio::test]
async fn a_wait_that_could_not_test_a_message_of_a_kept_channel_fails_and_says_no_word_of_it_to_anybody() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    for (source, file) in [(HEARS, "hears.js"), (ASKS_FOR_IT, "asks-for-it.js")] {
        rig.send("/api/blueprints", json!({ "source": source, "file": file })).await;
    }
    // Grace opens the shop and may read its runs, and is not in the channel.
    let grace = person(&rig, "Grace").await;
    let few = rig.send("/api/channels", json!({ "name": "Few", "project": "shop", "kept": true })).await;
    let few = few["id"].as_str().unwrap().to_string();
    let mut told = crate::kept::Told::of(&rig, &grace.token).await;

    let filter = format!("event.data.channel == '{few}' && int(event.data.body) > 3");
    let params = json!({ "topic": "channel.message", "where": filter });
    let body = json!({ "blueprint": "asks-for-it", "project": "shop", "params": params });
    let applied = rig.send("/api/apply", body).await;
    let (caller, run) = (applied["instance"].as_str().unwrap(), applied["run"].as_str().unwrap());
    let waiting = rig.event("step.waiting", |event| event.source.step.as_deref() == Some("answer")).await;
    let (kid, kids) = (waiting.source.instance.clone().unwrap(), waiting.source.run.clone().unwrap());
    say(&rig, &rig.token, &few, json!({ "body": "Zanzibar" })).await;
    over(&rig, &kids).await;
    over(&rig, run).await;

    for (name, token) in [("Ada", &rig.token), ("Grace", &grace.token)] {
        for (instance, run, step) in [(kid.as_str(), kids.as_str(), "answer"), (caller, run, "child")] {
            for path in ways(run, instance) {
                let (status, answer) = rig.call(Method::GET, &path, Some(token), None).await;
                assert_eq!(status, StatusCode::OK, "{name}, at {path}: {answer}");
                assert!(!answer.to_string().contains("Zanzibar"), "{name}, at {path}: {answer}");
                // Which wait failed, and on what, is still said.
                let one = shown(&answer, run);
                assert_eq!(one["status"], "failed", "{name}, at {path}: {one}");
                let error = one["error"].as_str().unwrap_or_default();
                assert!(error.contains("`channel.message`, number "), "{name}, at {path}: {one}");
            }
            let path = format!("/api/runs/{run}/steps/{step}/log");
            let (status, log) = rig.call(Method::GET, &path, Some(token), None).await;
            assert_eq!(status, StatusCode::OK, "{name}, at {path}: {log}");
            assert!(!log.to_string().contains("Zanzibar"), "{name}, at {path}: {log}");
        }
    }
    // Nor as it was said: Grace heard the step fail, and no word of why it did but which event it was.
    rig.send("/api/emit/shop.after", json!({ "project": "shop" })).await;
    told.until("shop.after").await;
    assert!(told.heard.contains("step.failed"), "{}", told.heard);
    assert!(!told.heard.contains("Zanzibar"), "{}", told.heard);
}

#[tokio::test]
async fn a_run_whose_part_cannot_be_read_is_kept_from_everybody_but_the_owner_elevated_until_it_is_mended() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/blueprints", json!({ "source": HEARS, "file": "hears.js" })).await;
    let grace = person(&rig, "Grace").await;
    let yard = rig.send("/api/channels", json!({ "name": "yard", "project": "shop" })).await;
    let yard = yard["id"].as_str().unwrap().to_string();
    let hears = json!({ "topic": "channel.message", "where": format!("event.data.channel == '{yard}'") });
    let (instance, run) = waits(&rig, "broken", hears.clone()).await;
    say(&rig, &rig.token, &yard, json!({ "body": "a greengage" })).await;
    over(&rig, &run).await;
    assert!(packed(&rig, "shop").await.runs >= 1);
    // And one that reads well, listed beside it.
    let (_, good) = waits(&rig, "good", hears).await;
    say(&rig, &rig.token, &yard, json!({ "body": "a damson" })).await;
    over(&rig, &good).await;

    let parts = crate::packed::parts(&rig.dir);
    let (part, _) = parts.into_iter().find(|(_, text)| text.contains(&run)).expect("the run's part");
    let bytes = std::fs::read(&part).unwrap();
    std::fs::write(&part, &bytes[..12]).unwrap();

    let ada = rig.token.clone();
    let key = crate::kept::key(&rig, &ada, &["blueprints:read", "channels:read"]).await;
    let log = format!("/api/runs/{run}/steps/noted/log");
    let kept = async |name: &str, token: &str, told_how: bool| {
        for path in ways(&run, &instance) {
            let (status, answer) = rig.call(Method::GET, &path, Some(token), None).await;
            assert_eq!(status, StatusCode::OK, "{name}, at {path}: {answer}");
            assert!(!answer.to_string().contains("greengage"), "{name}, at {path}: {answer}");
            let one = shown(&answer, &run);
            assert_eq!(one["kept_from"], true, "{name}, at {path}: {one}");
            let why = one["archived"]["unread"].as_str().unwrap_or_default();
            assert!(why.contains("its part"), "{name} is told why, at {path}: {one}");
            let how = one["once_elevated"].as_str().unwrap_or_default();
            assert_eq!(how.contains("Confirm it's you"), told_how, "{name}, at {path}: {one}");
            if path.ends_with("limit=100") {
                let good = shown(&answer, &good);
                assert!(good.get("kept_from").is_none(), "{name}, at {path}: {good}");
                assert!(good.to_string().contains("damson"), "{name}, at {path}: {good}");
            }
        }
    };
    for (name, token, told_how) in
        [("Grace", &grace.token, false), ("Ada", &ada, true), ("a key of Ada's", &key, false)]
    {
        kept(name, token, told_how).await;
    }
    for (name, token) in [("Grace", &grace.token), ("a key of Ada's", &key)] {
        let (status, refused) = rig.call(Method::GET, &log, Some(token), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{name}: {refused}");
        assert!(refused.to_string().contains("its part"), "{name} is told why: {refused}");
    }
    let (status, refused) = rig.unelevated(Method::GET, &log, None).await;
    assert_eq!((status, refused["error"]["kind"].as_str()), (StatusCode::FORBIDDEN, Some("elevate")));
    assert!(refused.to_string().contains("its part"), "{refused}");

    // Elevated, she reads what is left of it, with why it is no more; a key of hers does not, nor what is asked for
    // her inside another request.
    crate::kept::elevated(&rig).await;
    for path in ways(&run, &instance) {
        let (status, answer) = rig.unelevated(Method::GET, &path, None).await;
        assert_eq!(status, StatusCode::OK, "{path}: {answer}");
        let one = shown(&answer, &run);
        assert!(one.get("kept_from").is_none() && one.get("once_elevated").is_none(), "{path}: {one}");
        assert!(one["outputs"].to_string().contains("greengage"), "{path}: {one}");
        assert!(one["archived"]["unread"].as_str().unwrap().contains("its part"), "{path}: {one}");
    }
    let (status, printed) = rig.unelevated(Method::GET, &log, None).await;
    assert_eq!(status, StatusCode::OK, "{printed}");
    assert!(printed.to_string().contains("greengage"), "{printed}");
    kept("a key of Ada's, elevated", &key, false).await;
    let inside = format!("/api/together?get=/runs/{run}&get=/runs/{run}/steps/noted/log");
    let (_, inside) = rig.unelevated(Method::GET, &inside, None).await;
    assert_eq!(inside["answers"][0]["body"]["kept_from"], true, "{inside}");
    assert_eq!(inside["answers"][1]["status"], 403, "{inside}");
    assert!(!inside.to_string().contains("greengage"), "{inside}");

    // Mended, it is read whole by whoever read it before, elevated or not.
    std::fs::write(&part, &bytes).unwrap();
    let (status, ended) = rig.call(Method::DELETE, "/api/me/elevate", Some(&ada), None).await;
    assert_eq!(status, StatusCode::OK, "{ended}");
    let whole_to: &[&str] = &["Ada", "Grace"];
    let one = Heard { what: "the mended run", word: Some("greengage"), run, instance, whole_to };
    for (name, token) in [("Ada", &ada), ("Grace", &grace.token)] {
        read(&rig, token, &one, true, name).await;
    }
}

/// Makes the event that the step `answer` of `run` heard one that cannot be read as an event, its words as they were.
async fn torn(rig: &Rig, run: &str) {
    let mut rows = 0;
    for journal in rig.node().app.journal.every() {
        let run = run.to_string();
        let tear = "UPDATE steps SET output = json_remove(output, '$.event.seq')
                    WHERE run = ?1 AND step = 'answer' AND json_extract(output, '$.event.seq') IS NOT NULL";
        rows += journal.db().call(move |connection| connection.execute(tear, [run])).await.unwrap();
    }
    assert_eq!(rows, 1, "the step's row is written, with the event it heard");
}

#[tokio::test]
async fn a_run_of_a_step_that_heard_what_cannot_be_read_is_kept_from_everybody_the_owner_elevated_too() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/blueprints", json!({ "source": HEARS, "file": "hears.js" })).await;
    let grace = person(&rig, "Grace").await;
    let yard = rig.send("/api/channels", json!({ "name": "yard", "project": "shop" })).await;
    let yard = yard["id"].as_str().unwrap().to_string();
    let hears = json!({ "topic": "channel.message", "where": format!("event.data.channel == '{yard}'") });
    let (instance, run) = waits(&rig, "torn", hears).await;
    say(&rig, &rig.token, &yard, json!({ "body": "a greengage" })).await;
    over(&rig, &run).await;

    // Said in an open channel, it is read by both until what was heard cannot be.
    let ada = rig.token.clone();
    let whole_to: &[&str] = &["Ada", "Grace"];
    let one = Heard { what: "the run", word: Some("greengage"), run, instance, whole_to };
    for (name, token) in [("Ada", &ada), ("Grace", &grace.token)] {
        read(&rig, token, &one, true, name).await;
    }
    torn(&rig, &one.run).await;

    let log = format!("/api/runs/{}/steps/noted/log", one.run);
    for when in ["as it ended", "packed away"] {
        if when == "packed away" {
            assert!(packed(&rig, "shop").await.runs >= 1);
        }
        read(&rig, &grace.token, &one, false, &format!("Grace, {when}")).await;
        for elevated in [false, true] {
            if elevated {
                crate::kept::elevated(&rig).await;
            }
            let of = format!("Ada, elevated: {elevated}, {when}");
            for path in ways(&one.run, &one.instance) {
                let (status, answer) = rig.unelevated(Method::GET, &path, None).await;
                assert_eq!(status, StatusCode::OK, "{of}, at {path}: {answer}");
                assert!(!answer.to_string().contains("greengage"), "{of}, at {path}: {answer}");
                let shown = shown(&answer, &one.run);
                assert_eq!(shown["kept_from"], true, "{of}, at {path}: {shown}");
                // Confirming it is her would show her no more, so nothing says it would.
                assert!(shown.get("once_elevated").is_none(), "{of}, at {path}: {shown}");
            }
            let (status, refused) = rig.unelevated(Method::GET, &log, None).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{of}: {refused}");
            assert!(!refused.to_string().contains("greengage"), "{of}: {refused}");
        }
        let (status, ended) = rig.call(Method::DELETE, "/api/me/elevate", Some(&ada), None).await;
        assert_eq!(status, StatusCode::OK, "{ended}");
    }
}

/// Reads the run `of` says as `token` by each way there is: whole, or kept from them with none of what it heard.
async fn read(rig: &Rig, token: &str, one: &Heard, whole: bool, of: &str) {
    let (run, instance) = (&one.run, &one.instance);
    for path in [
        format!("/api/runs/{run}"),
        format!("/api/runs?instance={instance}"),
        "/api/runs?project=shop&limit=100".to_string(),
        "/api/runs?limit=100".to_string(),
        format!("/api/processes/{instance}"),
    ] {
        let (status, answer) = rig.call(Method::GET, &path, Some(token), None).await;
        assert_eq!(status, StatusCode::OK, "{of}, at {path}: {answer}");
        let shown = match answer["runs"].as_array() {
            Some(runs) => runs.iter().find(|listed| listed["id"] == run.as_str()).cloned(),
            None => Some(answer.clone()),
        };
        let shown = shown.unwrap_or_else(|| panic!("{of}: the run is there at {path}: {answer}"));
        // Whoever it is kept from still reads that it ran, when, and how it went.
        assert_eq!(shown["status"], "ok", "{of}, at {path}: {shown}");
        assert!(shown["started"].is_i64() && shown["finished"].is_i64(), "{of}, at {path}: {shown}");
        if whole {
            assert!(shown.get("kept_from").is_none(), "{of}, at {path}: {shown}");
            assert!(shown.to_string().contains(one.word.unwrap_or("nothing")), "{of}, at {path}: {shown}");
        } else {
            assert_eq!(shown["kept_from"], true, "{of}, at {path}: {shown}");
            let word = one.word.expect("only what heard something is kept from anybody");
            assert!(!answer.to_string().contains(word), "`{word}` is read, {of}, at {path}: {answer}");
        }
        // And read alone, how each step ended.
        if path.ends_with(run.as_str()) {
            let steps: Vec<_> = shown["steps"].as_array().into_iter().flatten().collect();
            let ended: Vec<_> =
                steps.iter().map(|step| (step["step"].as_str(), step["status"].as_str())).collect();
            assert_eq!(ended, [(Some("answer"), Some("ok")), (Some("noted"), Some("ok"))], "{of}: {shown}");
        }
    }
    let path = format!("/api/runs/{run}/steps/noted/log");
    let (status, log) = rig.call(Method::GET, &path, Some(token), None).await;
    if whole {
        assert_eq!(status, StatusCode::OK, "{of}: {log}");
        assert!(log.to_string().contains(one.word.unwrap_or("nothing")), "{of}: {log}");
    } else {
        assert_eq!(status, StatusCode::NOT_FOUND, "{of}: {log}");
    }
}
