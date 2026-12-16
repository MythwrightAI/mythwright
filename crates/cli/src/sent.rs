//! `api <METHOD> <path> [--body JSON|-]`: one request of the daemon's HTTP
//! API, sent as this terminal is signed in, and what it answered printed
//! as it came: what the client's API page copies a request it tried as.
//!
//! And a project's saved requests (`requests`): `api requests <project>`
//! lists them by folder, `api run <project> <request>` sends one through
//! the daemon (filled from its environment there, a secret never printed)
//! and prints what came back, which the daemon keeps, and `api answers
//! <project> <request>` lists what each sending of it was answered.

use reqwest::Method;
use serde_json::Value;

use crate::args::Args;
use crate::client::Client;

const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE"];

pub async fn api(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        Some("requests") => return listed(client, args).await,
        Some("run") => return run(client, args).await,
        Some("answers") => return answers(client, args).await,
        Some("save") => return commanded::requestkept::save(client, args).await,
        Some("change") => return commanded::requestkept::change(client, args).await,
        _ => {}
    }
    let usage = format!(
        "`{cli} api <METHOD> <path> [--body JSON|-]`, as `GET /api/meta`, or `{cli} api run <project> <request>`",
        cli = brand::CLI
    );
    let said = body_given(args)?;
    let method = args.need(1, &format!("the method: {usage}"))?.to_ascii_uppercase();
    if !METHODS.contains(&method.as_str()) {
        return Err(format!("`{method}` is no method the API answers: one of {}", METHODS.join(", ")));
    }
    let path = args.need(2, &format!("the path: {usage}"))?;
    if !path.starts_with('/') {
        return Err(format!("`{path}` is no path: write it from the daemon's address, as `/api/meta`"));
    }
    let body = match said {
        None => None,
        Some(text) => Some(serde_json::from_str::<Value>(&text).map_err(|err| {
            format!("what was given after `--body` is not JSON ({err}); write it as `--body '{{\"title\": \"A card\"}}'`")
        })?),
    };
    args.heed().check()?;
    let method = Method::from_bytes(method.as_bytes()).map_err(|err| err.to_string())?;
    let answer = client.call(method, path, body).await?;
    match &answer {
        Value::String(text) => print!("{text}{}", if text.ends_with('\n') { "" } else { "\n" }),
        other => println!("{}", serde_json::to_string_pretty(other).unwrap_or_default()),
    }
    Ok(())
}

/// What `--body` says: its value, or standard input where it is `-`.
fn body_given(args: &Args) -> Result<Option<String>, String> {
    match args.value("body") {
        Some("-") => {
            let mut text = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut text)
                .map_err(|err| format!("standard input could not be read for `--body -`: {err}"))?;
            Ok(Some(text))
        }
        other => Ok(other.map(str::to_string)),
    }
}

/// The project's saved requests, by folder: each its id, method, path and title.
async fn listed(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, &format!("the project: `{} api requests <project>`", brand::CLI))?;
    args.heed().check()?;
    let read = client.call(Method::GET, &format!("/api/projects/{}/requests", encode(project)), None).await?;
    let mut all: Vec<&Value> =
        read["requests"].as_array().map(|all| all.iter().collect()).unwrap_or_default();
    if all.is_empty() {
        println!("{project} has no saved requests: save one from Try on the API page");
        return Ok(());
    }
    all.sort_by_key(|one| one["data"]["folder"].as_str().unwrap_or_default().to_string());
    let mut folder = None;
    for one in all {
        let data = &one["data"];
        let here = data["folder"].as_str().unwrap_or_default();
        if folder != Some(here) {
            println!("{}", if here.is_empty() { "(in no folder)" } else { here });
            folder = Some(here);
        }
        let said = |key: &str| data[key].as_str().unwrap_or_default().to_string();
        println!(
            "  {}  {} {}  {}",
            one["id"].as_str().unwrap_or_default(),
            said("method"),
            said("path"),
            said("title")
        );
    }
    Ok(())
}

/// Sends a saved request through the daemon, which keeps what came back,
/// and prints how it went, what came back and what came of its checks;
/// it fails where the answer is a refusal or an error, or a check failed,
/// having printed it.
async fn run(client: &Client, args: &Args) -> Result<(), String> {
    let usage = format!("`{} api run <project> <request> [--environment E] [--as me|KEY]`", brand::CLI);
    let project = args.need(2, &format!("the project: {usage}"))?;
    let request = args.need(3, &format!("the request, by its id or its title: {usage}"))?;
    let mut body = serde_json::Map::new();
    for (name, key) in [("environment", "environment"), ("as", "as")] {
        if let Some(said) = args.value(name) {
            body.insert(key.to_string(), Value::from(said));
        }
    }
    args.heed().check()?;
    let path = format!("/api/projects/{}/requests/{}/run", encode(project), encode(request));
    let sent = client.call(Method::POST, &path, Some(Value::Object(body))).await?;
    let answer = &sent["answer"];
    let status = answer["status"].as_u64().unwrap_or_default();
    println!(
        "{}  {} ms  {} bytes  as {}  ({})",
        sent["response"]["data"]["title"].as_str().unwrap_or_default(),
        answer["ms"],
        answer["size"],
        answer["as"].as_str().unwrap_or_default(),
        answer["sent"].as_str().unwrap_or_default()
    );
    let text = answer["text"].as_str().unwrap_or_default();
    match serde_json::from_str::<Value>(text) {
        Ok(json) => println!("{}", serde_json::to_string_pretty(&json).unwrap_or_default()),
        Err(_) => println!("{text}"),
    }
    // What came of its checks, a line each, after what came back.
    let checks: Vec<&str> =
        answer["checks"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    for line in &checks {
        println!("{line}");
    }
    let kept = sent["response"]["id"].as_str().unwrap_or_default();
    if answer["passed"] == Value::Bool(false) {
        let failed = checks.iter().filter(|line| line.starts_with("failed")).count();
        return Err(format!("{failed} of its {} checks failed, kept as {kept}", checks.len()));
    }
    match status < 400 {
        true => Ok(()),
        false => Err(format!("it was answered {status}, kept as {kept}")),
    }
}

/// What each sending of a saved request was answered, the newest first.
async fn answers(client: &Client, args: &Args) -> Result<(), String> {
    let usage = format!("`{} api answers <project> <request>`", brand::CLI);
    let project = args.need(2, &format!("the project: {usage}"))?;
    let request = args.need(3, &format!("the request, by its id or its title: {usage}"))?;
    args.heed().check()?;
    let path = format!("/api/projects/{}/requests/{}", encode(project), encode(request));
    let read = client.call(Method::GET, &path, None).await?;
    let answers = read["answers"].as_array().cloned().unwrap_or_default();
    if answers.is_empty() {
        println!("it was never sent: `{} api run {project} {request}` sends it", brand::CLI);
    }
    for one in answers {
        let data = &one["data"];
        println!(
            "{}  {}  {} ms  {} bytes  as {}  {}",
            one["id"].as_str().unwrap_or_default(),
            data["title"].as_str().unwrap_or_default(),
            data["ms"],
            data["size"],
            data["as"].as_str().unwrap_or_default(),
            data["sent"].as_str().unwrap_or_default()
        );
    }
    Ok(())
}

/// One part of a path as it is sent: a title may hold a `/`, which is encoded too.
fn encode(text: &str) -> String {
    crate::client::encode(text).replace('/', "%2F")
}
