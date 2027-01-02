//! Commands about the daemon itself, signing in, projects, behaviours,
//! instances and runs.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, ago, encode, now_ms, table};
// What every command prints and asks with came out of this file into `commanded` with half the commands (card
// 1134), and is offered here under the names it had.
pub use commanded::shown::{ask, given_or_ask, list, plain, project_of, show, step_rows, text};

/// Stops the daemon, however it was started: by `up`, or by the desktop app
/// on someone's behalf.
pub async fn down(client: &Client, args: &Args) -> Result<(), String> {
    let at = json!({ "at": args.value("at"), "of": args.value("of") });
    let (drain, within) = (args.has("drain"), args.value("within"));
    if args.value("of").is_some() && args.value("at").is_none() {
        return Err("`--of` says which blueprint the step of `--at` is a step of: name the step too".into());
    }
    match (drain, within.is_some(), args.value("at").is_some()) {
        (true, _, true) => {
            return Err("`--drain` stops once what is in hand is done, and `--at` at a step: say one".into());
        }
        (false, true, _) => {
            return Err("`--within` says how long `--drain` waits at most: say `--drain` too".into());
        }
        (true, ..) => return crate::drained::down(client, within).await,
        _ => {}
    }
    match client.post("/api/system/stop", at).await {
        Ok(answer) => {
            show(client, &answer, || match answer["at"].as_str() {
                Some(step) => format!(
                    "the daemon will stop as a step called `{step}`{} begins, keeping nothing said after that; \
                     `{} up` then goes on from there",
                    answer["of"].as_str().map(|of| format!(" of {of}")).unwrap_or_default(),
                    brand::CLI
                ),
                None => format!(
                    "the daemon is stopping; what it runs is left running, and `{} up` picks it up again",
                    brand::CLI
                ),
            });
            // Stopped at once, and not at a step: over when the daemon has gone (`gone`).
            match answer["at"].as_str() {
                Some(_) => Ok(()),
                None => crate::gone::waited(client, &answer).await,
            }
        }
        // Already what was wanted.
        Err(error) if error.starts_with("nothing is answering") => {
            println!("nothing is running at {}", client.url);
            Ok(())
        }
        Err(error) => Err(error),
    }
}

/// Which program a daemon says it is, in words: a copy on its own, or one
/// run from the checkout it was built in. Nothing for a daemon that does
/// not say.
fn runs_from(meta: &Value) -> Option<&'static str> {
    match meta["runs_from"].as_str() {
        Some("installed") => Some("A copy on its own: it changes only when it is replaced."),
        Some("checkout") => Some("Run from its checkout: what is built or edited there is what this runs."),
        _ => None,
    }
}

/// What a daemon that serves no client says of it: the product ships none, and the command line does everything.
fn no_client(meta: &Value) -> Option<String> {
    (meta["serves_client"] == false).then(|| {
        format!(
            "It serves no client: the product ships none, and `{}` does everything a client would. To use one, put the \
             client beside its repository and install again (`{} help client`).",
            brand::CLI,
            brand::CLI
        )
    })
}

/// What a daemon still taking up what it was doing as it started says of
/// how far it has come (`api::resuming`): nothing of one that is not.
fn taking_up(meta: &Value) -> Option<String> {
    meta["taking_up"]["says"].as_str().map(str::to_string)
}

pub async fn status(client: &Client) -> Result<(), String> {
    let meta = client.get("/api/meta").await?;
    // Which factory this is, said first, for the ones that have a name:
    // the same commands do the same things to whichever one answers.
    let named = meta["profile"].as_str().or(meta["environment"].as_str());
    let (environment, to) = match named {
        Some(name) => (format!(" ({name})"), format!("{} --profile {name}", brand::CLI)),
        None => (String::new(), brand::CLI.to_string()),
    };
    if meta["needs_setup"] == true {
        show(client, &meta, || {
            format!(
                "{} {}{environment} is running on {} and has no owner yet.\n{}Make the first account with `{to} register`, or open {}.",
                text(&meta, "name"),
                text(&meta, "version"),
                text(&meta, "device"),
                runs_from(&meta).map(|said| format!("{said}\n")).unwrap_or_default(),
                client.url
            )
        });
        return Ok(());
    }
    if !client.signed_in() {
        show(client, &meta, || {
            format!(
                "{}{environment} is running on {}. Sign in with `{to} login`.{}",
                text(&meta, "name"),
                text(&meta, "device"),
                taking_up(&meta).map(|said| format!("\n{said}")).unwrap_or_default(),
            )
        });
        return Ok(());
    }
    let fleet = client.get("/api/fleet").await?;
    // What every page says across its top (a copy of another factory), and a daemon draining to stop, first.
    let draining = crate::drained::first(client, &meta).await;
    show(client, &fleet, || {
        let resources = &fleet["device"]["resources"];
        let mut lines = vec![format!(
            "{} {}{environment} on {} ({} CPUs, {} MB free of {} MB, load {})",
            text(&meta, "name"),
            text(&meta, "version"),
            text(&fleet["device"], "name"),
            resources["cpus"],
            resources["free_mem_mb"],
            resources["total_mem_mb"],
            resources["load1"].as_f64().map_or("unknown".to_string(), |load| format!("{load:.1}")),
        )];
        lines.extend(runs_from(&meta).map(str::to_string));
        if let Some(data) = fleet["device"]["data"].as_str() {
            lines.push(format!("Data in {data}"));
        }
        lines.extend(no_client(&meta));
        // A daemon that has just started, still taking up what it was doing.
        lines.extend(taking_up(&meta));
        lines.extend(meta["started"]["says"].as_str().map(str::to_string));
        lines.extend(draining.clone());
        // What another installation sees this one prove, when the two link.
        if let Some(id) = fleet["device"]["id"].as_str() {
            lines.push(format!("To a device or a hub it links with, it is {id}."));
        }
        let count = |key: &str| list(&fleet[key]).len();
        lines.push(format!(
            "{} live instances, {} services, {} routers, {} agents",
            count("instances"),
            count("services"),
            count("routers"),
            list(&fleet["agents"]).iter().filter(|agent| agent["active"] == true).count()
        ));
        // Whether an agent's program is kept to its work here, and which are not.
        let walls = &fleet["device"]["walls"];
        let open: Vec<&str> = list(&fleet["agents"])
            .iter()
            // The built-in assistant has no program to keep in, and
            // one the factory does not start has none here.
            .filter(|agent| agent["active"] == true && agent["wall"] != true)
            .filter(|agent| agent["adapter"] != "builtin" && agent["adapter"] != agents::EXTERNAL)
            .map(|agent| text(agent, "name"))
            .collect();
        if walls["open"] == true {
            lines.push(
                "It was started holding no walls: every agent's program sees this device as whoever runs the daemon does."
                    .to_string(),
            );
        } else if let Some(why) = walls["why"].as_str() {
            lines.push(format!(
                "No wall can be held here: {why}. An agent that has one is not started (`{} help wall`).",
                brand::CLI
            ));
        } else if walls["held"] == true && !open.is_empty() {
            lines.push(format!(
                "Walls are held here, and {} with none: {} (`{} help wall`).",
                if open.len() == 1 { "1 agent works" } else { "some agents work" },
                open.join(", "),
                brand::CLI
            ));
        } else if walls["held"] == true {
            lines.push(
                "Walls are held here: an agent's program is shown its work and little else.".to_string(),
            );
        }
        // Whether the factory's own git is kept to the repository it writes in: said where it is not, with why where the
        // line before has not said that already.
        if walls["git"]["held"] == false {
            let why = walls["git"]["why"].as_str().filter(|_| walls["held"] == true);
            lines.push(format!(
                "The daemon's git writes behind no wall here{}: it looks for links in the repository before it writes, \
                 and nothing more keeps it there (`{} help wall`).",
                why.map(|why| format!(" ({why})")).unwrap_or_default(),
                brand::CLI
            ));
        }
        // A git too old to be kept out of a repository inside a worktree, or that did not say which it is.
        lines.extend(fleet["device"]["git"]["says"].as_str().map(str::to_string));
        if fleet["device"]["runs"] == "nothing" {
            lines.push(format!(
                "It runs no programs on this machine (`--runs nothing`): each is refused, or a step's sent to a linked \
                 device (`{} device programs`).",
                brand::CLI
            ));
        }
        let behind: Vec<&str> =
            list(&fleet["device"]["packages_behind"]).iter().filter_map(Value::as_str).collect();
        if !behind.is_empty() {
            lines.push(format!(
                "Installed packages that are not the ones that came with this installation: {} (`{} package list`).",
                behind.join(", "),
                brand::CLI
            ));
        }
        for service in list(&fleet["services"]) {
            lines.push(format!(
                "  service {}  {}  port {}",
                text(service, "name"),
                text(service, "status"),
                service["port"]
            ));
        }
        lines.join("\n")
    });
    Ok(())
}

pub async fn logout(client: &Client, args: &Args) -> Result<(), String> {
    // Everywhere: every session of whoever this is, wherever it was begun.
    // That is asked as whoever is signed in, and so it can be refused.
    if args.has("everywhere") {
        let ended = client.post("/api/auth/logout", json!({ "everywhere": true })).await?;
        client.forget_session();
        let keys = match ended["keys"].as_u64().unwrap_or(0) {
            0 => String::new(),
            many => format!(
                "\n{many} of your keys still work: a key is no session. `{0} keys` lists them, and `{0} key revoke <id>` withdraws one.",
                brand::CLI
            ),
        };
        println!("Signed out everywhere: {} sessions ended.{keys}", ended["sessions"].as_u64().unwrap_or(0));
        return Ok(());
    }
    let _ = client.post("/api/auth/logout", json!({})).await;
    client.forget_session();
    println!("Signed out.");
    Ok(())
}

pub async fn whoami(client: &Client) -> Result<(), String> {
    let me = client.get("/api/me").await?;
    show(client, &me, || {
        let scopes: Vec<&str> = list(&me["principal"]["scopes"]).iter().filter_map(Value::as_str).collect();
        let mut said = format!(
            "{} ({})\nmay: {}",
            text(&me["principal"], "name"),
            text(&me, "actor"),
            scopes.join(", ")
        );
        // What is held only while elevated, and whether it is now.
        let back: Vec<&str> = list(&me["principal"]["held_back"]).iter().filter_map(Value::as_str).collect();
        match crate::elevated::said(&me) {
            Some(elevated) => said.push_str(&format!("\n{elevated}")),
            None if !back.is_empty() => {
                said.push_str(&format!("\nonce elevated: {} (`{} elevate`)", back.join(", "), brand::CLI))
            }
            None => {}
        }
        said
    });
    Ok(())
}

/// Who made a project, when and through which door, as `project list --who` says it: what was not kept of one made
/// before it was, said so.
fn made(project: &Value) -> String {
    let when = project["created"].as_i64().map(kernel::flags::moment_of).unwrap_or_default();
    match (text(project, "made_by"), text(project, "made_through")) {
        ("", _) => format!("made {when}, by whom not kept"),
        (by, "") => format!("made {when} by {by}"),
        (by, door) => format!("made {when} by {by}, through {door}"),
    }
}

pub async fn project(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        None | Some("list") => {
            // With who made each, when, and through which door (card 1462): read before anything is asked.
            let who = args.has("who");
            let projects = client.get("/api/projects").await?;
            show(client, &projects, || {
                let rows: Vec<Vec<String>> = list(&projects["projects"])
                    .iter()
                    .map(|project| {
                        let mut row = vec![
                            text(project, "id").into(),
                            text(project, "name").into(),
                            text(project, "path").into(),
                            // Said only of one that is not: a folder taken
                            // up as it stood, whose own files do not stand
                            // in for the behaviours that ship.
                            if project["trusted"] == false { "not trusted" } else { "" }.into(),
                        ];
                        if who {
                            row.push(made(project));
                        }
                        row
                    })
                    .collect();
                if rows.is_empty() {
                    return format!("no projects yet; `{} project create <name>`", brand::CLI);
                }
                let mut lines = vec![table(&rows)];
                // One made over another of its id, which is said only to whoever opens everything.
                for project in
                    list(&projects["projects"]).iter().filter(|project| who && project["mixed"].is_object())
                {
                    lines.push(format!("{}: {}.", text(project, "id"), text(&project["mixed"], "said")));
                }
                lines.join("\n")
            });
        }
        Some("environment" | "environments") => return crate::environs::run(client, args).await,
        Some("add") => return commanded::setupkept::project_add(client, args).await,
        Some("branches") => return crate::environs::branches(client, args).await,
        Some("git") => return crate::gitseen::run(client, args).await,
        Some("brief" | "interview" | "team" | "workspace" | "build" | "mode") => {
            return crate::begunsteps::run(client, args).await;
        }
        Some("create") => {
            // A setup the factory keeps, by its name, in the place of its default.
            let setup = args.value("setup");
            let name = args.rest(2);
            if name.is_empty() {
                return Err("missing the project's name".into());
            }
            // A project is added with what one starts with unless it is to
            // be bare, or to be without some of it. What there is to start
            // with is the daemon's to say, so nothing here names any of it.
            let bare = args.has("bare");
            let without = args.values("without");
            // And with what it is not given unless said.
            let with = args.values("with");
            let (path, workspace) = (args.value("path"), args.value("workspace"));
            // A channel there is for its fleet to report in, in the place of one of its own.
            let channel = args.value("channel");
            let set_up = match (bare, without.is_empty() && with.is_empty() && setup.is_none()) {
                (true, true) => json!(false),
                (true, false) => {
                    return Err(
                        "`--bare` is the project alone, with none of what one starts with: say one or the other"
                            .into(),
                    );
                }
                (false, true) => json!(true),
                (false, false) if without.is_empty() && with.is_empty() => json!({ "setup": setup }),
                (false, false) => {
                    let read = match &setup {
                        Some(setup) => {
                            client.get(&format!("/api/setups/{}", encode(setup))).await?["rows"].clone()
                        }
                        None => client.get("/api/meta").await?["project_starts"].clone(),
                    };
                    let starts = list(&read);
                    let known: Vec<&str> = starts.iter().map(|start| text(start, "name")).collect();
                    if let Some(unknown) = without.iter().find(|name| !known.contains(name)) {
                        return Err(format!(
                            "`{unknown}` is nothing a project starts with, so there is nothing to leave out. It may be without: {}",
                            known.join(", ")
                        ));
                    }
                    if let Some(unknown) = with.iter().find(|name| !known.contains(name)) {
                        return Err(format!(
                            "`{unknown}` is nothing a project starts with. It may be with: {}",
                            known.join(", ")
                        ));
                    }
                    let kept: Vec<&str> = starts
                        .iter()
                        .filter(|start| start["on"] == true || with.contains(&text(start, "name")))
                        .map(|start| text(start, "name"))
                        .filter(|name| !without.contains(name))
                        .collect();
                    match setup {
                        Some(setup) => json!({ "setup": setup, "rows": kept }),
                        None => json!(kept),
                    }
                }
            };
            if bare && channel.is_some() {
                return Err("`--channel` is where the project's fleet reports, and `--bare` gives it none: say one or \
                            the other"
                    .into());
            }
            let body = json!({
                "name": name, "path": path, "set_up": set_up, "workspace": workspace, "channel": channel,
            });
            let project = client.post("/api/projects", body).await?;
            let tree = client.get(&format!("/api/projects/{}/tree", text(&project, "id"))).await?;
            show(client, &project, || {
                let files: Vec<&str> = list(&tree["entries"])
                    .iter()
                    .filter(|e| e["dir"] == false)
                    .map(|e| text(e, "path"))
                    .collect();
                let kind = if project["brownfield"] == true { "adopted as it is" } else { "created" };
                // What was already in the folder was written by somebody
                // else, and does not get to say what `std/board` means here
                // until the owner says it may.
                let trust = if project["trusted"] == false {
                    format!(
                        "\nIt is not trusted, since its folder was there before it: `{} project trust {}`",
                        brand::CLI,
                        text(&project, "id")
                    )
                } else {
                    String::new()
                };
                format!(
                    "project `{}` {kind} at {}{}{trust}\n{}",
                    text(&project, "id"),
                    text(&project, "path"),
                    crate::created::given(&project, bare),
                    files.join("\n")
                )
            });
        }
        Some(word @ ("trust" | "distrust")) => {
            let id = args.need(2, "which project")?;
            let trusted = word == "trust";
            let project =
                client.post(&format!("/api/projects/{id}/trust"), json!({ "trusted": trusted })).await?;
            show(client, &project, || {
                if trusted { format!("`{id}` is trusted") } else { format!("`{id}` is not trusted") }
            });
        }
        Some("rename") => {
            let id = args.need(2, "which project")?;
            let name = args.words_from(3).join(" ");
            let new_id = args.value("id");
            if name.trim().is_empty() && new_id.is_none() {
                return Err(format!(
                    "say what `{id}` is to be called: `{cli} project rename {id} <name>`, and `--id <new-id>` for \
                     another id as well",
                    cli = brand::CLI
                ));
            }
            let mut body = json!({});
            if !name.trim().is_empty() {
                body["name"] = json!(name);
            }
            if let Some(new_id) = new_id {
                body["id"] = json!(new_id);
                body["move_folder"] = json!(args.has("move-folder"));
            }
            let project =
                client.call(reqwest::Method::PATCH, &format!("/api/projects/{id}"), Some(body)).await?;
            show(client, &project, || {
                let called = format!("`{id}` is called {}", text(&project, "name"));
                match project.get("id_change") {
                    Some(change) => {
                        let mut said = match name.trim().is_empty() {
                            true => text(change, "said").to_string(),
                            false => format!("{called}. {}", text(change, "said")),
                        };
                        if let Some(folder) = change["folder"].as_str() {
                            said.push_str(&format!("\n{folder}"));
                        }
                        if change["moved"].is_object() {
                            said.push_str(&format!("\nIts folder is now at {}.", text(&project, "path")));
                        }
                        said
                    }
                    None => format!("{called} now; its id is as it was"),
                }
            });
        }
        Some("aliases") => {
            let listed = match args.value("days") {
                Some(days) => {
                    let days: u32 = days.parse().map_err(|_| {
                        format!("`--days` is a whole number of days, and `{days}` is not one")
                    })?;
                    client
                        .call(reqwest::Method::PUT, "/api/project-aliases", Some(json!({ "days": days })))
                        .await?
                }
                None => client.get("/api/project-aliases").await?,
            };
            show(client, &listed, || {
                let days = listed["days"].as_u64().unwrap_or_default();
                let mut lines =
                    vec![format!("An id a project had answers for it for {days} days after it was changed.")];
                for alias in list(&listed["aliases"]) {
                    let until = alias["until"].as_i64().unwrap_or_default();
                    let answers = if alias["answers"] == true { "answers until" } else { "answered until" };
                    lines.push(format!(
                        "{} is {} now ({answers} {})",
                        text(alias, "alias"),
                        text(alias, "project"),
                        kernel::flags::day_of(until)
                    ));
                }
                lines.join("\n")
            });
        }
        Some("move") => {
            let id = args.need(2, "which project")?;
            let to = args.need(3, "where its folder is to go")?;
            let to = whole_from_here(to)?;
            let moved = client
                .post(&format!("/api/projects/{id}/move"), json!({ "to": to.to_string_lossy() }))
                .await?;
            show(client, &moved, || text(&moved, "said").to_string());
        }
        Some("place") => {
            let id = args.need(2, "which project")?;
            let (under, group, top) = (args.value("under"), args.value("group"), args.has("top"));
            let body = match (under, group, top) {
                (Some(under), None, false) => json!({ "under": under }),
                (None, Some(group), false) => json!({ "group": group }),
                (None, None, true) => json!({}),
                _ => {
                    return Err(format!(
                        "say one place for `{id}`: `--under <project>`, `--group <name>` or `--top` \
                         (`{} help project`)",
                        brand::CLI
                    ));
                }
            };
            let placed = client.post(&format!("/api/projects/{id}/place"), body).await?;
            show(client, &placed, || {
                let (under, group) = (text(&placed, "under"), text(&placed, "group"));
                let at = match (under.is_empty(), group.is_empty()) {
                    (false, _) => format!("under `{under}`"),
                    (true, false) => format!("in the group {group}"),
                    (true, true) => "at the top".to_string(),
                };
                format!("`{id}` is drawn {at} in the side panel, for everybody; its folder is where it was")
            });
        }
        Some("outline") => crate::outlined::outline(client, args).await?,
        Some("tree") => {
            let tree = client.get(&format!("/api/projects/{}/tree", args.need(2, "the project")?)).await?;
            show(client, &tree, || {
                list(&tree["entries"])
                    .iter()
                    .map(|entry| {
                        format!("{}{}", text(entry, "path"), if entry["dir"] == true { "/" } else { "" })
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            });
        }
        Some("scan") => {
            let found = client
                .post(&format!("/api/projects/{}/scan", args.need(2, "the project")?), json!({}))
                .await?;
            show(client, &found, || {
                let changes = list(&found["changes"]);
                if changes.is_empty() {
                    return "nothing changed".to_string();
                }
                changes
                    .iter()
                    .map(|change| format!("{:<9}{}", text(change, "change"), text(change, "path")))
                    .collect::<Vec<_>>()
                    .join("\n")
            });
        }
        Some("forget") => {
            let id = args.need(2, "the project")?;
            let gone = client.call(reqwest::Method::DELETE, &format!("/api/projects/{id}"), None).await?;
            show(client, &gone, || {
                let mut said = vec![match gone["trash"].as_str() {
                    Some(trash) => format!(
                        "forgot `{id}`, into the Trash as `{trash}`; its files are where they were, and `{cli} trash restore {trash}` gives it back",
                        cli = brand::CLI
                    ),
                    None => format!("forgot `{id}`; its files are where they were"),
                }];
                said.extend(crate::removed::still_running(&gone["running"]));
                said.join("\n")
            });
        }
        Some("remove") => return crate::removed::project(client, args).await,
        Some(other) => {
            return Err(format!(
                "`project {other}` is not a command; try list, create, add, tree, scan, move, forget or remove"
            ));
        }
    }
    Ok(())
}

/// A folder said on the command line, as a whole path: from where this
/// is run, where it is said from there, with `.` and `..` worked out as
/// they are written, since what is there is the daemon's to look at.
fn whole_from_here(said: &str) -> Result<std::path::PathBuf, String> {
    use std::path::Component;
    let here =
        std::env::current_dir().map_err(|err| format!("where this is run from is not known: {err}"))?;
    let mut whole = std::path::PathBuf::new();
    for part in here.join(said).components() {
        match part {
            Component::ParentDir => {
                whole.pop();
            }
            Component::CurDir => {}
            other => whole.push(other),
        }
    }
    Ok(whole)
}

pub async fn fleet(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        Some("init") => {
            let project =
                args.word(2).map(str::to_string).or_else(|| std::env::var(brand::env_var("PROJECT")).ok());
            let project = project.ok_or("missing the project")?;
            let entry = client.post(&format!("/api/projects/{project}/fleet"), json!({})).await?;
            show(client, &entry, || {
                let came = match entry["there"].as_bool() {
                    Some(true) => "already has its fleet",
                    _ => "has its fleet",
                };
                format!(
                    "`{project}` {came}: who works it is its rows (`{cli} record list {project} agents`, \
                     `{cli} record list {project} stages`), and where it reports, what it sends where and \
                     how it merges are its settings (`{cli} apply std/fleet --project {project}` with them)",
                    cli = brand::CLI
                )
            });
            Ok(())
        }
        Some("channel") => crate::created::reports(client, args).await,
        None | Some("status") => status(client).await,
        Some(other) => Err(format!("`fleet {other}` is not a command; try `fleet init <project>`")),
    }
}

pub async fn apply(client: &Client, args: &Args) -> Result<(), String> {
    // An instance that is there, applied again as it is, with what it was
    // started with; with `--take`, by what its behaviour's name finds now.
    if let Some(process) = args.value("process") {
        let mut body =
            json!({ "force": args.has("force"), "wait": !args.has("no-wait"), "take": args.has("take") });
        // Settings changed, each over what it has (`--param key=value`).
        for pair in args.values("param") {
            let (key, value) =
                pair.split_once('=').ok_or_else(|| format!("`--param {pair}` should be `key=value`"))?;
            body["params"][key] =
                serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_string()));
        }
        let applied = client.post(&format!("/api/processes/{}/apply", encode(process)), body).await?;
        return crate::applied::applied_as(client, &applied);
    }
    let target = args.need(1, "the name of a blueprint, or `--process <id>`")?;
    let mut params = serde_json::Map::new();
    for pair in args.values("param") {
        let (key, value) =
            pair.split_once('=').ok_or_else(|| format!("`--param {pair}` should be `key=value`"))?;
        params.insert(
            key.to_string(),
            serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_string())),
        );
    }
    let mut labels = serde_json::Map::new();
    for pair in args.values("label") {
        let (name, value) =
            pair.split_once('=').ok_or_else(|| format!("`--label {pair}` should be `name=value`"))?;
        labels.insert(name.to_string(), Value::String(value.to_string()));
    }
    let body = json!({
        "project": project_of(args),
        "params": params,
        "labels": labels,
        "key": args.value("key"),
        "environment": args.value("environment"),
        "force": args.has("force"),
        "wait": !args.has("no-wait"),
        "blueprint": target,
    });
    // A file is no behaviour: one of your own is loaded first, then applied by its name.
    if brand::is_text_path(target) || target.starts_with(['.', '/', '~']) || target.contains('\\') {
        return Err(format!(
            "`{target}` is a file, and a file is not applied: name a blueprint (`{} blueprint \
             list`), or load one of your own as JavaScript (`{} blueprint load`)",
            brand::CLI,
            brand::CLI
        ));
    }
    let applied = client.post("/api/apply", body).await?;
    crate::applied::applied_as(client, &applied)
}

/// What an instance runs, in a few characters: the start of its
/// revision, and the version of its behaviour where it runs one.
fn text_of(process: &Value) -> String {
    let mut said = text(process, "revision").chars().take(8).collect::<String>();
    if let Some(version) = process["version"].as_str() {
        said.push_str(&format!(" v{version}"));
    }
    said
}

/// What an instance says beyond its row, each line set in under it: what
/// it says of itself beside its status.
fn said_under(process: &Value) -> Vec<String> {
    let said = process["error"].as_str();
    said.into_iter().flat_map(str::lines).map(|line| format!("    {line}")).collect()
}

pub async fn processes(client: &Client, args: &Args) -> Result<(), String> {
    let live = if args.has("all") { "" } else { "live=true&" };
    let project = project_of(args).map(|p| format!("project={}&", encode(&p))).unwrap_or_default();
    let limit = args.value("limit").unwrap_or("200");
    let label = args.value("label").map(|label| format!("label={}&", encode(label))).unwrap_or_default();
    let found = client.get(&format!("/api/processes?{live}{project}{label}limit={}", encode(limit))).await?;
    // A list cut at so many says so, under it, and not in what is printed as JSON.
    if found["more"] == true {
        let listed = list(&found["instances"]).len();
        eprintln!("There are more than these {listed}, the newest; `--limit` says how many are listed.");
    }
    show(client, &found, || {
        let now = now_ms();
        let rows: Vec<Vec<String>> = list(&found["instances"])
            .iter()
            .map(|i| {
                let parent = i["parent"].as_str().map_or(String::new(), |parent| format!("in {parent}"));
                // Under which of its project's environments, where it is under one.
                let under = i["environment"].as_str().filter(|under| !under.is_empty());
                let parent = match under {
                    Some(under) => format!("under {under} {parent}").trim_end().to_string(),
                    None => parent,
                };
                vec![
                    text(i, "id").into(),
                    // What it is called for what it does (Build times), then the blueprint that does it (card 901).
                    text(i, "process_name").into(),
                    text(i, "blueprint").into(),
                    text(i, "key").into(),
                    text(i, "status").into(),
                    text_of(i),
                    ago(now, i["updated"].as_i64().unwrap_or(now)),
                    parent,
                    list(&i["labels"]).iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" "),
                ]
            })
            .collect();
        if rows.is_empty() {
            return "nothing is running".to_string();
        }
        let lines = table(&rows);
        let under = list(&found["instances"]).iter().map(said_under);
        let lines =
            lines.lines().zip(under).flat_map(|(row, under)| std::iter::once(row.to_string()).chain(under));
        let hearing = crate::applied::hearing_every_project(list(&found["instances"]));
        lines.chain(hearing).collect::<Vec<_>>().join("\n")
    });
    Ok(())
}

pub async fn process(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        Some("versions") => return commanded::stepped::versions(client, args).await,
        Some("steps") => return commanded::stepped::steps(client, args).await,
        _ => {}
    }
    // `process label <id> +ready -pipeline`: labels added and taken away.
    if args.word(1) == Some("label") {
        let id = args.need(2, "the process's id")?;
        let words = args.words_from(3);
        let of =
            |sign: char| -> Vec<&str> { words.iter().filter_map(|one| one.strip_prefix(sign)).collect() };
        let body = json!({ "add": of('+'), "remove": of('-') });
        let said = client
            .call(reqwest::Method::PUT, &format!("/api/processes/{}/labels", encode(id)), Some(body))
            .await?;
        let labels: Vec<&str> = list(&said["labels"]).iter().filter_map(Value::as_str).collect();
        show(client, &said, || {
            format!("{id}: {}", if labels.is_empty() { "no labels".into() } else { labels.join(" ") })
        });
        return Ok(());
    }
    let found = client.get(&format!("/api/processes/{}", args.need(1, "the process's id")?)).await?;
    show(client, &found, || {
        let i = &found["instance"];
        let mut lines = vec![format!(
            "{} {}: {} ({}) {}",
            text(i, "id"),
            text(i, "process_name"),
            text(i, "blueprint"),
            text(i, "key"),
            text(i, "status")
        )];
        // An instance of a behaviour says what the behaviour does, where a
        // text's says which text it runs.
        match found["blueprint"].is_object() {
            true => lines.extend(crate::behaved::said_of(&found["blueprint"])),
            false => lines.push(format!("  text {}", text_of(i))),
        }
        lines.extend(said_under(i));
        if crate::applied::hears_every_project(i) {
            lines.push(format!("  hears {}", crate::applied::HEARS_EVERY_PROJECT));
        }
        lines.push(format!("  params {}  state {}", i["params"], i["state"]));
        if !list(&i["holds"]).is_empty() {
            lines.push(format!("  holds {}", i["holds"]));
        }
        for child in list(&found["children"]) {
            lines.push(format!(
                "  child {} {} {}",
                text(child, "id"),
                text(child, "blueprint"),
                text(child, "status")
            ));
        }
        for run in list(&found["runs"]).iter().take(8) {
            lines.push(format!("  run {} {} {}", text(run, "id"), text(run, "flow"), text(run, "status")));
        }
        lines.join("\n")
    });
    Ok(())
}

pub async fn stop(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(1, "the instance's id")?;
    client.post(&format!("/api/processes/{id}/stop"), json!({})).await?;
    println!("stopped {id}");
    Ok(())
}

/// What an argument says is written inside it, as lines: where each
/// thing is written, what kind of thing it is, and its sentence. In the
/// order the program itself writes them (`behaviour::Within::rows`).
fn inside(within: &Value, under: &str, rows: &mut Vec<Vec<String>>) {
    let mut row =
        |path: String, kind: &str, says: &str| rows.push(vec![format!("  {path}"), kind.into(), says.into()]);
    let under = match within["each"].as_str() {
        Some(each) => {
            row(format!("{under}*"), "each", each);
            format!("{under}*.")
        }
        None => under.to_string(),
    };
    for word in list(&within["words"]) {
        row(format!("{under}{}", text(word, "name")), "word", text(word, "help"));
    }
    for key in list(&within["keys"]) {
        let path = format!("{under}{}", text(key, "name"));
        row(path.clone(), text(key, "type"), text(key, "help"));
        for word in list(&key["words"]) {
            row(format!("{path}.{}", text(word, "name")), "word", text(word, "help"));
        }
    }
    for key in list(&within["keys"]) {
        inside(&key["within"], &format!("{under}{}.", text(key, "name")), rows);
    }
}

pub async fn actions(client: &Client, args: &Args) -> Result<(), String> {
    let catalog = client.get("/api/actions").await?;
    let all = list(&catalog["actions"]);
    match args.word(1) {
        None => show(client, &catalog, || {
            let rows: Vec<Vec<String>> = all
                .iter()
                .map(|action| vec![text(action, "name").into(), text(action, "summary").into()])
                .collect();
            table(&rows)
        }),
        Some(name) => {
            let action = all
                .iter()
                .find(|action| action["name"] == name)
                .ok_or_else(|| format!("there is no action called `{name}`"))?;
            show(client, action, || {
                let mut lines = vec![format!("{}: {}", name, text(action, "summary"))];
                if let Some(capability) = action["capability"].as_str() {
                    lines.push(format!("needs: {capability}"));
                }
                let rows: Vec<Vec<String>> = list(&action["args"])
                    .iter()
                    .map(|arg| {
                        let required = if arg["required"] == true { "required" } else { "" };
                        vec![
                            format!("  {}", text(arg, "name")),
                            text(arg, "type").into(),
                            required.into(),
                            text(arg, "help").into(),
                        ]
                    })
                    .collect();
                if !rows.is_empty() {
                    lines.push("with:".into());
                    lines.push(table(&rows));
                }
                // What an argument says is written inside it, a line for
                // each key and each word, by where it is written.
                for arg in list(&action["args"]) {
                    let mut rows = Vec::new();
                    inside(&arg["within"], "", &mut rows);
                    if !rows.is_empty() {
                        let name = text(arg, "name");
                        lines.push(format!("inside `{name}` (`*` is a name of your own choosing):"));
                        lines.push(table(&rows));
                    }
                }
                let outputs: Vec<Vec<String>> = list(&action["outputs"])
                    .iter()
                    .map(|output| {
                        vec![
                            format!("  {}", output[0].as_str().unwrap_or_default()),
                            output[1].as_str().unwrap_or_default().into(),
                        ]
                    })
                    .collect();
                if !outputs.is_empty() {
                    lines.push("returns:".into());
                    lines.push(table(&outputs));
                }
                lines.join("\n")
            });
        }
    }
    Ok(())
}
