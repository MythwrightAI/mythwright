//! `type list|show|save|remove|use|update`: the resource types (card 865, G4). A type is saved from its file (TOML, as
//! the application project keeps it, read here so that a wrong line is said by its line), or from a project's table as
//! it is declared now (`--from <project>/<table>`). Use and Update show what they come to and ask yes first, unless
//! told `--yes`.

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::show;

pub async fn types(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    // Heard before anything is sent, as every flag a command takes is.
    let yes = args.has("yes");
    let named = |at: usize| {
        args.word(at).ok_or_else(|| {
            format!(
                "say which type: `{cli} type {} <type>` (`{cli} help type`)",
                args.word(1).unwrap_or("show")
            )
        })
    };
    match args.word(1) {
        None | Some("list") => {
            let found = client.get("/api/types").await?;
            show(client, &found, || listed(&found));
        }
        Some("show") => {
            let found = client.get(&format!("/api/types/{}", encode(named(2)?))).await?;
            show(client, &found, || resources::typefile::render(&read(&found["type"])));
        }
        Some("save") => save(client, args).await?,
        Some("remove") => {
            let name = named(2)?;
            agreed(yes, &format!("The type `{name}` goes; its tables stay, owned by it. Sure? (yes)"))?;
            let gone = client.call(Method::DELETE, &format!("/api/types/{}", encode(name)), None).await?;
            show(client, &gone, || format!("The type `{name}` is taken away."));
        }
        Some(doing @ ("use" | "update")) => {
            let (Some(group), Some(name)) = (args.word(2), args.word(3)) else {
                return Err(format!("say the project and the type: `{cli} type {doing} <project> <type>`"));
            };
            let plan =
                client.get(&format!("/api/types/{}/plan?group={}", encode(name), encode(group))).await?;
            if !client.json {
                eprintln!("{}", planned(&plan));
            }
            agreed(yes, "Go on? (yes)")?;
            let body = json!({ "group": group });
            let done = client.post(&format!("/api/types/{}/{doing}", encode(name)), body).await?;
            show(client, &done, || match done["process"].as_str() {
                Some(process) => {
                    format!("`{name}` is the type of `{group}`'s table `{name}`, kept by {process}.")
                }
                None => format!("`{name}` is the type of `{group}`'s table `{name}`."),
            });
        }
        Some(other) => {
            return Err(format!(
                "`{other}` is nothing a type does: list, show, save, remove, use or update (`{cli} help type`)"
            ));
        }
    }
    Ok(())
}

/// Saves a type: from its file, or from a project's table (`--from <project>/<table>`).
async fn save(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let Some(said) = args.word(2) else {
        return Err(format!(
            "say the type's file, or its name and the table it is made of: `{cli} type save <file>` or `{cli} type \
             save <type> --from <project>/<table>`"
        ));
    };
    let (name, body) = match args.value("from") {
        Some(from) => {
            let Some((group, table)) = from.split_once('/') else {
                return Err(format!(
                    "`--from {from}` says a project's table as `<project>/<table>`, as in `research/trials`"
                ));
            };
            let says = args.value("says").unwrap_or_default();
            (said.to_string(), json!({ "from": { "group": group, "table": table }, "says": says }))
        }
        None => {
            let text = match said {
                "-" => crate::settled::read_stdin()?,
                file => {
                    std::fs::read_to_string(file).map_err(|err| format!("could not read {file}: {err}"))?
                }
            };
            let one = resources::typefile::read(&text).map_err(|why| format!("{said}, {why}"))?;
            (one.name.clone(), one.to_value())
        }
    };
    let saved = client.call(Method::PUT, &format!("/api/types/{}", encode(&name)), Some(body)).await?;
    show(client, &saved, || {
        let mut said = match saved["changed"].as_bool() {
            Some(false) => format!("The type `{name}` is as it was: nothing changed."),
            _ => format!("The type `{name}` is kept, at version {}.", saved["type"]["version"]),
        };
        // What it does not keep of the table (card 907, K1).
        for notice in saved["notices"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            said.push_str(&format!("\nNote: {notice}."));
        }
        said
    });
    Ok(())
}

/// Goes on where somebody said yes, or `--yes` was given.
fn agreed(yes: bool, asking: &str) -> Result<(), String> {
    if yes {
        return Ok(());
    }
    match crate::work::ask(asking, false) {
        Ok(said) if said.trim().eq_ignore_ascii_case("yes") => Ok(()),
        Ok(_) => Err("not yes: nothing was done".into()),
        Err(why) => Err(format!("{why}; say `--yes` to go on without being asked")),
    }
}

fn read(value: &Value) -> resources::types::Type {
    resources::types::Type::read(value).unwrap_or_else(|_| {
        resources::types::Type::read(&json!({ "name": "", "version": 0, "fields": {} }))
            .expect("an empty type")
    })
}

/// The types, a line each.
fn listed(found: &Value) -> String {
    let lines: Vec<String> = found["types"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| {
            let blueprint =
                one["blueprint"].as_str().map(|pinned| format!(", kept by {pinned}")).unwrap_or_default();
            format!(
                "{}  v{}{blueprint}  {}",
                one["name"].as_str().unwrap_or_default(),
                one["version"],
                one["says"].as_str().unwrap_or_default()
            )
        })
        .collect();
    if lines.is_empty() { "No types yet.".into() } else { lines.join("\n") }
}

/// What a plan says of what changing, reading and steering a table's records take, a sentence for each that changes
/// (card 907, K1), as the client says it (the classic client's `src/typesof.ts`, `permissionWords`).
fn permissions(said: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    let mut scoped = |doing: &str, about: &Value, closed: &str| {
        let (from, to) = (about["from"].as_str(), about["to"].as_str());
        match (from, to) {
            (from, to) if from == to => {}
            (None, Some(to)) => lines.push(format!("{doing} its records takes `{to}`{closed}.")),
            (Some(from), None) => {
                lines.push(format!("{doing} its records took `{from}`, and takes nothing more of its own."))
            }
            (Some(from), Some(to)) => lines.push(format!("{doing} its records takes `{to}`, not `{from}`.")),
            (None, None) => {}
        }
    };
    scoped("Reading", &said["reads"], ": it is kept private");
    scoped("Changing", &said["takes"], "");
    let steers = &said["steers"];
    let asks = if steers["takes_admin"].as_bool() == Some(true) { ", which takes `admin`" } else { "" };
    match (steers["from"].as_str(), steers["to"].as_str()) {
        (from, to) if from == to => {}
        (None, Some(to)) => lines.push(format!("Its records steer those of `{to}`.")),
        (Some(from), None) => lines.push(format!("Its records steer those of `{from}` no more{asks}.")),
        (Some(from), Some(to)) => {
            lines.push(format!("Its records steer those of `{to}`, not `{from}`{asks}."))
        }
        (None, None) => {}
    }
    lines
}

/// What Use or Update comes to, in words.
fn planned(plan: &Value) -> String {
    let (group, name) =
        (plan["group"].as_str().unwrap_or_default(), plan["type"].as_str().unwrap_or_default());
    let words = |list: &Value| {
        let all: Vec<&str> = list.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        if all.is_empty() { "none".to_string() } else { all.join(", ") }
    };
    let mut lines = vec![match plan["made"].as_bool() {
        Some(true) => format!(
            "`{group}` is given the table `{name}`, of the type `{name}` version {}.",
            plan["version"]["to"]
        ),
        _ => format!(
            "`{group}`'s table `{name}` goes from version {} of its type to {}.",
            plan["version"]["from"], plan["version"]["to"]
        ),
    }];
    lines.push(format!(
        "Fields added: {}. Hidden: {}.",
        words(&plan["fields"]["added"]),
        words(&plan["fields"]["hidden"])
    ));
    lines.extend(permissions(&plan["permissions"]));
    let (from, to) = (plan["blueprint"]["from"].as_str(), plan["blueprint"]["to"].as_str());
    lines.push(match (from, to) {
        (_, None) if from.is_some() => format!("What kept it ({}) is stopped.", from.unwrap_or_default()),
        (_, None) => "Nothing keeps it.".into(),
        (Some(from), Some(to)) if from == to => format!("It is kept by {to}, as it is now."),
        (Some(from), Some(to)) => format!("What keeps it goes from {from} to {to}, run as you."),
        (None, Some(to)) => format!("It is kept by {to}, run as you."),
    });
    lines.join("\n")
}
