//! `design`: a project's design library (`help design`). What a library
//! is, and what its files may hold, is the daemon's; what is here is the
//! words a person types:
//!
//! ```text
//! design init <project>                       give it the library that ships, where it has not got it
//! design ask <project> <words...> [--select <file>#<path>]... [--agent A] [--role R]
//!                                             ask its designer for screens, or for a change to the nodes selected
//! design accept <card>                        land the files of a designer's card
//! design changes <card> <words...>            ask the designer for changes to them
//! design reject <card>                        write nothing of them
//! design recover <card> --turn <turn> [--retries N]
//!                                             take up a card whose asking failed after the designer answered
//! design publish <project> [--to <folder>]     write its site out: into its `site/`, or a folder here
//! design history <project> [--path <file>]    every change of it, who made it and when
//! design versions <project>                   its named versions
//! design name <project> <name>                name it as it is now a version
//! design restore <project> <name>             put it back as a version has it, nothing lost
//! ```
//!
//! Each of the designer's is the blueprint `std/design` applied and waited
//! for, as the canvas and the card's buttons apply it.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::Client;
use crate::shown::show;

/// What gives a project the library that ships.
const LIBRARY: &str = "std/design-library";
/// What asks a project's designer, and lands or rejects what it made.
const DESIGNER: &str = "std/design";

pub async fn run(client: &Client, args: &Args) -> Result<(), String> {
    match args.need(
        1,
        "what to do: init, ask, accept, changes, reject, recover, publish, history, versions, name or restore",
    )? {
        "init" => init(client, args).await,
        "publish" => publish(client, args).await,
        "history" => history(client, args).await,
        "versions" => versions(client, args).await,
        "name" => {
            let project = args.need(2, "the project")?;
            let name = args.rest(3);
            if name.trim().is_empty() {
                return Err("say what the version is called: `design name <project> <name>`".into());
            }
            let route = format!("/api/projects/{}/design/versions", crate::client::encode(project));
            let named = client.post(&route, json!({ "name": name })).await?;
            println!(
                "`{project}`'s design is the version “{}” now: {} files kept as they are.",
                named["name"].as_str().unwrap_or_default(),
                named["files"]
            );
            Ok(())
        }
        "restore" => {
            let project = args.need(2, "the project")?;
            let name = args.rest(3);
            if name.trim().is_empty() {
                return Err("say which version: `design restore <project> <name>`".into());
            }
            let route = format!(
                "/api/projects/{}/design/versions/{}/restore",
                crate::client::encode(project),
                crate::client::encode(name.trim())
            );
            let done = client.post(&route, json!({})).await?;
            let count = |key: &str| done[key].as_array().map_or(0, Vec::len);
            println!(
                "`{project}`'s design is as “{}” had it: {} files written back, {} put in the Trash. What it was is the \
                 version “{}”, and what it is now “{}”.",
                name.trim(),
                count("written"),
                count("removed"),
                done["before"].as_str().unwrap_or_default(),
                done["version"].as_str().unwrap_or_default()
            );
            Ok(())
        }
        "ask" => {
            let project = args.need(2, "the project")?.to_string();
            let selection: Vec<String> = args.values("select").into_iter().map(str::to_string).collect();
            let (agent, role) = (args.value("agent").unwrap_or(""), args.value("role").unwrap_or(""));
            let words = args.rest(3);
            if words.trim().is_empty() {
                return Err("say what the designer is asked for: `design ask <project> <words...>`".into());
            }
            let mut params = json!({ "words": words, "selection": selection, "agent": agent });
            if !role.is_empty() {
                params["role"] = json!(role);
            }
            let finished = designer(client, &project, params).await?;
            said(client, &finished, &project, None).await
        }
        verdict @ ("accept" | "changes" | "reject") => {
            let card = args.need(2, "the designer's card, by its id (`shop-designs-1`)")?.to_string();
            let words = args.rest(3);
            if verdict == "changes" && words.trim().is_empty() {
                return Err("say what to change: `design changes <card> <words...>`".into());
            }
            let record = client.get(&format!("/api/records/{}", crate::client::encode(&card))).await?;
            let project = record["project"].as_str().unwrap_or_default().to_string();
            let params = json!({ "ask": card, "verdict": verdict, "words": words });
            let finished = designer(client, &project, params).await?;
            said(client, &finished, &project, Some(card)).await
        }
        "recover" => {
            let card = args.need(2, "the designer's card, by its id (`shop-designs-1`)")?.to_string();
            let Some(turn) = args.value("turn").filter(|turn| !turn.is_empty()) else {
                return Err(format!(
                    "say which turn answered it: `design recover <card> --turn <turn>` (`{} agent turns <designer>` lists them)",
                    brand::CLI
                ));
            };
            let mut params = json!({ "ask": card, "turn": turn });
            // How many times a refused answer is sent back to the designer, each a turn that is paid for: 2 unless
            // said. Read before anything is sent: a flag not yet read when the first request goes is refused.
            if let Some(retries) = args.value("retries") {
                let retries: u32 = retries.parse().map_err(|_| format!("`--retries` is a number of turns, not `{retries}`"))?;
                params["retries"] = json!(retries);
            }
            let record = client.get(&format!("/api/records/{}", crate::client::encode(&card))).await?;
            let project = record["project"].as_str().unwrap_or_default().to_string();
            let finished = designer(client, &project, params).await?;
            said(client, &finished, &project, Some(card)).await
        }
        other => Err(format!("`design {other}` is nothing to do: `{} help design`", brand::CLI)),
    }
}

/// Applies the designer's blueprint and waits for it: what it finished as.
async fn designer(client: &Client, project: &str, params: Value) -> Result<Value, String> {
    // Each asking an instance of its own, as the canvas's are.
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis());
    let asked = json!({ "blueprint": DESIGNER, "project": project, "key": format!("design-{at}"), "params": params, "wait": true });
    let applied = client.post("/api/apply", asked).await?;
    let finished = applied["finished"].clone();
    if finished["status"] != "ok" {
        let why = finished["error"].as_str().unwrap_or("it did not finish");
        return Err(format!("the designer could not be asked: {why}"));
    }
    Ok(finished)
}

/// What the card it ended on says: where it stands, and why.
async fn said(client: &Client, finished: &Value, project: &str, card: Option<String>) -> Result<(), String> {
    let outputs = &finished["outputs"];
    if let Some(why) = outputs["why"].as_str() {
        return Err(why.to_string());
    }
    let Some(card) = card.or_else(|| outputs["card"].as_str().map(str::to_string)) else {
        println!("Asked. `{} table {project} designs` lists the designer's cards.", brand::CLI);
        return Ok(());
    };
    let record = client.get(&format!("/api/records/{}", crate::client::encode(&card))).await?;
    let data = &record["data"];
    let status = data["status"].as_str().unwrap_or_default();
    let why = data["why"].as_str().filter(|why| !why.is_empty());
    match (status, why) {
        ("failed", why) => Err(format!("{card} failed: {}", why.unwrap_or("the designer made nothing"))),
        (_, Some(why)) => Err(format!("{card} is {status}: {why}")),
        ("review", None) => {
            println!(
                "{card} is waiting for review: {}. `{cli} design accept {card}`, `{cli} design changes {card} <words>` or \
                 `{cli} design reject {card}`.",
                data["title"].as_str().unwrap_or_default(),
                cli = brand::CLI
            );
            Ok(())
        }
        (status, None) => {
            let more = data["said"]
                .as_str()
                .filter(|said| !said.is_empty())
                .map(|said| format!(" {said}"))
                .unwrap_or_default();
            println!("{card} is {status}.{more}");
            Ok(())
        }
    }
}

/// When something was, as the command line says a time.
fn when(at: &Value) -> String {
    at.as_i64().map(|then| crate::client::ago(crate::client::now_ms(), then)).unwrap_or_default()
}

/// Every change of a project's design, the newest first.
async fn history(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, "the project")?;
    let mut route = format!("/api/projects/{}/design/history", crate::client::encode(project));
    if let Some(path) = args.value("path") {
        route.push_str(&format!("?path={}", crate::client::encode(path)));
    }
    let said = client.get(&route).await?;
    let changes = said["changes"].as_array().cloned().unwrap_or_default();
    if changes.is_empty() {
        println!("Nothing of `{project}`'s design was saved through the factory yet.");
    }
    for change in changes {
        let made = match (change["card"].as_str(), change["agent"].as_str()) {
            (Some(card), Some(agent)) if !agent.is_empty() => {
                format!("{agent}'s {card}, accepted by {}", change["who"].as_str().unwrap_or_default())
            }
            (Some(card), _) => format!("{card}, accepted by {}", change["who"].as_str().unwrap_or_default()),
            _ => change["who"].as_str().unwrap_or_default().to_string(),
        };
        let gone = if change["removed"] == true { " (taken away)" } else { "" };
        println!(
            "{:>5}  {}  {}{gone}  {made}",
            change["nth"],
            when(&change["at"]),
            change["path"].as_str().unwrap_or_default()
        );
    }
    Ok(())
}

/// A project's named versions, the newest first.
async fn versions(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, "the project")?;
    let said =
        client.get(&format!("/api/projects/{}/design/versions", crate::client::encode(project))).await?;
    let versions = said["versions"].as_array().cloned().unwrap_or_default();
    if versions.is_empty() {
        println!(
            "`{project}`'s design has no versions: `{} design name {project} <name>` names one.",
            brand::CLI
        );
    }
    for version in versions {
        let files = version["paths"].as_array().map_or(0, Vec::len);
        let from =
            version["restored"].as_str().map(|from| format!(", restored from “{from}”")).unwrap_or_default();
        println!(
            "{}  {}  {files} files{from}",
            when(&version["at"]),
            version["name"].as_str().unwrap_or_default()
        );
    }
    Ok(())
}

/// Publishes a project's site: the daemon writes it into the project's
/// `site/`, or, with `--to`, hands its files over and they are written
/// into that folder where this runs, made where it is not there.
async fn publish(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, "the project")?;
    let route = format!("/api/projects/{}/design/publish", crate::client::encode(project));
    let notes = |said: &Value| {
        for note in said["notes"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            println!("  {note}");
        }
    };
    let Some(to) = args.value("to") else {
        let published = client.post(&route, json!({})).await?;
        let files = published["files"].as_array().map_or(0, Vec::len);
        let removed = published["removed"].as_array().map_or(0, Vec::len);
        let gone = if removed == 0 {
            String::new()
        } else {
            format!(", and {removed} from before put in the Trash")
        };
        println!(
            "`{project}`'s site is published: {files} files in `{}`{gone}.",
            published["folder"].as_str().unwrap_or("site")
        );
        notes(&published);
        return Ok(());
    };
    let sent = client.post(&route, json!({ "send": true })).await?;
    let folder = std::path::Path::new(to);
    let mut count = 0;
    for file in sent["files"].as_array().into_iter().flatten() {
        let path = file["path"].as_str().unwrap_or_default();
        let fine = !path.is_empty()
            && std::path::Path::new(path)
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_)));
        if !fine {
            return Err(format!(
                "the daemon sent `{path}`, which is no file of a site: nothing more was written"
            ));
        }
        let bytes = match (file["text"].as_str(), file["base64"].as_str()) {
            (Some(text), _) => text.as_bytes().to_vec(),
            (None, Some(coded)) => {
                use base64::Engine;
                base64::engine::general_purpose::STANDARD
                    .decode(coded)
                    .map_err(|err| format!("`{path}` came in no form it can be written in: {err}"))?
            }
            _ => continue,
        };
        let target = folder.join(path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|err| format!("`{}` could not be made: {err}", parent.display()))?;
        }
        std::fs::write(&target, bytes)
            .map_err(|err| format!("`{}` could not be written: {err}", target.display()))?;
        count += 1;
    }
    println!("`{project}`'s site is published: {count} files in `{}`.", folder.display());
    notes(&sent);
    Ok(())
}

async fn init(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, "the project")?;
    let asked = json!({ "blueprint": LIBRARY, "project": project, "wait": true });
    let applied = client.post("/api/apply", asked).await?;
    let finished = &applied["finished"];
    if finished["status"] != "ok" {
        let why = finished["error"].as_str().unwrap_or("it did not finish");
        return Err(format!("`{project}` was not given a design library: {why}"));
    }
    let (written, kept) = (finished["outputs"]["written"].as_u64(), finished["outputs"]["kept"].as_u64());
    show(client, &applied, || {
        let kept = match kept.unwrap_or(0) {
            0 => String::new(),
            1 => ", and left the one that was there as it was".to_string(),
            n => format!(", and left the {n} that were there as they were"),
        };
        let files = match written.unwrap_or(0) {
            1 => "one file".to_string(),
            n => format!("{n} files"),
        };
        format!(
            "`{project}` has a design library: {files} written{kept}. Its tokens are `design/tokens.json`, its \
             components `design/components/`, its screens `design/screens/` and where they are laid out \
             `design/canvas.json`, shown on its Design page."
        )
    });
    Ok(())
}
