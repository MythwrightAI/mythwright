//! `connect`: a file of a project made a table once, from a contract an
//! agent proposes and the person who asked approves (`help connect`):
//!
//! ```text
//! connect <project> <file> [--names-only] [--agent <name>]   asked for
//! connect list <project>                 each being connected, and each that ended today
//! connect show <id>                      what it read, what was proposed and what changed
//! connect accept <id> [<file | ->]       approved, as it is or as the file says
//! connect refuse <id> [<why>]            declined: nothing is made
//! ```

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{list, show, text};

/// A stage in words.
fn stage(one: &Value) -> String {
    match text(one, "stage") {
        "reading" => "reading the file".into(),
        "proposing" => "asking an agent for a contract".into(),
        "waiting" => "waits for whoever asked to approve it".into(),
        "making" => "making the table".into(),
        "loading" => "loading its rows".into(),
        "loaded" => format!("made {}: {} rows", text(one, "table"), one["came"]["added"]),
        "failed" => format!("failed: {}", text(one, "error")),
        other => other.to_string(),
    }
}

fn line(one: &Value) -> String {
    format!("{}  {}  {}", text(one, "instance"), text(one, "path"), stage(one))
}

pub async fn run(client: &Client, args: &Args) -> Result<(), String> {
    let first = args.need(1, "the project and the file, or list, show, accept or refuse")?;
    match first {
        "list" => {
            let project = args.need(2, "the project")?;
            let found = client.get(&format!("/api/connect?project={}", encode(project))).await?;
            show(client, &found, || match list(&found["connects"]) {
                [] => format!("Nothing of {project} is being connected."),
                all => all.iter().map(line).collect::<Vec<_>>().join("\n"),
            });
        }
        "show" => {
            let one =
                client.get(&format!("/api/connect/{}", encode(args.need(2, "which, by its id")?))).await?;
            show(client, &one, || shown(&one));
        }
        "accept" | "refuse" => {
            let id = args.need(2, "which, by its id")?;
            let body = match first {
                "accept" => {
                    let contract = match args.word(3) {
                        None => String::new(),
                        Some("-") => crate::settled::read_stdin()?,
                        Some(file) => std::fs::read_to_string(file)
                            .map_err(|err| format!("cannot read {file}: {err}"))?,
                    };
                    json!({ "approve": true, "contract": contract })
                }
                _ => json!({ "decline": true, "why": args.rest(3) }),
            };
            let said = client.call(Method::POST, &format!("/api/connect/{}", encode(id)), Some(body)).await?;
            show(client, &said, || match said["approved"].as_bool() {
                Some(true) => {
                    "Approved: the table is made and its rows loaded; you are told in your inbox how it went."
                        .into()
                }
                _ => "Declined: nothing is made of it.".into(),
            });
        }
        project => {
            let path = args.need(2, "the file, from the top of the project's folder")?;
            let names_only = args.has("names-only");
            let agent = args.value("agent").unwrap_or_default().to_string();
            let body = json!({ "project": project, "path": path, "names_only": names_only, "agent": agent });
            let asked = client.call(Method::POST, "/api/connect", Some(body)).await?;
            show(client, &asked, || {
                format!(
                    "Connecting {path} ({} rows) as {}. Its proposal waits in your inbox; `{} connect show {}` shows it.",
                    asked["rows"],
                    text(&asked, "instance"),
                    brand::CLI,
                    text(&asked, "instance")
                )
            });
        }
    }
    Ok(())
}

/// One, as `show` prints it: where it stands, who proposed what, what it
/// changed of the guess, and the contract to approve.
fn shown(one: &Value) -> String {
    let mut out = vec![line(one)];
    let read = &one["read"];
    if !read.is_null() {
        out.push(format!(
            "{} rows, {} columns ({}, {})",
            read["rows"],
            list(&read["columns"]).len(),
            text(read, "format"),
            text(read, "encoding")
        ));
    }
    let by = match one["agent"].as_str() {
        Some(agent) if one["floor"] == json!(false) => format!("Proposed by {agent}."),
        _ => "No agent proposed a contract: this is the factory's own guess.".into(),
    };
    out.push(by);
    for changed in list(&one["changed"]) {
        out.push(format!("  {}", changed.as_str().unwrap_or_default()));
    }
    let wrong = list(&one["wrong"]);
    if !wrong.is_empty() {
        out.push("Refused of what an agent answered:".into());
        out.extend(wrong.iter().map(|one| format!("  {}", one.as_str().unwrap_or_default())));
    }
    out.push(String::new());
    out.push(text(one, "text").to_string());
    out.join("\n")
}
