//! Grants (decision 0029): a person's leave to an agent to post words in one
//! channel, addressed to one member there, for them. `grant give`, `list`,
//! `show` and `withdraw`; an agent posts under one with `post --grant <id>`
//! (`crate::channels::post`).

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

pub async fn grant(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        Some("give") => give(client, args).await,
        None | Some("list") => listed(client, args).await,
        Some("show") => shown(client, args).await,
        Some("withdraw") => withdraw(client, args).await,
        Some(other) => Err(format!(
            "`{other}` is not something done with a grant: `give`, `list`, `show` or `withdraw` (`{} help grant`)",
            brand::CLI
        )),
    }
}

/// How a grant stands, in a few words.
fn standing(grant: &Value) -> String {
    if grant["withdrawn"].is_i64() {
        return "withdrawn".into();
    }
    if grant["ended"].is_i64() {
        return format!("ended: {}", text(grant, "ended_why"));
    }
    match grant["until"].as_i64() {
        Some(until) => format!("until {}", kernel::clock::rfc3339(until)),
        None => "until withdrawn".into(),
    }
}

/// One grant on a line: its id, its agent, whom and where, for whom, how it stands and its uses.
fn line(grant: &Value) -> String {
    let uses = match grant["uses"].as_i64() {
        Some(most) => format!("{} of {most} uses", grant["used"]),
        None => format!("{} uses", grant["used"]),
    };
    format!(
        "{}  {} to @{} in #{}, for {}, {}, {uses}",
        text(grant, "id"),
        text(grant, "agent"),
        text(grant, "naming"),
        text(grant, "channel_name"),
        text(grant, "giver_name"),
        standing(grant)
    )
}

/// `grant give <agent> --channel C --to <member> [--days N | --forever] [--uses N] [--ends-when R:F=V] [--why WORDS]`.
async fn give(client: &Client, args: &Args) -> Result<(), String> {
    let agent = args.need(2, "the agent it is given to")?;
    let channel = args.value("channel").ok_or("say the channel it is for: `--channel <name>`")?;
    let to =
        args.value("to").ok_or("say whom its messages are to, a member of the channel: `--to @<name>`")?;
    let number = |flag: &str| -> Result<Option<i64>, String> {
        args.value(flag)
            .map(|said| said.parse::<i64>().map_err(|_| format!("`--{flag}` is a number")))
            .transpose()
    };
    let mut body = json!({
        "agent": agent, "channel": channel.trim_start_matches('#'), "to": to,
        "why": args.value("why").unwrap_or_default(), "forever": args.has("forever"),
    });
    if let Some(days) = number("days")? {
        body["days"] = json!(days);
    }
    if let Some(uses) = number("uses")? {
        body["uses"] = json!(uses);
    }
    // Ends once a card or a record reaches a value: `shop-12:status=done`.
    if let Some(said) = args.value("ends-when") {
        // The card or record, then after its colon the field and the value.
        let (record, rest) = said.split_at(said.find(':').unwrap_or(said.len()));
        let rest = rest.get(1..).unwrap_or_default();
        let (field, value) = rest.split_once('=').unwrap_or_default();
        if record.is_empty() || field.is_empty() {
            return Err(format!(
                "`--ends-when` is a card or a record, a field of it and a value: `shop-12:status=done`, not `{said}`"
            ));
        }
        body["ends_when"] = json!({ "record": record, "field": field, "value": value });
    }
    let given = client.post("/api/grants", body).await?;
    show(client, &given, || {
        format!(
            "gave {agent} leave to post to @{} in #{}, for you, {}: grant {} (`{} grant withdraw {}` ends it)",
            text(&given, "naming"),
            text(&given, "channel_name"),
            standing(&given),
            text(&given, "id"),
            brand::CLI,
            text(&given, "id")
        )
    });
    Ok(())
}

/// `grant list [--agent <name>]`: those you gave and those given to you; every one, for whoever manages the factory.
async fn listed(client: &Client, args: &Args) -> Result<(), String> {
    let path = match args.value("agent") {
        Some(agent) => format!("/api/grants?agent={}", encode(agent)),
        None => "/api/grants".to_string(),
    };
    let found = client.get(&path).await?;
    show(client, &found, || {
        let grants = list(&found["grants"]);
        match grants.is_empty() {
            true => "no grants".to_string(),
            false => grants.iter().map(line).collect::<Vec<_>>().join("\n"),
        }
    });
    Ok(())
}

/// `grant show <id>`: one grant, and each of its uses with the message it made.
async fn shown(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the grant, by its id")?;
    let found = client.get(&format!("/api/grants/{}", encode(id))).await?;
    show(client, &found, || {
        let grant = &found["grant"];
        let mut lines = vec![line(grant)];
        if !text(grant, "why").is_empty() {
            lines.push(format!("  why: {}", text(grant, "why")));
        }
        for one in list(&found["uses"]) {
            let what = match (one["message"].as_str(), one["why"].as_str()) {
                (Some(message), _) => format!(" {message}"),
                (None, Some(why)) => format!(": {why}"),
                _ => String::new(),
            };
            lines.push(format!(
                "  {} {}{what}",
                kernel::clock::rfc3339(one["at"].as_i64().unwrap_or(0)),
                text(one, "status")
            ));
        }
        lines.join("\n")
    });
    Ok(())
}

/// `grant withdraw <id>`: as its giver, or whoever manages the factory.
async fn withdraw(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the grant, by its id")?;
    let done = client.post(&format!("/api/grants/{}/withdraw", encode(id)), json!({})).await?;
    show(client, &done, || format!("{}: {}", text(&done, "id"), standing(&done)));
    Ok(())
}
