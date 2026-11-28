//! Behaviours the factory keeps, from the command line: one loaded from a
//! file, listed, shown with its versions, one made current, and one asked
//! once with a view from a file.

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{list, show, text};

fn read(file: &str, what: &str) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|err| format!("could not read the {what} `{file}`: {err}"))
}

/// One line of a kept behaviour or version: its name, its version, what it
/// is written as and what it may end with.
fn line(one: &Value) -> String {
    let ends: Vec<&str> = list(&one["meta"]["ends"]).iter().filter_map(Value::as_str).collect();
    let version = match one["current"].is_string() {
        true => text(one, "current"),
        false => text(one, "version"),
    };
    let ends = if ends.is_empty() { String::new() } else { format!("  ends {}", ends.join(", ")) };
    format!("{}  {version}  {}{ends}", text(one, "name"), text(one, "kind"))
}

pub async fn behaviour(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    match args.word(1) {
        None | Some("list") => {
            let found = client.get("/api/behaviours").await?;
            show(client, &found, || {
                let lines: Vec<String> = list(&found["behaviours"]).iter().map(line).collect();
                match lines.is_empty() {
                    true => {
                        format!("no behaviour is kept here. `{cli} help behaviour` says how one is loaded")
                    }
                    false => lines.join("\n"),
                }
            });
            Ok(())
        }
        Some("load") => {
            let file = args.need(2, "the file the behaviour is written in, such as `council.js`")?;
            let asked =
                json!({ "source": read(file, "behaviour")?, "file": file, "kind": args.value("kind") });
            let loaded = client.post("/api/behaviours", asked).await?;
            show(client, &loaded, || {
                let (name, version) = (text(&loaded, "name"), text(&loaded, "version"));
                match loaded["new"].as_bool() == Some(true) {
                    true => format!("loaded `{name}` at version {version}, which is current"),
                    false => {
                        format!("`{name}` is kept at version {version} with this text already; it is current")
                    }
                }
            });
            Ok(())
        }
        Some("show") | Some("versions") => {
            let name = args.need(2, "the behaviour's name")?;
            let found = client.get(&format!("/api/behaviours/{}", named(name))).await?;
            show(client, &found, || {
                let versions = list(&found["versions"]);
                let mut lines: Vec<String> = versions
                    .iter()
                    .map(|one| {
                        let mark = if one["current"] == json!(true) { "  (current)" } else { "" };
                        format!("{}  {}  {}{mark}", text(one, "version"), text(one, "kind"), text(one, "by"))
                    })
                    .collect();
                // What the current one does, said plainly under its versions.
                if let Some(current) = versions.iter().find(|one| one["current"] == json!(true)) {
                    lines.push(String::new());
                    lines.extend(said_of(&current["meta"]));
                }
                format!("{name}\n{}", lines.join("\n"))
            });
            Ok(())
        }
        Some("current") => {
            let name = args.need(2, "the behaviour's name")?;
            let version = args.need(3, "the version to make current")?;
            let path = format!("/api/behaviours/{}/current", encode(name));
            let made = client.call(Method::PUT, &path, Some(json!({ "version": version }))).await?;
            show(client, &made, || format!("`{name}` is at version {version} for what begins from now on"));
            Ok(())
        }
        Some("try") => {
            let name = args.need(2, "the behaviour's name")?;
            let view = match args.value("view") {
                Some(file) => serde_json::from_str(&read(file, "view")?)
                    .map_err(|err| format!("the view `{file}` is not JSON: {err}"))?,
                None => json!({}),
            };
            let path = format!("/api/behaviours/{}/try", encode(name));
            let asked = client.post(&path, json!({ "view": view, "version": args.value("version") })).await?;
            show(client, &asked, || match (asked["failed"].is_string(), asked["refused"].is_string()) {
                (true, _) => format!("its asking failed: {}", text(&asked, "failed")),
                (false, true) => format!("its answer is refused: {}", text(&asked, "refused")),
                (false, false) => serde_json::to_string_pretty(&asked["answer"]).unwrap_or_default(),
            });
            Ok(())
        }
        Some(other) => Err(format!(
            "`{other}` is not something `{cli} behaviour` does: list, load, show, current or try (`{cli} help behaviour`)"
        )),
    }
}

/// A behaviour's name as one part of a route's path: one that ships has a
/// `/` in it (`std/review`).
pub fn named(name: &str) -> String {
    encode(name).replace('/', "%2F")
}

/// What a behaviour says of itself, a plain line each, as it is shown
/// wherever one is shown by what it is: what it is given, what it is begun
/// for, what it may do and hold, and what it may end with. Its cases are not
/// said: they are what it was held to as it was loaded.
pub fn said_of(meta: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    let takes = list(&meta["takes"]);
    if !takes.is_empty() {
        lines.push("  takes".to_string());
    }
    for one in takes {
        let default = match &one["default"] {
            Value::Null => String::new(),
            Value::String(word) if word.is_empty() => ", empty unless said".to_string(),
            Value::String(word) => format!(", unless said `{word}`"),
            other => format!(", unless said {other}"),
        };
        let kind = text(one, "kind");
        lines.push(format!("    {} ({kind}{default}): {}", text(one, "name"), text(one, "sentence")));
    }
    let hears = list(&meta["hears"]);
    if !hears.is_empty() {
        lines.push("  hears".to_string());
    }
    for one in hears {
        let what = match one["at"].as_str() {
            Some(at) => format!("each day at {at}"),
            None => text(one, "on").to_string(),
        };
        let matches: Vec<String> = one["where"]
            .as_object()
            .map(|all| {
                all.iter()
                    .map(|(field, value)| match value.as_str() {
                        Some(word) => format!("{field} {word}"),
                        None => format!("{field} {value}"),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let matches =
            if matches.is_empty() { String::new() } else { format!(" where {}", matches.join(", ")) };
        let whose = match one["scope"].as_str() {
            Some("own") => " (its own)",
            Some("fleet") => " (the factory's)",
            Some("target") => " (what it is attached to)",
            _ => "",
        };
        lines.push(format!("    {what}{matches}{whose}"));
    }
    for (key, said) in [("does", "may do"), ("holds", "holds"), ("ends", "ends with")] {
        let words: Vec<&str> = list(&meta[key]).iter().filter_map(Value::as_str).collect();
        if !words.is_empty() {
            lines.push(format!("  {said} {}", words.join(", ")));
        }
    }
    if meta["one_at_a_time"] == json!(true) {
        lines.push("  its runs take turns, one after another".to_string());
    }
    if meta["keeps_nothing"] == json!(true) {
        lines.push("  keeps nothing as it goes: one stopped in the middle is begun again".to_string());
    }
    lines
}
