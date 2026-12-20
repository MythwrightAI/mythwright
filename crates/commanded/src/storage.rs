//! `storage`: what each project takes on disk, in plain words, and when it was counted; counted again; and the
//! factory's settings of its counts. Each form's request is made where every door makes it (`catalogue::storage`,
//! decision 0051), and the route decides who may read and change what (`help storage`). This prints what comes
//! back. Nothing here frees anything.

use catalogue::storage as forms;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::sync::watch;

use crate::args::Args;
use crate::client::Client;
use crate::shown::{list, show, text};

/// `storage [<project>] | storage count [<project>] | storage counting [--built N,N] [--fresh M] [--floor S]`.
pub async fn storage(client: &Client, args: &Args) -> Result<(), String> {
    if args.word(1) == Some("counting") {
        return settings(client, args).await;
    }
    let force = args.word(1) == Some("count");
    let project = args.word(if force { 2 } else { 1 });
    let (progress, mut current) = watch::channel(None);
    let request = figures(client, project, force, &progress);
    tokio::pin!(request);
    if client.json {
        return request.await;
    }
    if let Ok(result) = tokio::time::timeout(Duration::from_secs(1), &mut request).await {
        return result;
    }
    eprintln!("Counting what each project takes. The first time can take a few minutes.");
    loop {
        tokio::select! {
            result = &mut request => return result,
            Ok(()) = current.changed() => {
                if let Some(id) = current.borrow_and_update().as_ref() {
                    eprintln!("Counting {id}.");
                }
            }
        }
    }
}

async fn figures(
    client: &Client,
    project: Option<&str>,
    force: bool,
    progress: &watch::Sender<Option<String>>,
) -> Result<(), String> {
    let mut previous = None;
    if !force || !client.json {
        let said = client.request(&forms::shown(project)).await?;
        let fresh = said["settings"]["fresh_minutes"].as_i64().unwrap_or(60) * 60_000;
        if let Some(ended) = said["counted"]["ended"].as_i64() {
            let ready = !force && now() - ended <= fresh;
            if ready || !client.json {
                show(client, &said, || said_whole(&said));
            }
            if ready {
                return Ok(());
            }
            previous = Some(ended);
        }
    }
    let counted = if client.json {
        client.request(&forms::count(project)).await
    } else {
        follow(client, project, progress).await
    };
    let said = match counted {
        Ok(said) => said,
        Err(why) if force => return Err(why),
        Err(why) => {
            let mut said = client.request(&forms::shown(project)).await?;
            said["asked"] = json!(why);
            said
        }
    };
    // Inside the floor the answer can be the very figures already printed.
    if !client.json
        && previous.is_some()
        && previous == said["counted"]["ended"].as_i64()
        && said.get("asked").is_none()
    {
        return Ok(());
    }
    show(client, &said, || said_whole(&said));
    Ok(())
}

async fn follow(
    client: &Client,
    project: Option<&str>,
    progress: &watch::Sender<Option<String>>,
) -> Result<Value, String> {
    let mut response = client.post_stream(&forms::following(project)).await?;
    let failed = |err: reqwest::Error| format!("Reading the count failed: {err}");
    // A previous daemon, or a count within the floor, answers with ordinary JSON.
    if response.headers().get("content-type").is_none_or(|kind| kind != "application/x-ndjson") {
        return response.json().await.map_err(failed);
    }
    let mut line = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(failed)? {
        for part in chunk.split_inclusive(|byte| *byte == b'\n') {
            line.extend_from_slice(part);
            if part.ends_with(b"\n") {
                let said: Value = serde_json::from_slice(&line)
                    .map_err(|err| format!("Reading the count failed: {err}"))?;
                line.clear();
                if let Some(why) = said["error"]["message"].as_str() {
                    return Err(why.to_owned());
                }
                let Some(current) = said.get("counting") else { return Ok(said) };
                progress.send_replace(current.as_str().map(String::from));
            }
        }
    }
    Err("The connection ended before the count arrived. Ask again.".to_owned())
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
    let said = client.request(&forms::counting(built, fresh, floor)).await?;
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
            out.push(format!("  {:<52} {:>9}", text(part, "says"), bytes(&part["bytes"])));
            for line in list(&part["lines"]).iter().filter(|line| line["bytes"].as_u64().unwrap_or(0) > 0) {
                out.push(format!("    {:<50} {:>9}", text(line, "says"), bytes(&line["bytes"])));
            }
        }
        if let Some(kept) = project["kept"].as_object() {
            out.push(format!("  {:<52} {:>9}", "Kept from some readers", bytes(&kept["bytes"])));
        }
        if let Some(records) = project["records"].as_str() {
            out.push(format!("({records})"));
        }
    }
    if let Some(factory) = said["factory"].as_object() {
        out.push(String::new());
        out.push(format!("The factory's own: {}", bytes(&factory["bytes"])));
        for line in list(&factory["lines"]).iter().filter(|line| line["bytes"].as_u64().unwrap_or(0) > 0) {
            out.push(format!("    {:<50} {:>9}", text(line, "says"), bytes(&line["bytes"])));
        }
    }
    out.join("\n")
}
