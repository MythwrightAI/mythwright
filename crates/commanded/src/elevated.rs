//! Elevated access from the command line (`people::elevated`).
//!
//! `elevate` elevates this terminal's session for the factory's minutes:
//! by proving this machine's data folder where it can, else with the
//! password asked at the terminal. `elevate <code>` elevates the page that
//! shows that code instead, by the same proof. `elevate --end` ends it.
//! `elevations` is the record of who was elevated, how, and what they did.
//!
//! A command refused for want of elevated access is asked again, elevated
//! for that one request alone, by the client itself where it can prove the
//! folder (`Client::answer`): nothing is left elevated by it.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, ago, now_ms, table, took};
use crate::shown::{list, show, text};

/// The header that elevates one request by itself (`api::routes::elevated::ONCE`).
pub const ONCE: &str = "x-elevate";

/// How long is left of an elevation that lasts until `until`.
fn left(until: i64) -> String {
    // In whole minutes, a minute begun counted whole.
    took(((until - now_ms()).max(0) + 59_999) / 60_000 * 60_000)
}

pub async fn elevate(client: &Client, args: &Args) -> Result<(), String> {
    if args.has("end") {
        let ended = client.call(reqwest::Method::DELETE, "/api/me/elevate", None).await?;
        show(client, &ended, || match ended["ended"].as_bool() {
            Some(true) => "elevated access ended".to_string(),
            _ => "nothing was elevated".to_string(),
        });
        return Ok(());
    }
    if let Some(code) = args.word(1) {
        let (nonce, proof) = client.data_proof(Ok(client.data_asked())).await?;
        let made =
            client.post("/api/me/elevate", json!({ "code": code, "nonce": nonce, "proof": proof })).await?;
        let until = made["elevation"]["until"].as_i64().unwrap_or_default();
        show(client, &made, || {
            format!(
                "the page that showed {code} is elevated for {}, proved by this machine's data folder",
                left(until)
            )
        });
        return Ok(());
    }
    let made = match client.data_proof(Ok(client.data_asked())).await {
        Ok((nonce, proof)) => {
            client.post("/api/me/elevate", json!({ "nonce": nonce, "proof": proof })).await?
        }
        Err(_) if std::io::IsTerminal::is_terminal(&std::io::stdin()) => {
            let password = crate::shown::ask("your password, to confirm it's you", true)?;
            client.post("/api/me/elevate", json!({ "password": password })).await?
        }
        Err(cannot) => return Err(cannot),
    };
    let until = made["elevation"]["until"].as_i64().unwrap_or_default();
    show(client, &made, || {
        format!(
            "elevated for {}, proved by {}; `{} elevate --end` ends it",
            left(until),
            if text(&made["elevation"], "proved") == "password" {
                "your password"
            } else {
                "this machine's data folder"
            },
            brand::CLI
        )
    });
    Ok(())
}

pub async fn elevations(client: &Client, args: &Args) -> Result<(), String> {
    let limit = args.value("limit").unwrap_or("50");
    let all = if args.has("all") { "&all=true" } else { "" };
    let record = client.get(&format!("/api/elevations?limit={limit}{all}")).await?;
    show(client, &record, || {
        let now = now_ms();
        let mut rows: Vec<Vec<String>> = Vec::new();
        for one in list(&record["elevations"]) {
            let began = one["began"].as_i64().unwrap_or_default();
            let how = match (one["ended"].as_i64(), one["how"].as_str()) {
                (Some(_), Some(how)) => how.to_string(),
                _ => format!("lasts {} more", left(one["until"].as_i64().unwrap_or_default())),
            };
            rows.push(vec![
                ago(now, began),
                text(one, "name").to_string(),
                text(one, "proved").to_string(),
                how,
                one["why"].as_str().unwrap_or("").to_string(),
            ]);
            for did in list(&one["did"]) {
                let status = did["status"].as_i64().unwrap_or_default();
                rows.push(vec![
                    String::new(),
                    format!("  {} {}", text(did, "method"), text(did, "path")),
                    status.to_string(),
                    String::new(),
                    String::new(),
                ]);
            }
        }
        match rows.is_empty() {
            true => "nobody was elevated".to_string(),
            false => table(&rows),
        }
    });
    Ok(())
}

/// What a person's elevation is, as `whoami` says it: nothing where none.
pub fn said(me: &Value) -> Option<String> {
    let until = me["elevation"]["until"].as_i64()?;
    Some(format!("elevated for {} more (`{} elevate --end` ends it)", left(until), brand::CLI))
}

pub async fn terminals(client: &Client, args: &Args) -> Result<(), String> {
    match (args.word(1), args.word(2), args.word(3)) {
        (None, None, None) => {
            let result = client.get("/api/terminals").await?;
            show(client, &result, || {
                let rows: Vec<_> = list(&result["terminals"])
                    .iter()
                    .map(|s| {
                        vec![
                            text(s, "id").to_string(),
                            text(s, "project").to_string(),
                            text(s, "folder").to_string(),
                        ]
                    })
                    .collect();
                if rows.is_empty() { "No open terminals.".into() } else { table(&rows) }
            });
        }
        (Some("close"), Some(id), None)
            if id.starts_with("terminal_") && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') =>
        {
            let result = client.post(&format!("/api/terminals/{id}/close"), json!({})).await?;
            show(client, &result, || format!("Closed {id}."));
        }
        _ => return Err(format!("Use `{} terminals [close <id>]`.", brand::CLI)),
    }
    Ok(())
}
