//! `theme` and `appearance`: what one wears in the client, kept with one's account, as the client's Appearance has it.
//! One's own themes and those offered to everybody (`/api/themes`), made, changed, removed, worn (`…/chosen`) and
//! offered (`…/{id}/offer`); and how what one reads looks (`/api/appearance`). Each is a door to its route: which
//! colours a theme has and which words a setting takes are the daemon's to check, and it says so in a sentence.
//!
//! A theme and the appearance are kept whole, as the client sends them; so what is not said of one changed here is
//! kept as it was, read first, as the client's editor does.

use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

pub async fn theme(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    match args.word(1) {
        None | Some("list") => {
            let kept = client.get("/api/themes").await?;
            show(client, &kept, || listed(&kept));
            Ok(())
        }
        Some("make") => {
            let (colours, light, look) =
                (json_of(args, "colours")?, json_of(args, "light")?, json_of(args, "looks")?);
            let name = args.rest(2);
            if name.is_empty() {
                return Err(format!("say what it is called: `{cli} theme make <name> --colours <json>`"));
            }
            let body = json!({ "name": name, "colours": colours, "light": light, "look": look });
            let made = client.post("/api/themes", body).await?;
            show(client, &made, || {
                format!(
                    "made {} ({}); `{cli} theme wear {}` wears it",
                    text(&made, "name"),
                    text(&made, "id"),
                    text(&made, "id")
                )
            });
            Ok(())
        }
        Some("change") => {
            let (colours, light, look) =
                (json_of(args, "colours")?, json_of(args, "light")?, json_of(args, "looks")?);
            let name = args.value("name");
            let id = args.need(2, "the theme, by its id as `theme list` says it")?;
            let kept = client.get("/api/themes").await?;
            let was =
                list(&kept["own"]).iter().find(|one| one["id"] == json!(id)).cloned().ok_or_else(|| {
                    format!("you have no theme `{id}` of your own: `{cli} theme list` says yours")
                })?;
            let body = json!({
                "name": name.map_or(was["name"].clone(), |name| json!(name)),
                "colours": colours.unwrap_or_else(|| was["colours"].clone()),
                "light": light.unwrap_or_else(|| was["light"].clone()),
                "look": look.unwrap_or_else(|| was["look"].clone()),
            });
            let changed =
                client.call(Method::PUT, &format!("/api/themes/{}", encode(id)), Some(body)).await?;
            show(client, &changed, || format!("changed {} ({id})", text(&changed, "name")));
            Ok(())
        }
        Some("remove") => {
            let id = args.need(2, "the theme, by its id as `theme list` says it")?;
            let gone = client.call(Method::DELETE, &format!("/api/themes/{}", encode(id)), None).await?;
            show(client, &gone, || format!("{id} is removed"));
            Ok(())
        }
        Some("wear") => {
            let id = args.need(2, "the theme, by its id, or `usual`")?;
            let theme = if id == "usual" { Value::Null } else { json!(id) };
            let chosen =
                client.call(Method::PUT, "/api/themes/chosen", Some(json!({ "theme": theme }))).await?;
            show(client, &chosen, || match chosen["chosen"].as_str() {
                Some(id) => format!("you wear {id}"),
                None => "you wear the usual theme".to_string(),
            });
            Ok(())
        }
        Some("offer") => {
            let withdraw = args.has("withdraw");
            let id = args.need(2, "the theme, by its id as `theme list` says it")?;
            let at = format!("/api/themes/{}/offer", encode(id));
            let said = match withdraw {
                true => client.call(Method::DELETE, &at, None).await?,
                false => client.post(&at, json!({})).await?,
            };
            show(client, &said, || match withdraw {
                true => format!("{id} is offered to nobody now"),
                false => format!("{id} is offered to everybody"),
            });
            Ok(())
        }
        Some(other) => Err(format!(
            "`theme {other}` is not a command: list, make, change, remove, wear or offer (`{cli} help theme`)"
        )),
    }
}

/// A flag's JSON, where it is said.
fn json_of(args: &Args, flag: &str) -> Result<Option<Value>, String> {
    args.value(flag)
        .map(|said| {
            serde_json::from_str(said)
                .map_err(|err| format!("`--{flag}` is JSON, as `{} help theme` writes it: {err}", brand::CLI))
        })
        .transpose()
}

/// One's own themes, those offered, and which is worn.
fn listed(kept: &Value) -> String {
    let chosen = kept["chosen"].as_str();
    let line = |one: &Value, whose: &str| {
        let worn = if chosen == Some(text(one, "id")) { "  (worn)" } else { "" };
        let light = if one["light"].is_object() { ", with a light version" } else { "" };
        format!("{}  {}{whose}{light}{worn}", text(one, "id"), text(one, "name"))
    };
    let mut lines: Vec<String> = list(&kept["own"])
        .iter()
        .map(|one| {
            let offered = if one["offered"].is_object() { ", offered to everybody" } else { "" };
            line(one, offered)
        })
        .collect();
    lines.extend(list(&kept["offered"]).iter().map(|one| {
        let by = one["owner_name"].as_str().map(|by| format!(", offered by {by}")).unwrap_or_default();
        line(one, &by)
    }));
    if chosen.is_none() {
        lines.push("you wear the usual theme".to_string());
    }
    lines.join("\n")
}

/// `appearance [set <setting>=<word>... | usual]`: how what one reads looks, said or changed.
pub async fn appearance(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    match args.word(1) {
        None => {
            let kept = client.get("/api/appearance").await?;
            show(client, &kept, || said(&kept));
            Ok(())
        }
        Some("set") => {
            let words = args.words_from(2);
            if words.is_empty() {
                return Err(format!(
                    "say what changes, as `text=larger colour=dark` (`{cli} help appearance`)"
                ));
            }
            let mut setting = Map::new();
            let mut back = Map::new();
            for word in words {
                let Some((name, value)) = word.split_once('=') else {
                    return Err(format!("`{word}` should be `setting=word`, as in `text=larger`"));
                };
                let (name, value) = (name.trim(), value.trim());
                if matches!(name, "first" | "step" | "ratio" | "most") {
                    let number = value
                        .parse::<serde_json::Number>()
                        .map_err(|_| format!("`{name}` needs a number."))?;
                    back.insert(name.to_string(), Value::Number(number));
                } else {
                    setting.insert(name.to_string(), json!(value));
                }
            }
            if !setting.is_empty() {
                let kept = client.get("/api/appearance").await?;
                if let Some(previous) = kept["appearance"].as_object() {
                    for (name, value) in previous {
                        setting.entry(name).or_insert_with(|| value.clone());
                    }
                }
            }
            if !back.is_empty() {
                setting.insert("back".into(), Value::Object(back));
            }
            let now = client.call(Method::PUT, "/api/appearance", Some(Value::Object(setting))).await?;
            show(client, &now, || said(&now));
            Ok(())
        }
        Some("usual") => {
            let now = client
                .call(Method::PUT, "/api/appearance", Some(json!({"text": null, "back": null})))
                .await?;
            show(client, &now, || said(&now));
            Ok(())
        }
        Some(other) => Err(format!(
            "`appearance {other}` is not a command: `appearance`, `appearance set <setting>=<word>...` or \
             `appearance usual` (`{cli} help appearance`)"
        )),
    }
}

/// What is kept, a setting a line.
fn said(kept: &Value) -> String {
    let mut lines = match kept["appearance"].as_object() {
        None => "you keep no appearance of your own: everything is as usual".to_string(),
        Some(setting) => setting
            .iter()
            .filter(|(_, word)| !word.is_null())
            .map(|(name, word)| format!("{name}: {}", word.as_str().unwrap_or_default()))
            .collect::<Vec<_>>()
            .join("\n"),
    };
    if let Some(back) = kept["back"].as_object() {
        for name in ["first", "step", "ratio", "most"] {
            lines.push_str(&format!("\n{name}: {}", back[name]));
        }
    }
    lines
}
