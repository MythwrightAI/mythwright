//! `conductor [<project>]`: the conductors, read: each with what it acts
//! as and how many processes it looks after; or one, with what it looks
//! after and what of its project nothing live looks after.

use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, encode, table};
use crate::work::{list, show, text};

pub async fn conductor(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        None => {
            let found = client.get("/api/conductors").await?;
            show(client, &found, || every(&found));
        }
        // Applied again now, with its settings file as it stands: `@`, or nothing, for the factory's.
        Some("apply") => {
            let place = args.word(2).unwrap_or("@");
            let applied = client
                .post(&format!("/api/conductors/{}/apply", encode(place)), serde_json::json!({}))
                .await?;
            show(client, &applied, || {
                let made = if applied["created"] == true { "made" } else { "applied again" };
                format!("the conductor of {place} is {}, {made}", text(&applied, "process"))
            });
        }
        Some(project) => {
            let found = client.get(&format!("/api/conductors/{}", encode(project))).await?;
            show(client, &found, || one(&found));
        }
    }
    Ok(())
}

fn every(found: &Value) -> String {
    let mut rows = vec![["where", "process", "acts as", "looks after"].map(str::to_string).to_vec()];
    for one in list(&found["conductors"]) {
        let place = match text(one, "project") {
            "@" => "the factory (@)".to_string(),
            project => project.to_string(),
        };
        let count = one["looks_after"].as_u64().unwrap_or(0);
        rows.push(vec![
            place,
            text(one, "process").to_string(),
            text(one, "actor").to_string(),
            count.to_string(),
        ]);
    }
    match list(&found["conductors"]).is_empty() {
        true => "no conductor runs".to_string(),
        false => table(&rows),
    }
}

fn process(one: &Value) -> Vec<String> {
    vec![
        text(one, "id").to_string(),
        text(one, "blueprint").to_string(),
        text(one, "key").to_string(),
        text(one, "status").to_string(),
    ]
}

fn one(found: &Value) -> String {
    let mut out = match found["process"]["id"].as_str() {
        Some(id) => format!("its conductor is {id}, as {}\n", text(found, "actor")),
        None => "it has no conductor running\n".to_string(),
    };
    for (said, at) in [
        ("it looks after", "looks_after"),
        ("of its place, nothing live looks after", "unlooked"),
        ("failed, and not decided yet", "undecided"),
        ("failed on its first run", "failed_first"),
        ("failed before it was looked after, which is never decided", "failed_before"),
    ] {
        let all = list(&found[at]);
        match all.is_empty() {
            true => out.push_str(&format!("\n{said}: nothing\n")),
            false => {
                let mut rows = vec![["process", "blueprint", "key", "status"].map(str::to_string).to_vec()];
                rows.extend(all.iter().map(process));
                out.push_str(&format!("\n{said}:\n{}", table(&rows)));
            }
        }
    }
    out.trim_end().to_string()
}

/// `offer [show] <message>|@` and `offer take <message>|@ <key>`: what a
/// conductor's message offers to begin, each with what it begins; and one
/// taken as you. `@` is what the factory's conductor offered as it first
/// spoke in its channel.
pub async fn offer(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    match (args.word(1), args.word(2), args.word(3)) {
        (Some("take"), Some(message), Some(key)) => take(client, message, key).await,
        (Some("take"), ..) => {
            Err(format!("say which message and which of its offers: `{cli} offer take <message> <key>`"))
        }
        (Some("show"), Some(message), _) | (Some(message), None, _) if message != "show" => {
            let found = client.get(&format!("/api/messages/{}/offers", encode(message))).await?;
            show(client, &found, || offers(&found));
            Ok(())
        }
        _ => Err(format!(
            "say which message: `{cli} offer <message>`, or `@` for what the factory's conductor offered"
        )),
    }
}

/// `tour`, and `begin a project`: what the factory's conductor offered as
/// it first spoke, taken as you, by its key.
pub async fn offered(client: &Client, args: &Args, key: &str) -> Result<(), String> {
    if args.word(0) == Some("begin") && (args.word(1), args.word(2)) != (Some("a"), Some("project")) {
        return Err(format!("`{} begin a project` is how it is said", brand::CLI));
    }
    take(client, "@", key).await
}

async fn take(client: &Client, message: &str, key: &str) -> Result<(), String> {
    let path = format!("/api/messages/{}/offers/{}", encode(message), encode(key));
    let taken = client.post(&path, serde_json::json!({})).await?;
    show(client, &taken, || match taken["found"] == true {
        true => format!("begun for you already: {}", text(&taken, "instance")),
        false => format!("begun, as you: {} ({})", text(&taken, "instance"), text(&taken, "blueprint")),
    });
    Ok(())
}

fn offers(found: &Value) -> String {
    let all = list(&found["offers"]);
    if all.is_empty() {
        return "it offers nothing".to_string();
    }
    let mut out = String::new();
    for one in all {
        out.push_str(&format!(
            "{}  {}\n  {}\n  {}\n",
            text(one, "key"),
            text(one, "title"),
            text(one, "says"),
            text(one, "begins")
        ));
        if let Some(id) = one["process"]["id"].as_str() {
            out.push_str(&format!("  begun for you already: {id} ({})\n", text(&one["process"], "status")));
        }
    }
    out.trim_end().to_string()
}
