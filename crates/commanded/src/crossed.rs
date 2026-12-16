//! A card among boards, and a board read a column at a time, as the client reads them: what a card waits on of
//! other boards and what of theirs waits on it (`GET /api/board/items/{id}/across`), the cards of other boards it
//! may wait on (`GET /api/board/{project}/elsewhere`), one column a window at a time (`GET
//! /api/board/{project}/columns/{column}/cards`), and a file as it stands at the tip of a card's branch (`GET
//! /api/board/items/{id}/file`). Each is a door to its route, read as whoever asks may read it.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

/// `board across|elsewhere|column|file ...`.
pub async fn board(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1).unwrap_or_default() {
        "across" => across(client, args).await,
        "elsewhere" => elsewhere(client, args).await,
        "column" => column(client, args).await,
        _ => file(client, args).await,
    }
}

/// A card of another board as a line: its id, where it stands and its title; nothing of one you may not read.
fn card_line(card: &Value) -> String {
    if card["hidden"] == json!(true) {
        return "a card you may not read".to_string();
    }
    let done = if card["done"] == json!(true) { ", done" } else { "" };
    format!("{}  {}{done}  {}", text(card, "id"), text(card, "status"), text(card, "title"))
}

/// `board across <card>`: what it waits on of other boards, and what of theirs waits on it.
async fn across(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the card")?;
    let read = client.get(&format!("/api/board/items/{}/across", encode(id))).await?;
    show(client, &read, || {
        let (waits, blocking) = (list(&read["waits_on"]), list(&read["blocking"]));
        if waits.is_empty() && blocking.is_empty() {
            return format!("{id} waits on no card of another board, and none of another board waits on it");
        }
        let mut lines = Vec::new();
        if !waits.is_empty() {
            lines.push(format!("{id} waits on:"));
            lines.extend(waits.iter().map(|card| format!("  {}", card_line(card))));
        }
        if !blocking.is_empty() {
            lines.push(format!("waiting on {id}:"));
            lines.extend(blocking.iter().map(|card| format!("  {}", card_line(card))));
        }
        lines.join("\n")
    });
    Ok(())
}

/// `board elsewhere <project> [<words>...] [--limit N]`: cards of other boards its cards may wait on.
async fn elsewhere(client: &Client, args: &Args) -> Result<(), String> {
    let limit = args.value("limit").map(|limit| format!("&limit={}", encode(limit))).unwrap_or_default();
    let project = args.need(2, "the project whose cards would wait")?;
    let words = args.words_from(3).join(" ");
    let at = format!("/api/board/{}/elsewhere?q={}{limit}", encode(project), encode(&words));
    let read = client.get(&at).await?;
    show(client, &read, || {
        let cards = list(&read["cards"]);
        if cards.is_empty() {
            return "no card of another board that you may read fits".to_string();
        }
        cards.iter().map(card_line).collect::<Vec<_>>().join("\n")
    });
    Ok(())
}

/// `board column <project> <column> [--sort S] [--limit N] [--after P | --at N]`: one column a window at a time.
async fn column(client: &Client, args: &Args) -> Result<(), String> {
    let mut asked = Vec::new();
    for flag in ["sort", "limit", "after", "at"] {
        if let Some(value) = args.value(flag) {
            asked.push(format!("{flag}={}", encode(value)));
        }
    }
    let project = args.need(2, "the project")?;
    let name = args.need(3, "the column, as `board columns <project>` says it")?;
    let query = if asked.is_empty() { String::new() } else { format!("?{}", asked.join("&")) };
    let read =
        client.get(&format!("/api/board/{}/columns/{}/cards{query}", encode(project), encode(name))).await?;
    show(client, &read, || {
        let cards = list(&read["cards"]);
        let mut lines =
            vec![format!("{} of {} cards in {name}, by {}", cards.len(), read["total"], text(&read, "sort"))];
        lines.extend(cards.iter().map(|card| format!("  {}  {}", text(card, "id"), text(card, "title"))));
        if let Some(after) = read["after"].as_str() {
            lines.push(format!("(more: --after {after})"));
        }
        lines.join("\n")
    });
    Ok(())
}

/// `board file <card> <path>`: a file as it stands at the tip of the card's branch.
async fn file(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the card")?;
    let path = args.need(3, "the file, by its path in the project")?;
    let read = client.get(&format!("/api/board/items/{}/file?path={}", encode(id), encode(path))).await?;
    show(client, &read, || {
        let mut said = text(&read, "text").to_string();
        if read["cut"] == json!(true) {
            said.push_str("\n(cut: the file is longer than is handed out)");
        }
        said
    });
    Ok(())
}
