//! `page branch`: a page's branches (card 1221, the page builder's P7), concepts of a page kept as pages beside it,
//! each with its own live editing, history and Trash: listed, one made from the page or from another of its branches,
//! and one chosen, its text and settings made the page's as one revision of the page that names it.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

fn usage() -> String {
    format!(
        "usage: {} page branch <page> [list] | make <name...> [--from <branch>] | choose <branch> [--trash-others]",
        brand::CLI
    )
}

/// One branch as a line: its id and its name.
fn line(branch: &Value) -> String {
    format!("{}  {}", text(branch, "id"), text(branch, "name"))
}

pub async fn branch(client: &Client, args: &Args) -> Result<(), String> {
    let page = args.word(2).ok_or_else(usage)?;
    let path = encode(page);
    match args.word(3) {
        None | Some("list") => {
            let read = client.get(&format!("/api/pages/{path}/branches")).await?;
            show(client, &read, || {
                let title = text(&read["page"]["data"], "title");
                let branches = list(&read["branches"]);
                match branches.is_empty() {
                    true => format!(
                        "{title} has no branches: `{} page branch {page} make <name>` makes one",
                        brand::CLI
                    ),
                    false => {
                        let mut out = vec![format!("branches of {title} ({}):", branches.len())];
                        out.extend(branches.iter().map(|one| format!("  {}", line(one))));
                        out.join("\n")
                    }
                }
            });
        }
        Some("make") => {
            let from = args.value("from");
            let name = args.rest(4);
            if name.is_empty() {
                return Err(usage());
            }
            let made = client
                .post(&format!("/api/pages/{path}/branches"), json!({ "name": name, "from": from }))
                .await?;
            show(client, &made, || {
                let branch = &made["branch"];
                format!(
                    "made the branch {} of {}: {}",
                    text(&branch["data"], "branch"),
                    text(&made["page"]["data"], "title"),
                    text(branch, "id")
                )
            });
        }
        Some("choose") => {
            let trash_others = args.has("trash-others");
            let chosen = args.word(4).ok_or_else(usage)?;
            let asked = json!({ "branch": chosen, "trash_others": trash_others });
            let done = client.post(&format!("/api/pages/{path}/choose"), asked).await?;
            show(client, &done, || {
                let title = text(&done["page"]["data"], "title");
                let name = text(&done["chosen"], "name");
                let mut out = vec![match done["changed"].as_bool() {
                    Some(true) => {
                        format!("chose {name}: {title} says what it says now, in a revision that names it")
                    }
                    _ => format!("{title} says what {name} says already: nothing changed"),
                }];
                let trashed = list(&done["trashed"]);
                if !trashed.is_empty() {
                    let names: Vec<&str> = trashed.iter().map(|one| text(one, "name")).collect();
                    out.push(format!("sent to the Trash: {}", names.join(", ")));
                }
                out.join("\n")
            });
        }
        Some(_) => return Err(usage()),
    }
    Ok(())
}
