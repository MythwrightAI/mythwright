//! What every command prints and asks with: a value as JSON or as its
//! summary, text made safe to print, a line asked of whoever types, the
//! project a command is about, and a run's steps as rows. Each command
//! family of this crate and of `cli` says what it says by these.

use std::io::{IsTerminal, Write};

use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, table, took};

/// Prints `value` as JSON when asked for it, else the summary.
pub fn show(client: &Client, value: &Value, summary: impl FnOnce() -> String) {
    if client.json {
        println!("{}", serde_json::to_string_pretty(value).unwrap_or_default());
    } else {
        let text = plain(&summary());
        if !text.is_empty() {
            println!("{text}");
        }
    }
}

/// Text as it is safe to print where somebody reads it: what a terminal
/// would obey and not show (an escape, a bell, a carriage return) is shown
/// as a mark. Much of what is printed was written by an agent or a
/// program, and a terminal does what such characters say: moves the
/// cursor, retitles the window, rewrites what was printed above.
pub fn plain(text: &str) -> String {
    let obeyed = |c: char| c.is_control() && c != '\n' && c != '\t';
    if !text.chars().any(obeyed) {
        return text.to_string();
    }
    text.chars().map(|c| if obeyed(c) { '\u{fffd}' } else { c }).collect()
}

pub fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

pub fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// Asks for a line of input. A secret is not echoed when typed at a
/// terminal that can be told so, which is Unix's (`stty`); elsewhere it
/// is shown as it is typed.
pub fn ask(label: &str, secret: bool) -> Result<String, String> {
    eprint!("{label}: ");
    let _ = std::io::stderr().flush();
    if secret && std::io::stdin().is_terminal() && agents::launches::Origin::here()?.is_some() {
        return Err("An agent cannot prompt for a secret at a terminal.".into());
    }
    let hide = secret && cfg!(unix) && std::io::stdin().is_terminal();
    if hide {
        let _ = std::process::Command::new("stty").arg("-echo").status();
    }
    let mut line = String::new();
    let read = std::io::stdin().read_line(&mut line);
    if hide {
        let _ = std::process::Command::new("stty").arg("echo").status();
        eprintln!();
    }
    read.map_err(|err| format!("could not read {label}: {err}"))?;
    Ok(line.trim_end_matches(['\n', '\r']).to_string())
}

pub fn given_or_ask(args: &Args, flag: &str, label: &str, secret: bool) -> Result<String, String> {
    match args.value(flag) {
        Some(value) => Ok(value.to_string()),
        None => ask(label, secret),
    }
}

pub fn project_of(args: &Args) -> Option<String> {
    args.value("project")
        .map(str::to_string)
        .or_else(|| std::env::var(brand::env_var("PROJECT")).ok().filter(|p| !p.is_empty()))
}

pub fn step_rows(run: &Value) -> String {
    let decided = list(&run["steps"]).iter().any(|step| step["decided"]["do"].is_string());
    let rows: Vec<Vec<String>> = list(&run["steps"])
        .iter()
        .map(|step| {
            let duration = match (step["started"].as_i64(), step["finished"].as_i64()) {
                (Some(started), Some(finished)) if step["status"] != "skipped" => took(finished - started),
                _ => String::new(),
            };
            let mut row = vec![format!("  {}", text(step, "step"))];
            // A behaviour's decision says the action it was decided as.
            if decided {
                row.push(step["decided"]["do"].as_str().map_or(String::new(), |does| format!("({does})")));
            }
            row.extend([text(step, "status").into(), duration, text(step, "error").into()]);
            row
        })
        .collect();
    table(&rows)
}
