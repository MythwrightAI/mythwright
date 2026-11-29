//! `board route`: a card sent to another stage than its merge's router
//! would send it, with why. One riding a train whose gates are running
//! goes there once its train lands. And `board train cancel`: a stage's
//! train whose gates run, cancelled, its cards back to gathering.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{show, text};

pub async fn route(client: &Client, args: &Args) -> Result<(), String> {
    let (id, to) =
        (args.need(2, "the card")?, args.need(3, "the stage it goes to, by its title or its column")?);
    let path = format!("/api/board/items/{}/route", encode(id));
    let routed = client.post(&path, json!({ "to": to, "why": args.value("why") })).await?;
    show(client, &routed, || text(&routed, "says").to_string());
    Ok(())
}

pub async fn train(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(2) {
        Some("cancel") => {}
        _ => return Err("what of the train? `board train cancel <project> <stage> [--why TEXT]`".into()),
    }
    let (project, stage) =
        (args.need(3, "the project")?, args.need(4, "the stage, by its title or its column")?);
    let path = format!("/api/board/{}/trains/{}/cancel", encode(project), encode(stage));
    let cancelled = client.post(&path, json!({ "why": args.value("why") })).await?;
    show(client, &cancelled, || text(&cancelled, "says").to_string());
    Ok(())
}

/// `board review`: what a card's review is under, a field at a line, each
/// with where it comes from: the card's own, its column's, or the default.
pub async fn review(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the card")?;
    let laid = client.get(&format!("/api/board/items/{}/review", encode(id))).await?;
    show(client, &laid, || {
        let stage = laid["stage"].as_str().map(|stage| format!(" in {stage}")).unwrap_or_default();
        let mut lines = vec![format!("{id} is reviewed{stage}:")];
        for cell in laid["cells"].as_array().into_iter().flatten() {
            let from = match cell["from"].as_str() {
                Some("card") => "this card's",
                Some("column") => "its column's",
                _ => "the default",
            };
            let value = match &cell["value"] {
                Value::String(said) => said.clone(),
                other => other.to_string(),
            };
            lines.push(format!("  {:<8} {value:<10} {from}", text(cell, "name")));
        }
        lines.join("\n")
    });
    Ok(())
}

/// `board diff <card> [--whole]`: what a card's work changed on its own
/// branch, its commits and git's summary, and with `--whole` the change
/// itself; `board talking <card>`: which agents follow what is said on it.
pub async fn talked(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the card")?;
    if args.word(1) == Some("talking") {
        let talk = client.get(&format!("/api/board/items/{}/talking", encode(id))).await?;
        show(client, &talk, || {
            let following: Vec<&str> =
                talk["following"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            match (following.as_slice(), talk["follows"] == true) {
                (_, false) => format!(
                    "agents named on {id} answer only where they are named: its board has them follow nothing"
                ),
                ([], true) => format!("no agent follows what is said on {id}"),
                (some, true) => format!(
                    "{} follow{} what is said on {id}",
                    some.join(", "),
                    if some.len() == 1 { "s" } else { "" }
                ),
            }
        });
        return Ok(());
    }
    let whole = if args.has("whole") { "?whole=true" } else { "" };
    let diff = client.get(&format!("/api/board/items/{}/diff{whole}", encode(id))).await?;
    show(client, &diff, || {
        let worked = &diff["worked"];
        if worked.is_null() {
            return text(&diff, "said").to_string();
        }
        let mut lines = vec![format!("{id} is worked on {}:", text(worked, "branch"))];
        for one in worked["commits"].as_array().into_iter().flatten() {
            let commit: String = text(one, "commit").chars().take(10).collect();
            lines.push(format!("  {commit} {}", text(one, "subject")));
        }
        lines.push(text(worked, "stat").to_string());
        if let Some(patch) = worked["patch"].as_str().filter(|patch| !patch.is_empty()) {
            lines.push(String::new());
            lines.push(patch.trim_end().to_string());
            if worked["cut"] == true {
                lines.push("(cut here: the whole of it is the branch's)".to_string());
            }
        }
        lines.join("\n")
    });
    Ok(())
}
