//! `board remove <card>`: a card taken off its board into the Trash, as
//! the client's Remove does (`DELETE /api/board/items/{id}`), asked to be
//! refused where an agent has it in hand (`in_hand=refuse`, card 1341).
//! What waited on it is said, which waits on it no more (card 1342). The
//! daemon decides all of it; this says what it answered.

use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{list, show, text};

pub async fn remove(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the card")?;
    let path = format!("/api/board/items/{}?in_hand=refuse", encode(id));
    let gone = client.call(reqwest::Method::DELETE, &path, None).await?;
    show(client, &gone, || said(id, &gone));
    Ok(())
}

/// Where it went, and what waited on it.
fn said(id: &str, gone: &Value) -> String {
    let cli = brand::CLI;
    let mut lines = vec![match (gone["trash"].as_str(), gone["kept"].as_i64()) {
        (Some(trash), Some(days)) => format!(
            "took {id} away, into the Trash as `{trash}` for {days} days; `{cli} trash restore {trash}` gives it back"
        ),
        (Some(trash), None) => {
            format!(
                "took {id} away, into the Trash as `{trash}`; `{cli} trash restore {trash}` gives it back"
            )
        }
        (None, _) => format!("took {id} away, for good: this factory keeps nothing deleted"),
    }];
    let waited: Vec<String> = list(&gone["waited"])
        .iter()
        .map(|card| format!("  {}  {} ({})", text(card, "id"), text(card, "title"), text(card, "status")))
        .collect();
    let unseen = gone["unseen"].as_u64().unwrap_or(0);
    if !waited.is_empty() || unseen > 0 {
        lines.push("What waited on it waits on it no more, until it is given back:".to_string());
        lines.extend(waited);
        match unseen {
            0 => {}
            1 => lines.push("  and a card you may not read".to_string()),
            many => lines.push(format!("  and {many} cards you may not read")),
        }
    }
    lines.join("\n")
}
