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
