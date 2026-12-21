//! A request of the API saved in a project, and changed, as the client's API page saves one from Try (`POST
//! /api/projects/{id}/requests`, `PATCH …/requests/{request}`). Each is a door to its route: what a saved request
//! may say, and whether it is sent as somebody it may be, is the daemon's to check. `api run` and `api answers`
//! send one and read what it was answered.

use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{show, text};

/// What the flags say of a saved request, by the field each is kept as: several `--header` and `--check` are a
/// line each.
fn said(args: &Args) -> Map<String, Value> {
    let mut fields = Map::new();
    for (flag, field) in [
        ("title", "title"),
        ("method", "method"),
        ("path", "path"),
        ("query", "query"),
        ("body", "body"),
        ("sent-as", "as"),
        ("folder", "folder"),
        ("notes", "notes"),
        ("environment", "environment"),
    ] {
        if let Some(value) = args.value(flag) {
            fields.insert(field.into(), json!(value));
        }
    }
    for (flag, field) in [("header", "headers"), ("check", "checks")] {
        let lines = args.values(flag);
        if !lines.is_empty() {
            fields.insert(field.into(), json!(lines.join("\n")));
        }
    }
    fields
}

/// `api save <project> <METHOD> <path> [--title T] [--query Q] [--header H]... [--body B] [--check C]... [--sent-as
/// me|KEY] [--folder F] [--environment E] [--notes N]`.
pub async fn save(client: &Client, args: &Args) -> Result<(), String> {
    let mut fields = said(args);
    let project = args.need(2, "the project")?;
    let method = args.need(3, "the method, as `GET`")?;
    let path = args.need(4, "the path, as `/api/meta`")?;
    fields.insert("method".into(), json!(method));
    fields.insert("path".into(), json!(path));
    let at = format!("/api/projects/{}/requests", encode(project));
    let saved = client.post(&at, Value::Object(fields)).await?;
    show(client, &saved, || said_of("saved", &saved));
    Ok(())
}

/// `api change <project> <request> [--method M] [--path P] [--title T] ...`: what is said changed, the rest kept.
pub async fn change(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let fields = said(args);
    let project = args.need(2, "the project")?;
    let request = args.need(3, "the request, by its id or its title")?;
    if fields.is_empty() {
        return Err(format!(
            "say what changes: --title, --method, --path, --query, --header, --body, --check, --sent-as, --folder, \
             --environment or --notes (`{cli} help api`)"
        ));
    }
    let at = format!("/api/projects/{}/requests/{}", encode(project), encode(request));
    let changed = client.call(Method::PATCH, &at, Some(Value::Object(fields))).await?;
    show(client, &changed, || said_of("changed", &changed));
    Ok(())
}

fn said_of(done: &str, record: &Value) -> String {
    let data = &record["data"];
    format!(
        "{done} {}: {} {} ({})",
        text(record, "id"),
        text(data, "method"),
        text(data, "path"),
        text(data, "title")
    )
}
