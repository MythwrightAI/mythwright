//! `pipeline`: a project's pipelines (`help pipeline`): those that fill a
//! table, set here, and those its triggers run, listed with them.
//! What one is, what it came to and its diff are the daemon's and are
//! printed as `settings::printed` says; what is here is the words a person
//! types:
//!
//! ```text
//! pipeline list <project>                 each, what it does; one that fills, its four steps and the last day's figures
//! pipeline show <project> <name>          its contract, its versions and its latest rounds
//! pipeline set <project> <file | ->       its contract set, as TOML
//! pipeline on | pause <project> <name>    switched on, or paused
//! pipeline sync <project> <name>          a file kept in sync read again now (Sync now)
//! pipeline keep <project> <name> <field>  a file connected once kept in sync, each row known by that field
//! pipeline remove <project> <name>        into the Trash; its table and rows stay
//! pipeline round <run>                    what a round came to: its rows added, changed and removed
//! ```

use reqwest::Method;
use serde_json::{Value, json};
use settings::printed;

use crate::args::Args;
use crate::client::{Client, ago, encode, now_ms};
use crate::work::{list, show};

pub async fn run(client: &Client, args: &Args) -> Result<(), String> {
    let what =
        args.need(1, "what to do: list, show, set, on, pause, sync, keep, remove, round, rounds or ran")?;
    let when = |at: i64| ago(now_ms(), at);
    match what {
        "rounds" => return commanded::stepped::rounds(client, args).await,
        "ran" => return commanded::stepped::ran(client, args).await,
        _ => {}
    }
    if what == "round" {
        let run = client.get(&format!("/api/runs/{}", encode(args.need(2, "the round's run")?))).await?;
        show(client, &run, || printed::diff(&run));
        return Ok(());
    }
    let project = args.need(2, "the project")?;
    let at = |name: &str| format!("/api/fills/{}/{}", encode(project), encode(name));
    match what {
        "list" => {
            let since = now_ms() - 86_400_000;
            let found = client.get(&format!("/api/fills?project={}&since={since}", encode(project))).await?;
            // And what its triggers run: a project that keeps none has no such table, and runs none.
            let triggers = client
                .get(&format!("/api/collections/{}/triggers/records", encode(project)))
                .await
                .unwrap_or_default();
            let rows: Vec<Value> = list(&triggers["records"]).iter().map(|row| row["data"].clone()).collect();
            let mut found = found;
            found["triggers"] = json!(rows);
            show(client, &found, || {
                let mut said: Vec<String> =
                    list(&found["pipelines"]).iter().map(|one| printed::pipeline(one, &when)).collect();
                said.extend(printed::runs(list(&found["triggers"])));
                match said.is_empty() {
                    true => format!(
                        "{project} has no pipeline yet; `{} help pipeline` says how to set one",
                        brand::CLI
                    ),
                    false => said.join("\n\n"),
                }
            });
        }
        "show" => {
            let one = client.get(&at(args.need(3, "the pipeline, by its name")?)).await?;
            show(client, &one, || printed::shown(&one, &when));
        }
        "set" => {
            let file = args.need(3, "the contract's file, or - to read it from standard input")?;
            let contract = match file {
                "-" => crate::settled::read_stdin()?,
                file => std::fs::read_to_string(file).map_err(|err| format!("cannot read {file}: {err}"))?,
            };
            let set = client
                .call(
                    Method::PUT,
                    &format!("/api/fills/{}", encode(project)),
                    Some(json!({ "contract": contract })),
                )
                .await?;
            show(client, &set, || printed::set(&set));
        }
        "on" | "pause" => {
            let name = args.need(3, "the pipeline, by its name")?;
            let set = client
                .call(Method::PUT, &format!("{}/on", at(name)), Some(json!({ "on": what == "on" })))
                .await?;
            show(client, &set, || {
                let now = format!("{name} is {}.", if what == "on" { "on" } else { "paused" });
                match set["incomplete"].as_str() {
                    Some(said) => format!("{now}\n{said}."),
                    None => now,
                }
            });
        }
        "sync" | "keep" => {
            let name = args.need(3, "the pipeline, by its name")?;
            let body =
                (what == "keep").then(|| args.need(4, "the field each row is known by")).transpose()?;
            let did = client
                .call(Method::POST, &format!("{}/{what}", at(name)), Some(json!({ "key": body })))
                .await?;
            show(client, &did, || match what {
                "sync" => format!(
                    "A round of {name} began: `{} pipeline show {project} \"{name}\"` says how it went.",
                    brand::CLI
                ),
                _ => format!(
                    "{name} is kept in sync from now on: `{} pipeline sync {project} \"{name}\"` reads it.",
                    brand::CLI
                ),
            });
        }
        "remove" => {
            let name = args.need(3, "the pipeline, by its name")?;
            let gone: Value = client.call(Method::DELETE, &at(name), None).await?;
            show(client, &gone, || format!("{name} is in the Trash; its table and its rows stay."));
        }
        other => {
            return Err(format!(
                "`{other}` is not something `pipeline` does: list, show, set, on, pause, sync, keep, remove, round, \
                 rounds or ran"
            ));
        }
    }
    Ok(())
}
