//! The setups a factory keeps, and a project given what it may start with after it was made, as the dialog that adds
//! a project and the Details of a page of the project have them: the setups kept and the usual rows (`GET
//! /api/setups`), one saved (`PUT /api/setups/{name}`), what each row's blueprint may be handed (`GET /api/starts`),
//! and rows of the usual setup given to a project that is there (`POST /api/projects/{id}/starts`). Each is a door
//! to its route: who may save one, and what a row may be, is the daemon's to say.

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

/// `setup list | starts [--setup NAME] | save <name> <file|->`.
pub async fn setup(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    match args.word(1) {
        None | Some("list") => {
            let kept = client.get("/api/setups").await?;
            show(client, &kept, || {
                let names = |rows: &Value| {
                    let on: Vec<&str> = list(rows)
                        .iter()
                        .filter(|row| row["on"] == json!(true))
                        .map(|row| text(row, "name"))
                        .collect();
                    on.join(", ")
                };
                let mut lines = vec![format!("usual: {}", names(&kept["usual"]))];
                for one in list(&kept["setups"]) {
                    let by = one["by"]
                        .as_str()
                        .filter(|by| !by.is_empty())
                        .map(|by| format!(" (by {by})"))
                        .unwrap_or_default();
                    lines.push(format!("{}{by}: {}", text(one, "name"), names(&one["rows"])));
                }
                lines.join("\n")
            });
            Ok(())
        }
        Some("starts") => {
            let of = args.value("setup").map(|setup| format!("?setup={}", encode(setup))).unwrap_or_default();
            let read = client.get(&format!("/api/starts{of}")).await?;
            show(client, &read, || {
                let mut lines = Vec::new();
                for one in list(&read["starts"]) {
                    lines.push(format!("{} ({})", text(one, "name"), text(one, "blueprint")));
                    for (param, said) in one["params"].as_object().into_iter().flatten() {
                        let what = said["description"]
                            .as_str()
                            .or_else(|| said["help"].as_str())
                            .unwrap_or_default();
                        lines.push(format!("  {param}  {what}").trim_end().to_string());
                    }
                }
                lines.join("\n")
            });
            Ok(())
        }
        Some("save") => {
            let name = args.need(2, "what the setup is called, or `default` for what a new project gets")?;
            let file = args.need(3, "the file of its rows as JSON, or `-` for standard input")?;
            let written = match file {
                "-" => {
                    let mut text = String::new();
                    std::io::Read::read_to_string(&mut std::io::stdin(), &mut text)
                        .map_err(|err| format!("standard input could not be read: {err}"))?;
                    text
                }
                file => std::fs::read_to_string(file).map_err(|err| format!("cannot read {file}: {err}"))?,
            };
            let said: Value = serde_json::from_str(&written).map_err(|err| {
                format!("the rows are JSON, as `{cli} setup list --json` says them under `usual`: {err}")
            })?;
            // Rows alone, or a setup as it is listed, with its rows.
            let rows = match said.get("rows") {
                Some(rows) => rows.clone(),
                None => said,
            };
            let at = format!("/api/setups/{}", encode(name));
            let saved = client.call(Method::PUT, &at, Some(json!({ "rows": rows }))).await?;
            show(client, &saved, || {
                format!(
                    "saved {} with {} rows; `{cli} project create <name> --setup {}` sets a project up with it",
                    text(&saved, "name"),
                    list(&saved["rows"]).len(),
                    text(&saved, "name")
                )
            });
            Ok(())
        }
        Some(other) => {
            Err(format!("`setup {other}` is not a command: list, starts or save (`{cli} help setup`)"))
        }
    }
}

/// `project add <project> <row>...`: rows of the usual setup given to a project that is there, as its Details give
/// one; what it has already is said to be there, and what was left out says why.
pub async fn project_add(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let project = args.need(2, "the project")?;
    let names = args.words_from(3);
    if names.is_empty() {
        return Err(format!("say what it is given, by its name as `{cli} setup list` says the usual rows"));
    }
    let at = format!("/api/projects/{}/starts", encode(project));
    let given = client.post(&at, json!({ "names": names })).await?;
    show(client, &given, || {
        let named = |items: &Value| -> Vec<String> {
            list(items)
                .iter()
                .map(|item| item.as_str().map_or_else(|| text(item, "name").to_string(), str::to_string))
                .collect()
        };
        let mut lines = Vec::new();
        let gave: Vec<&String> = given
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(key, _)| !["there", "left"].contains(&key.as_str()))
            .map(|(key, _)| key)
            .collect();
        if !gave.is_empty() {
            lines.push(format!(
                "{project} is given {}",
                gave.iter().map(|one| one.as_str()).collect::<Vec<_>>().join(", ")
            ));
        }
        let there = named(&given["there"]);
        if !there.is_empty() {
            lines.push(format!("{project} has already: {}", there.join(", ")));
        }
        lines.extend(named(&given["left"]).into_iter().map(|left| format!("left out: {left}")));
        if lines.is_empty() { format!("{project} is given nothing more") } else { lines.join("\n") }
    });
    Ok(())
}
