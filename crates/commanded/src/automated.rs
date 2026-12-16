//! `automation`: a table's automations, as the Automations part of a table's Tools panel has them
//! (`/api/projects/{id}/automations`, `/api/automations`): listed with what each came to, made and changed checked
//! as the client's are, switched, and one tried on a row with nothing done. `if` and `then` are said as JSON, as
//! the row keeps them (`help automations`); what each may do is the daemon's to say.

use serde_json::{Map, Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

pub async fn automation(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    match args.word(1) {
        Some("list") | None => listed(client, args).await,
        Some("add") => {
            let said = said(args, true)?;
            let (project, table) = (args.need(2, "the project")?, args.need(3, "the table")?);
            let mut body = said;
            body.insert("table".into(), json!(table));
            let made = client
                .post(&format!("/api/projects/{}/automations", encode(project)), Value::Object(body))
                .await?;
            show(client, &made, || {
                format!(
                    "made {}: it is on (`{cli} automation list {project} {table}` says what it comes to)",
                    text(&made, "id")
                )
            });
            Ok(())
        }
        Some("try") => {
            let said = said(args, true)?;
            let (project, table) = (args.need(2, "the project")?, args.need(3, "the table")?);
            let mut body = said;
            body.insert("table".into(), json!(table));
            if let Some(record) = args.word(4) {
                body.insert("record".into(), json!(record));
            }
            let path = format!("/api/projects/{}/automations/try", encode(project));
            let tried = client.post(&path, Value::Object(body)).await?;
            show(client, &tried, || tried_said(&tried, table));
            Ok(())
        }
        Some("set") => {
            let said = said(args, false)?;
            let id = args.need(2, "the automation, by its id as `automation list` says it")?;
            if said.is_empty() {
                return Err(format!(
                    "say what changes: --title, --when, --if, --then or --limit (`{cli} help automations`)"
                ));
            }
            changed(client, id, said).await
        }
        Some(doing @ ("on" | "off")) => {
            let id = args.need(2, "the automation, by its id as `automation list` says it")?;
            changed(client, id, Map::from_iter([("on".to_string(), json!(doing == "on"))])).await
        }
        Some(other) => Err(format!(
            "`automation {other}` is not a command: list, add, try, set, on or off (`{cli} help automations`)"
        )),
    }
}

/// What the flags say of one, as its row keeps it: `if` and `then` as JSON text, `limit` a number. Of one made or
/// tried, `then` is asked for.
fn said(args: &Args, whole: bool) -> Result<Map<String, Value>, String> {
    let cli = brand::CLI;
    let mut said = Map::new();
    if let Some(title) = args.value("title") {
        said.insert("title".into(), json!(title));
    }
    if let Some(when) = args.value("when") {
        said.insert("when".into(), json!(when));
    }
    if let Some(conditions) = args.value("if") {
        said.insert("if".into(), json!(conditions));
    }
    match args.value("then") {
        Some(steps) => {
            said.insert("then".into(), json!(steps));
        }
        None if whole => {
            return Err(format!(
                "missing what it does: `--then` as JSON, as in `--then '[{{\"do\": \"tell\", \"to\": [\"user:<id>\"], \
                 \"says\": \"{{Title}} is in\"}}]'` (`{cli} help automations`)"
            ));
        }
        None => {}
    }
    if let Some(limit) = args.value("limit") {
        let limit: Value = match limit {
            "usual" => Value::Null,
            count => json!(count.parse::<u64>().map_err(|_| {
                format!(
                    "`--limit` is how many times an hour it acts at most, a number, or `usual`: not `{count}`"
                )
            })?),
        };
        said.insert("limit".into(), limit);
    }
    Ok(said)
}

async fn changed(client: &Client, id: &str, fields: Map<String, Value>) -> Result<(), String> {
    let done = client
        .call(
            reqwest::Method::PATCH,
            &format!("/api/automations/{}", encode(id)),
            Some(Value::Object(fields)),
        )
        .await?;
    show(client, &done, || {
        let on = done["data"]["on"] == json!(true);
        format!("changed {id}: it is {}", if on { "on" } else { "off" })
    });
    Ok(())
}

/// `automation list [<project> [<table>]]`: a project's, a table's, or every project's you may read.
async fn listed(client: &Client, args: &Args) -> Result<(), String> {
    let found = match (args.word(2), args.word(3)) {
        (Some(project), table) => {
            let of = table.map(|table| format!("?table={}", encode(table))).unwrap_or_default();
            client.get(&format!("/api/projects/{}/automations{of}", encode(project))).await?
        }
        (None, _) => client.get("/api/automations").await?,
    };
    show(client, &found, || {
        let lines: Vec<String> = list(&found["automations"]).iter().map(one_said).collect();
        let mut said = match lines.is_empty() {
            true => "no automations".to_string(),
            false => lines.join("\n"),
        };
        if found["running"] == json!(false) && !lines.is_empty() {
            said.push_str("\nnothing does them now: the project's `std/automations` is not running");
        }
        said
    });
    Ok(())
}

/// One automation in a line, with what is wrong with it and when it last acted under it.
fn one_said(one: &Value) -> String {
    let on = if one["on"] == json!(true) { "on" } else { "off" };
    let of = match one["project_called"].as_str() {
        Some(project) => format!("{project} / {}", text(one, "table")),
        None => text(one, "table").to_string(),
    };
    let when = one["when"].as_str().unwrap_or("matches");
    let mut lines = vec![format!("{}  {on}  {of}  when {when}: {}", text(one, "id"), text(one, "title"))];
    if let Some(wrong) = one["wrong"].as_str() {
        lines.push(format!("  does nothing: {wrong}"));
    }
    if let Some(last) = one["last"].as_object() {
        let title = last.get("title").and_then(Value::as_str).unwrap_or_default();
        let came = last.get("came").and_then(Value::as_str).filter(|came| !came.is_empty());
        lines.push(match came {
            Some(came) => format!("  last acted on {title}, and could not: {came}"),
            None => format!("  last acted on {title}"),
        });
    }
    lines.join("\n")
}

/// What trying one on a row came to: whether it matches, and what each step would say.
fn tried_said(tried: &Value, table: &str) -> String {
    let Some(row) = tried["row"].as_object() else {
        return format!("{table} has no rows to try it on");
    };
    let id = row.get("id").and_then(Value::as_str).unwrap_or_default();
    let title = row.get("title").and_then(Value::as_str).unwrap_or_default();
    let matches = if tried["matches"] == json!(true) { "matches" } else { "does not match" };
    let mut lines = vec![format!("{id} ({title}) {matches}; nothing was done")];
    for step in list(&tried["says"]) {
        let doing = step["do"]["do"].as_str().unwrap_or_default();
        lines.push(format!("  {doing}: {}", text(step, "says")));
    }
    lines.join("\n")
}
