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
            let found = client.get(&format!("/api/behaviours/{}", encode(name))).await?;
            show(client, &found, || {
                let lines: Vec<String> = list(&found["versions"])
                    .iter()
                    .map(|one| {
                        let mark = if one["current"] == json!(true) { "  (current)" } else { "" };
                        format!("{}  {}  {}{mark}", text(one, "version"), text(one, "kind"), text(one, "by"))
                    })
                    .collect();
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
