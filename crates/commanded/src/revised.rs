//! A page's past and its links, and its words written whole: what it said before (`GET /api/pages/{id}/revisions`),
//! the pages that link to it (`…/linked`), its body and title saved as the client saves them as they are typed
//! (`PATCH /api/pages/{id}`, with what it began from as `base`, so that what another wrote meanwhile is joined and
//! never lost), and a workspace's graph of its pages, documents, cards and records (`GET /api/workspaces/{id}/graph`).
//! Each is a door to its route; who may read and write is the daemon's to say.

use reqwest::Method;
use serde_json::{Map, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

/// `page revisions <page>`: what it said before, oldest first, each by whom and when, with how it began.
pub async fn revisions(client: &Client, args: &Args) -> Result<(), String> {
    let page = args.need(2, "the page, by its title or its id")?;
    let read = client.get(&format!("/api/pages/{}/revisions", encode(page))).await?;
    show(client, &read, || {
        let revisions = list(&read["revisions"]);
        if revisions.is_empty() {
            return format!("{page} has no earlier versions kept");
        }
        let mut lines = Vec::new();
        for one in revisions {
            let who = one["who"].as_str().or_else(|| one["by"].as_str()).unwrap_or("somebody");
            let when = kernel::clock::rfc3339(one["at"].as_i64().unwrap_or(0));
            let branch = one["branch"]["name"]
                .as_str()
                .map(|name| format!(", chosen from {name}"))
                .unwrap_or_default();
            lines.push(format!("{}  {when}  {who}{branch}: {}", one["nth"], text(one, "title")));
            let said = [text(one, "summary"), text(one, "body")];
            if let Some(first) =
                said.iter().find_map(|text| text.lines().find(|line| !line.trim().is_empty()))
            {
                lines.push(format!("    {}", begins(first)));
            }
        }
        lines.join("\n")
    });
    Ok(())
}

fn begins(line: &str) -> String {
    const MOST: usize = 80;
    let cut: String = line.trim().chars().take(MOST).collect();
    if cut.chars().count() < line.trim().chars().count() { format!("{}…", cut.trim_end()) } else { cut }
}

/// `page linked <page>`: the pages that link to it.
pub async fn linked(client: &Client, args: &Args) -> Result<(), String> {
    let page = args.need(2, "the page, by its title or its id")?;
    let read = client.get(&format!("/api/pages/{}/linked", encode(page))).await?;
    show(client, &read, || {
        let lines: Vec<String> = list(&read["linked"])
            .iter()
            .map(|one| {
                let place =
                    one["wiki"]["title"].as_str().map(|wiki| format!(" (in {wiki})")).unwrap_or_default();
                format!("{}  {}{place}", text(one, "id"), text(one, "title"))
            })
            .collect();
        if lines.is_empty() { format!("no page links to {page}") } else { lines.join("\n") }
    });
    Ok(())
}

/// `page write <page> [--body TEXT | --file PATH] [--title T]`: its words written whole, from what it says now.
pub async fn write(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let page = args.need(2, "the page, by its title or its id")?;
    let (said, file, title) = (args.value("body"), args.value("file"), args.value("title"));
    let body = match (said, file) {
        (Some(_), Some(_)) => return Err("say its words once: `--body TEXT` or `--file PATH`".into()),
        (Some(body), None) => Some(body.to_string()),
        (None, Some(path)) => {
            Some(std::fs::read_to_string(path).map_err(|err| format!("`{path}` cannot be read: {err}"))?)
        }
        (None, None) => None,
    };
    if body.is_none() && title.is_none() {
        return Err(format!(
            "say what it is to say: `--body TEXT`, `--file PATH` or `--title T` (`{cli} help page`)"
        ));
    }
    let read = client.get(&format!("/api/pages/{}", encode(page))).await?;
    let id = text(&read["page"], "id").to_string();
    let mut fields = Map::new();
    let mut base = Map::new();
    if let Some(body) = body {
        // What it began from, as the client says it, so that what somebody wrote since is joined to it.
        base.insert("body".into(), json!(text(&read["page"]["data"], "body")));
        fields.insert("body".into(), json!(body));
    }
    if let Some(title) = title {
        fields.insert("title".into(), json!(title));
    }
    let body = json!({ "fields": fields, "base": base });
    let saved = client.call(Method::PATCH, &format!("/api/pages/{}", encode(&id)), Some(body)).await?;
    show(client, &saved, || {
        let mut said = format!("saved {}", topics::printed::line(&saved["page"]));
        if let Some(joined) = saved["conflicts"].as_object().filter(|joined| !joined.is_empty()) {
            let fields: Vec<&str> = joined.keys().map(String::as_str).collect();
            said.push_str(&format!(
                "\nsomebody changed it meanwhile: joined with theirs in {} (`{cli} page show {id}`)",
                fields.join(", ")
            ));
        }
        said
    });
    Ok(())
}

/// `workspace graph <workspace> [--project P]... [--kind K]...`: its things and what links them, as you may read them.
pub async fn graph(client: &Client, args: &Args) -> Result<(), String> {
    let workspace = args.need(2, "the workspace")?;
    let mut asked: Vec<String> = Vec::new();
    for flag in ["project", "kind"] {
        asked.extend(args.values(flag).into_iter().map(|value| format!("{flag}={}", encode(value))));
    }
    let query = if asked.is_empty() { String::new() } else { format!("?{}", asked.join("&")) };
    let read = client.get(&format!("/api/workspaces/{}/graph{query}", encode(workspace))).await?;
    show(client, &read, || {
        let nodes = list(&read["nodes"]);
        if nodes.is_empty() {
            return format!("nothing of {workspace} that you may read is in its graph");
        }
        let title = |id: &str| {
            nodes
                .iter()
                .find(|node| node["id"] == json!(id))
                .map_or(id.to_string(), |node| text(node, "title").into())
        };
        let mut lines: Vec<String> = nodes
            .iter()
            .map(|node| {
                let of = node["project"].as_str().map(|project| format!(" of {project}")).unwrap_or_default();
                format!(
                    "{} {}  {}{of}  ({} in, {} out)",
                    text(node, "kind"),
                    text(node, "id"),
                    text(node, "title"),
                    node["links_in"].as_u64().unwrap_or(0),
                    node["links_out"].as_u64().unwrap_or(0)
                )
            })
            .collect();
        let edges = list(&read["edges"]);
        if !edges.is_empty() {
            lines.push(String::new());
            lines.extend(edges.iter().map(|edge| {
                format!("{} → {} ({})", title(text(edge, "from")), title(text(edge, "to")), text(edge, "via"))
            }));
        }
        lines.join("\n")
    });
    Ok(())
}
