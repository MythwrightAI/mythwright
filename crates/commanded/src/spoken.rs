//! What is said in channels, read and kept as the client reads and keeps it: what runs and posts in a channel
//! (`GET /api/channels/{id}/running`), how its discussions go (`GET /api/channels/{id}/discussing`), what the
//! factory's bot did lately (`GET /api/system/speaker/history`) and what it may ask at most (`PUT
//! /api/system/speaker/holds`), and a copy attached to a message kept as a project's file (`POST
//! /api/attachments/{id}/project`). Each is a door to its route, which decides who may.

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::channels::which;
use crate::client::{Client, ago, encode, now_ms, table};
use crate::shown::{list, show, text};

/// `channel running|discussing <channel>`.
pub async fn channel(client: &Client, args: &Args) -> Result<(), String> {
    let channel = which(client, args.need(2, "the channel")?).await?;
    match args.word(1).unwrap_or_default() {
        "running" => running(client, &channel).await,
        _ => discussing(client, &channel).await,
    }
}

/// What runs and posts in `channel`, each process by its id, blueprint, key and status.
async fn running(client: &Client, channel: &str) -> Result<(), String> {
    let read = client.get(&format!("/api/channels/{}/running", encode(channel))).await?;
    show(client, &read, || {
        let found = list(&read["instances"]);
        if found.is_empty() {
            return format!("nothing runs that posts in #{channel}");
        }
        let mut rows = vec![["process", "blueprint", "key", "status"].map(str::to_string).to_vec()];
        rows.extend(
            found.iter().map(|one| {
                ["id", "blueprint", "key", "status"].map(|key| text(one, key).to_string()).to_vec()
            }),
        );
        table(&rows)
    });
    Ok(())
}

/// How `channel`'s discussions go: who takes part and how, and each discussion open there.
async fn discussing(client: &Client, channel: &str) -> Result<(), String> {
    let read = client.get(&format!("/api/channels/{}/discussing", encode(channel))).await?;
    show(client, &read, || {
        let settings = &read["settings"];
        let mut lines = Vec::new();
        if settings.is_null() {
            lines.push(format!("#{channel} holds no discussions: nothing set up there takes turns"));
        } else {
            let taking: Vec<&str> = list(&read["taking"]).iter().filter_map(Value::as_str).collect();
            lines.push(format!("#{channel} discusses, taking part: {}", taking.join(", ")));
            let on: Vec<&str> = list(&settings["on"]).iter().filter_map(Value::as_str).collect();
            if !on.is_empty() {
                lines.push(format!("  begun on: {}", on.join(", ")));
            }
            if let Some(turns) = settings["turns"].as_u64() {
                lines.push(format!("  turns at most: {turns}"));
            }
        }
        let open = list(&read["discussions"]);
        match open.is_empty() {
            true => lines.push("no discussion is open there".to_string()),
            false => {
                let mut rows = vec![["discussion", "status", "stretch"].map(str::to_string).to_vec()];
                rows.extend(open.iter().map(|one| {
                    vec![
                        text(one, "root").to_string(),
                        text(one, "status").to_string(),
                        one["stretch"].to_string(),
                    ]
                }));
                lines.push(table(&rows));
            }
        }
        lines.join("\n")
    });
    Ok(())
}

/// `bots history [--limit N]`, `bots holds <scope>... | --usual` and `bots off|on <workspace> <command...>`.
pub async fn bots(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1).unwrap_or_default() {
        "history" => history(client, args).await,
        doing @ ("off" | "on") => switch(client, args, doing == "on").await,
        _ => holds(client, args).await,
    }
}

/// A command the factory's bot may be said in a channel, switched off in a workspace's channels or on again
/// (`PUT /api/system/speaker/commands`): what is off there after.
async fn switch(client: &Client, args: &Args, on: bool) -> Result<(), String> {
    let workspace = args.need(2, "the workspace, by its id or name")?;
    let form = args.words_from(3).join(" ");
    if form.is_empty() {
        return Err(format!(
            "say the command, as it begins (`{} bots off <workspace> trash restore`)",
            brand::CLI
        ));
    }
    let asked = json!({ "workspace": workspace, "command": form, "on": on });
    let now = client.call(Method::PUT, "/api/system/speaker/commands", Some(asked)).await?;
    show(client, &now, || {
        let off: Vec<&str> = list(&now["off"]).iter().filter_map(Value::as_str).collect();
        let name = text(&now, "name");
        match off.is_empty() {
            true => format!("{name} takes every command it may be said in the channels of {workspace}"),
            false => format!("{name} takes none of these in the channels of {workspace}: {}", off.join(", ")),
        }
    });
    Ok(())
}

/// What the factory's bot did lately, newest first: what it wrote in a record's history and what it said in a
/// channel, each with the blueprint it did it through.
async fn history(client: &Client, args: &Args) -> Result<(), String> {
    // Fifty where nothing is said, as the route hands out where it is asked for no number.
    let limit = args.value("limit").unwrap_or("50");
    let read = client.get(&format!("/api/system/speaker/history?limit={}", encode(limit))).await?;
    show(client, &read, || {
        let done = list(&read["done"]);
        let name = text(&read, "name");
        if done.is_empty() {
            return format!("{name} has done nothing lately that you may read");
        }
        let now = now_ms();
        let mut rows = vec![["when", "where", "what", "through"].map(str::to_string).to_vec()];
        rows.extend(done.iter().map(|line| {
            let when = ago(now, line["ts"].as_i64().unwrap_or(now));
            let place = match text(line, "kind") {
                "said" => format!("#{}", text(line, "channel")),
                _ => text(line, "record").to_string(),
            };
            let said: String = text(line, "said").chars().take(80).collect();
            vec![when, place, said, line["via"].as_str().unwrap_or("-").to_string()]
        }));
        format!("what {name} did lately, newest first:\n{}", table(&rows))
    });
    Ok(())
}

/// What the factory's bot may ask at most: the scopes named, or with `--usual` everything its commands reach.
async fn holds(client: &Client, args: &Args) -> Result<(), String> {
    let scopes = args.words_from(2);
    let holds = match (args.has("usual"), scopes.is_empty()) {
        (true, true) => Value::Null,
        (false, false) => json!(scopes),
        _ => {
            return Err(format!(
                "say the scopes the bot may ask at most (`{cli} bots holds channels:write records:write`), or \
                 `{cli} bots holds --usual` for everything its commands reach",
                cli = brand::CLI
            ));
        }
    };
    let now = client.call(Method::PUT, "/api/system/speaker/holds", Some(json!({ "holds": holds }))).await?;
    show(client, &now, || match now["holds"].as_array() {
        Some(scopes) => {
            let scopes: Vec<&str> = scopes.iter().filter_map(Value::as_str).collect();
            format!("{} may ask at most: {}", text(&now, "name"), scopes.join(", "))
        }
        None => format!("{} may ask everything its commands reach again", text(&now, "name")),
    });
    Ok(())
}

/// `attachment keep <id> <project> <path>`: a copy attached to a message written among the project's files, which
/// the message names from then on.
pub async fn keep(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "what is attached, by its id")?;
    let project = args.need(3, "the project to keep it in")?;
    let path = args.need(4, "where in the project, as a path from its top")?;
    let asked = json!({ "project": project, "path": path });
    let kept = client.post(&format!("/api/attachments/{}/project", encode(id)), asked).await?;
    show(client, &kept, || {
        let file = &kept["file"];
        format!(
            "kept {} as {}/{}; the message names that file from now on",
            text(&kept, "name"),
            text(file, "project"),
            text(file, "path")
        )
    });
    Ok(())
}
