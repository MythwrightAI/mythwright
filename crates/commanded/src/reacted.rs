//! Reactions (card 1168): `react` puts an emoji on a message or on what was
//! said on a record, `unreact` takes one's own back, and `reactions` says
//! each emoji there with who put it, as the client's do.

use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

/// Where the thing reacted to is asked: a message by its id, or what was
/// said on a record by the record and the number it was said at.
fn place(args: &Args, with_emoji: bool) -> Result<(String, String), String> {
    let first =
        args.need(1, "the message, by its id, or the record and the number of what was said on it")?;
    let numbered = args.word(2).filter(|second| second.parse::<u64>().is_ok());
    let (path, at) = match numbered {
        Some(number) => (format!("/api/records/{}/comments/{number}/reactions", encode(first)), 3),
        None => (format!("/api/messages/{}/reactions", encode(first)), 2),
    };
    let emoji = match with_emoji {
        true => args.need(at, "the emoji, as itself: 👍")?.to_string(),
        false => String::new(),
    };
    Ok((path, emoji))
}

/// Each emoji with who put it there: `👍 2 (Mira, Nell)`.
pub fn counted(reactions: &Value) -> Vec<String> {
    list(reactions)
        .iter()
        .map(|one| {
            let by: Vec<&str> = list(&one["by"]).iter().map(|who| text(who, "name")).collect();
            format!("{} {} ({})", text(one, "emoji"), by.len(), by.join(", "))
        })
        .collect()
}

/// `react` and `unreact`: an emoji put on, or one's own taken back.
pub async fn react(client: &Client, args: &Args, on: bool) -> Result<(), String> {
    let (path, emoji) = place(args, true)?;
    let how = if on { reqwest::Method::PUT } else { reqwest::Method::DELETE };
    let done = client.call(how, &format!("{path}/{}", encode(&emoji)), None).await?;
    show(client, &done, || {
        let now = counted(&done["reactions"]);
        let now = if now.is_empty() { "no reactions".to_string() } else { now.join("  ") };
        match (on, done["changed"] == true) {
            (true, true) => format!("reacted {emoji}: {now}"),
            (true, false) => format!("you had reacted {emoji} already: {now}"),
            (false, true) => format!("took back {emoji}: {now}"),
            (false, false) => format!("you had not reacted {emoji}: {now}"),
        }
    });
    Ok(())
}

/// `reactions --mine <emoji>` or `--by <who> <emoji>`: what was marked with it, messages and comments.
async fn marked(client: &Client, args: &Args) -> Result<(), String> {
    let emoji = args.need(1, "the emoji, as itself: ⏳")?;
    let mut path = format!("/api/reactions?emoji={}", encode(emoji));
    if let Some(by) = args.value("by") {
        path.push_str(&format!("&by={}", encode(by)));
    }
    let found = client.get(&path).await?;
    show(client, &found, || {
        let messages = list(&found["messages"])
            .iter()
            .map(|one| format!("{}  #{}", text(one, "message"), text(one, "name")));
        let comments =
            list(&found["comments"]).iter().map(|one| format!("{} {}", text(one, "record"), one["comment"]));
        let lines: Vec<String> = messages.chain(comments).collect();
        match lines.is_empty() {
            true => format!("nothing carries {emoji} of {}", text(&found, "by")),
            false => lines.join("\n"),
        }
    });
    Ok(())
}

/// `reactions`: each emoji on a message, or on what was said on a record, with who put it there.
pub async fn reactions(client: &Client, args: &Args) -> Result<(), String> {
    if args.has("mine") || args.value("by").is_some() {
        return marked(client, args).await;
    }
    let (path, _) = place(args, false)?;
    let found = match path.starts_with("/api/messages/") {
        true => client.get(&path).await?,
        // What was said on a record keeps its reactions on its line of the record's history.
        false => {
            let (record, number) = (args.need(1, "the record")?, args.need(2, "the number")?);
            let history = client.get(&format!("/api/records/{}/history", encode(record))).await?;
            let wanted = number.parse::<u64>().ok();
            let line = list(&history["history"]).iter().find(|line| line["seq"].as_u64() == wanted);
            let line = line.ok_or_else(|| format!("nothing was said on `{record}` at {number}"))?;
            serde_json::json!({ "record": record, "comment": line["seq"], "reactions": line["data"]["reactions"] })
        }
    };
    show(client, &found, || {
        let lines = counted(&found["reactions"]);
        match lines.is_empty() {
            true => format!("no reactions; `{} react <message> <emoji>` puts one on", brand::CLI),
            false => lines.join("\n"),
        }
    });
    Ok(())
}
