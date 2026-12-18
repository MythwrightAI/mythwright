//! `storage`: what each project takes on disk, in the owner's words, and when it was counted (`/api/storage`);
//! counted again (`/api/storage/count`); and the factory's settings of its counts (`/api/storage/settings`). Each
//! is a door to its route, which decides who may read and change what (`help storage`). Nothing here frees anything.

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

/// `storage [<project>] | storage count [<project>] | storage counting [--built N,N] [--fresh M] [--floor S]`.
pub async fn storage(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        Some("count") => {
            let project = args.word(2);
            let said = client.post("/api/storage/count", json!({ "project": project })).await?;
            show(client, &said, || said_whole(&said));
            Ok(())
        }
        Some("counting") => settings(client, args).await,
        project => {
            let at = match project {
                Some(project) => format!("/api/storage?project={}", encode(project)),
                None => "/api/storage".to_string(),
            };
            let mut said = client.get(&at).await?;
            // Counted first where nothing was, or what was is older than the factory says a count is fresh for.
            let fresh = said["settings"]["fresh_minutes"].as_i64().unwrap_or(60) * 60_000;
            let ended = said["counted"]["ended"].as_i64();
            if ended.is_none_or(|ended| now() - ended > fresh) {
                // A try that could not read everything keeps the last count, which is said with what was missed.
                match client.post("/api/storage/count", json!({ "project": project })).await {
                    Ok(counted) => said = counted,
                    // Said, never swallowed: what the try came to, then what there is to show.
                    Err(why) => {
                        said = client.get(&at).await?;
                        said["asked"] = json!(why);
                    }
                }
            }
            show(client, &said, || said_whole(&said));
            Ok(())
        }
    }
}

async fn settings(client: &Client, args: &Args) -> Result<(), String> {
    let built = args
        .value("built")
        .map(|names| names.split(',').map(str::trim).map(String::from).collect::<Vec<_>>());
    let number = |name: &str| -> Result<Option<u64>, String> {
        args.value(name)
            .map(|said| {
                said.parse::<u64>()
                    .map_err(|_| format!("`--{name}` takes a whole number, and `{said}` is not one"))
            })
            .transpose()
    };
    let (fresh, floor) = (number("fresh")?, number("floor")?);
    let said = match (&built, fresh, floor) {
        (None, None, None) => client.get("/api/storage/settings").await?,
        _ => {
            let body = json!({ "built": built, "fresh_minutes": fresh, "floor_seconds": floor });
            client.call(Method::PUT, "/api/storage/settings", Some(body)).await?
        }
    };
    show(client, &said, || settings_said(&said));
    Ok(())
}

fn settings_said(said: &Value) -> String {
    let names: Vec<&str> = list(&said["built"]).iter().filter_map(Value::as_str).collect();
    format!(
        "build output, by its folders' names: {}\na count is fresh for {} minutes\nanother is not begun within {} seconds of the last",
        if names.is_empty() { "none named".to_string() } else { names.join(", ") },
        said["fresh_minutes"],
        said["floor_seconds"],
    )
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| i64::try_from(since.as_millis()).unwrap_or(i64::MAX))
}

fn bytes(value: &Value) -> String {
    kernel::storage::bytes(value.as_u64().unwrap_or(0))
}

/// Everything the answer says, as a person reads it.
fn said_whole(said: &Value) -> String {
    let mut out: Vec<String> = Vec::new();
    if let Some(asked) = said["asked"].as_str() {
        out.push(format!("Counting now came to no count: {asked}"));
    }
    if let Some(counted) = said["counted"].as_object() {
        let ended = counted["ended"].as_i64().unwrap_or(0);
        let took = counted["took_ms"].as_u64().unwrap_or(0) as f64 / 1000.0;
        out.push(format!("Counted {}, in {took:.2} s.", kernel::storage::ago(now(), ended)));
    }
    if let Some(words) = said["said"].as_str() {
        let mut words = words.to_string();
        if let Some(first) = words.get(..1) {
            words.replace_range(..1, &first.to_uppercase());
        }
        out.push(format!("{words}."));
    }
    if let Some(tried) = said["tried"].as_object() {
        for folder in tried.get("unread").map(list).unwrap_or_default() {
            out.push(format!("  could not read {}", folder.as_str().unwrap_or_default()));
        }
    }
    for disk in list(&said["disks"]) {
        let ours = match disk["factory"].as_u64() {
            Some(ours) => format!("; the factory takes {} of it", kernel::storage::bytes(ours)),
            None => String::new(),
        };
        out.push(format!(
            "The disk at {}: {}, {} left{ours}.",
            text(disk, "mount"),
            bytes(&disk["total"]),
            bytes(&disk["free"])
        ));
    }
    for project in list(&said["projects"]) {
        out.push(String::new());
        if project["counted"] != true {
            out.push(format!("{}: {}", text(project, "id"), text(project, "said")));
            continue;
        }
        if let Some(held) = project["held"].as_str() {
            out.push(format!("{}: {} ({held})", text(project, "id"), bytes(&project["bytes"])));
            continue;
        }
        let changed = match project["changed"].as_bool() {
            Some(true) => "  (work has run in it since)",
            Some(false) => "",
            None => "  (it may have changed since: the factory was started again after the count)",
        };
        out.push(format!("{}: {}{changed}", text(project, "id"), bytes(&project["bytes"])));
        for part in list(&project["parts"]) {
            out.push(format!("  {:<20} {:>9}", text(part, "says"), bytes(&part["bytes"])));
            for line in list(&part["lines"]).iter().filter(|line| line["bytes"].as_u64().unwrap_or(0) > 0) {
                out.push(format!("    {:<46} {:>9}", text(line, "says"), bytes(&line["bytes"])));
            }
        }
        if let Some(kept) = project["kept"].as_object() {
            out.push(format!("  {:<20} {:>9}", "Kept from some readers", bytes(&kept["bytes"])));
        }
    }
    if let Some(factory) = said["factory"].as_object() {
        out.push(String::new());
        out.push(format!("The factory's own: {}", bytes(&factory["bytes"])));
        for line in list(&factory["lines"]).iter().filter(|line| line["bytes"].as_u64().unwrap_or(0) > 0) {
            out.push(format!("    {:<46} {:>9}", text(line, "says"), bytes(&line["bytes"])));
        }
    }
    out.join("\n")
}
