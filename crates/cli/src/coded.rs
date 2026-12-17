//! `code`: a page's blocks of code, run behind the wall (`help code`).
//!
//! ```text
//! code                                          whether it is on, and each language's runner and whether it can run here
//! code on | code off                            install, or remove, the package that says the runners
//! code block <page> <n> [--seconds N] [--allow W]...   run block n of a page as the page keeps it
//! code page <page>                              the last run of each block of a page
//! code shown <project> [all|own]                whether a project keeps runs for all who read it, or for who ran each
//! code tests <page> [<name>] [--file F|--none]  a page's hidden tests, listed, one whole, kept or taken away
//! ```
//!
//! On and off is the package being installed or not: which one it is, is
//! found by what it brings (`runners`), never by its name.

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::show;

pub async fn run(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        None | Some("status") => status(client).await,
        Some(word @ ("on" | "off")) => switch(client, word == "on").await,
        Some("block") => block(client, args).await,
        Some("tests") => commanded::seldom::tests(client, args).await,
        Some("page") => {
            let page = args.need(2, "the page, as `topic:<id>` or `file:<project>:<path>`")?;
            let runs = client.get(&format!("/api/code/runs?page={}", encode(page))).await?;
            show(client, &runs, || {
                let all = runs["runs"].as_array().cloned().unwrap_or_default();
                if all.is_empty() {
                    return "No block of it has been run.".to_string();
                }
                all.iter().map(said).collect::<Vec<_>>().join("\n\n")
            });
            Ok(())
        }
        Some("shown") => {
            let project = args.need(2, "the project")?;
            let path = format!("/api/code/projects/{}", encode(project));
            let kept = match args.word(3) {
                None => client.get(&path).await?,
                Some(shown) => client.call(Method::PUT, &path, Some(json!({ "shown": shown }))).await?,
            };
            show(client, &kept, || match kept["shown"].as_str() {
                Some("own") => format!("{project} keeps the last run of each block for who ran it alone."),
                _ => format!("{project} keeps the last run of each block for whoever reads its pages."),
            });
            Ok(())
        }
        Some(other) => {
            Err(format!("`code {other}` is not a command; `{} help code` says what is", brand::CLI))
        }
    }
}

async fn status(client: &Client) -> Result<(), String> {
    let status = client.get("/api/code").await?;
    // Off is answered, not refused, so that a page asking is not told "not found": said here as before, as what went wrong.
    if let Some(off) = status["off"].as_str() {
        return Err(off.to_string());
    }
    show(client, &status, || {
        let mut lines = vec![format!(
            "Running blocks of code is on (the package `{}`).",
            status["package"].as_str().unwrap_or("")
        )];
        if status["wall"]["held"] != true {
            lines.push(format!("No wall is held here: {}.", status["wall"]["why"].as_str().unwrap_or("")));
        }
        for runner in status["runners"].as_array().into_iter().flatten() {
            let languages: Vec<&str> =
                runner["languages"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            let how = match runner["ready"] == true {
                true => format!("runs here with `{}`", runner["tool"].as_str().unwrap_or("")),
                false => runner["why"].as_str().unwrap_or("").to_string(),
            };
            lines.push(format!("  {}: {how}", languages.join(", ")));
        }
        if let Some(gpu) = status["gpu"].as_str() {
            lines.push(format!("A runner that needs the GPU runs on {gpu}."));
        }
        lines.join("\n")
    });
    Ok(())
}

/// The package installed, or offered, that says runners.
fn runners_of(packages: &Value, list: &str) -> Option<String> {
    packages[list]
        .as_array()?
        .iter()
        .find(|package| !package["runners"].is_null())
        .and_then(|package| package["name"].as_str().map(str::to_string))
}

async fn switch(client: &Client, on: bool) -> Result<(), String> {
    let packages = client.get("/api/packages").await?;
    let installed = runners_of(&packages, "packages");
    match (on, installed) {
        (true, Some(name)) => println!("Running blocks of code is on already (the package `{name}`)."),
        (true, None) => {
            let name = runners_of(&packages, "offered").ok_or_else(|| {
                "No package that runs blocks of code came with this program, so it cannot be turned on here.".to_string()
            })?;
            client.post("/api/packages", json!({ "name": name })).await?;
            println!("Running blocks of code is on: a block whose language has a runner here has Run.");
        }
        (false, Some(name)) => {
            client.call(Method::DELETE, &format!("/api/packages/{name}"), None).await?;
            println!("Running blocks of code is off.");
        }
        (false, None) => println!("Running blocks of code is off already."),
    }
    Ok(())
}

async fn block(client: &Client, args: &Args) -> Result<(), String> {
    let page = args.need(2, "the page, as `topic:<id>` or `file:<project>:<path>`")?;
    let block: u64 = args
        .need(3, "which block of the page that names its language, from nought")?
        .parse()
        .map_err(|_| "the block is a whole number from nought".to_string())?;
    let mut body = json!({ "page": page, "block": block, "allow": args.values("allow") });
    if let Some(seconds) = args.value("seconds") {
        body["seconds"] =
            json!(seconds.parse::<u64>().map_err(|_| "`--seconds` is a whole number".to_string())?);
    }
    let answer = client.post("/api/code/run", body).await?;
    if let Some(asks) = answer["asks"].as_str() {
        return Err(format!(
            "{} Run it again with `--allow {asks}` to say yes.",
            answer["said"].as_str().unwrap_or("")
        ));
    }
    show(client, &answer, || said(&answer["run"]));
    let outcome = &answer["run"]["outcome"];
    match outcome["exit"] == 0 && outcome["stopped"].is_null() {
        true => Ok(()),
        false => Err(String::new()),
    }
}

/// A run, as it is read in a terminal: what it printed, its errors, and how it ended.
fn said(run: &Value) -> String {
    let outcome = &run["outcome"];
    let mut lines = vec![format!(
        "block {} ({}), run by {}:",
        run["block"],
        run["language"].as_str().unwrap_or(""),
        run["who"].as_str().unwrap_or("")
    )];
    for (part, name) in [("output", ""), ("errors", "errors:")] {
        let text = outcome[part].as_str().unwrap_or("");
        if !text.is_empty() {
            if !name.is_empty() {
                lines.push(name.to_string());
            }
            lines.push(text.trim_end().to_string());
        }
    }
    let ended = match (outcome["exit"].as_i64(), outcome["signal"].as_i64()) {
        (Some(code), _) => format!("ended with {code}"),
        (None, Some(signal)) => format!("ended by signal {signal}"),
        _ => "ended".to_string(),
    };
    lines.push(format!("{ended} in {} ms", outcome["ms"]));
    if let Some(stopped) = outcome["stopped"].as_str() {
        lines.push(stopped.to_string());
    }
    if let Some(gpu) = outcome["gpu"].as_str() {
        lines.push(format!("on {gpu}"));
    }
    lines.join("\n")
}
