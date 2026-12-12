//! What a board's cards are laid out by: its columns (`board columns`),
//! its kinds of card (`board kinds`), which may be part of which (`board
//! hierarchy`), and a card's parts (`board parts`).

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{list, show, text};

/// `board columns <project> [<column>...] [--colour <column>=<colour>]...`:
/// a board's columns and the colour each is drawn in, or them set in the
/// order given, as the client's layout of a board's columns asks, and
/// drawn in the colours given (`--colour done=green`; `done=declared` to
/// draw it as its board declares again).
pub async fn columns(client: &Client, args: &Args) -> Result<(), String> {
    let colours = args.values("colour");
    let project = args.need(2, "the project")?;
    let mut columns = Vec::new();
    while let Some(column) = args.word(3 + columns.len()) {
        columns.push(column);
    }
    let mut body = serde_json::Map::new();
    if !columns.is_empty() {
        body.insert("columns".into(), json!(columns));
    }
    if !colours.is_empty() {
        body.insert("colours".into(), Value::Object(typed::hues::columns_said(&colours)?));
    }
    let found = match body.is_empty() {
        true => client.get(&format!("/api/board/{}", encode(project))).await?,
        false => client.post(&format!("/api/board/{}/columns", encode(project)), Value::Object(body)).await?,
    };
    show(client, &found, || {
        let named: Vec<&str> = list(&found["columns"]).iter().filter_map(Value::as_str).collect();
        let drawn: Vec<String> = named
            .iter()
            .filter_map(|column| Some(format!("{column} {}", found["colours"][*column].as_str()?)))
            .collect();
        let drawn = if drawn.is_empty() { String::new() } else { format!("\ncolours: {}", drawn.join(", ")) };
        format!("{}{drawn}", named.join(" "))
    });
    Ok(())
}

/// `board kinds <project>`: its kinds, and what is offered of those that
/// ship; `board kinds add <project> <name> [--description D] [--colour C] [--icon I]`, a
/// kind (one that ships, as it ships); `take <project> <name>...`, what is
/// offered; `decline <project> <name>...`, not to be offered it again.
pub async fn kinds(client: &Client, args: &Args) -> Result<(), String> {
    let how = args.word(2).filter(|how| matches!(*how, "add" | "take" | "decline"));
    let project = args.need(if how.is_some() { 3 } else { 2 }, "the project")?;
    let path = format!("/api/board/{}/kinds", encode(project));
    let found = match how {
        None => client.get(&path).await?,
        Some("add") => {
            let name = args.words_from(4).join(" ");
            if name.trim().is_empty() {
                return Err("missing the kind's name, as in `board kinds add shop Epic`".into());
            }
            let body = json!({
                "add": name,
                "description": args.value("description"),
                "colour": args.value("colour"),
                "icon": args.value("icon"),
            });
            client.post(&path, body).await?
        }
        Some(how) => {
            let names = args.words_from(4);
            if names.is_empty() {
                return Err(format!(
                    "missing which kinds to {how}, by name, as in `board kinds {how} shop Bug`"
                ));
            }
            client.post(&path, json!({ how: names })).await?
        }
    };
    show(client, &found, || said(&found));
    Ok(())
}

/// The kinds as lines, and what is offered under them.
fn said(found: &Value) -> String {
    let mut lines: Vec<String> = list(&found["kinds"])
        .iter()
        .map(|kind| {
            let colour =
                kind["data"]["colour"].as_str().map(|colour| format!("  {colour}")).unwrap_or_default();
            let described = kind["data"]["description"]
                .as_str()
                .filter(|said| !said.is_empty())
                .map(|said| format!("  {said}"))
                .unwrap_or_default();
            let title = kind["data"]["title"].as_str().unwrap_or_default();
            format!("{}  {title}{colour}{described}", text(kind, "id"))
        })
        .collect();
    if lines.is_empty() {
        lines.push("the board has no kinds".into());
    }
    let titles = |key: &str| -> Vec<String> {
        list(&found["offered"][key])
            .iter()
            .filter_map(|row| row["title"].as_str())
            .map(str::to_string)
            .collect()
    };
    let (new, back) = (titles("new"), titles("back"));
    if !new.is_empty() {
        lines.push(format!(
            "offered, new in this version: {} (`board kinds take <project> <name>`)",
            new.join(", ")
        ));
    }
    if !back.is_empty() {
        lines.push(format!(
            "offered again, given before and taken away: {} (`board kinds take <project> <name>`)",
            back.join(", ")
        ));
    }
    lines.join("\n")
}

/// `board hierarchy <project> [<kind>=<kind>,<kind>...]... [--preset tasks|none]`:
/// each kind with the kinds a card of it may be part of, or them set: by
/// kind (`Task=Feature,Bug`, `Task=` for no rule), or as a hierarchy offered.
pub async fn hierarchy(client: &Client, args: &Args) -> Result<(), String> {
    let preset = args.value("preset");
    let project = args.need(2, "the project")?;
    let path = format!("/api/board/{}/hierarchy", encode(project));
    let mut parents = serde_json::Map::new();
    for said in args.words_from(3) {
        let Some((kind, under)) = said.split_once('=') else {
            return Err(format!(
                "`{said}` says no kinds: say a kind and the kinds it may be part of, as in `Task=Feature,Bug`, or                  `Task=` for none"
            ));
        };
        let under: Vec<&str> = under.split(',').map(str::trim).filter(|one| !one.is_empty()).collect();
        parents.insert(kind.trim().to_string(), json!(under));
    }
    let found = match (preset, parents.is_empty()) {
        (Some(_), false) => {
            return Err("say either `--preset` or the kinds each may be part of, not both".into());
        }
        (Some(preset), true) => client.post(&path, json!({ "preset": preset })).await?,
        (None, false) => client.post(&path, json!({ "parents": parents })).await?,
        (None, true) => client.get(&path).await?,
    };
    show(client, &found, || {
        let mut lines: Vec<String> = list(&found["kinds"])
            .iter()
            .map(|kind| {
                let titles: Vec<&str> = list(&kind["titles"]).iter().filter_map(Value::as_str).collect();
                match titles.as_slice() {
                    [] => format!("{}: part of anything", text(kind, "title")),
                    _ => format!(
                        "{}: part of only {}",
                        text(kind, "title"),
                        kernel::nested::either(&titles.iter().map(|one| one.to_string()).collect::<Vec<_>>())
                    ),
                }
            })
            .collect();
        if lines.is_empty() {
            lines.push("the board has no kinds".into());
        }
        for preset in list(&found["presets"]) {
            let chosen = if preset["chosen"] == true { " (chosen)" } else { "" };
            lines.push(format!(
                "offered: --preset {}, {}{chosen}",
                text(preset, "name"),
                text(preset, "title")
            ));
        }
        lines.join("\n")
    });
    Ok(())
}

/// `board parts <card>`: what it is part of, and its parts with how many
/// are done.
pub async fn parts(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the card")?;
    let found = client.get(&format!("/api/board/items/{}/parts", encode(id))).await?;
    show(client, &found, || {
        let mut lines = Vec::new();
        match (&found["parent"], found["names"].as_str()) {
            (Value::Object(_), _) => lines.push(format!(
                "part of {}: {}",
                text(&found["parent"], "id"),
                text(&found["parent"], "title")
            )),
            (_, Some(names)) => lines.push(format!("part of {names}, which is no card of its board")),
            _ => lines.push("part of nothing".into()),
        }
        // A circle made before one was refused, said so somebody takes it apart (card 1355).
        if let Some(said) = found["said"].as_str() {
            lines.push(said.to_string());
        }
        let parts = list(&found["parts"]);
        if parts.is_empty() {
            lines.push("no card is part of it".into());
        } else {
            lines.push(format!("{} of {} done", found["done"], parts.len()));
            for part in parts {
                lines.push(format!(
                    "  {}  {}  {}",
                    text(part, "id"),
                    text(part, "status"),
                    text(part, "title")
                ));
            }
        }
        lines.join("\n")
    });
    Ok(())
}
