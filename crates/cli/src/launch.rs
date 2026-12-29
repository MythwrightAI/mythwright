//! Local children do not pass through the daemon's normal action checks.
//! Ask the originating daemon, independently of the client destination.
//! The turn's original grant remains a ceiling if its slot changes.

use agents::launches::Origin;
use catalogue::{Request, Verb};
use std::time::Duration;

async fn allowed(origin: &Origin, argv: Option<&[String]>) -> Result<bool, String> {
    let unavailable = || "The factory did not confirm this command. Ask a person on the card.".to_string();
    let token = std::fs::read_to_string(&origin.token).map_err(|_| unavailable())?;
    let request = Request::asking(Verb::Post, "/api/me/launch".into(), Some(serde_json::json!(argv)));
    let response = link::tls::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|_| unavailable())?
        .post(format!("{}{}", origin.url, request.path))
        .bearer_auth(token.trim())
        .json(&request.body)
        .send()
        .await
        .map_err(|_| unavailable())?;
    if response.status() == reqwest::StatusCode::FORBIDDEN {
        return Ok(false);
    }
    let answer = response
        .error_for_status()
        .map_err(|_| unavailable())?
        .json::<serde_json::Value>()
        .await
        .map_err(|_| unavailable())?;
    if answer["allowed"] != origin.slot {
        return Err(unavailable());
    }
    Ok(origin.permits(argv))
}

pub async fn check(name: &str, argv: Option<&[String]>) -> Result<bool, String> {
    let Some(origin) = Origin::here()? else { return Ok(false) };
    if !allowed(&origin, argv).await? {
        let command = argv.map(|args| args.join(" ")).unwrap_or_else(|| format!("{} {name}", brand::CLI));
        return Err(format!(
            "Your slot does not name `{command}` as a command you may run. Ask a person on the card to allow it."
        ));
    }
    Ok(origin.restricted())
}

/// The private wrapper entry points run before the normal runtime exists.
pub fn internal(name: &str) -> Result<(), String> {
    if Origin::here()?.is_some() {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?
            .block_on(check(name, None))?;
    }
    Ok(())
}
