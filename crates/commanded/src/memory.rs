//! `memory`: how much of this machine's memory what the factory starts may
//! use (`help memory`), shown, and changed: `memory all 12GB`, `memory each usual`.

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::Client;
use crate::shown::{list, show, text};

pub async fn run(client: &Client, args: &Args) -> Result<(), String> {
    let standing = match args.word(1) {
        None => client.get("/api/system/memory").await?,
        Some(which @ ("all" | "each")) => {
            // `12 GB` said as two words is one amount.
            args.need(2, "how much: an amount (12GB), usual, or none for no limit")?;
            let asked = json!({ which: args.rest(2) });
            client.call(Method::PUT, "/api/system/memory", Some(asked)).await?
        }
        Some("on-failure") => {
            let policy = args.need(2, "say refuse or warn")?;
            client.call(Method::PUT, "/api/system/memory", Some(json!({"on_failure":policy}))).await?
        }
        Some(other) => {
            return Err(format!(
                "`{other}` is no limit: say `all` (everything the factory starts), `each` (each thing it starts) or `on-failure`"
            ));
        }
    };
    show(client, &standing, || said(&standing));
    Ok(())
}

/// How the limits stand, as a person reads it.
fn said(standing: &Value) -> String {
    let limit = |name: &str| {
        let usual = if text(standing, name) == "usual" { ", the usual on this machine" } else { "" };
        match standing["held"][name].as_u64() {
            Some(bytes) => format!("{}{usual}", kernel::memory::size(bytes)),
            None => "no limit".to_string(),
        }
    };
    let mut lines = match standing["why"].as_str() {
        Some(why) => vec![
            format!("No limit on memory is held: {}.", why.trim_end_matches('.')),
            format!(
                "Said for where one can be: {} for everything, {} for each thing started.",
                text(standing, "all"),
                text(standing, "each")
            ),
        ],
        None => vec![
            format!("Everything the factory starts: {}.", limit("all")),
            format!("Each thing it starts (a turn, a step, a service, a block of code): {}.", limit("each")),
        ],
    };
    if let Some(policy) = standing["on_failure"].as_str() {
        let action = if policy == "warn" { "warn and run" } else { "refuse new work" };
        lines.push(format!("If a memory limit cannot be verified, {action}."));
    }
    if let Some(used) = standing["used"].as_u64() {
        let machine = standing["machine"].as_u64().unwrap_or_default();
        lines.push(format!(
            "In use now: {} of this machine's {}.",
            kernel::memory::size(used),
            kernel::memory::size(machine)
        ));
    }
    let ended = list(&standing["ended"]);
    if !ended.is_empty() {
        lines.push(String::new());
        lines.push("Ended for lack of memory since the daemon started, the last first:".into());
        lines.extend(ended.iter().map(|one| format!("  {}", text(one, "said"))));
    }
    lines.join("\n")
}
