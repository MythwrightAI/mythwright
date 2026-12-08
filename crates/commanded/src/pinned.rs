//! The tabs pinned to a channel's Tools panel: listed (the channel's, for
//! everybody in it, and the asker's own there), one pinned or unpinned for
//! the asker alone (kept with their account, as the client keeps them), or
//! with `--everyone` for everybody in the channel, by its managers.
//!
//! A tab is said by the line it is known by (`kernel::pinned`): `activity`,
//! `board:shop`, `table:shop:tickets#newest`, `topic:<id>`; and a message
//! said there, `message:<id>`, which is pinned for everybody or not at all.

use kernel::pinned::Pinned;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode, table};
use crate::shown::{show, text};

fn list(value: &Value) -> Vec<Value> {
    value.as_array().cloned().unwrap_or_default()
}

/// `channel pins <channel>`, `channel pin <channel> <tab> [--everyone]`, `channel unpin <channel> <tab> [--everyone]`.
pub async fn pinned(client: &Client, args: &Args, channel: &str, for_everyone: bool) -> Result<(), String> {
    let found = client.get(&format!("/api/channels/{}", encode(channel))).await?;
    let id = text(&found, "id").to_string();
    let path = format!("/api/channels/{}/pins", encode(&id));
    let doing = args.word(1).unwrap_or("pins");
    if doing != "pins" {
        let said = args.need(3, "the tab, as `activity`, `board:shop` or `table:shop:tickets#newest`")?;
        let tab = Pinned::from_key(said)?;
        // A message is pinned for everybody in its channel, and for nobody alone.
        match (doing, for_everyone || tab.kind == "message") {
            ("pin", true) => drop(client.post(&path, json!({ "tab": tab })).await?),
            (_, true) => {
                let gone = format!("{path}?key={}", encode(&tab.key()));
                drop(client.call(reqwest::Method::DELETE, &gone, None).await?);
            }
            (_, false) => {
                let read = client.get("/api/arranged").await?;
                let mut arrangement = match read["arrangement"].clone() {
                    Value::Null => json!({}),
                    kept => kept,
                };
                let ours = |one: &Value| one["channel"] == id.as_str() && same(&one["tab"], &tab);
                let mut tabs: Vec<Value> =
                    list(&arrangement["tabs"]).into_iter().filter(|one| !ours(one)).collect();
                if doing == "pin" {
                    tabs.push(json!({ "channel": id, "tab": tab }));
                }
                arrangement["tabs"] = json!(tabs);
                client.call(reqwest::Method::PUT, "/api/arranged", Some(arrangement)).await?;
            }
        }
    }
    let everyone = client.get(&path).await?;
    let arranged = client.get("/api/arranged").await.unwrap_or_default();
    let mine: Vec<Value> = list(&arranged["arrangement"]["tabs"])
        .into_iter()
        .filter(|one| one["channel"] == id.as_str())
        .collect();
    let answer = json!({ "pins": everyone["pins"], "mine": mine });
    show(client, &answer, || {
        let mut rows: Vec<Vec<String>> = list(&everyone["pins"])
            .iter()
            .map(|pin| {
                let said = &pin["message"];
                let words = text(said, "body")
                    .lines()
                    .next()
                    .map(|words| format!("  [{}] {words}", text(said, "author_name")));
                vec![
                    text(pin, "key").to_string(),
                    format!("for everyone, by {}{}", text(pin, "by_name"), words.unwrap_or_default()),
                ]
            })
            .collect();
        for one in &mine {
            let key =
                serde_json::from_value::<Pinned>(one["tab"].clone()).map(|tab| tab.key()).unwrap_or_default();
            rows.push(vec![key, "for you".to_string()]);
        }
        if rows.is_empty() { "nothing is pinned to its Tools panel".to_string() } else { table(&rows) }
    });
    Ok(())
}

/// Whether what is kept shows the same as `tab`.
fn same(kept: &Value, tab: &Pinned) -> bool {
    serde_json::from_value::<Pinned>(kept.clone()).is_ok_and(|kept| kept.key() == tab.key())
}
