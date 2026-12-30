//! Behaviours the factory keeps, from the command line: one loaded from a
//! file, listed, shown with its versions, one made current, and one asked
//! once with a view from a file.

use std::io::IsTerminal;

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

fn read(file: &str, what: &str) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|err| format!("could not read the {what} `{file}`: {err}"))
}

/// The most words files handed with a behaviour from beside its file.
const MOST_BESIDE: usize = 64;

/// The words files beside a behaviour's file (each `.md` of `prompts/`
/// next to it), by their names: what it reads of them (its meta's
/// `words`) is kept with it, and the rest passed over.
fn beside(file: &str) -> Result<serde_json::Map<String, Value>, String> {
    let folder = std::path::Path::new(file).parent().unwrap_or(std::path::Path::new("")).join("prompts");
    let mut words = serde_json::Map::new();
    let Ok(entries) = std::fs::read_dir(&folder) else { return Ok(words) };
    let mut found: Vec<std::path::PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.is_file() && path.extension().is_some_and(|ending| ending == "md"))
        .collect();
    found.sort();
    if found.len() > MOST_BESIDE {
        return Err(format!(
            "`{}` has {} words files, and at most {MOST_BESIDE} are handed with a blueprint",
            folder.display(),
            found.len()
        ));
    }
    for path in found {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else { continue };
        let text = read(&path.to_string_lossy(), "words file")?;
        words.insert(name.to_string(), Value::String(text));
    }
    Ok(words)
}

/// One line of a kept behaviour or version: its name, its version, what it
/// is written as and what it may end with.
fn line(one: &Value) -> String {
    let ends: Vec<&str> = list(&one["meta"]["ends"]).iter().filter_map(Value::as_str).collect();
    let version = match one["current"].is_string() {
        true => text(one, "current"),
        false => text(one, "version"),
    };
    let ends = if ends.is_empty() { String::new() } else { format!("  ends {}", ends.join(", ")) };
    format!("{}  {version}  {}{ends}", text(one, "name"), text(one, "kind"))
}

/// `?project=…` for a request about one project, where one is said.
fn for_project(args: &Args) -> String {
    crate::shown::project_of(args).map(|project| format!("?project={}", encode(&project))).unwrap_or_default()
}

/// Whose a version is, in a few words, as a list of what a project runs says it.
fn whose(from: &Value) -> &'static str {
    match from.as_str() {
        Some("project") => "its own",
        Some("factory") => "the factory's",
        Some("package") => "as its package brings it",
        _ => "as it ships",
    }
}

/// What a project runs under each name, a line each: what begins there
/// under it now, and what its instances still run where that differs.
fn project_lines(found: &Value, project: &str) -> String {
    let lines: Vec<String> = list(&found["blueprints"])
        .iter()
        .map(|one| {
            let finds = &one["finds"];
            let mut line =
                format!("{}  {} {}", text(one, "name"), whose(&finds["from"]), text(finds, "version"));
            let mut still: Vec<String> = Vec::new();
            for ran in list(&one["instances"])
                .iter()
                .filter(|ran| ran["status"] == "active" || ran["status"] == "starting")
            {
                if ran["version"] != finds["version"] {
                    still.push(format!(
                        "{} on {} {}",
                        text(ran, "key"),
                        whose(&ran["from"]),
                        text(ran, "version")
                    ));
                }
            }
            if !still.is_empty() {
                line.push_str(&format!("\n    still running: {}", still.join(", ")));
            }
            line
        })
        .collect();
    match lines.is_empty() {
        true => format!("nothing runs in {project}, and it has no blueprint of its own"),
        false => lines.join("\n"),
    }
}

/// The words of a list, with a comma between.
fn several(words: &Value) -> String {
    list(words).iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")
}

/// What names another project's version and is refused it: what it is and
/// where, whose the version is, and the commands that put it right.
fn stopped_lines(found: &Value) -> String {
    let mut said: Vec<String> = Vec::new();
    for one in list(&found["lines"]) {
        let (id, at) = (text(one, "id"), text(one, "at"));
        let stops_in = several(&one["stops_in"]);
        // A process in no project finds only what the factory keeps for everybody.
        let everybodys = one["project"].is_null() && stops_in.is_empty();
        let place = match one["project"].as_str() {
            Some(project) => format!("in {project}"),
            None if everybodys => "in no project".to_string(),
            None => format!("the factory's, in {stops_in}"),
        };
        let what = match (text(one, "what"), at) {
            ("process", at) => format!("the process {id} ({at})"),
            ("row", at) => format!("the row {id} ({at})"),
            ("setting", at) => format!("the setting `{at}` of the process {id}"),
            (_, "") => format!("the blueprint {id}"),
            (_, at) => format!("the setting `{at}` of the blueprint {id}"),
        };
        let names = if one["may"] == json!(true) { "may begin" } else { "names" };
        let (named, version) = (text(one, "names"), text(one, "version"));
        let finds = if named == version { String::new() } else { format!(" (it finds {version})") };
        let whose = match several(&one["whose"]) {
            none if none.is_empty() => String::new(),
            whose => format!(", which is of {whose}"),
        };
        said.push(format!("{place}: {what} {names} {named}{finds}{whose}"));
        if everybodys {
            said.push(
                "    what is in no project finds only what the factory keeps, so this lets everybody read that text:"
                    .to_string(),
            );
        }
        let commands = list(&one["commands"]).iter().filter_map(Value::as_str);
        said.extend(commands.map(|command| format!("    {command}")));
    }
    if said.is_empty() {
        said.push("nothing written out here names another project's version".to_string());
    } else {
        said.push(
            "\nGive the commands of a line in their order: the first has that version found there, and the next gives \
             the name alone back what it finds now.\nOr change the row or the text, so that it names a version its \
             own project has."
                .to_string(),
        );
    }
    let unread = list(&found["unread"]);
    if !unread.is_empty() {
        said.push("\nnot read, and so not looked through:".to_string());
        for one in unread {
            let place = one["project"].as_str().unwrap_or("the factory's");
            said.push(format!("  {} ({place}): {}", text(one, "id"), text(one, "why")));
        }
    }
    said.push(format!("\n{}", text(found, "note")));
    said.join("\n")
}

pub async fn behaviour(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    match args.word(1) {
        None | Some("list") if args.has("stopped") => {
            if crate::shown::project_of(args).is_some() {
                return Err(format!(
                    "`--stopped` is of the whole factory, a line of it for each project: `{cli} blueprint list \
                     --stopped`"
                ));
            }
            let found = client.get("/api/updates/blueprints").await?;
            show(client, &found, || stopped_lines(&found));
            Ok(())
        }
        None | Some("list") => {
            if let Some(project) = crate::shown::project_of(args) {
                let found = client.get(&format!("/api/projects/{}/blueprints", encode(&project))).await?;
                show(client, &found, || project_lines(&found, &project));
                return Ok(());
            }
            let found = client.get("/api/blueprints").await?;
            show(client, &found, || {
                let lines: Vec<String> = list(&found["blueprints"]).iter().map(line).collect();
                match lines.is_empty() {
                    true => {
                        format!("no blueprint is kept here. `{cli} help blueprint` says how one is loaded")
                    }
                    false => lines.join("\n"),
                }
            });
            Ok(())
        }
        Some("load") => {
            // `load <file>`, or `load <name> <file>` to say what it is to be called.
            let (name, file) = match args.word(3) {
                Some(file) => (args.word(2), file),
                None => (None, args.need(2, "the file the blueprint is written in, such as `council.js`")?),
            };
            let asked = json!({
                "source": read(file, "blueprint")?, "file": file, "kind": args.value("kind"),
                "project": crate::shown::project_of(args), "name": name,
                "words": beside(file)?,
            });
            let loaded = client.post("/api/blueprints", asked).await?;
            show(client, &loaded, || {
                let (name, version) = (text(&loaded, "name"), text(&loaded, "version"));
                let mut said = match (loaded["new"].as_bool() == Some(true), loaded["project"].as_str()) {
                    (true, None) => format!("loaded `{name}` at version {version}, which is current"),
                    (false, None) => {
                        format!("`{name}` is kept at version {version} with this text already; it is current")
                    }
                    (_, Some(project)) => format!(
                        "loaded `{name}` at version {version} for {project}: what begins there under `{name}` from \
                         now on runs it"
                    ),
                };
                if let Some(ships) = loaded["replaces"].as_str() {
                    let project =
                        loaded["project"].as_str().map_or("every project".to_string(), str::to_string);
                    said.push_str(&format!(
                        ", in place of version {ships} that ships. What is running goes on with what it began \
                         with; what stands in {project} takes it once applied again (`{cli} blueprint take {name} \
                         --project <project>`)"
                    ));
                }
                said
            });
            Ok(())
        }
        Some("show") | Some("versions") => {
            let name = args.need(2, "the blueprint's name")?;
            if args.has("source") {
                let found = client
                    .get(&format!("/api/blueprints/{}/source{}", named(name), for_project(args)))
                    .await?;
                if client.json {
                    show(client, &found, String::new);
                    return Ok(());
                }
                if let Some(says) = found["says"].as_str() {
                    eprintln!("{says}.");
                }
                // As it is kept, with no line's end of ours: a version is one text, and what is saved of this in a
                // file is loaded as that version again only where not a letter differs.
                let source = crate::shown::plain(text(&found, "source"));
                print!("{source}");
                if !source.ends_with('\n') && std::io::stdout().is_terminal() {
                    println!();
                }
                return Ok(());
            }
            let found = client.get(&format!("/api/blueprints/{}{}", named(name), for_project(args))).await?;
            show(client, &found, || {
                let versions = list(&found["versions"]);
                let mut lines: Vec<String> = versions
                    .iter()
                    .map(|one| {
                        let mark = if one["current"] == json!(true) { "  (current)" } else { "" };
                        let projects: Vec<&str> =
                            list(&one["projects"]).iter().filter_map(Value::as_str).collect();
                        let mark = match projects.is_empty() {
                            true => mark.to_string(),
                            false => format!("{mark}  (the own of {})", projects.join(", ")),
                        };
                        format!("{}  {}  {}{mark}", text(one, "version"), text(one, "kind"), text(one, "by"))
                    })
                    .collect();
                if let Some(project) = found["project"].as_str() {
                    let finds = &found["finds"];
                    lines.push(format!(
                        "what begins in {project} runs {} version {}",
                        whose(&finds["from"]),
                        text(finds, "version")
                    ));
                }
                // What the current one does, said plainly under its versions.
                if let Some(current) = versions.iter().find(|one| one["current"] == json!(true)) {
                    lines.push(String::new());
                    lines.extend(said_of(&current["meta"]));
                }
                if found["written"] == "rust" {
                    lines.push(String::new());
                    lines.push(rust_said(name, &found["models"]));
                }
                format!("{name}\n{}", lines.join("\n"))
            });
            Ok(())
        }
        Some("cases") => {
            let name = args.need(2, "the blueprint's name")?;
            let found =
                client.get(&format!("/api/blueprints/{}/source{}", named(name), for_project(args))).await?;
            show(client, &found, || match found["written"].as_str() {
                Some("rust") => format!(
                    "`{name}` ships written in Rust, and its cases are the program's own suite. To hold one of your \
                     own to it, ask both with the same view: `{cli} blueprint try {name} --view view.json`, and the \
                     same with `--project <project>` once yours is loaded there.\n\n{}",
                    rust_said(name, &found["models"])
                ),
                _ => serde_json::to_string_pretty(&found["cases"]).unwrap_or_default(),
            });
            Ok(())
        }
        Some("current") => {
            let name = args.need(2, "the blueprint's name")?;
            let version = args.need(3, "the version to make current")?;
            let path = format!("/api/blueprints/{}/current", named(name));
            let body = json!({ "version": version, "project": crate::shown::project_of(args) });
            let made = client.call(Method::PUT, &path, Some(body)).await?;
            show(client, &made, || match made["project"].as_str() {
                Some(project) => {
                    format!("`{name}` is at version {version} for what begins in {project} from now on")
                }
                None => format!("`{name}` is at version {version} for what begins from now on"),
            });
            Ok(())
        }
        Some("remove") => {
            let name = args.need(2, "the blueprint's name")?;
            let path = format!("/api/blueprints/{}{}", named(name), for_project(args));
            let removed = client.call(Method::DELETE, &path, None).await?;
            show(client, &removed, || {
                let now = match removed["finds"]["version"].as_str() {
                    Some(version) => format!(
                        "what begins there from now on runs {} version {version}",
                        whose(&removed["finds"]["from"])
                    ),
                    None => "nothing is found under it now".to_string(),
                };
                let whose_own = removed["project"]
                    .as_str()
                    .map_or("the factory's".to_string(), |project| format!("{project}'s own"));
                format!(
                    "`{name}` {whose_own} (version {}) is taken away: {now}. What is running goes on with what it \
                     began with; what stands takes it once applied again (`{cli} blueprint take {name} --project \
                     <project>`)",
                    text(&removed, "was")
                )
            });
            Ok(())
        }
        Some("take") => {
            let name = args.need(2, "the blueprint's name")?;
            let project = crate::shown::project_of(args).ok_or_else(|| {
                format!("which project's? `{cli} blueprint take {name} --project <project>`")
            })?;
            let path = format!("/api/projects/{}/blueprints/{}/take", encode(&project), named(name));
            let took = client.post(&path, json!({})).await?;
            show(client, &took, || told::printed::took(name, &project, &took));
            Ok(())
        }
        Some("try") => {
            let name = args.need(2, "the blueprint's name")?;
            let view = match args.value("view") {
                Some(file) => serde_json::from_str(&read(file, "view")?)
                    .map_err(|err| format!("the view `{file}` is not JSON: {err}"))?,
                None => json!({}),
            };
            let path = format!("/api/blueprints/{}/try", named(name));
            let body = json!({ "view": view, "version": args.value("version"), "project": crate::shown::project_of(args) });
            let asked = client.post(&path, body).await?;
            show(client, &asked, || match (asked["failed"].is_string(), asked["refused"].is_string()) {
                (true, _) => format!("its asking failed: {}", text(&asked, "failed")),
                (false, true) => format!("its answer is refused: {}", text(&asked, "refused")),
                (false, false) => serde_json::to_string_pretty(&asked["answer"]).unwrap_or_default(),
            });
            Ok(())
        }
        Some(other) => Err(format!(
            "`{other}` is not something `{cli} blueprint` does: list, load, show, cases, current, remove, take or try \
             (`{cli} help blueprint`)"
        )),
    }
}

/// How one that ships in Rust is made a project's own: written in
/// JavaScript from its interface and cases, with one that ships as
/// JavaScript to read as a model.
fn rust_said(name: &str, models: &Value) -> String {
    let cli = brand::CLI;
    let models: Vec<String> =
        list(models).iter().filter_map(Value::as_str).map(|one| format!("`{one}`")).collect();
    format!(
        "It is written in Rust, and there is no JavaScript of it to copy. To make it a project's own, write a \
         blueprint in JavaScript from its interface and its cases: `{cli} blueprint show {name} --source` gives \
         what it says of itself as the start of the file, and `{cli} blueprint cases {name}` how to hold yours to \
         it. {} ship as JavaScript, to read as a model (`{cli} blueprint show <name> --source`). Then `{cli} \
         blueprint load {name} <file> --project <project>`",
        models.join(" and ")
    )
}

/// A behaviour's name as one part of a route's path: one that ships has a
/// `/` in it (`std/review`).
pub fn named(name: &str) -> String {
    encode(name).replace('/', "%2F")
}

/// What a behaviour says of itself, a plain line each, as it is shown
/// wherever one is shown by what it is: what it is given, what it is begun
/// for, what it may do and hold, and what it may end with. Its cases are not
/// said: they are what it was held to as it was loaded.
pub fn said_of(meta: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(description) = meta["description"].as_str().filter(|said| !said.is_empty()) {
        lines.push(format!("  {description}"));
    }
    let takes = list(&meta["takes"]);
    if !takes.is_empty() {
        lines.push("  takes".to_string());
    }
    for one in takes {
        let default = match &one["default"] {
            Value::Null => String::new(),
            Value::String(word) if word.is_empty() => ", empty unless said".to_string(),
            Value::String(word) => format!(", unless said `{word}`"),
            other => format!(", unless said {other}"),
        };
        let kind = text(one, "kind");
        let choices: Vec<String> = list(&one["choices"])
            .iter()
            .map(|choice| choice.as_str().map_or_else(|| choice.to_string(), |word| format!("`{word}`")))
            .collect();
        let choices =
            if choices.is_empty() { String::new() } else { format!(", one of {}", choices.join(", ")) };
        lines.push(format!(
            "    {} ({kind}{default}{choices}): {}",
            text(one, "name"),
            text(one, "sentence")
        ));
    }
    let hears = list(&meta["hears"]);
    if !hears.is_empty() {
        lines.push("  hears".to_string());
    }
    for one in hears {
        let what = match one["at"].as_str() {
            Some(at) => format!("each day at {at}"),
            None => text(one, "on").to_string(),
        };
        let matches: Vec<String> = one["where"]
            .as_object()
            .map(|all| {
                all.iter()
                    .map(|(field, value)| match value.as_str() {
                        Some(word) => format!("{field} {word}"),
                        None => format!("{field} {value}"),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let matches =
            if matches.is_empty() { String::new() } else { format!(" where {}", matches.join(", ")) };
        let whose = match one["scope"].as_str() {
            Some("own") => " (its own)",
            Some("fleet") => " (the factory's)",
            Some("target") => " (what it is attached to)",
            _ => "",
        };
        lines.push(format!("    {what}{matches}{whose}"));
    }
    for (key, said) in [("does", "may do"), ("holds", "holds"), ("ends", "ends with")] {
        let words: Vec<&str> = list(&meta[key]).iter().filter_map(Value::as_str).collect();
        if !words.is_empty() {
            lines.push(format!("  {said} {}", words.join(", ")));
        }
    }
    let here = list(&meta["here"]);
    let only = list(&meta["optional"]).iter().filter_map(Value::as_str).map(|name| {
        match here.contains(&json!(name)) {
            true => format!("{name} (here)"),
            false => format!("{name} (not here)"),
        }
    });
    let only: Vec<String> = only.collect();
    if !only.is_empty() {
        lines.push(format!("  may do only where it is here {}", only.join(", ")));
    }
    if meta["one_at_a_time"] == json!(true) {
        lines.push("  its runs take turns, one after another".to_string());
    }
    if meta["carried"] == json!(true) {
        lines
            .push("  takes its settings changed where it is, keeping what it keeps and its runs".to_string());
    }
    if meta["keeps_nothing"] == json!(true) {
        lines.push("  keeps nothing as it goes: one stopped in the middle is begun again".to_string());
    }
    lines
}
