//! A round of a pipeline says the same to the same reader whole or packed,
//! on its Runs, on its own page and in the list of pipelines (card 1909).
//!
//! What a round wrote is told to whoever reads the table and may hear the
//! event that set it off, and whose that event was is in its data, which
//! packing takes out of the run's row. Judged by the row, a round set off
//! by a person's words was kept from people who may hear them, and one set
//! off by what a process of `a` said in a channel of `b` was told to
//! somebody who opens `a` alone. A run listed is `packedtold.rs`.

use kernel::Cancel;
use reqwest::{Method, StatusCode};
use runs::archive::Archive;
use serde_json::{Value, json};

use crate::Rig;
use crate::following::grace;
use crate::packedread::packed;

/// Shapes a round of any of the pipelines here, and fails the round whose event says it is sour, with the event's words.
const SOURS: &str = r#"
var meta = {
  name: "sours",
  takes: [
    { name: "pipeline", kind: "text", sentence: "The pipeline." },
    { name: "data", kind: "table", sentence: "What came." },
  ],
  ends: ["shaped"],
};
function next(view) {
  var data = view.about.data || {};
  if (data.sour) return { do: [{ key: "sour", do: "fail", must: true, with: { message: "sour: " + data.words } }] };
  return { end: "shaped", said: { data: data } };
}
"#;

/// Says words in the channel it is given, as a process of the project it is applied for. `emit` is the runner's own,
/// and needs no naming in `does`.
const SAYS: &str = r#"
var meta = {
  name: "says",
  takes: [
    { name: "channel", kind: "text", sentence: "Where." },
    { name: "words", kind: "text", sentence: "What." },
    { name: "sour", kind: "flag", default: false, sentence: "Whether its round is to fail." },
  ],
  ends: ["said"],
};
function next(view) {
  var said = (view.done || []).filter(function (one) { return one.key === "say" && one.status === "ended"; })[0];
  if (said) return { end: "said" };
  var about = view.about;
  var words = { topic: "message.noted", channel: about.channel, words: about.words, sour: about.sour };
  return { do: [{ key: "say", do: "emit", must: true, with: words }] };
}
"#;

/// Sets the pipeline `name` of `a`, which fills a table of its name from `topic`: the instance that runs it.
async fn pipeline(rig: &Rig, name: &str, topic: &str) -> String {
    let contract = format!(
        "name = \"{name}\"\nfills = \"{name}\"\n\n[source]\nkind = \"event\"\ntopic = \"{topic}\"\n\n\
         [sync]\nwhen = \"each\"\n\n[[fields]]\nfrom = \"words\"\nto = \"words\"\nkind = \"text\"\n\n\
         [shape]\nblueprint = \"sours\"\n"
    );
    let set = json!({ "contract": contract });
    let (status, made) = rig.call(Method::PUT, "/api/fills/a", Some(&rig.token), Some(set)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let shown = rig.read(&format!("/api/fills/a/{name}")).await;
    shown["instance"].as_str().unwrap_or_else(|| panic!("{shown}")).to_string()
}

/// Says something by `path` and `body`, and waits until the round of `instance` it sets off has ended.
async fn round(rig: &Rig, instance: &str, path: &str, body: Value) {
    // From here on: the round before this one ended too, and is not the one to wait for.
    let mut ended = rig.follow_after(rig.mark(), "run.finished");
    rig.send(path, body).await;
    let of_it = async {
        loop {
            let event = ended.next().await.unwrap();
            if event.data["flow"] == "on.heard" && event.source.instance.as_deref() == Some(instance) {
                return;
            }
        }
    };
    crate::soon("the round to end", of_it).await;
}

/// What the three places say to `token` of the rounds of the pipeline `name`, each by its path: its steps, what failed
/// and its rounds. And every word of the answers.
async fn told(rig: &Rig, token: &str, name: &str) -> (Vec<(String, Value)>, String) {
    let (mut told, mut words) = (Vec::new(), String::new());
    for path in [
        format!("/api/fills/a/{name}/rounds"),
        format!("/api/fills/a/{name}"),
        "/api/fills?project=a".to_string(),
    ] {
        let (status, read) = rig.call(Method::GET, &path, Some(token), None).await;
        assert_eq!(status, StatusCode::OK, "{path}: {read}");
        let of = match read["pipelines"].as_array() {
            Some(all) => {
                all.iter().find(|one| one["name"] == name).unwrap_or_else(|| panic!("{read}")).clone()
            }
            None => read,
        };
        words.push_str(&of.to_string());
        let said = json!({ "rounds": of["rounds"], "failed": of["failed"], "steps": of["steps"] });
        told.push((path, said));
    }
    (told, words)
}

/// The two rounds each place says, the latest first: the one that failed, and the one that wrote a row.
fn two(said: &Value) -> (&Value, &Value) {
    match said["rounds"].as_array().map(Vec::as_slice) {
        Some([failed, wrote]) => (failed, wrote),
        _ => panic!("two rounds: {said}"),
    }
}

/// Asserts what one place at `path` says (`said`) of the two rounds of a pipeline: `all` of it, their events' `word`
/// with it, or only when each was and how it went.
fn says_of_two(path: &str, said: &Value, word: &str, all: bool, of: &str) {
    let (failed, wrote) = two(said);
    assert_eq!((&failed["status"], &wrote["status"]), (&json!("failed"), &json!("ok")), "{of}");
    assert!(failed["at"].is_i64() && wrote["at"].is_i64(), "{of}");
    if all {
        assert_eq!((failed.get("kept_from"), wrote.get("kept_from")), (None, None), "{of}");
        assert_eq!(wrote["added"], 1, "{of}");
        assert!(failed["error"].as_str().is_some_and(|why| why.contains(word)), "{of}");
    } else {
        assert_eq!((&failed["kept_from"], &wrote["kept_from"]), (&json!(true), &json!(true)), "{of}");
        assert_eq!((failed.get("error"), wrote.get("added")), (None, None), "{of}");
    }
    if path.ends_with("/rounds") {
        let row = wrote.get("wrote").map(|rows| rows[0]["values"]["words"].clone());
        assert_eq!(row, all.then(|| json!(word)), "{of}");
        return;
    }
    // The pages name the step that failed to anybody, and why to whoever may hear the event alone.
    let shapes = &said["failed"]["shapes"];
    assert_eq!((&shapes["count"], shapes["why"].is_string()), (&json!(1), all), "{of}");
    assert_eq!(shapes["why"].as_str().is_some_and(|why| why.contains(word)), all, "{of}");
    // Who set the latest off is said with that round, and to nobody it is kept from.
    let source = &said["steps"]["source"];
    assert_eq!((source["from"]["actor"].is_string(), source["last"].is_i64()), (all, true), "{of}");
}

/// Plays what is asked of the pipeline `name`, whose two rounds were set off by events that say `word`: whole, and
/// then packed, the owner is told all of them in every place, and Grace all or none as `hers` says, the same words
/// both times.
async fn the_same_whole_and_packed(rig: &Rig, grace: &str, (name, word, hers): (&str, &str, bool)) {
    let mut before = Vec::new();
    for when in ["whole", "packed"] {
        if when == "packed" {
            assert!(packed(rig, "a").await.runs >= 2);
        }
        let mut now = Vec::new();
        for (who, token, all) in [("the owner", rig.token.as_str(), true), ("Grace", grace, hers)] {
            let (places, words) = told(rig, token, name).await;
            assert_eq!(words.contains(word), all, "{who}, {when}: {words}");
            for (path, said) in &places {
                says_of_two(path, said, word, all, &format!("{who}, {when}, at {path}: {said}"));
            }
            now.push((who, places));
        }
        if when == "packed" {
            assert_eq!(now, before, "packed, a round says what it said whole");
        }
        before = now;
    }
}

/// Loads the blueprint that shapes the rounds, as `a`'s own.
async fn shapes(rig: &Rig) {
    rig.send("/api/blueprints", json!({ "source": SOURS, "file": "sours.js", "project": "a" })).await;
}

#[tokio::test]
async fn a_round_a_persons_words_set_off_is_told_to_who_may_hear_them_whole_and_packed() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    shapes(&rig).await;
    let persons = pipeline(&rig, "persons", "ledger.noted").await;
    for sour in [false, true] {
        let words = json!({ "project": "a", "words": "greengage", "sour": sour });
        round(&rig, &persons, "/api/emit/ledger.noted", words).await;
    }
    the_same_whole_and_packed(&rig, &grace.token, ("persons", "greengage", true)).await;
}

#[tokio::test]
async fn a_round_a_process_set_off_in_a_channel_somebody_does_not_open_is_kept_from_them_whole_and_packed() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    shapes(&rig).await;
    let made = rig.send("/api/channels", json!({ "name": "b-talk", "project": "b" })).await;
    let in_b = made["id"].as_str().unwrap_or_else(|| panic!("{made}")).to_string();
    rig.send("/api/blueprints", json!({ "source": SAYS, "file": "says.js" })).await;
    // Said by a process of the project Grace opens, whose table she reads: by its row alone it looks like hers.
    let processes = pipeline(&rig, "processes", "message.noted").await;
    for sour in [false, true] {
        let params = json!({ "channel": in_b, "words": "medlar", "sour": sour });
        let key = format!("says-{sour}");
        let says = json!({ "blueprint": "says", "project": "a", "key": key, "params": params });
        round(&rig, &processes, "/api/apply", says).await;
    }
    the_same_whole_and_packed(&rig, &grace.token, ("processes", "medlar", false)).await;
}

#[tokio::test]
async fn a_round_whose_part_does_not_read_is_told_as_one_kept_until_it_reads_again() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "A", "set_up": false })).await;
    shapes(&rig).await;
    let persons = pipeline(&rig, "persons", "ledger.noted").await;
    round(&rig, &persons, "/api/emit/ledger.noted", json!({ "project": "a", "words": "greengage" })).await;
    let (before, _) = told(&rig, &rig.token, "persons").await;
    packed(&rig, "a").await;

    let folder = Archive::of(&rig.node().app.journal).folder("a").unwrap();
    let parts: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|one| one.unwrap().path()).collect();
    let bytes: Vec<Vec<u8>> = parts.iter().map(|part| std::fs::read(part).unwrap()).collect();
    assert!(!parts.is_empty(), "the round's part is in {}", folder.display());
    for (part, bytes) in parts.iter().zip(&bytes) {
        std::fs::write(part, &bytes[..bytes.len() / 2]).unwrap();
    }
    let (cut, words) = told(&rig, &rig.token, "persons").await;
    assert!(!words.contains("greengage"), "{words}");
    for (path, said) in &cut {
        let one = &said["rounds"][0];
        assert_eq!((&one["kept_from"], &one["status"]), (&json!(true), &json!("ok")), "{path}: {said}");
        assert!(one["at"].is_i64(), "{path}: {said}");
        assert!(said["steps"]["source"]["from"].is_null(), "{path}: {said}");
    }
    for (part, bytes) in parts.iter().zip(&bytes) {
        std::fs::write(part, bytes).unwrap();
    }
    assert_eq!(told(&rig, &rig.token, "persons").await.0, before);
}

/// How many times the archive is read while `path` is answered, and the answer.
async fn reads_for(rig: &Rig, path: &str) -> (usize, Value) {
    let archive = Archive::of(&rig.node().app.journal);
    // Each read passes one of these, and stops at none.
    let passed: Vec<Cancel> = (0..100).map(|_| Cancel::new()).collect();
    for one in &passed {
        let go = Cancel::new();
        go.cancel();
        archive.holds_once("read.member", one.clone(), go);
    }
    let read = rig.read(path).await;
    // Those left are let go of, so that the next count is of its own.
    let reads = passed.iter().filter(|one| one.is_cancelled()).count();
    for _ in reads..passed.len() {
        archive.held_at("read.member").await;
    }
    (reads, read)
}

#[tokio::test]
async fn a_pipeline_with_more_rounds_than_are_shown_reads_the_archive_for_those_shown_alone() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "A", "set_up": false })).await;
    shapes(&rig).await;
    let persons = pipeline(&rig, "persons", "ledger.noted").await;
    // One that fails, five that no page shows, and the twenty latest, each in a part of its own.
    for nth in 0..26 {
        let words = json!({ "project": "a", "words": format!("word {nth}"), "sour": nth == 0 });
        round(&rig, &persons, "/api/emit/ledger.noted", words).await;
        packed(&rig, "a").await;
    }

    let (reads, window) = reads_for(&rig, "/api/fills/a/persons/rounds?limit=2").await;
    assert_eq!((window["rounds"].as_array().unwrap().len(), &window["more"]), (2, &json!(true)), "{window}");
    assert_eq!(window["rounds"][0]["wrote"][0]["values"]["words"], "word 25", "{window}");
    assert_eq!(reads, 2, "the two of the window, and not the one that says there are more");

    for path in ["/api/fills/a/persons", "/api/fills?project=a"] {
        let (reads, read) = reads_for(&rig, path).await;
        let shown = read["pipelines"].as_array().map_or(&read, |all| &all[0]);
        assert_eq!(shown["rounds"].as_array().unwrap().len(), 20, "{path}: {shown}");
        assert_eq!(shown["failed"]["shapes"]["count"], 1, "{path}: {shown}");
        assert_eq!(shown["steps"]["source"]["today"], 26, "{path}: every round is counted: {shown}");
        // The latest twenty and the one that failed, which is read once more for the step it failed at.
        assert_eq!(reads, 22, "{path}");
    }
}
