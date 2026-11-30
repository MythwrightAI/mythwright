//! `api <METHOD> <path> [--body JSON|-]`: one request of the daemon's HTTP
//! API, sent as this terminal is signed in, and what it answered printed
//! as it came: what the client's API page copies a request it tried as.

use reqwest::Method;
use serde_json::Value;

use crate::args::Args;
use crate::client::Client;

const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE"];

pub async fn api(client: &Client, args: &Args) -> Result<(), String> {
    let usage = format!("`{} api <METHOD> <path> [--body JSON|-]`, as `GET /api/meta`", brand::CLI);
    let said = body_given(args)?;
    let method = args.need(1, &format!("the method: {usage}"))?.to_ascii_uppercase();
    if !METHODS.contains(&method.as_str()) {
        return Err(format!("`{method}` is no method the API answers: one of {}", METHODS.join(", ")));
    }
    let path = args.need(2, &format!("the path: {usage}"))?;
    if !path.starts_with('/') {
        return Err(format!("`{path}` is no path: write it from the daemon's address, as `/api/meta`"));
    }
    let body = match said {
        None => None,
        Some(text) => Some(serde_json::from_str::<Value>(&text).map_err(|err| {
            format!("what was given after `--body` is not JSON ({err}); write it as `--body '{{\"title\": \"A card\"}}'`")
        })?),
    };
    args.heed().check()?;
    let method = Method::from_bytes(method.as_bytes()).map_err(|err| err.to_string())?;
    let answer = client.call(method, path, body).await?;
    match &answer {
        Value::String(text) => println!("{text}"),
        other => println!("{}", serde_json::to_string_pretty(other).unwrap_or_default()),
    }
    Ok(())
}

/// What `--body` says: its value, or standard input where it is `-`.
fn body_given(args: &Args) -> Result<Option<String>, String> {
    match args.value("body") {
        Some("-") => {
            let mut text = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut text)
                .map_err(|err| format!("standard input could not be read for `--body -`: {err}"))?;
            Ok(Some(text))
        }
        other => Ok(other.map(str::to_string)),
    }
}
