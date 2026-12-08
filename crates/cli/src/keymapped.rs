//! `keymap`: the keys whoever asks bound to the client's commands
//! themselves, kept with their account (`help keymap`). Which commands
//! there are and the client's own keys are the client's (System › Hotkeys
//! lists both); what is here is the person's own lines over them:
//!
//! ```text
//! keymap [list]                                 your own bindings, each with its context
//! keymap set <keys> <command> [--context C]     bind keys to a command there
//! keymap unbind <keys> [--context C]            have the keys do nothing there, the client's own binding too
//! keymap reset <keys> [--context C]             take your own line away, so what the client binds holds again
//! keymap vim [on|off]                           whether Vim mode is on in the client, or turn it on or off
//! ```
//!
//! `mw keys` was taken already: it is the keys for scripts (`help key`).

use std::collections::BTreeMap;

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, table};
use crate::work::{list, show, text};

type Sections = BTreeMap<String, BTreeMap<String, Value>>;

pub async fn run(client: &Client, args: &Args) -> Result<(), String> {
    let what = args.word(1).unwrap_or("list");
    let context = args.value("--context").unwrap_or("anywhere").to_string();
    if what == "vim" {
        let kept = match args.word(2) {
            None => client.get("/api/keymap").await?,
            Some(word @ ("on" | "off")) => {
                client.call(Method::PUT, "/api/keymap/vim", Some(json!({ "vim": word == "on" }))).await?
            }
            Some(other) => {
                return Err(format!("`keymap vim {other}` is not a command: it is `keymap vim on` or `off`"));
            }
        };
        let on = kept["vim"].as_bool().unwrap_or(false);
        show(client, &kept, || {
            if on {
                "Vim mode is on in the client.".to_string()
            } else {
                format!("Vim mode is off in the client: `{} keymap vim on` turns it on.", brand::CLI)
            }
        });
        return Ok(());
    }
    if what == "list" {
        let kept = client.get("/api/keymap").await?;
        show(client, &kept, || said(&kept["keymap"]));
        return Ok(());
    }
    let written = args.need(2, "the keys, as `ctrl+shift+p` or `g g`")?;
    let keys = people::keymap::keys(written)?;
    if !people::keymap::CONTEXTS.contains(&context.as_str()) {
        return Err(format!(
            "`{context}` is no context keys are bound in: it is one of {}",
            people::keymap::CONTEXTS.join(", ")
        ));
    }
    let bound = match what {
        "set" => Some(Value::String(args.need(3, "the command's id, as `format.bold`")?.to_string())),
        "unbind" => Some(Value::Null),
        "reset" => None,
        other => {
            return Err(format!(
                "`keymap {other}` is not a command; `{} help keymap` says what is",
                brand::CLI
            ));
        }
    };
    let kept = client.get("/api/keymap").await?;
    let mut sections = sections_of(&kept["keymap"]);
    let section = sections.entry(context.clone()).or_default();
    let was = match bound.clone() {
        Some(bound) => section.insert(keys.clone(), bound),
        None => section.remove(&keys),
    };
    let asked: Vec<Value> = sections
        .into_iter()
        .map(|(context, bindings)| json!({ "context": context, "bindings": bindings }))
        .collect();
    let came = client.call(Method::PUT, "/api/keymap", Some(json!(asked))).await?;
    show(client, &came, || match (bound, was) {
        (None, None) => {
            format!("You bound nothing to `{keys}` in {context}: what the client binds there holds.")
        }
        (None, Some(_)) => format!("`{keys}` in {context} is the client's again."),
        (Some(Value::Null), _) => format!("`{keys}` does nothing in {context} now."),
        (Some(command), _) => format!("`{keys}` runs {} in {context}.", command.as_str().unwrap_or_default()),
    });
    Ok(())
}

/// A keymap as the daemon keeps it, by context and then by keys.
fn sections_of(keymap: &Value) -> Sections {
    let mut sections = Sections::new();
    for section in list(keymap) {
        let into = sections.entry(text(section, "context").to_string()).or_default();
        for (keys, command) in section["bindings"].as_object().into_iter().flatten() {
            into.insert(keys.clone(), command.clone());
        }
    }
    sections
}

/// Each of one's own bindings as a line: where, the keys, and what they run.
fn said(keymap: &Value) -> String {
    let mut rows = vec![vec!["context".to_string(), "keys".to_string(), "command".to_string()]];
    for section in list(keymap) {
        for (keys, command) in section["bindings"].as_object().into_iter().flatten() {
            let runs = command.as_str().map_or("(nothing: unbound)".to_string(), str::to_string);
            rows.push(vec![text(section, "context").to_string(), keys.clone(), runs]);
        }
    }
    if rows.len() == 1 {
        return format!(
            "You have bound no keys yourself: the client's own hold everywhere (System › Hotkeys, or Ctrl+/, lists \
             them). `{} keymap set ctrl+shift+o palette.show` binds some.",
            brand::CLI
        );
    }
    table(&rows)
}
