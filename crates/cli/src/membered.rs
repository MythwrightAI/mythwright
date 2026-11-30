//! `board members <card>`: everyone on a card, a line each, marked as
//! which, with what each is to do there and where that comes from; `board
//! members <card> add|set <who> [--role R] [--follows on|off] [--may
//! read|change] [--model M] [--turns N] [--cost X] [--notify
//! all|mentions|none]` brings somebody onto it or changes what they do
//! there (`unset` leaves a setting to the board's or their own), and
//! `board members <card> remove <who>` takes them off it.

use serde_json::{Map, Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{show, text};

/// The settings a member is given by flag, each by the name it is set by.
const SETTINGS: [&str; 7] = ["role", "follows", "may", "model", "turns", "cost", "notify"];

pub async fn members(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the card")?;
    let path = format!("/api/board/items/{}/members", encode(id));
    let mut set = Map::new();
    for name in SETTINGS {
        if let Some(value) = args.value(name) {
            set.insert(name.to_string(), if value == "unset" { Value::Null } else { json!(value) });
        }
    }
    let listing = match args.word(3) {
        None => client.get(&path).await?,
        Some(how @ ("add" | "set" | "remove")) => {
            let who = args.need(4, "who: an agent by its name, or a person by their handle or email")?;
            let remove = how == "remove";
            client.post(&path, json!({ "who": who, "set": set, "remove": remove })).await?
        }
        Some(other) => {
            return Err(format!(
                "`{other}` is not something done with a card's members: `board members <card>`, or `add`, `set` or \
                 `remove <who>` after it"
            ));
        }
    };
    show(client, &listing, || said(id, &listing));
    Ok(())
}

/// Where a setting comes from, in words.
fn from(said: &Value) -> &'static str {
    match said["from"].as_str() {
        Some("card") => "this card's",
        Some("role") => "its role here",
        Some("board") => "the board's",
        Some("assignee") => "given it",
        Some("fleet") => "the fleet's",
        _ => "its own",
    }
}

fn said(id: &str, listing: &Value) -> String {
    let all = listing["members"].as_array().cloned().unwrap_or_default();
    if all.is_empty() {
        return format!("nobody is on {id} yet");
    }
    let mut lines = vec![format!("on {id}:")];
    for one in &all {
        let marks: Vec<&str> =
            one["marks"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let applies = &one["applies"];
        let mut what = Vec::new();
        if let Some(role) = applies["role"]["value"].as_str() {
            what.push(format!("{role} ({})", from(&applies["role"])));
        }
        if !applies["follows"].is_null() {
            let follows = if applies["follows"]["value"] == true { "follows" } else { "answers when named" };
            what.push(format!("{follows} ({})", from(&applies["follows"])));
        }
        if let Some(may) = applies["may"]["value"].as_str() {
            let may = if may == "read" { "reads and comments" } else { "may change it" };
            what.push(format!("{may} ({})", from(&applies["may"])));
        }
        if let Some(model) = applies["model"]["value"].as_str() {
            what.push(format!("on {model} ({})", from(&applies["model"])));
        }
        let spend = &applies["spend"];
        if !spend["turns"].is_null() || !spend["cost"].is_null() {
            let mut most = Vec::new();
            if let Some(turns) = spend["turns"].as_u64() {
                most.push(format!("{turns} turns"));
            }
            if let Some(cost) = spend["cost"].as_f64() {
                most.push(format!("${cost:.2}"));
            }
            what.push(format!("{} of at most {}", spend["had"], most.join(" or ")));
        }
        if let Some(notify) = applies["notify"]["value"].as_str() {
            what.push(format!("told of {notify} ({})", from(&applies["notify"])));
        }
        lines.push(format!("  {:<16} {:<28} {}", text(one, "name"), marks.join(", "), what.join("; ")));
        if let Some(stopped) = spend["stopped"].as_str() {
            lines.push(format!("  {:<16} {stopped}", ""));
        }
    }
    lines.join("\n")
}
