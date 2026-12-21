//! `project environment`: a project's environments and their variables.
//!
//! What an environment is, is the daemon's (`help environments`); what is
//! here is the words a person types:
//!
//! ```text
//! project environment <project>                         its environments
//! project environment <project> <env>                   one, with its variables
//! project environment <project> <env> add|remove        made, or taken away
//! project environment <project> <env> set K=V… [--agents | --not]
//! project environment <project> <env> unset K…
//! project environment <project> <env> agents K… [--not]
//! project environment <project> <env> deploy <behaviour>|--none
//! project environment <project> <env> approve <who>…|--none
//! project environment <project> <env> branches <branch>…|--any
//! project environment <project> <env> run <branch>
//! project environment <project> <env> builder [<name>|--none]
//! project environment <project> <env> builder new <shape> <name> K=V…
//! project environment <project> <env> members [add|remove <who>…|--none]
//! project environment <project> members [add|remove <who>…|--none]
//! project branches <project> [--fetch]
//! ```

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode, table};
use crate::shown::{list, show, text};

pub async fn run(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, "the project")?;
    let base = format!("/api/projects/{}/environments", encode(project));
    let Some(name) = args.word(3) else {
        let listed = client.get(&base).await?;
        show(client, &listed, || {
            let rows: Vec<Vec<String>> = list(&listed["environments"])
                .iter()
                .map(|environment| {
                    let vars = environment["vars"].as_object().map(|vars| vars.len()).unwrap_or(0);
                    let agents = environment["vars"]
                        .as_object()
                        .map(|vars| vars.values().filter(|var| var["agents"] == true).count())
                        .unwrap_or(0);
                    vec![
                        text(environment, "name").to_string(),
                        format!("{vars} variable{}", if vars == 1 { "" } else { "s" }),
                        if agents == 0 { String::new() } else { format!("{agents} for agents") },
                        last_run(environment),
                    ]
                })
                .collect();
            if rows.is_empty() {
                format!(
                    "`{project}` has no environments yet; `{} project environment {project} staging add` makes one",
                    brand::CLI
                )
            } else {
                table(&rows)
            }
        });
        return Ok(());
    };
    // Said of the project's environments as a whole, which no environment is called.
    if name == "members" {
        return members(client, args, (project, None), 4, &format!("the environments of `{project}`")).await;
    }
    let at = format!("{base}/{}", encode(name));
    let names = |from: usize| -> Result<Vec<String>, String> {
        let names = args.words_from(from);
        if names.is_empty() { Err("say which variables, by name".to_string()) } else { Ok(names) }
    };
    let answered = match args.word(4) {
        None => client.get(&at).await?,
        Some("add") => client.post(&base, json!({ "name": name })).await?,
        // What removing it would stop, said with nothing removed.
        Some("remove") if args.has("look") => {
            let path = format!("/api/projects/{}/environments/{}/remove", encode(project), encode(name));
            let would = client.get(&path).await?;
            show(client, &would, || text(&would, "said").to_string());
            return Ok(());
        }
        Some("remove") => {
            let removed = client.call(Method::DELETE, &at, None).await?;
            println!("{}", text(&removed, "said"));
            return Ok(());
        }
        Some("set") => {
            let agents = marked(args);
            let mut last = Value::Null;
            for pair in names(5)? {
                let (var, value) = pair.split_once('=').ok_or_else(|| {
                    format!("`{pair}` is not a variable and its value: write it as NAME=value")
                })?;
                // A value that reads as JSON is that (a number, true or
                // false), as a `--param` is; anything else is text.
                let value = serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_string()));
                let body = json!({ "value": value, "agents": agents });
                last = client.call(Method::PUT, &format!("{at}/vars/{}", encode(var)), Some(body)).await?;
            }
            last["environment"].clone()
        }
        Some("unset") => {
            let mut last = Value::Null;
            for var in names(5)? {
                last = client.call(Method::DELETE, &format!("{at}/vars/{}", encode(&var)), None).await?;
            }
            last["environment"].clone()
        }
        Some("agents") => {
            let agents = !args.has("not");
            let mut last = Value::Null;
            for var in names(5)? {
                let body = json!({ "agents": agents });
                last = client.call(Method::PUT, &format!("{at}/vars/{}", encode(&var)), Some(body)).await?;
            }
            last["environment"].clone()
        }
        Some("deploy") => {
            let none = args.has("none");
            let behaviour = match (args.word(5), none) {
                (Some(behaviour), false) => json!(behaviour),
                (None, true) => Value::Null,
                _ => return Err("say the blueprint it is loaded by, or `--none` for none".to_string()),
            };
            let body = json!({ "blueprint": behaviour });
            client.call(Method::PUT, &format!("{at}/deploy"), Some(body)).await?["environment"].clone()
        }
        Some("approve") => {
            let people = args.words_from(5);
            if people.is_empty() != args.has("none") {
                return Err("say who approves what goes under it (each by their name or email), or `--none` for nobody".to_string());
            }
            let body = json!({ "approve": people });
            client.call(Method::PUT, &format!("{at}/rules"), Some(body)).await?["environment"].clone()
        }
        Some("branches") => {
            let branches = args.words_from(5);
            if branches.is_empty() != args.has("any") {
                return Err(
                    "say which branches may be run under it (`main`, `release/*`), or `--any` for any"
                        .to_string(),
                );
            }
            let body = json!({ "branches": branches });
            client.call(Method::PUT, &format!("{at}/rules"), Some(body)).await?["environment"].clone()
        }
        Some("run") => {
            let branch = args.need(5, "the branch, such as dev or origin/dev")?;
            let ran = client.post(&format!("{at}/run"), json!({ "branch": branch })).await?;
            show(client, &ran, || {
                let last = &ran["environment"]["ran"];
                let commit: String = text(last, "commit").chars().take(10).collect();
                format!(
                    "`{name}` is being loaded from `{}` ({commit}) by `{}`: its run is {} (`{} logs {}`)",
                    text(last, "branch"),
                    text(last, "blueprint"),
                    text(last, "run"),
                    brand::CLI,
                    text(last, "run"),
                )
            });
            return Ok(());
        }
        Some("members") => {
            return members(client, args, (project, Some(name)), 5, &format!("`{name}`")).await;
        }
        // Its secrets, each with what is handed it: processes, services and agents.
        Some("secrets") => {
            let path = format!("/api/projects/{}/environments/{}/secrets", encode(project), encode(name));
            let read = client.get(&path).await?;
            show(client, &read, || secrets_said(name, &read));
            return Ok(());
        }
        Some("builder") => return builder(client, args, project, name, &at).await,
        Some(other) => {
            return Err(format!(
                "`{other}` is not something done to an environment: add, remove, set, unset, agents, deploy, \
                 builder, approve, branches, members, secrets or run (`{} help environments`)",
                brand::CLI
            ));
        }
    };
    show(client, &answered, || said(&answered));
    Ok(())
}

/// `members [add|remove <who>…|--none]` of the page (`of` its project and no environment) or of one environment:
/// who it is kept to, each by name; `--none` opens it.
async fn members(
    client: &Client,
    args: &Args,
    of: (&str, Option<&str>),
    from: usize,
    what: &str,
) -> Result<(), String> {
    let (project, environment) = of;
    let at = match environment {
        None => format!("/api/projects/{}/environments", encode(project)),
        Some(name) => format!("/api/projects/{}/environments/{}", encode(project), encode(name)),
    };
    let at = at.as_str();
    let body = match (args.word(from), args.has("none")) {
        (None, false) => {
            let read = client.get(at).await?;
            let listed: Vec<&str> =
                read["members"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            show(client, &read["members"], || match listed.is_empty() {
                true => format!("{what} are open to whoever may read the project"),
                false => format!("{what} are kept to {}", listed.join(", ")),
            });
            return Ok(());
        }
        (None, true) => json!({ "members": [] }),
        (Some(way @ ("add" | "remove")), false) => {
            let who = args.words_from(from + 1);
            if who.is_empty() {
                return Err(format!(
                    "say whom to {way}: a person by their name or email, or an agent by its name"
                ));
            }
            json!({ way: who })
        }
        _ => return Err("say `add <who>…`, `remove <who>…`, or `--none` to open it to everybody".to_string()),
    };
    // Each path written where it is sent, so that what sends it is plain to read.
    let path = match environment {
        None => format!("/api/projects/{}/environments/members", encode(project)),
        Some(name) => format!("/api/projects/{}/environments/{}/members", encode(project), encode(name)),
    };
    let said = client.call(Method::PUT, &path, Some(body)).await?;
    let now = if said["members"].is_array() { &said["members"] } else { &said["environment"]["members"] };
    let listed: Vec<&str> = now.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    show(client, &said, || match listed.is_empty() {
        true => format!("{what}: open to whoever may read the project"),
        false => format!("{what}: kept to {}", listed.join(", ")),
    });
    Ok(())
}

/// `builder [<name>|--none]` and `builder new <shape> <name> K=V…`: how an
/// environment is built and run, chosen among the project's builders or
/// made from a shape (`help environments`).
async fn builder(client: &Client, args: &Args, project: &str, name: &str, at: &str) -> Result<(), String> {
    let builders = format!("/api/projects/{}/builders", encode(project));
    let answered = match (args.word(5), args.has("none")) {
        (None, false) => {
            let read = client.get(&builders).await?;
            show(client, &read, || {
                let mut rows: Vec<Vec<String>> = list(&read["builders"])
                    .iter()
                    .map(|one| vec![text(one, "name").to_string(), text(one, "description").to_string()])
                    .collect();
                rows.extend(
                    list(&read["shapes"]).iter().map(|one| {
                        vec![format!("new {}", text(one, "shape")), text(one, "title").to_string()]
                    }),
                );
                table(&rows)
            });
            return Ok(());
        }
        (None, true) => {
            client.call(Method::PUT, &format!("{at}/deploy"), Some(json!({ "blueprint": null }))).await?
        }
        (Some("new"), _) => {
            let shape = args.need(6, "the shape: command, service, site or image")?;
            let called = args.need(7, "the builder's name")?;
            let mut fields = serde_json::Map::new();
            for pair in args.words_from(8) {
                let (field, value) = pair
                    .split_once('=')
                    .ok_or_else(|| format!("`{pair}` is not a field and its value: FIELD=value"))?;
                fields.insert(field.to_string(), json!(value));
            }
            let body = json!({ "shape": shape, "name": called, "fields": fields, "environment": name });
            let made = client.post(&builders, body).await?;
            show(client, &made, || format!("`{called}` is made, and is how `{name}` is built and run"));
            return Ok(());
        }
        (Some(chosen), _) => {
            client.call(Method::PUT, &format!("{at}/deploy"), Some(json!({ "blueprint": chosen }))).await?
        }
    };
    show(client, &answered["environment"], || said(&answered["environment"]));
    Ok(())
}

/// Whether what is set is handed to agents: `--agents`, `--not`, or as it was.
fn marked(args: &Args) -> Value {
    match (args.has("agents"), args.has("not")) {
        (true, _) => json!(true),
        (false, true) => json!(false),
        _ => Value::Null,
    }
}

/// An environment as a terminal prints it: its name, then each variable.
fn said(environment: &Value) -> String {
    let mut lines = vec![format!("{} (made by {})", text(environment, "name"), text(environment, "by_name"))];
    if let Some(deploy) = environment["deploy"].as_str() {
        lines.push(format!("  built by {deploy}"));
    }
    let members: Vec<&str> =
        environment["members"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if !members.is_empty() {
        lines.push(format!("  kept to {}", members.join(", ")));
    }
    let approve: Vec<&str> =
        environment["rules"]["approve"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if !approve.is_empty() {
        lines.push(format!("  approved by {}", approve.join(", ")));
    }
    let branches: Vec<&str> =
        environment["rules"]["branches"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if !branches.is_empty() {
        lines.push(format!("  runs {} alone", branches.join(", ")));
    }
    if environment["last"].is_object() {
        lines.push(format!("  last run: {}", last_run(environment)));
    }
    match environment["vars"].as_object().filter(|vars| !vars.is_empty()) {
        None => lines.push("  no variables".to_string()),
        Some(vars) => {
            let rows: Vec<Vec<String>> = vars
                .iter()
                .map(|(name, var)| {
                    let value = match &var["value"] {
                        Value::String(text) => text.clone(),
                        other => other.to_string(),
                    };
                    let agents = if var["agents"] == true { "for agents" } else { "" };
                    vec![format!("  {name}"), value, agents.to_string()]
                })
                .collect();
            lines.push(table(&rows));
        }
    }
    lines.join("\n")
}

/// What an environment last ran, as the daemon says it (`environments::last`),
/// with when beside it where it says when: the same words the page says.
fn last_run(environment: &Value) -> String {
    let last = &environment["last"];
    match last["at"].as_i64() {
        Some(at) => format!("{}, {}", text(last, "said"), crate::client::ago(crate::client::now_ms(), at)),
        None => text(last, "said").to_string(),
    }
}

/// `project branches <project> [--fetch]`: the branches of a project's
/// repository, local and as each remote holds them; with `--fetch` its
/// remotes are asked what they have now first, which is the network.
pub async fn branches(client: &Client, args: &Args) -> Result<(), String> {
    let fetch = args.has("fetch");
    let project = args.need(2, "the project")?;
    let base = format!("/api/projects/{}/branches", encode(project));
    if fetch {
        let fetched = client.post(&format!("{base}/fetch"), json!({})).await?;
        eprintln!("{}", text(&fetched, "said"));
    }
    let listed = client.get(&base).await?;
    show(client, &listed, || {
        if listed["repository"] == false {
            return text(&listed, "said").to_string();
        }
        let rows: Vec<Vec<String>> = list(&listed["branches"])
            .iter()
            .map(|branch| {
                let commit: String = text(branch, "commit").chars().take(10).collect();
                vec![text(branch, "name").to_string(), commit, text(branch, "subject").to_string()]
            })
            .collect();
        if rows.is_empty() {
            format!("`{project}` has no branch yet: nothing is committed")
        } else {
            table(&rows)
        }
    });
    Ok(())
}

/// An environment's secrets, each with whether it is set and what it is handed to.
fn secrets_said(name: &str, read: &Value) -> String {
    let secrets = read["secrets"].as_array().cloned().unwrap_or_default();
    if secrets.is_empty() {
        return format!("`{name}` keeps no secrets");
    }
    let names = |list: &Value| -> String {
        let named: Vec<String> = list
            .as_array()
            .into_iter()
            .flatten()
            .map(|one| one["key"].as_str().or_else(|| one["name"].as_str()).unwrap_or_default().to_string())
            .collect();
        if named.is_empty() { "-".to_string() } else { named.join(", ") }
    };
    let mut rows = vec![["secret", "set", "processes", "services", "agents"].map(str::to_string).to_vec()];
    rows.extend(secrets.iter().map(|one| {
        let named = &one["named"];
        vec![
            text(one, "name").to_string(),
            if one["kept"] == true { "set" } else { "not set" }.to_string(),
            names(&named["instances"]),
            names(&named["services"]),
            names(&named["agents"]),
        ]
    }));
    table(&rows)
}
