//! `settings`: a project's settings files, each a TOML file of its folder
//! that says the rows of its tables (`help settings`). What a file says
//! and how it is applied is the daemon's; what is here is the words a
//! person or an agent types:
//!
//! ```text
//! settings list <project>                                each file, its version, and whether it says the rows
//! settings show <project> <kind>                         the file as the rows say it now
//! settings versions <project> <kind>                     what changed at each version lately, and who changed it
//! settings export <project> [<kind>] [--force]           written from the rows, and kept with them from then on
//! settings apply <project> [<kind>] [--from FILE] [--force]   the file applied to the rows, as one write
//! settings follow <project> [--off]                       each file applied as it changes, as you
//! ```

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{list, show, text};

/// The kinds of file there are, as the daemon calls them.
const KINDS: &[&str] = &["team", "board", "pipelines", "pages", "automations", "runs", "hosting"];

pub async fn run(client: &Client, args: &Args) -> Result<(), String> {
    let what = args.need(1, "what to do: list, show, versions, export, apply or follow")?;
    let project = args.need(2, "the project")?;
    let base = format!("/api/projects/{}/settings", encode(project));
    let kind = args.word(3);
    if let Some(kind) = kind.filter(|kind| !KINDS.contains(kind)) {
        return Err(format!("there is no settings file `{kind}`; there are: {}", KINDS.join(", ")));
    }
    let force = args.has("force");
    match what {
        "list" => {
            let listed = client.get(&base).await?;
            show(client, &listed, || said(&listed));
        }
        "show" => {
            let kind = args.need(3, "which file: team, board, pipelines, pages or hosting")?;
            let shown = client.get(&format!("{base}/{kind}")).await?;
            show(client, &shown, || text(&shown, "text").trim_end().to_string());
        }
        "versions" => {
            let kind = args.need(3, "which file: team, board, pipelines, pages or hosting")?;
            let shown = client.get(&format!("{base}/{kind}")).await?;
            show(client, &shown, || {
                let lines: Vec<String> = list(&shown["versions"])
                    .iter()
                    .map(|version| {
                        let said: Vec<&str> =
                            list(&version["said"]).iter().filter_map(Value::as_str).collect();
                        let by = text(version, "by");
                        format!(
                            "{:<4} {}{}",
                            version["version"],
                            said.join(", "),
                            if by.is_empty() { String::new() } else { format!(" ({by})") }
                        )
                    })
                    .collect();
                match lines.is_empty() {
                    true => format!(
                        "{} has no versions yet: `{} settings export` writes the first.",
                        text(&shown, "path"),
                        brand::CLI
                    ),
                    false => lines.join("\n"),
                }
            });
        }
        "export" => {
            let kinds = match kind {
                Some(kind) => vec![kind.to_string()],
                None => listed_kinds(client, &base).await?,
            };
            let mut written = Vec::new();
            for kind in kinds {
                written.push(client.post(&format!("{base}/{kind}/export"), json!({ "over": force })).await?);
            }
            let all = Value::Array(written.clone());
            show(client, &all, || {
                let lines: Vec<String> = written
                    .iter()
                    .map(|one| {
                        format!("Wrote {} from the rows, at version {}.", text(one, "path"), one["version"])
                    })
                    .collect();
                lines.join("\n")
            });
        }
        "apply" => {
            let from = match args.value("from") {
                Some("-") => Some(read_stdin()?),
                Some(file) => {
                    Some(std::fs::read_to_string(file).map_err(|err| format!("cannot read {file}: {err}"))?)
                }
                None => None,
            };
            let kinds = match (kind, &from) {
                (Some(kind), _) => vec![kind.to_string()],
                (None, Some(_)) => {
                    return Err("say which file it is: team, board, pipelines, pages or hosting".into());
                }
                (None, None) => listed_kinds(client, &base).await?,
            };
            let mut applied = Vec::new();
            for kind in kinds {
                let body = json!({ "text": from, "over": force });
                applied.push(client.post(&format!("{base}/{kind}/apply"), body).await?);
            }
            let all = Value::Array(applied.clone());
            show(client, &all, || applied.iter().map(sentence).collect::<Vec<_>>().join("\n"));
        }
        "follow" => {
            let on = !args.has("off");
            let path = format!("{base}/following");
            let came = client.call(reqwest::Method::PUT, &path, Some(json!({ "on": on }))).await?;
            show(client, &came, || match on {
                true => format!(
                    "{project}'s settings files are followed: each changed is applied as you, without what lets a \
                     program at this device or names a secret, which `{} settings apply` writes.",
                    brand::CLI
                ),
                false => {
                    format!("{project}'s settings files are no longer followed: a change is applied by hand.")
                }
            });
        }
        other => {
            return Err(format!(
                "`settings {other}` is not a command; `{} help settings` says what is",
                brand::CLI
            ));
        }
    }
    Ok(())
}

/// The files kept with the project's rows, or every one its tables can be
/// said in where none is kept yet.
async fn listed_kinds(client: &Client, base: &str) -> Result<Vec<String>, String> {
    let listed = client.get(base).await?;
    let files = list(&listed["files"]);
    let kept: Vec<String> =
        files.iter().filter(|file| file["kept"] == true).map(|file| text(file, "kind").to_string()).collect();
    match kept.is_empty() {
        true => Ok(files.iter().map(|file| text(file, "kind").to_string()).collect()),
        false => Ok(kept),
    }
}

pub(crate) fn read_stdin() -> Result<String, String> {
    let mut text = String::new();
    std::io::Read::read_to_string(&mut std::io::stdin(), &mut text)
        .map_err(|err| format!("cannot read standard input: {err}"))?;
    Ok(text)
}

/// What applying one file came to, in a sentence.
fn sentence(applied: &Value) -> String {
    let count = |key: &str| list(&applied[key]).len();
    let (added, changed, removed) = (count("added"), count("changed"), count("removed"));
    let path = text(applied, "path");
    if added + changed + removed == 0 {
        return format!("{path} says what the rows do already; nothing was written.");
    }
    let mut said = format!(
        "Applied {path}: {added} added, {changed} changed, {removed} taken away (into the Trash); the rows are at version {}.",
        applied["version"]
    );
    if let Some(untaken) = applied["untaken"].as_str() {
        said.push_str(&format!(" Not taken yet: {untaken}."));
    }
    said
}

/// Each file, as a table: its kind, where it is, its version, and whether
/// the file on the disk says what the rows do.
fn said(listed: &Value) -> String {
    let files = list(&listed["files"]);
    if files.is_empty() {
        return "The project has none of the tables a settings file says.".into();
    }
    let mut lines: Vec<String> = files
        .iter()
        .map(|file| {
            let state = match (file["kept"] == true, file["same"] == true) {
                (false, _) => format!("not written yet: `{} settings export` writes it", brand::CLI),
                (true, true) => "says the rows".to_string(),
                (true, false) => "differs from the rows".to_string(),
            };
            format!(
                "{:<10} {:<28} version {:<4} {state}",
                text(file, "kind"),
                text(file, "path"),
                file["version"]
            )
        })
        .collect();
    if let Some(by) = listed["following"]["by"].as_str() {
        lines.push(format!("Followed as they change, applied as {by}."));
    }
    lines.join("\n")
}
