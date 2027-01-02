//! `project brief`, `project interview`, `project team`, `project workspace`
//! and `project build`: a new project's first steps (card 1422), each asked of
//! the daemon's route for it (`/api/begin/<step>`), as the factory's bot and a
//! process ask the same; and `project mode`, how its work is run (card 1426).

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::Client;
use crate::work::{list, show, text};

/// Does `project <step> ...`.
pub async fn run(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let named = |at: usize, what: &str| {
        args.word(at).map(str::to_string).ok_or_else(|| format!("say {what}: `{cli} help project`"))
    };
    let step = |name: &str, body: Value| {
        let path = format!("/api/begin/{name}");
        async move { client.post(&path, body).await }
    };
    match args.word(1) {
        Some("brief") => {
            let name = named(2, "the project's name")?;
            let brief = args.value("brief");
            if args.has("brief") && brief.is_none_or(|body| body.trim().is_empty()) {
                return Err("give `--brief` some text or leave it out".into());
            }
            let begun = step("project.brief", json!({ "name": name, "brief": brief })).await?;
            if brief.is_some() && text(&begun, "page").is_empty() {
                return Err(format!(
                    "project `{}` was begun but its Brief page was not saved",
                    text(&begun, "id")
                ));
            }
            show(client, &begun, || {
                format!(
                    "begun from its brief: {} (its channel {}, no team yet)",
                    text(&begun, "id"),
                    text(&begun, "channel")
                )
            });
        }
        Some("interview") => {
            let project = named(2, "the project")?;
            let body = json!({ "project": project, "blueprint": args.value("blueprint"), "agent": args.value("agent") });
            let begun = step("interview.start", body).await?;
            show(client, &begun, || match (begun["started"] == false, begun["found"] == true) {
                (true, _) => format!("not begun: {}", text(&begun, "why")),
                (false, true) => format!("begun already: {}", text(&begun, "instance")),
                (false, false) => {
                    format!("begun, as you: {} ({})", text(&begun, "instance"), text(&begun, "blueprint"))
                }
            });
        }
        Some("mode") => {
            let project = named(2, "the project")?;
            let path = format!("/api/projects/{}/run-mode", crate::client::encode(&project));
            let now = match args.word(3) {
                Some(mode) => client.call(reqwest::Method::PUT, &path, Some(json!({ "mode": mode }))).await?,
                None => client.get(&path).await?,
            };
            show(client, &now, || {
                let lines: Vec<String> = list(&now["modes"])
                    .iter()
                    .map(|one| {
                        let chosen = if one["mode"] == now["mode"] { "*" } else { " " };
                        format!(
                            "{chosen} {:<10} {}: {}",
                            text(one, "mode"),
                            text(one, "said"),
                            text(one, "does")
                        )
                    })
                    .collect();
                lines.join("\n")
            });
        }
        Some("team") => {
            let project = named(2, "the project")?;
            match args.word(3) {
                Some("propose") => {
                    let file = named(4, "the file of the project that says the team")?;
                    let proposed = step("team.propose", json!({ "project": project, "file": file })).await?;
                    show(client, &proposed, || {
                        format!(
                            "proposed in {}: nothing changes until `{cli} project team {project} apply`",
                            text(&proposed, "draft")
                        )
                    });
                }
                Some("apply") => {
                    let applied = step("team.apply", json!({ "project": project })).await?;
                    show(client, &applied, || {
                        format!("applied: its team file is at version {}", applied["version"])
                    });
                }
                _ => return Err(format!("`{cli} project team <project> propose <file>`, or `apply`")),
            }
        }
        Some("workspace") => {
            let project = named(2, "the project")?;
            let file = named(3, "the file of the project that says the list")?;
            let set = step("workspace.set_up", json!({ "project": project, "file": file })).await?;
            show(client, &set, || format!("set up: {} pages made", list(&set["pages"]).len()));
        }
        _ => {
            let project = named(2, "the project")?;
            let started = step("build.start", json!({ "project": project })).await?;
            show(client, &started, || {
                let refused: String =
                    list(&started["refused"]).iter().map(|one| format!("\n{}", text(one, "why"))).collect();
                format!(
                    "{} moved to be worked, {} waiting on others{refused}",
                    list(&started["moved"]).len(),
                    list(&started["waiting"]).len()
                )
            });
        }
    }
    Ok(())
}
