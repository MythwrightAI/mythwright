//! Packages: what runs agents, beyond what is built in, and the
//! actions and behaviours that come with somebody else's product.

use std::path::Path;

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, table};
use crate::shown::{list, show, text};

/// The manifest's name inside a package's folder.
const MANIFEST: &str = "extension.yaml";

/// The behaviours a package brings, by name.
fn behaviours(extension: &Value) -> Vec<&str> {
    extension["blueprints"].as_array().into_iter().flatten().filter_map(Value::as_str).collect()
}

/// What a package's manifest still says of blueprints, which is passed over.
fn retired(extension: &Value) -> Vec<&str> {
    extension["retired"].as_array().into_iter().flatten().filter_map(Value::as_str).collect()
}

/// What a package's program may take of the environment of whoever runs
/// the daemon, as its manifest declares: said wherever the package is
/// added and listed, since nothing else of it reaches the program.
fn variables(extension: &Value) -> Option<String> {
    let names: Vec<&str> =
        extension["variables"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    (!names.is_empty()).then(|| format!("reads from your environment: {}", names.join(", ")))
}

/// The actions a package brings, each as it is described everywhere.
fn actions(extension: &Value) -> impl Iterator<Item = &Value> {
    extension["actions"].as_array().into_iter().flatten()
}

/// One action in a line: its name, what it takes (in brackets what may be
/// left out) and gives out, and what it does.
fn action_row(action: &Value) -> Vec<String> {
    let takes: Vec<String> = action["args"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|arg| {
            let name = text(arg, "name");
            if arg["required"] == true { name.to_string() } else { format!("[{name}]") }
        })
        .collect();
    let gives: Vec<&str> =
        action["outputs"].as_array().into_iter().flatten().filter_map(|output| output[0].as_str()).collect();
    let mut shape = takes.join(", ");
    if !gives.is_empty() {
        shape = format!("{shape} -> {}", gives.join(", ")).trim_start().to_string();
    }
    vec![format!("  {}", text(action, "name")), shape, text(action, "summary").to_string()]
}

/// The installed packages a listing says are not the ones of their names
/// that came with this installation.
fn behind(found: &Value) -> Vec<&str> {
    found["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|extension| extension["behind"] == true)
        .map(|extension| text(extension, "name"))
        .collect()
}

/// What taking the package that came with this installation came to, as
/// the daemon answered: whether anything was replaced, and where the one
/// that came differed from the copy.
fn taken_in_words(taken: &Value) -> String {
    let name = text(taken, "name");
    if taken["updated"] != true {
        return format!("`{name}` is already the one that came with this installation");
    }
    let mut said = format!(
        "`{name}` is now the one that came with this installation. It replaced the copy that was installed, \
         whatever was changed in that; the copy is kept beside it (`extension.was.yaml`, in the package's \
         folder under the data folder's `extensions`)."
    );
    let differs = text(&taken["differs"], "words");
    if !differs.is_empty() {
        said.push_str(&format!("\nAgainst that copy, the one that came {differs}."));
    }
    if taken["available"] != true && !text(taken, "program").is_empty() {
        said.push_str(&format!(
            "\nnote: its program, `{}`, is not installed on the daemon's device",
            text(taken, "program")
        ));
    }
    said
}

/// Its version and where it came from, as a listing's column says them; nothing for one installed before that
/// was kept, or offered and not installed.
fn from_words(extension: &Value) -> String {
    let origin = &extension["origin"];
    let path = text(origin, "path");
    let came = match text(origin, "from") {
        "" => return String::new(),
        "program" => format!("came with the program at {}", text(origin, "program")),
        "text" => "from a manifest's text".to_string(),
        from => format!("from the {from} {path}"),
    };
    let changed = if origin["changed"] == true { ", changed since" } else { "" };
    match extension["version"].as_str() {
        Some(version) => format!("{version}, {came}{changed}"),
        None => format!("{came}{changed}"),
    }
}

/// What is known of an installed copy that differs from the one that came, from where it came from: one
/// changed since, one as an earlier program left it, or one installed from elsewhere.
fn copy_words(extension: &Value) -> String {
    let origin = &extension["origin"];
    match (text(origin, "from"), origin["changed"] == true) {
        ("", _) => String::new(),
        (_, true) => "; the copy was changed since it was installed".to_string(),
        ("program", false) => {
            format!("; the copy is as it came with the program at {}, unchanged", text(origin, "program"))
        }
        ("text", false) => {
            "; the copy was installed from a manifest's text, not from the program".to_string()
        }
        (from, false) => {
            format!("; the copy was installed from the {from} {}, not from the program", text(origin, "path"))
        }
    }
}

pub async fn extension(client: &Client, args: &Args) -> Result<(), String> {
    let whole = matches!(args.word(0), Some("extension" | "extensions"));
    if whole
        && matches!(args.word(1), None | Some("list" | "show" | "try" | "changes" | "set" | "on" | "off"))
    {
        return manage(client, args).await;
    }
    match args.word(1) {
        None | Some("list") => {
            let found = client.get("/api/packages").await?;
            show(client, &found, || {
                let rows: Vec<Vec<String>> = found["packages"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|extension| {
                        let here = if extension["available"] == true {
                            "ready".to_string()
                        } else {
                            format!("`{}` is not installed here", text(extension, "program"))
                        };
                        // What it is for: agents run on it, or it brings
                        // behaviours. Its actions are many, and follow.
                        let mut brings = behaviours(extension).join(", ");
                        if extension["agent"] == true {
                            brings =
                                if brings.is_empty() { "agents".into() } else { format!("agents, {brings}") };
                        }
                        // Installed as a copy, it says what it said then.
                        let behind =
                            if extension["behind"] == true { "not the one that came with this" } else { "" };
                        vec![
                            text(extension, "name").to_string(),
                            text(extension, "title").to_string(),
                            here,
                            brings,
                            from_words(extension),
                            behind.to_string(),
                        ]
                    })
                    .collect();
                let offered: Vec<&str> = found["offered"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|extension| text(extension, "name"))
                    .collect();
                let mut said =
                    if rows.is_empty() { "no packages are installed".to_string() } else { table(&rows) };
                let done: Vec<Vec<String>> = found["packages"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .flat_map(actions)
                    .map(action_row)
                    .collect();
                if !done.is_empty() {
                    said.push_str(&format!(
                        "\nactions they bring, for a blueprint to decide (`{} actions <name>` says more):\n{}",
                        brand::CLI,
                        table(&done)
                    ));
                }
                for extension in list(&found["packages"]) {
                    if let Some(reads) = variables(extension) {
                        said.push_str(&format!("\n`{}` {reads}", text(extension, "name")));
                    }
                }
                let behind = behind(&found);
                if !behind.is_empty() {
                    said.push_str(&format!(
                        "\nnot the ones that came with this installation: {}. Each is a copy made when it was installed, and \
                         says what its package said then; `{cli} package update <name>` (or `--all`) takes the one that \
                         came with this in its place, whatever was changed in the copy, and keeps the copy beside it.",
                        behind.join(", "),
                        cli = brand::CLI
                    ));
                    // Where each differs, which is all that is known of it.
                    for extension in list(&found["packages"]) {
                        let differs = text(&extension["differs"], "words");
                        if !differs.is_empty() {
                            said.push_str(&format!(
                                "\n  {}: the one that came {differs}{}",
                                text(extension, "name"),
                                copy_words(extension)
                            ));
                        }
                    }
                }
                if !offered.is_empty() {
                    said.push_str(&format!(
                        "\ncame with this installation, not installed: {}  (`{} package add <name>`)",
                        offered.join(", "),
                        brand::CLI
                    ));
                } else if rows.is_empty() {
                    said.push_str(&format!(
                        "; `{} package add <folder>` adds one (`{} help packages`)",
                        brand::CLI,
                        brand::CLI
                    ));
                }
                said
            });
        }
        // Read and checked here, as installing reads it, with no daemon asked and nothing installed.
        Some("create") => return crate::seldom::create(client, args).await,
        Some("check") => {
            let given = args.need(2, "the package's folder, or its archive")?;
            let checked = agents::brought::checked(Path::new(given))?;
            if whole {
                show(client, &json!({"checked":checked}), || checked);
            } else {
                println!("{checked}");
            }
        }
        Some("add") => {
            let wanted = args.words_from(2);
            if wanted.is_empty() {
                args.need(
                    2,
                    "the package's folder, its archive (with `--sha256 <hex>`), or the name of one that came with \
                     the product; several are installed together",
                )?;
            }
            let hashes = args.values("sha256");
            if wanted.len() > 1 && !hashes.is_empty() && hashes.len() != wanted.len() {
                return Err(format!(
                    "{} packages were given and {} `--sha256`: give one `--sha256` for each, in the same order, or \
                     none",
                    wanted.len(),
                    hashes.len()
                ));
            }
            let mut bodies = Vec::new();
            for (at, one) in wanted.iter().enumerate() {
                bodies.push(asked_body(one, hashes.get(at).copied())?);
            }
            if bodies.len() == 1 {
                let added = client.post("/api/packages", bodies.remove(0)).await?;
                show(client, &added, || added_words(&added, !hashes.is_empty()));
            } else {
                let added = client.post("/api/packages", json!({ "packages": bodies })).await?;
                show(client, &added["packages"], || {
                    let mut said: Vec<String> = list(&added["packages"])
                        .iter()
                        .map(|one| added_words(one, !hashes.is_empty()))
                        .collect();
                    let names: Vec<&str> =
                        list(&added["packages"]).iter().map(|one| text(one, "name")).collect();
                    said.push(format!("installed together, as one step: {}", names.join(", ")));
                    said.join("\n")
                });
            }
        }
        Some("update") => {
            let named = args.words_from(2);
            if whole {
                let all = args.has("all");
                if !args.has("accept-changes") {
                    let found = client.get("/api/packages?whole=true").await?;
                    for row in list(&found["packages"]) {
                        let name = text(row, "name");
                        if (all || named.iter().any(|n| n == name))
                            && !list(&row["changes"]["reach"]).is_empty()
                        {
                            return Err(format!(
                                "{}\nReview `{} extension changes {name}` and repeat the update with --accept-changes.",
                                preview(row),
                                brand::CLI
                            ));
                        }
                    }
                }
            }
            if !args.has("all") && named.len() == 1 {
                let name = &named[0];
                let taken = client.post(&format!("/api/packages/{name}/update"), json!({})).await?;
                show(client, &taken, || taken_in_words(&taken));
                return Ok(());
            }
            if !args.has("all") && named.is_empty() {
                args.need(
                    2,
                    "the package's name, or `--all` for every installed package that is not the one that came \
                     with this installation",
                )?;
            }
            // Taken as one step, all or none: two that each need the other's new version go together.
            let body = if args.has("all") { json!({}) } else { json!({ "names": named }) };
            let taken = client.post("/api/packages/update", body).await?;
            let all = taken["packages"].as_array().cloned().unwrap_or_default();
            show(client, &Value::Array(all.clone()), || {
                if all.is_empty() {
                    return "every installed package is already the one that came with this installation"
                        .into();
                }
                let mut said: Vec<String> = all.iter().map(taken_in_words).collect();
                let together: Vec<&str> = list(&taken["together"]).iter().filter_map(Value::as_str).collect();
                if together.len() > 1 {
                    said.push(format!("taken together, as one step: {}", together.join(", ")));
                }
                said.join("\n")
            });
        }
        Some("remove") => {
            let name = args.need(2, "the package's name")?;
            client.call(reqwest::Method::DELETE, &format!("/api/packages/{name}"), None).await?;
            if whole && client.json {
                println!("{}", json!({"removed":name}));
                return Ok(());
            }
            println!(
                "`{name}` is removed; agents that ran on it will say so when next asked to work, and what was applied from it runs on as it was"
            );
        }
        // Its program's own approval modes (card 918), as the factory offers them for an agent on it.
        Some("modes") => {
            let name = args.need(2, "what runs the agent, such as a package's name")?;
            let agents = client.get("/api/agents").await?;
            let Some(found) =
                agents["providers"].as_array().into_iter().flatten().find(|one| one["name"] == name)
            else {
                return Err(format!(
                    "nothing called `{name}` runs agents here: `package list` says what does"
                ));
            };
            show(client, &found["modes"], || {
                let mut lines = vec![format!(
                    "{}'s own approval modes, which it enforces and not the factory:",
                    text(found, "title")
                )];
                for mode in found["modes"].as_array().into_iter().flatten() {
                    let usual = if mode["default"] == true { ", its default" } else { "" };
                    lines.push(format!(
                        "  {} ({}{usual}): {}",
                        text(mode, "name"),
                        text(mode, "is"),
                        text(mode, "says")
                    ));
                }
                lines.push(format!(
                    "A list of commands an agent may run unasked on edit: {}",
                    text(&found["commands"], "says")
                ));
                lines.join("\n")
            });
        }
        Some("models") => {
            let name = args.need(2, "what runs the agent, such as a package's name")?;
            // Asked again, the daemon runs the program: that is no read.
            let path = format!("/api/providers/{name}/models");
            let found = match args.has("fresh") {
                true => client.post(&path, serde_json::json!({})).await?,
                false => client.get(&path).await?,
            };
            show(client, &found, || {
                let rows: Vec<Vec<String>> = found["models"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|model: &Value| {
                        let usual = if model["default"] == true { "  (its default)" } else { "" };
                        vec![
                            text(model, "id").to_string(),
                            format!("{}{usual}", text(model, "label")),
                            text(model, "note").to_string(),
                        ]
                    })
                    .collect();
                if rows.is_empty() {
                    format!("`{name}` does not say which models it offers; name one with --model")
                } else {
                    table(&rows)
                }
            });
        }
        Some(other) => {
            return Err(format!(
                "`package {other}` is not a command; there are list, check, add, update, remove, models and create"
            ));
        }
    }
    Ok(())
}

/// What `POST /api/packages` is sent for one package as `package add` names it: its folder or manifest's file,
/// its archive, or the name of one that came with the product.
fn asked_body(wanted: &str, sha256: Option<&str>) -> Result<Value, String> {
    let given = Path::new(wanted);
    // Where it was, as whoever installs it names it, is kept with it.
    let path = || std::path::absolute(given).unwrap_or_else(|_| given.to_path_buf()).display().to_string();
    if agents::brought::is_archive(given) {
        use base64::Engine;
        let bytes = std::fs::read(given).map_err(|err| format!("cannot read {}: {err}", given.display()))?;
        let archive = base64::engine::general_purpose::STANDARD.encode(bytes);
        return Ok(json!({ "archive": archive, "sha256": sha256, "path": path() }));
    }
    let manifest = if given.is_dir() { given.join(MANIFEST) } else { given.to_path_buf() };
    match std::fs::read_to_string(&manifest) {
        // What its manifest may name beside it goes with it.
        Ok(source) => {
            let folder = manifest.parent().unwrap_or(Path::new("."));
            let from = if given.is_dir() { "folder" } else { "file" };
            Ok(json!({
                "source": source, "files": agents::extension::beside(folder), "from": from,
                "path": path(), "sha256": sha256,
            }))
        }
        // Not a file here: one of those the daemon has beside it.
        Err(_) if !wanted.contains(['/', '\\', '.']) => {
            if sha256.is_some() {
                return Err(format!(
                    "`{wanted}` came with the program, which is not checked by a hash: `--sha256` is for a folder or \
                     an archive"
                ));
            }
            Ok(json!({ "name": wanted }))
        }
        Err(err) => Err(format!(
            "cannot read {}: {err}. A package is a folder with an `{MANIFEST}` in it, or an archive of one (.tar, \
             .tar.gz, .tgz or .zip).",
            manifest.display()
        )),
    }
}

/// What installing a package came to, as the daemon answered: its version, what it brings and what it needs here.
fn added_words(added: &Value, hashed: bool) -> String {
    let name = text(added, "name");
    let mut said = match added["version"].as_str() {
        Some(version) => format!("`{name}` {version} is installed"),
        None => format!("`{name}` is installed"),
    };
    if added["agent"] == true {
        said.push_str(&format!("; agents can run on it: `{} agent add <name> --adapter {name}`", brand::CLI));
    }
    let done: Vec<&str> = actions(added).map(|action| text(action, "name")).collect();
    if let Some(first) = done.first() {
        said.push_str(&format!(
            "\nit brings actions for a blueprint to decide: {} (`{} actions {first}`)",
            done.join(", "),
            brand::CLI
        ));
    }
    if let Some(reads) = variables(added) {
        said.push_str(&format!("\nits program {reads}, and of it nothing else"));
    }
    if hashed {
        said.push_str(&format!(
            "\nits SHA-256 is the one given ({}), {}",
            text(&added["origin"], "sha256"),
            from_words(added)
        ));
    }
    for behaviour in behaviours(added) {
        said.push_str(&format!("\nit brings `{behaviour}`: `{} apply {behaviour}`", brand::CLI));
    }
    let passed = retired(added);
    if !passed.is_empty() {
        said.push_str(&format!(
            "\nnote: its manifest still says texts of 0.1.0's blueprints, which are no longer run and are passed over: {}",
            passed.join(", ")
        ));
    }
    if added["available"] != true {
        said.push_str(&format!(
            "\nnote: its program, `{}`, is not installed on the daemon's device yet",
            text(added, "program")
        ));
        if !text(added, "install").is_empty() {
            said.push_str(&format!(". {}", text(added, "install")));
        }
    }
    said
}

fn state(value: &Value) -> &'static str {
    if value == true { "on" } else { "off" }
}

fn joined(value: &Value) -> String {
    let words = list(value).iter().filter_map(Value::as_str).collect::<Vec<_>>();
    if words.is_empty() { "none".into() } else { words.join(", ") }
}

fn settings(row: &Value) -> String {
    row["settings"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| format!("{k}={}", state(v)))
        .collect::<Vec<_>>()
        .join("  ")
}

fn listing(found: &Value, details: bool) -> String {
    let mut rows = vec![vec![
        "Extension".into(),
        "Version".into(),
        "State".into(),
        "Program".into(),
        "Attention".into(),
        "Title".into(),
    ]];
    let mut done = Vec::new();
    for row in list(&found["packages"]) {
        rows.push(vec![
            text(row, "name").into(),
            text(row, "version").into(),
            state(&row["enabled"]).into(),
            text(row, "program").into(),
            joined(&row["attention"]),
            text(row, "title").into(),
        ]);
        if details {
            done.extend(actions(row).map(action_row));
        }
    }
    let mut lines = vec![if rows.len() == 1 { "No extensions are installed.".into() } else { table(&rows) }];
    if !done.is_empty() {
        lines.push(table(&done));
    }
    let offered = list(&found["offered"]).iter().map(|e| text(e, "name")).collect::<Vec<_>>();
    if !offered.is_empty() {
        lines.push(format!("Available with the program: {}", offered.join(", ")));
    }
    lines.join("\n")
}

fn checks(row: &Value) -> String {
    list(&row["needs"])
        .iter()
        .map(|need| {
            let status = match need["ok"].as_bool() {
                Some(true) => "OK",
                Some(false) => "Missing",
                None => "Unknown",
            };
            format!("{status}  {}", text(need, "sentence"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn describe(row: &Value) -> String {
    let reach = &row["reach"];
    let uses = &row["uses"];
    let mut lines = vec![
        format!("{}  {}  {}", text(row, "name"), text(row, "title"), state(&row["enabled"])),
        text(row, "description").into(),
        format!("Version and origin: {}", from_words(row)),
        format!(
            "Program: {}  Agent: {}",
            text(row, "program"),
            if row["agent"] == true { "yes" } else { "no" }
        ),
        format!("Blueprints: {}", joined(&row["blueprints"])),
        format!(
            "Views: {}",
            joined(&json!(list(&row["views"]).iter().map(|v| text(v, "name")).collect::<Vec<_>>()))
        ),
        format!("Actions: {}", joined(&reach["actions"])),
    ];
    lines.extend(actions(row).map(|a| action_row(a).join("  ")));
    for (name, access) in reach["blueprints"].as_object().into_iter().flatten() {
        if let Some(error) = access["error"].as_str() {
            lines.push(format!("  {name}: {error}"));
            continue;
        }
        lines.push(format!(
            "  {name}  holds {}  requires {}  actions {}",
            joined(&access["holds"]),
            joined(&access["requires"]),
            joined(&access["actions"])
        ));
    }
    if !row["runners"].is_null() {
        lines.push(format!("Code runners: {}", row["runners"]));
    }
    if row["agent"] == true {
        lines.push(format!("Permissions: {}", joined(&reach["permissions"])));
        for mode in list(&reach["modes"]) {
            lines.push(format!("  {}  {}", text(mode, "name"), text(mode, "says")));
        }
        let wall = &reach["wall"];
        lines.push(format!("Wall access beside the program: {}", joined(&wall["beside"])));
        lines.push(format!("Files in the user’s home: {}", joined(&wall["keeps"])));
        if let Some(file) = wall["instructions"].as_str() {
            lines.push(format!("Instructions: {file}"));
        }
        if !reach["signin"].is_null() {
            lines.push(format!("Sign-in variables: {}", joined(&reach["signin"])));
        }
        lines.push(format!("Commands: {}", text(&reach["commands"], "says")));
    }
    if !list(&row["actions"]).is_empty() {
        lines.push(format!(
            "Actions run as the daemon user with extensions:{} and no wall.",
            text(row, "name")
        ));
    }
    lines.push(format!("Environment: {}", joined(&row["variables"])));
    lines.push(format!("Needs:\n{}", checks(row)));
    if row["available"] == false {
        lines.push(text(row, "install").into());
    }
    lines.push(format!("Settings: {}", settings(row)));
    lines.push(format!("Projects: {}", joined(&uses["projects"])));
    lines.push("Agents:".into());
    for slot in list(&uses["agents"]) {
        lines.push(format!(
            "  {}  {}  {}  {}  {}",
            text(slot, "name"),
            text(slot, "project"),
            state(&slot["enabled"]),
            text(slot, "permission"),
            joined(&slot["scopes"])
        ));
    }
    lines.push("Triggers:".into());
    for trigger in list(&uses["triggers"]) {
        lines.push(format!(
            "  {}  {}  {}",
            text(trigger, "project"),
            text(trigger, "id"),
            text(trigger, "blueprint")
        ));
    }
    if row["behind"] == true {
        lines.push(format!(
            "An update differs. See `{} extension changes {}`.",
            brand::CLI,
            text(row, "name")
        ));
    }
    lines.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n")
}

fn preview(row: &Value) -> String {
    let name = text(row, "name");
    if row["behind"] != true {
        return format!("There is no different bundled copy of `{name}`.");
    }
    let mut lines = Vec::new();
    for change in list(&row["changes"]["reach"]) {
        lines.push(format!("{}: {} → {}", text(change, "field"), change["before"], change["after"]));
    }
    if lines.is_empty() {
        lines.push("No change to declared permissions.".into());
    }
    lines.push(format!(
        "`{name}` would take the bundled copy ({} → {}). {}",
        row["version"],
        row["changes"]["version"],
        text(&row["differs"], "words")
    ));
    if !list(&row["changes"]["files"]).is_empty() {
        lines.push(format!("Files: {}", joined(&row["changes"]["files"])));
    }
    lines.join("\n")
}

async fn manage(client: &Client, args: &Args) -> Result<(), String> {
    use crate::client::{encode, encode_segment};
    let command = args.word(1).unwrap_or("list");
    let project = args.value("project");
    let mut path = "/api/packages?whole=true".to_string();
    if let Some(p) = project {
        path.push_str(&format!("&project={}", encode(p)));
    }
    if command == "try" {
        path.push_str("&check=true");
    }
    if command == "list" {
        let details = args.has("actions");
        let found = client.get(&path).await?;
        show(client, &found, || listing(&found, details));
        return Ok(());
    }
    let name = args.need(2, "the extension's name")?;
    if matches!(command, "on" | "off" | "set") {
        let (key, value) = if command == "set" {
            args.need(3, "setting=value")?.split_once('=').ok_or("Give the setting as setting=value.")?
        } else {
            ("enabled", command)
        };
        let body = json!({"setting":key,"value":value,"project":project,"workspace":args.value("workspace")});
        let name = encode_segment(name);
        let row = client.post(&format!("/api/packages/{name}/settings"), body).await?;
        show(client, &row, || {
            if row["projects"].is_array() {
                return list(&row["projects"])
                    .iter()
                    .map(|one| format!("{}  {}", text(one, "project"), settings(one)))
                    .collect::<Vec<_>>()
                    .join("\n");
            }
            format!("{}  {}", text(&row, "name"), settings(&row))
        });
    } else {
        let row = client.get(&format!("{path}&name={}", encode(name))).await?;
        match command {
            "try" => show(client, &row["needs"], || checks(&row)),
            "changes" => show(
                client,
                &json!({"name":name,"behind":row["behind"],"changes":row["changes"],"differs":row["differs"]}),
                || preview(&row),
            ),
            _ => show(client, &row, || describe(&row)),
        }
    }
    Ok(())
}
