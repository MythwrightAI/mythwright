//! `measure <name> [--kind build|test|deploy] [--project <p>] -- <command>…`: runs a command as it would run alone,
//! its output passed through byte for byte, and says how it went as one event of the project's own
//! (`hosting::measured`): a build, a test run or a deploy, with how long it took, how it ended, the machine as it
//! began, the most memory it held and, for tests, how many passed and failed. It checks a list-bound agent before launch. After launch a factory
//! that does not answer is said so once, on the standard error, and the command's own code is kept.
//!
//! It says it with the project's measuring key where one is here for it (an agent's, handed it as a file, or the one
//! the factory's data folder keeps, on its own machine), else as whoever this command line is.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use hosting::measured::{self, Around, KINDS};
use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, encode, url_of};

pub async fn measure(args: &Args) -> ExitCode {
    let cli = brand::CLI;
    let kind = args.value("kind").unwrap_or("build").to_string();
    let named = args.word(1).map(str::to_string);
    let command = args.words_from(2);
    let (Some(name), false, true) = (named, command.is_empty(), KINDS.contains(&kind.as_str())) else {
        eprintln!(
            "error: `{cli} measure <name> [--kind build|test|deploy] [--project <project>] -- <command>...`: what \
             it is called, then the command after `--`"
        );
        return ExitCode::from(2);
    };
    let checked = crate::launch::check("measure", Some(&command)).await;
    let checked = checked.and_then(|origin| {
        let found = crate::launch::found(origin.as_ref(), &command[0])?;
        Ok((origin.is_some(), found))
    });
    let (restricted, found) = match checked {
        Ok(checked) => checked,
        Err(why) => {
            eprintln!("error: {why}");
            return ExitCode::FAILURE;
        }
    };
    let flagged = args.value("project").map(str::to_string);
    let client = Client::new(args);
    let dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    // Git is found along PATH, on which an agent held to its commands may have put a `git` of its own: by a command
    // that only copies, say, where the one it may measure is named by its whole path. So for it git is not asked.
    let (commit, branch) = if restricted { (None, None) } else { measured::repository(&dir) };
    let began = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64);
    let load = measured::load();
    let (run, at) = (command.clone(), dir.clone());
    let counts = kind == "test";
    let ran = match tokio::task::spawn_blocking(move || measured::run(&run, &found, &at, counts)).await {
        Ok(Ok(ran)) => ran,
        Ok(Err(err)) => {
            eprintln!("error: `{}` could not be started: {err}", command[0]);
            return ExitCode::from(127);
        }
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let code = ExitCode::from(u8::try_from(ran.exit()).unwrap_or(1));
    let Ok(mut client) = client else {
        eprintln!("{cli} measure: no factory is known here, so {name} was not said");
        return code;
    };
    let project = match flagged.or_else(|| std::env::var(brand::env_var("PROJECT")).ok()) {
        Some(project) => project,
        None => match project_of(&client, &dir).await {
            Ok(Some(project)) => project,
            Ok(None) => {
                eprintln!(
                    "{cli} measure: no project's folder holds {}, so {name} was not said",
                    dir.display()
                );
                return code;
            }
            Err(err) => return unsaid(&name, &err, code),
        },
    };
    let around = Around {
        name: name.clone(),
        kind: kind.clone(),
        project: project.clone(),
        command,
        began,
        load,
        cpus: std::thread::available_parallelism().map_or(1, usize::from),
        commit,
        branch,
        worktree: dir.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
        whose: std::env::var(brand::env_var("SLOT")).ok().filter(|slot| !slot.is_empty()),
    };
    if let Some(key) = key_for(&project, &client) {
        client.ask_as(Some(&key));
    }
    let topic = measured::topic(&kind, &project);
    let path = format!("/api/emit/{}?from={}", encode(&topic), encode(&format!("{cli} measure")));
    match client.post(&path, measured::said(&around, &ran)).await {
        Ok(_) => code,
        Err(err) => unsaid(&name, &err, code),
    }
}

/// Says once why nothing was said, and keeps the command's own code.
fn unsaid(name: &str, err: &str, code: ExitCode) -> ExitCode {
    let cli = brand::CLI;
    match Client::is_unreachable(err) {
        true => eprintln!("{cli} measure: the factory did not answer, so {name} was not said ({err})"),
        false => eprintln!("{cli} measure: {name} was not said: {err}"),
    }
    code
}

/// The project whose folder holds `dir`, the deepest where one is inside another.
async fn project_of(client: &Client, dir: &Path) -> Result<Option<String>, String> {
    let listed = client.get("/api/projects").await?;
    let whole = |path: &Path| kernel::whole::whole(path).unwrap_or_else(|_| path.to_path_buf());
    let here = whole(dir);
    let holds = |project: &&Value| {
        project["path"].as_str().is_some_and(|path| kernel::whole::within(&here, &whole(Path::new(path))))
    };
    let found = listed["projects"].as_array().into_iter().flatten().filter(holds);
    let deepest = found.max_by_key(|project| project["path"].as_str().map_or(0, str::len));
    Ok(deepest.and_then(|project| project["id"].as_str()).map(str::to_string))
}

/// The project's measuring key, where one is here for it: an agent's, by the file it is handed, or, on the factory's
/// own machine, the one its data folder keeps (where that folder is the one serving the factory asked).
fn key_for(project: &str, client: &Client) -> Option<String> {
    let read = |path: &Path| {
        std::fs::read_to_string(path).ok().map(|key| key.trim().to_string()).filter(|key| !key.is_empty())
    };
    if let Some(file) = std::env::var_os(brand::env_var("MEASURE_KEY_FILE")) {
        return read(Path::new(&file));
    }
    let data = client.data_asked();
    let serves = api::folder::served(&data).map(url_of).is_some_and(|url| url == client.url);
    serves.then(|| read(&agents::measure_key_in(&data.join(api::snapshot::SLOTS), project))).flatten()
}

/// `insights [status] <project>`, `insights on <project> [builds|tests|deploys]...`, `insights off <project> [...]`:
/// a project's ready-made Builds, Test runs and Deploys, switched on or off, every one where none is said.
pub async fn insights(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let usage = || format!("`{cli} insights on|off|status <project> [builds|tests|deploys]...`");
    let (verb, project, at) = match (args.word(1), args.word(2)) {
        (Some(verb @ ("on" | "off" | "status")), Some(project)) => (verb, project, 3),
        (Some(project), None) => ("status", project, 2),
        _ => return Err(usage()),
    };
    let path = format!("/api/projects/{}/insights", encode(project));
    let said = match verb {
        "status" => client.get(&path).await?,
        _ => {
            let body = serde_json::json!({ "on": verb == "on", "insights": args.words_from(at) });
            client.call(reqwest::Method::PUT, &path, Some(body)).await?
        }
    };
    if args.has("json") {
        println!("{said:#}");
        return Ok(());
    }
    for one in said["insights"].as_array().into_iter().flatten() {
        let state = match (one["on"].as_bool(), one["set"].as_bool()) {
            (Some(true), _) => "on",
            (_, Some(true)) => "off, its rows kept",
            _ => "off",
        };
        println!(
            "{:<10} {:<9} {}  {state}",
            one["name"].as_str().unwrap_or_default(),
            one["table"].as_str().unwrap_or_default(),
            one["topic"].as_str().unwrap_or_default()
        );
    }
    if said["key"] == true {
        println!("its measuring key is kept here: `{cli} measure` says its measurements with it");
    }
    Ok(())
}
