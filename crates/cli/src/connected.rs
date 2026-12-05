//! `connect`: a file of a project made a table once, from a contract an
//! agent proposes and the person who asked approves (`help connect`):
//!
//! ```text
//! connect <project> <file> [--sync [--when <when>]] [--names-only] [--agent <name>]   once or kept in sync
//! connect list <project>                 each being connected, and each that ended today
//! connect show <id>                      what it read, what was proposed and what changed
//! connect accept <id> [<file | ->]       approved, as it is or as the file says
//! connect refuse <id> [<why>]            declined: nothing is made
//! ```

use reqwest::Method;
use serde_json::json;

use crate::args::Args;
use crate::client::{Client, encode};
use settings::printed_connect::{line, shown};

use crate::work::{list, show, text};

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
                Some(true) => "Approved: it goes on, and you are told in your inbox how it went.".into(),
                _ => "Declined: nothing is made or written of it.".into(),
            });
        }
        project => {
            let path = args.need(2, "the file, from the top of the project's folder")?;
            let (names_only, when) = (args.has("names-only"), args.value("when").unwrap_or_default());
            let agent = args.value("agent").unwrap_or_default().to_string();
            let sync = args.has("sync") || !when.is_empty();
            let body = json!({
                "project": project, "path": path, "names_only": names_only, "agent": agent, "sync": sync, "when": when,
            });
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
