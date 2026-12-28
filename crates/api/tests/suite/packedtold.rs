//! A run says the same to the same reader whole or packed, in a list or
//! alone (card 1869).
//!
//! Who reads a run whole goes by the event that set it off, and by whose
//! that event was. Packing takes the data out of the event a run's row
//! keeps, and a list has only the row: it went by the process that said the
//! event, or by nothing. So a run set off by what a process of `a` said in
//! `b` was handed to somebody who opens `a` alone, once it was packed; and
//! one set off by a person's words was kept from people who read them.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::following::grace;
use crate::kept::say;

/// A table of `b`, named by a word that nothing else says.
const TABLE: &str = r#"
blueprint: quinces
permissions: [projects, records]
steps:
  quinces:
    do: collection.ensure
    with:
      name: quinces
      fields: { title: { type: text, required: true } }
"#;

/// Says a line in the channel it is given and writes a row of `b`, as a process of whatever project it is applied for.
const TELLS: &str = r#"
var meta = { name: "tells", takes: [{ name: "channel", kind: "text" }], does: ["channel.post", "record.add"], ends: ["told"] };
function next(view) {
  var row = { project: "b", collection: "quinces", fields: { title: "one" } };
  var steps = [
    { key: "line", do: "channel.post", must: true, with: { channel: view.about.channel, body: "the medlar ledger" } },
    { key: "row", do: "record.add", must: true, with: row },
  ];
  var over = (view.done || []).filter(function (one) { return one.status !== "in hand"; });
  return over.length === steps.length ? { end: "told" } : { do: steps };
}
"#;

/// Stands and hears `topic` where its `field` is `value`, in every project, and gives out all that it heard.
fn hearing(name: &str, (topic, field, value): (&str, &str, &str)) -> String {
    format!(
        r#"
var meta = {{
  name: "{name}", ends: ["on"],
  hears: [{{ name: "said", on: "{topic}", scope: "fleet", where: {{ {field}: "{value}" }} }}],
}};
function next(view) {{
  if (view.by !== "said") return {{ end: "on" }};
  var noted = (view.done || [])[0];
  if (!noted || noted.status === "in hand") {{
    return {{ do: [{{ key: "noted", do: "log", must: true, with: {{ message: "heard" }} }}] }};
  }}
  return {{ end: "on", said: {{ words: JSON.stringify(view.heard.data) }} }};
}}
"#
    )
}

/// A run that what was said set off: of which instance, and the word of what it heard that it gives out.
struct Heard {
    what: &'static str,
    word: &'static str,
    instance: String,
    began: String,
    run: String,
    whole_to_grace: bool,
}

/// Applies for `a`, as the owner, a blueprint that hears `on`.
async fn hears(
    rig: &Rig,
    (what, name, word): (&'static str, &str, &'static str),
    on: (&str, &str, &str),
    whole_to_grace: bool,
) -> Heard {
    rig.send("/api/blueprints", json!({ "source": hearing(name, on) })).await;
    let applied = rig.send("/api/apply", json!({ "blueprint": name, "project": "a", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{what}: {applied}");
    let text = |key: &str| applied[key].as_str().unwrap_or_else(|| panic!("{what}: {applied}")).to_string();
    Heard { what, word, instance: text("instance"), began: text("run"), run: String::new(), whole_to_grace }
}

/// The run `id` in what `token` reads at `path`, and everything that says of runs.
async fn read(rig: &Rig, token: &str, path: &str, id: &str) -> (Value, String) {
    let (status, read) = rig.call(Method::GET, path, Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{path}: {read}");
    match read["runs"].as_array() {
        Some(runs) => {
            let run = runs.iter().find(|one| one["id"] == id).unwrap_or_else(|| panic!("{path}: {read}"));
            (run.clone(), read["runs"].to_string())
        }
        None => (read.clone(), read.to_string()),
    }
}

#[tokio::test]
async fn a_run_says_the_same_to_the_same_reader_whole_and_packed_in_every_list_and_alone() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let channel = async |name: &str, project: &str| {
        let made = rig.send("/api/channels", json!({ "name": name, "project": project })).await;
        made["id"].as_str().unwrap_or_else(|| panic!("{made}")).to_string()
    };
    let (in_a, in_b) = (channel("a-talk", "a").await, channel("b-talk", "b").await);
    let made = rig.send("/api/apply", json!({ "source": TABLE, "project": "b", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");

    let line = ("a line a process of `a` said in `b`", "hears-line", "medlar");
    let row = ("a row of `b` that a process of `a` wrote", "hears-row", "quinces");
    let person = ("what a person said in a channel she reads", "hears-person", "greengage");
    let mut every = [
        hears(&rig, line, ("channel.message", "channel", &in_b), false).await,
        hears(&rig, row, ("record.created", "collection", "quinces"), false).await,
        hears(&rig, person, ("channel.message", "channel", &in_a), true).await,
    ];
    rig.send("/api/blueprints", json!({ "source": TELLS })).await;
    let tells = json!({ "blueprint": "tells", "project": "a", "params": { "channel": in_b }, "wait": true });
    let told = rig.send("/api/apply", tells).await;
    assert_eq!(told["finished"]["status"], "ok", "{told}");
    say(&rig, &rig.token, &in_a, json!({ "body": "a greengage" })).await;
    for one in &mut every {
        let ended = rig
            .event("run.finished", |event| {
                event.source.instance.as_deref() == Some(one.instance.as_str())
                    && event.source.run.as_deref() != Some(one.began.as_str())
            })
            .await;
        one.run = ended.source.run.clone().unwrap();
    }

    for when in ["as it ended", "packed"] {
        if when == "packed" {
            assert!(crate::packedread::packed(&rig, "a").await.runs >= every.len());
        }
        for Heard { what, word, instance, run, whole_to_grace, .. } in &every {
            for path in [
                format!("/api/runs/{run}"),
                format!("/api/runs?instance={instance}"),
                "/api/runs?project=a&limit=100".to_string(),
                format!("/api/processes/{instance}"),
            ] {
                let of = format!("{what}, {when}, at {path}");
                let (whole, _) = read(&rig, &rig.token, &path, run).await;
                let words = whole["outputs"]["words"].as_str().unwrap_or_else(|| panic!("{of}: {whole}"));
                assert!(words.contains(word) && whole.get("kept_from").is_none(), "{of}: {whole}");

                let (hers, all) = read(&rig, &grace.token, &path, run).await;
                assert_eq!(hers["status"], "ok", "{of}: {hers}");
                if *whole_to_grace {
                    assert_eq!(hers.get("kept_from"), None, "{of}: {hers}");
                    assert_eq!(hers["outputs"], whole["outputs"], "{of}");
                } else {
                    assert_eq!((&hers["kept_from"], &hers["outputs"]), (&json!(true), &Value::Null), "{of}");
                    assert!(!all.contains(word), "{of}: she is told `{word}`: {all}");
                }
                // A list says no more of a packed run's event than that there was one, to whoever asks.
                if when == "packed" && !path.ends_with(run.as_str()) {
                    assert_eq!(whole["event"]["data"], json!({ "archived": true }), "{of}: {whole}");
                }
            }
        }
    }
}
