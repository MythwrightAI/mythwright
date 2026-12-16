//! A process and a pipeline in detail, as their pages show them: every definition a process was applied with
//! (`GET /api/processes/{id}/versions`) and its steps laid out with what each came to in its latest runs (`…/steps`);
//! a pipeline's rounds a window at a time (`GET /api/fills/{project}/{name}/rounds`), and what each pipeline that runs
//! came to lately (`GET /api/pipelines/ran`). Each is a door to its route.

use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, ago, encode, now_ms, table};
use crate::shown::{list, show, text};

/// `process versions <id>`: each definition it was applied with, oldest first, by whom and how it went.
pub async fn versions(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the process's id")?;
    let read = client.get(&format!("/api/processes/{}/versions", encode(id))).await?;
    show(client, &read, || {
        let mut rows = vec![["version", "applied", "by", "came to", "revision"].map(String::from).to_vec()];
        rows.extend(list(&read["versions"]).iter().map(|one| {
            let by =
                [text(one, "by_name"), text(one, "by")].into_iter().find(|by| !by.is_empty()).unwrap_or("-");
            vec![
                one["version"].to_string(),
                kernel::clock::rfc3339(one["applied"].as_i64().unwrap_or(0)),
                by.to_string(),
                text(one, "outcome").to_string(),
                text(one, "revision").chars().take(12).collect(),
            ]
        }));
        table(&rows)
    });
    Ok(())
}

/// `process steps <id>`: its steps by flow, with in how many of its latest runs each ended, failed and never ran.
pub async fn steps(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the process's id")?;
    let read = client.get(&format!("/api/processes/{}/steps", encode(id))).await?;
    show(client, &read, || {
        let mut lines = vec![format!("over its latest {} runs", read["runs"].as_u64().unwrap_or(0))];
        for flow in list(&read["flows"]) {
            let how = match (flow["laid_out"].as_bool(), flow["housekeeping"].as_bool()) {
                (_, Some(true)) => "housekeeping",
                (Some(true), _) => "laid out",
                _ => "learned from its runs",
            };
            lines.push(format!(
                "{} ({how}, {} runs)",
                text(flow, "flow"),
                flow["runs"].as_u64().unwrap_or(0)
            ));
            for step in list(&flow["steps"]) {
                let says = step["says"].as_str().map(|says| format!(": {says}")).unwrap_or_default();
                lines.push(format!(
                    "  {}{says}  ended {}, failed {}, not run {}",
                    text(step, "key"),
                    step["ended"].as_u64().unwrap_or(0),
                    step["failed"].as_u64().unwrap_or(0),
                    step["not_run"].as_u64().unwrap_or(0)
                ));
            }
            if let Some(more) = flow["more"].as_u64().filter(|more| *more > 0) {
                lines.push(format!("  and {more} more steps"));
            }
        }
        if let Some(more) = read["archived_more"].as_u64().filter(|more| *more > 0) {
            lines.push(format!("{more} more runs are archived and not counted"));
        }
        lines.join("\n")
    });
    Ok(())
}

/// `pipeline rounds <project> <name> [--limit N] [--after <run>]`: its rounds, the latest first, each with what it
/// wrote.
pub async fn rounds(client: &Client, args: &Args) -> Result<(), String> {
    let (project, name) = (args.need(2, "the project")?, args.need(3, "the pipeline, by its name")?);
    let mut asked = Vec::new();
    for flag in ["limit", "after"] {
        if let Some(value) = args.value(flag) {
            asked.push(format!("{flag}={}", encode(value)));
        }
    }
    let query = if asked.is_empty() { String::new() } else { format!("?{}", asked.join("&")) };
    let read = client.get(&format!("/api/fills/{}/{}/rounds{query}", encode(project), encode(name))).await?;
    show(client, &read, || {
        let rounds = list(&read["rounds"]);
        if rounds.is_empty() {
            return format!("{name} has had no round yet");
        }
        let count = |one: &Value, key: &str| one[key].as_u64().unwrap_or(0);
        let mut lines: Vec<String> = rounds
            .iter()
            .map(|one| {
                let mut said = format!(
                    "{}  {}  {}: {} added, {} changed, {} removed",
                    text(one, "run"),
                    kernel::clock::rfc3339(one["at"].as_i64().unwrap_or(0)),
                    text(one, "status"),
                    count(one, "added"),
                    count(one, "changed"),
                    count(one, "removed")
                );
                if let Some(error) = one["error"].as_str().filter(|error| !error.is_empty()) {
                    said.push_str(&format!("\n    {error}"));
                }
                said
            })
            .collect();
        if read["more"].as_bool() == Some(true)
            && let Some(last) = rounds.last()
        {
            lines.push(format!("(more: --after {})", text(last, "run")));
        }
        lines.join("\n")
    });
    Ok(())
}

/// `pipeline ran <project> <blueprint>... [--since MS]`: what each came to since then (a day ago where none is said):
/// when it last began, how often, how many failed, and its latest runs.
pub async fn ran(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, "the project")?;
    let since = match args.value("since") {
        Some(since) => {
            since.parse::<i64>().map_err(|_| format!("`--since` is a time in milliseconds, not `{since}`"))?
        }
        None => now_ms() - 86_400_000,
    };
    let names = args.words_from(3);
    if names.is_empty() {
        return Err(format!(
            "say which pipelines, by the blueprints they run (`{} pipeline list {project}` lists them)",
            brand::CLI
        ));
    }
    let asked: String = names.iter().map(|name| format!("&name={}", encode(name))).collect();
    let read =
        client.get(&format!("/api/pipelines/ran?project={}&since={since}{asked}", encode(project))).await?;
    show(client, &read, || {
        let mut lines = Vec::new();
        for (name, one) in read["pipelines"].as_object().into_iter().flatten() {
            let last = match one["last"].as_i64() {
                Some(at) => format!("last began {}", ago(now_ms(), at)),
                None => "never began".to_string(),
            };
            lines.push(format!(
                "{name}: {last}; {} times since, {} failed",
                one["today"].as_u64().unwrap_or(0),
                one["failed"].as_u64().unwrap_or(0)
            ));
            for run in list(&one["latest"]) {
                lines.push(format!(
                    "  {}  {}  {}",
                    text(run, "run"),
                    kernel::clock::rfc3339(run["started"].as_i64().unwrap_or(0)),
                    run["status"].as_str().unwrap_or_default()
                ));
            }
        }
        lines.join("\n")
    });
    Ok(())
}
