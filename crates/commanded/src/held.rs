//! `work`: the work of a project, or of every project, stopped for a while and started again, or turned down while an
//! application is in use (`help work`), through `/api/work`. A stop with something at work says what, and stops nothing, until it is told `--terminate` or
//! `--safe`, as the client's confirmation asks.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode, now_ms, took};
use crate::shown::{list, show, text};

pub async fn work(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let verb = args.word(1).unwrap_or("show");
    let all = args.has("all");
    let project = args.word(2).filter(|_| !all);
    // Every flag the command takes is read before anything is sent, whichever way it is asked (`help work`).
    let (lasts, no_wait) = (args.value("for"), args.has("no-wait"));
    let (terminate, safe) = (args.has("terminate"), args.has("safe"));
    match verb {
        "show" => {
            let path = match project {
                Some(project) => format!("/api/work?project={}", encode(project)),
                None => "/api/work".to_string(),
            };
            let now = client.get(&path).await?;
            show(client, &now, || match project {
                Some(_) => standing(&now),
                None => list(&now["projects"]).iter().map(standing).collect::<Vec<_>>().join("\n"),
            });
            Ok(())
        }
        "quiet" => {
            if project.is_none() && !all {
                return Err(format!("say which project (`{cli} work quiet <project>`), or `--all`"));
            }
            let mut body = json!({ "to": "quiet" });
            if let Some(lasts) = lasts {
                body["for"] = json!(lasts);
            }
            if let Some(project) = project {
                body["project"] = json!(project);
            }
            let now = client.post("/api/work", body).await?;
            show(client, &now, || match project {
                Some(_) => standing(&now),
                None => list(&now["projects"]).iter().map(standing).collect::<Vec<_>>().join("\n"),
            });
            Ok(())
        }
        "stop" | "start" => {
            let stop = verb == "stop";
            let how = match (terminate, safe) {
                (true, true) => return Err("say one of `--terminate` and `--safe`, not both".into()),
                (true, false) => Some("terminate"),
                (false, true) => Some("safe"),
                (false, false) => None,
            };
            if project.is_none() && !all {
                return Err(format!(
                    "say which project (`{cli} work {verb} <project>`), or `--all` for every project you open"
                ));
            }
            let mut body = json!({ "to": if stop { "stopped" } else { "on" } });
            if stop {
                body["wait"] = json!(!no_wait);
                if let Some(how) = how {
                    body["how"] = json!(how);
                }
                if let Some(lasts) = lasts {
                    body["for"] = json!(lasts);
                }
            }
            if let Some(project) = project {
                body["project"] = json!(project);
            }
            let now = client.post("/api/work", body).await?;
            show(client, &now, || match project {
                Some(_) => said(stop, &now),
                None => {
                    let mut lines: Vec<String> =
                        list(&now["projects"]).iter().map(|one| said(stop, one)).collect();
                    for not in list(&now["not"]) {
                        lines.push(format!(
                            "`{}` was not {verb}ped: {}.",
                            text(not, "project"),
                            text(not, "why")
                        ));
                    }
                    lines.join("\n")
                }
            });
            Ok(())
        }
        other => Err(format!(
            "`{cli} work {other}` is not a command: `show`, `stop`, `start` or `quiet`, then a project or `--all` \
             (`{cli} help work`)"
        )),
    }
}

/// What came of a press of `stop`, or of `start`, for one project.
pub fn said(stop: bool, now: &Value) -> String {
    let project = text(now, "project");
    let mut lines = match (stop, now["started"].as_bool()) {
        (true, _) => vec![standing(now)],
        (false, Some(true)) => vec![format!("The work of `{project}` goes on from where it was stopped.")],
        (false, _) => vec![format!("The work of `{project}` was not stopped.")],
    };
    if let Some(more) = now["said"].as_str() {
        lines.push(format!("{more}."));
    }
    lines.join("\n")
}

/// How the work of one project stands, as `/api/work` says it.
pub fn standing(now: &Value) -> String {
    let project = text(now, "project");
    let words = |key: &str| -> Vec<String> {
        list(&now["at_work"][key]).iter().filter_map(Value::as_str).map(str::to_string).collect()
    };
    let (at_work, finishes) = (words("cut"), words("finishes"));
    let hold = &now["stopped"];
    let through = match hold["through"].as_str() {
        Some(key) => format!(" through the key `{key}`"),
        None => String::new(),
    };
    let until = match hold["until"].as_i64() {
        Some(until) => {
            format!(" for another {}", took(((until - now_ms()).max(0) + 59_999) / 60_000 * 60_000))
        }
        None => String::new(),
    };
    let by = text(hold, "by_name");
    let how = match hold["how"].as_str() {
        Some("safe") => "letting what is at work finish",
        _ => "cutting what is at work",
    };
    match text(now, "state") {
        "stopping" => {
            let mut waits = at_work.clone();
            waits.extend(finishes);
            match waits.is_empty() {
                true => format!("The work of `{project}` is being stopped ({by}{through}), {how}."),
                false => format!(
                    "The work of `{project}` is being stopped ({by}{through}), {how}: it waits for {}.",
                    waits.join(", ")
                ),
            }
        }
        "stopped" => format!(
            "The work of `{project}` is stopped{until} ({by} stopped it{through}). `{} work start {project}` has it go \
             on.",
            brand::CLI
        ),
        "starting" => format!("The work of `{project}` is being started again."),
        "quiet" => {
            let until = now["quiet"]["until"].as_i64().unwrap_or_default();
            let left = took(((until - now_ms()).max(0) + 59_999) / 60_000 * 60_000);
            format!(
                "The work of `{project}` is turned down for another {left} ({} asked): commands wait, and its programs \
                 run at a low priority. `{} work start {project}` has it back on.",
                text(&now["quiet"], "by_name"),
                brand::CLI
            )
        }
        _ if at_work.is_empty() && finishes.is_empty() => {
            format!("The work of `{project}` goes on; nothing is at work.")
        }
        _ => {
            let mut all = at_work;
            all.extend(finishes);
            format!("The work of `{project}` goes on: {}.", all.join(", "))
        }
    }
}
