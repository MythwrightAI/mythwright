//! `board route`: a card sent to another stage than its merge's router
//! would send it, with why. One riding a train whose gates are running
//! goes there once its train lands.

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
