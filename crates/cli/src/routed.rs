//! `board route`: a card sent to another stage than its merge's router
//! would send it, with why. One riding a train whose gates are running
//! goes there once its train lands. And `board train cancel`: a stage's
//! train whose gates run, cancelled, its cards back to gathering.

use serde_json::json;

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
