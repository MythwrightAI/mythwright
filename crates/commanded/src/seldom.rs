//! What is seldom wanted, read as the client reads it: what revoking a key would stop, before it is revoked (`GET
//! /api/credentials/{id}/withdrawing`); what the program is, its guides and what each release brought (`GET
//! /api/about`, `GET /api/about/guides/{name}`, `GET /api/releases`); the changes an inbox line told of (`GET
//! /api/inbox/{id}/changes`); and Markdown shown as a library page (`POST /api/preview`). Each is a door to its
//! route.

use std::io::Write;

use serde_json::json;

use crate::args::Args;
use crate::client::{Client, encode, table};
use crate::shown::{list, show, text};

/// `key revoke <id> --look`: what revoking it would stop, with nothing revoked.
pub async fn withdrawing(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the key's id, as `keys` lists it")?;
    let read = client.get(&format!("/api/credentials/{}/withdrawing", encode(id))).await?;
    show(client, &read, || {
        let names = |key: &str| -> Vec<String> {
            list(&read[key])
                .iter()
                .map(|one| one["name"].as_str().unwrap_or_else(|| text(one, "id")).to_string())
                .collect()
        };
        let mut lines = vec![format!(
            "revoking {} ({}) would stop, and nothing is revoked yet (`{} key revoke {id}` does it):",
            text(&read, "name"),
            text(&read, "key"),
            brand::CLI
        )];
        for (key, what) in [
            ("keys", "keys made with it"),
            ("agents", "agents that would stop"),
            ("invited", "agents it invited"),
        ] {
            let named = names(key);
            if !named.is_empty() {
                lines.push(format!("  {what}: {}", named.join(", ")));
            }
        }
        let running = list(&read["running"]);
        if !running.is_empty() {
            lines.push(format!("  what was applied with it, stopped: {}", running.len()));
            lines.extend(
                running.iter().map(|one| format!("    {}  {}", text(one, "id"), text(one, "blueprint"))),
            );
        }
        if lines.len() == 1 {
            lines.push("  nothing but the key itself".to_string());
        }
        lines.join("\n")
    });
    Ok(())
}

/// Markup of a page made words: tags taken out, the common entities written as what they stand for.
fn words_of(html: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for character in html.chars() {
        match character {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(character),
            _ => {}
        }
    }
    let out = out
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    let mut lines: Vec<&str> = out.lines().map(str::trim_end).collect();
    lines.dedup_by(|one, other| one.is_empty() && other.is_empty());
    lines.join("\n").trim().to_string()
}

/// `about [guide <name> | releases]`: what the program is and its guides; one guide; what each release brought.
pub async fn about(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        None => {
            let read = client.get("/api/about").await?;
            show(client, &read, || {
                let mut lines = vec![words_of(text(&read, "html"))];
                let guides: Vec<Vec<String>> = list(&read["guides"])
                    .iter()
                    .map(|one| vec![text(one, "name").to_string(), text(one, "title").to_string()])
                    .collect();
                if !guides.is_empty() {
                    lines.push(format!(
                        "\nguides (`{} about guide <name>`):\n{}",
                        brand::CLI,
                        table(&guides)
                    ));
                }
                let packages: Vec<Vec<String>> = list(&read["packages"])
                    .iter()
                    .map(|one| vec![text(one, "name").to_string(), text(one, "stands").to_string()])
                    .collect();
                if !packages.is_empty() {
                    lines.push(format!("\npackages:\n{}", table(&packages)));
                }
                lines.join("\n")
            });
        }
        Some("guide") => {
            let name = args.need(2, "the guide, by its name as `about` lists it")?;
            let read = client.get(&format!("/api/about/guides/{}", encode(name))).await?;
            show(client, &read, || words_of(text(&read, "html")));
        }
        Some("releases") => {
            let whole = args.has("whole");
            let read = client.get("/api/releases").await?;
            show(client, &read, || match whole {
                true => words_of(text(&read, "html")),
                false => {
                    let rows: Vec<Vec<String>> = list(&read["releases"])
                        .iter()
                        .map(|one| {
                            vec![
                                text(one, "title").to_string(),
                                one["at"].as_str().unwrap_or_default().to_string(),
                            ]
                        })
                        .collect();
                    format!(
                        "{}\n(`{} about releases --whole` says what each brought)",
                        table(&rows),
                        brand::CLI
                    )
                }
            });
        }
        Some(other) => {
            return Err(format!(
                "`{other}` is not something `about` says: `about`, `about guide <name>` or `about releases`"
            ));
        }
    }
    Ok(())
}

/// `inbox changes <line>`: the changes a line of news told of, each with what it was of.
pub async fn changes(client: &Client, args: &Args) -> Result<(), String> {
    let line = args.need(2, "the line, by its id as `inbox` lists it")?;
    let read = client.get(&format!("/api/inbox/{}/changes", encode(line))).await?;
    show(client, &read, || {
        let changes = list(&read["changes"]);
        if changes.is_empty() {
            return format!("{line} told of no change you may read");
        }
        changes
            .iter()
            .map(|one| {
                let label = one["label"].as_str().unwrap_or_else(|| text(one, "record"));
                format!("{label}  {} {} by {}", text(one, "noun"), text(one, "verb"), text(one, "from"))
            })
            .collect::<Vec<_>>()
            .join("\n")
    });
    Ok(())
}

/// `page preview <file> [--name N] [--out FILE]`: a Markdown file shown as a library page would show it, as HTML.
pub async fn preview(client: &Client, args: &Args) -> Result<(), String> {
    let file = args.need(2, "the Markdown file to show")?;
    let source = std::fs::read_to_string(file).map_err(|err| format!("cannot read {file}: {err}"))?;
    let (name, out) = (args.value("name").unwrap_or(file), args.value("out"));
    let read = client.post("/api/preview", json!({ "source": source, "name": name })).await?;
    let html = text(&read, "html");
    match out {
        Some(out) => {
            std::fs::write(out, html).map_err(|err| format!("cannot write {out}: {err}"))?;
            show(client, &read, || format!("wrote {} as a page to {out}", text(&read, "title")));
        }
        None if client_is_json(args) => show(client, &read, String::new),
        None => {
            let mut out = std::io::stdout().lock();
            out.write_all(html.as_bytes())
                .and_then(|()| out.flush())
                .map_err(|err| format!("writing it out failed: {err}"))?;
        }
    }
    Ok(())
}

fn client_is_json(args: &Args) -> bool {
    args.has("json")
}
