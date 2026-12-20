//! A new project's first steps, asked of the factory's bot in a channel (card
//! 1422): each line said as the command line says it, done by asking the
//! daemon's route for that step (`/api/begin/<step>`) as whoever said it, so
//! the bot, the command line, the API and a process take one path.

use kernel::Principal;
use serde_json::{Value, json};

use crate::asking::Here;
use crate::bidden::{Routes, Verb, ask};
use crate::commanded::{count, elsewhere, list, named_project, part, text};
use crate::taken::Said;

/// The lines of what the bot takes that this does, by their keys.
pub(crate) const KEYS: &[&str] = &[
    "project brief",
    "project interview",
    "project team propose",
    "project team apply",
    "project workspace",
    "project build",
];

/// Does the step `key` with what was `said`, as `who`.
pub(crate) async fn run(
    routes: &dyn Routes,
    who: &Principal,
    here: &Here<'_>,
    key: &str,
    said: &Said,
) -> Result<String, String> {
    let step =
        |name: &str, body: Value| ask(routes, who, Verb::Post, format!("/api/begin/{name}"), Some(body));
    if key == "project brief" {
        // A project begun is another project than this channel's.
        if let Some(project) = here.within {
            return Err(elsewhere(
                project,
                "a project is begun from a brief in a channel that is no project's",
            ));
        }
        let name = part(said.word("name"), "a project")?;
        let begun = step("project.brief", json!({ "name": name, "brief": said.flag("brief") })).await?;
        return Ok(format!(
            "`{}` is begun from its brief, as you: its board, its library and its channel `{}`, with no team yet.",
            text(&begun, "id"),
            text(&begun, "channel")
        ));
    }
    let project = named_project(said, here.within)?;
    Ok(match key {
        "project interview" => {
            let body = json!({
                "project": project, "blueprint": said.flag("blueprint"), "agent": said.flag("agent"),
            });
            let begun = step("interview.start", body).await?;
            if begun["started"] == false {
                return Ok(format!("No interview is begun: {}.", text(&begun, "why")));
            }
            match begun["found"] == true {
                true => {
                    format!("The interview of `{project}` is begun already: `{}`.", text(&begun, "instance"))
                }
                false => format!(
                    "The interview of `{project}` is begun, as you: `{}` ({}).",
                    text(&begun, "instance"),
                    text(&begun, "blueprint")
                ),
            }
        }
        "project team propose" => {
            let file = part(said.word("file"), "a file")?;
            let proposed = step("team.propose", json!({ "project": project, "file": file })).await?;
            format!(
                "The team of `{project}` is proposed in `{}`, {}; nothing changes until it is applied.",
                text(&proposed, "draft"),
                count(proposed["agents"].as_u64().unwrap_or(0) as usize, "row of agents", "rows of agents")
            )
        }
        "project team apply" => {
            let applied = step("team.apply", json!({ "project": project })).await?;
            format!(
                "The team proposed for `{project}` is applied: its team file is at version {}.",
                applied["version"]
            )
        }
        "project workspace" => {
            let file = part(said.word("file"), "a file")?;
            let set = step("workspace.set_up", json!({ "project": project, "file": file })).await?;
            format!(
                "The workspace of `{project}` is set up from `{file}`: {}.",
                count(list(&set["pages"]).len(), "page made", "pages made")
            )
        }
        _ => {
            let started = step("build.start", json!({ "project": project })).await?;
            let (moved, waiting) = (list(&started["moved"]).len(), list(&started["waiting"]).len());
            // A card the board did not let be worked, with why: a line each.
            let refused: String =
                list(&started["refused"]).iter().map(|one| format!("\n- {}", text(one, "why"))).collect();
            format!(
                "Building `{project}` is begun: {} moved to be worked, {} waiting on others.{refused}",
                count(moved, "card", "cards"),
                count(waiting, "card", "cards")
            )
        }
    })
}
