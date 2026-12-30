//! `telemetry`: a project's telemetry, as its Telemetry page has it. Its switch, its tables, its key and its service
//! keys (`/api/projects/{id}/telemetry`, `…/keys`); what its signals are held to, redacted of and captured (`/api/otlp/
//! {project}`); and its captured exports, a window of one signal downloaded or every signal's read again
//! (`…/telemetry/captured`, `…/captured/again`). Each is a door to its route: what may be set, and by whom, is the
//! daemon's to say (`help otlp`).

use std::io::Write;

use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

pub async fn telemetry(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    match args.word(1) {
        Some(doing @ ("on" | "off")) => {
            let project = args.need(2, "the project")?;
            let at = format!("/api/projects/{}/telemetry", encode(project));
            let said = client.call(Method::PUT, &at, Some(json!({ "on": doing == "on" }))).await?;
            show(client, &said, || switched(&said));
            Ok(())
        }
        Some("service") => service(client, args).await,
        Some("setting") => {
            let project = args.need(2, "the project")?;
            let said = client.get(&format!("/api/otlp/{}", encode(project))).await?;
            show(client, &said, || setting(&said));
            Ok(())
        }
        Some("set") => set(client, args).await,
        Some("captured") => captured(client, args).await,
        Some("replay") => {
            let project = args.need(2, "the project")?;
            let window = window(args, false)?;
            let at = format!("/api/projects/{}/telemetry/captured/again", encode(project));
            let begun = client.post(&at, Value::Object(window)).await?;
            show(client, &begun, || {
                format!(
                    "{project}'s captures are being read again; `{cli} events --topics otlp.captured.read` says when \
                     it is done and how much it read"
                )
            });
            Ok(())
        }
        None => Err(format!("say the project: `{cli} telemetry <project>` (`{cli} help otlp`)")),
        Some(project) => {
            let said = client.get(&format!("/api/projects/{}/telemetry", encode(project))).await?;
            show(client, &said, || told(&said));
            Ok(())
        }
    }
}

/// A project's telemetry as it stands: switched on or not, each table and its pipeline, its key, and its services'.
fn told(said: &Value) -> String {
    let project = text(said, "project");
    let on = if said["on"] == json!(true) { "on" } else { "off" };
    let mut lines = vec![format!("{project}'s telemetry is {on}, received at {}", text(said, "endpoint"))];
    for table in list(&said["tables"]) {
        let state = match (table["set"] == json!(true), table["on"] == json!(true)) {
            (false, _) => "not set",
            (true, true) => "on",
            (true, false) => "paused",
        };
        lines.push(format!(
            "  {}: table {} by pipeline {}, {state}",
            text(table, "signal"),
            text(table, "table"),
            text(table, "pipeline")
        ));
    }
    let key = &said["key"];
    lines.push(match key["out"] == json!(true) {
        true => format!("key {}: out, {}", text(key, "name"), used(&key["used"])),
        false => format!("key {}: none out", text(key, "name")),
    });
    for one in list(&said["services"]) {
        lines.push(format!(
            "service {}: key {}, made by {}, {}",
            text(one, "service"),
            text(one, "name"),
            text(one, "by"),
            used(&one["used"])
        ));
    }
    lines.join("\n")
}

fn used(when: &Value) -> String {
    match when.as_i64() {
        Some(at) => format!("last sent something kept {}", kernel::clock::rfc3339(at)),
        None => "has sent nothing kept".to_string(),
    }
}

/// What switching it said, with the key's token where it was made, shown once.
fn switched(said: &Value) -> String {
    let mut lines = vec![told(said)];
    if let Some(token) = said["token"].as_str() {
        lines.push(format!("its key: {token}"));
        lines.push(format!("(shown {})", text(said, "shown")));
    }
    lines.join("\n")
}

/// `telemetry service <project> <service> [--withdraw]`: a key that sends the project's telemetry as that service
/// alone, made and shown once, or withdrawn.
async fn service(client: &Client, args: &Args) -> Result<(), String> {
    let withdraw = args.has("withdraw");
    let project = args.need(2, "the project")?;
    let service = args.need(3, "the service, as its `service.name` says it")?;
    let at = format!("/api/projects/{}/telemetry/keys", encode(project));
    if withdraw {
        let said = client.call(Method::DELETE, &format!("{at}/{}", encode(service)), None).await?;
        show(client, &said, || {
            format!("{service}'s key is withdrawn; {project}'s other keys are as they were")
        });
        return Ok(());
    }
    let made = client.post(&at, json!({ "service": service })).await?;
    show(client, &made, || {
        format!(
            "made {} for {service}: {}\n(shown once: nothing keeps it, so give it to the service now, or roll the key \
             later)",
            text(&made, "name"),
            text(&made, "token")
        )
    });
    Ok(())
}

/// What a project's signals are held to, what each was last redacted of, and what its captures hold.
fn setting(said: &Value) -> String {
    let setting = &said["setting"];
    let number = |value: &Value| value.as_u64().map_or("-".to_string(), |number| number.to_string());
    let level = setting["level"].as_str().unwrap_or("each logs table's own");
    let capture = &setting["capture"];
    let mut lines = vec![
        format!(
            "{} bytes written a minute, {} received, {} events",
            number(&setting["written_per_minute"]),
            number(&setting["received_per_minute"]),
            number(&setting["events_per_minute"])
        ),
        format!("level: {level}; the least kept as it comes: {}", text(said, "floor")),
        format!("tables per signal: {}", number(&setting["tables_per_signal"])),
        match capture["on"] == json!(true) {
            true => format!(
                "captured: on, {} days, {} bytes a day; {} bytes kept, {} today",
                number(&capture["days"]),
                number(&capture["bytes_per_day"]),
                number(&said["captured"]["bytes"]),
                number(&said["captured"]["today"])
            ),
            false => "captured: off".to_string(),
        },
        format!("redaction: {}", setting["redaction"]),
    ];
    for (signal, last) in
        said["redacted"].as_object().into_iter().flatten().filter(|(_, last)| !last.is_null())
    {
        lines.push(format!("{signal} last redacted: {last}"));
    }
    lines.join("\n")
}

/// `telemetry set <project> [--written N] [--received N] [--events N] [--level L|usual] [--tables N] [--capture
/// on|off] [--capture-days N] [--capture-bytes N] [--redaction <json>]`: what is said, as the setting keeps it.
async fn set(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let project = args.need(2, "the project")?;
    let mut asked = Map::new();
    let numbered = |value: &str| value.parse::<u64>().map_or_else(|_| json!(value), |number| json!(number));
    for (flag, key) in [
        ("written", "written_per_minute"),
        ("received", "received_per_minute"),
        ("events", "events_per_minute"),
        ("tables", "tables_per_signal"),
    ] {
        if let Some(value) = args.value(flag) {
            asked.insert(key.into(), numbered(value));
        }
    }
    if let Some(level) = args.value("level") {
        asked.insert("level".into(), if level == "usual" { Value::Null } else { json!(level) });
    }
    let mut capture = Map::new();
    if let Some(on) = args.value("capture") {
        capture.insert(
            "on".into(),
            match on {
                "on" => json!(true),
                "off" => json!(false),
                other => return Err(format!("`--capture` is on or off, not `{other}`")),
            },
        );
    }
    for (flag, key) in [("capture-days", "days"), ("capture-bytes", "bytes_per_day")] {
        if let Some(value) = args.value(flag) {
            capture.insert(key.into(), numbered(value));
        }
    }
    if !capture.is_empty() {
        asked.insert("capture".into(), Value::Object(capture));
    }
    if let Some(redaction) = args.value("redaction") {
        let redaction: Value = serde_json::from_str(redaction)
            .map_err(|err| format!("`--redaction` is JSON, as `{cli} help otlp` writes it: {err}"))?;
        asked.insert("redaction".into(), redaction);
    }
    if asked.is_empty() {
        return Err(format!(
            "say what changes: --written, --received, --events, --level, --tables, --capture, --capture-days, \
             --capture-bytes or --redaction (`{cli} help otlp`)"
        ));
    }
    let said = client
        .call(Method::PUT, &format!("/api/otlp/{}", encode(project)), Some(Value::Object(asked)))
        .await?;
    show(client, &said, || {
        format!("{project}'s telemetry setting is changed (`{cli} telemetry setting {project}`)")
    });
    Ok(())
}

/// A window of captures as asked: `from` and `to` in milliseconds, each if said; with `signal`, the one asked.
fn window(args: &Args, signal: bool) -> Result<Map<String, Value>, String> {
    let mut said = Map::new();
    if signal {
        let signal = args.value("signal");
        said.insert(
            "signal".into(),
            json!(signal.ok_or("say which signal: `--signal spans`, `metrics` or `logs`")?),
        );
    }
    for flag in ["from", "to"] {
        if let Some(value) = args.value(flag) {
            let at = value
                .parse::<i64>()
                .map_err(|_| format!("`--{flag}` is a time in milliseconds, not `{value}`"))?;
            said.insert(flag.into(), json!(at));
        }
    }
    Ok(said)
}

/// `telemetry captured <project> --signal S [--from MS] [--to MS] [--out FILE]`: a window of one signal's captures,
/// a request a line of OpenTelemetry's JSON, written out as it is read.
async fn captured(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, "the project")?;
    let out = args.value("out");
    let window = window(args, true)?;
    let query: Vec<String> = window
        .iter()
        .map(|(key, value)| {
            format!("{key}={}", encode(value.as_str().map_or(value.to_string(), str::to_string).as_str()))
        })
        .collect();
    let at = format!("/api/projects/{}/telemetry/captured?{}", encode(project), query.join("&"));
    // An agent held to its commands may write in its work alone.
    let or = "leave `--out` out to have them printed";
    let place = out.map(|path| crate::written::file(path, or)).transpose()?;
    let mut response = client.stream(&at).await?;
    let mut writing = match (place, out) {
        (Some(place), Some(path)) => {
            Some(place.begins(false).map_err(|err| format!("`{path}` cannot be written: {err}"))?)
        }
        _ => None,
    };
    let failed = |err: std::io::Error| format!("writing what was downloaded failed: {err}");
    let mut bytes = 0usize;
    while let Some(chunk) = response.chunk().await.map_err(|err| format!("the download broke: {err}"))? {
        bytes += chunk.len();
        match &mut writing {
            Some(writing) => writing.write_all(&chunk),
            None => std::io::stdout().write_all(&chunk),
        }
        .map_err(failed)?;
    }
    match writing {
        Some(writing) => writing.done(),
        None => std::io::stdout().flush(),
    }
    .map_err(failed)?;
    if let Some(path) = out {
        eprintln!("{bytes} bytes written to {path}");
    }
    Ok(())
}
