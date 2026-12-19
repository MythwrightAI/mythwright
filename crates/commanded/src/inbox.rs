//! Commands about one's own inbox: what was addressed to whoever asks
//! (a person, or with `--as` an agent) and the news they are told, saying
//! a line was read or is to wait unread again, and putting one away; which
//! news is told (`crate::noticed`); writing a conversation
//! to somebody; and the messages one saved to come back to.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

/// How many lines wait unread in the inbox, as a change to a box was
/// answered with it: nothing where it was not, for a key that changes the
/// box and does not read it.
fn waiting(answer: &Value) -> String {
    answer["unread"].as_u64().map(|unread| format!("; {unread} unread")).unwrap_or_default()
}

pub async fn inbox(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        None | Some("list") if args.has("follow") => return crate::followed::follow(client).await,
        // Which news reaches the inbox (`crate::noticed`).
        Some("kinds" | "kind" | "on" | "off" | "usual") => return crate::noticed::kinds(client, args).await,
        // An invitation to a channel that asks first, accepted or declined (card 278).
        Some("accept" | "decline") => return crate::invited::decided(client, args).await,
        // The changes a line of news told of.
        Some("changes") => return crate::seldom::changes(client, args).await,
        None | Some("list") => {
            let all = if args.has("all") { "?all=true" } else { "" };
            let found = client.get(&format!("/api/inbox{all}")).await?;
            show(client, &found, || {
                let lines: Vec<String> = list(&found["lines"]).iter().map(told::printed::line).collect();
                match (lines.is_empty(), args.has("all")) {
                    (true, true) => "nothing was ever addressed to you here".to_string(),
                    (true, false) => {
                        "nothing waits in your inbox; --all lists what was put away too".to_string()
                    }
                    (false, _) => format!("{}\n{} unread", lines.join("\n"), found["unread"]),
                }
            });
        }
        Some("read") => {
            let read = match (args.word(2), args.has("all")) {
                (Some(line), false) => {
                    client.post(&format!("/api/inbox/{}/read", encode(line)), json!({})).await?
                }
                (None, true) => client.post("/api/inbox/read", json!({})).await?,
                _ => {
                    return Err(format!(
                        "say which line was read, by its id as `{cli} inbox` lists it, or --all for every one",
                        cli = brand::CLI
                    ));
                }
            };
            show(client, &read, || match read["read"].as_u64() {
                Some(1) => format!("1 line read{}", waiting(&read)),
                Some(lines) => format!("{lines} lines read{}", waiting(&read)),
                None => format!("read {}{}", text(&read["line"], "id"), waiting(&read)),
            });
        }
        Some("unread") => {
            let line = args.need(2, "the line to have wait unread again, by its id")?;
            let unread = client.post(&format!("/api/inbox/{}/unread", encode(line)), json!({})).await?;
            show(client, &unread, || {
                format!("{} waits unread again{}", text(&unread["line"], "id"), waiting(&unread))
            });
        }
        Some("parts") => {
            let line = args.need(2, "the line whose parts are shown, by its id")?;
            let read = client.get(&format!("/api/inbox/{}/parts", encode(line))).await?;
            show(client, &read, || {
                list(&read["parts"])
                    .iter()
                    .enumerate()
                    .map(told::printed::part)
                    .collect::<Vec<_>>()
                    .join("\n")
            });
        }
        // Every card the line lists, in one act.
        Some(verdict @ ("pass" | "fail")) if args.has("all") => {
            if args.word(3).is_some() {
                return Err("Name one card or use --all for every card still waiting.".into());
            }
            let reason = args.value("reason").unwrap_or_default();
            let line = args.need(2, "the line whose cards are decided, by its id")?;
            all(client, line, json!({ "do": verdict, "reason": reason }), (verdict, &format!("{verdict}ed")))
                .await?;
        }
        Some("say") => {
            let line = args.need(2, "the line whose cards it is said on, by its id")?;
            let words = args.rest(3);
            all(client, line, json!({ "do": "comment", "body": words }), ("say it on", "said on")).await?;
        }
        Some(verdict @ ("pass" | "fail")) => {
            // Every flag is read before anything is asked.
            let (reason, part) = (args.value("reason").unwrap_or_default(), args.value("part"));
            let line = args.need(2, "the line whose part lists the card, by its id")?;
            let card = args.need(3, "the card, by its id")?;
            let part = match part {
                Some(part) => part.to_string(),
                None => {
                    // The first part of the line that lists the card.
                    let read = client.get(&format!("/api/inbox/{}/parts", encode(line))).await?;
                    let lists = |part: &Value| list(&part["cards"]).iter().any(|one| text(one, "id") == card);
                    let found = list(&read["parts"]).iter().position(lists);
                    let found = found.ok_or_else(|| {
                        format!(
                            "no part of {line} lists {card}; `{} inbox parts {line}` says what each lists",
                            brand::CLI
                        )
                    })?;
                    (found + 1).to_string()
                }
            };
            let path = format!("/api/inbox/{}/parts/{}/cards/{}", encode(line), encode(&part), encode(card));
            let done = client.post(&path, json!({ "verdict": verdict, "reason": reason })).await?;
            show(client, &done, || match done["did"]["moved"].as_str() {
                Some(to) => format!("{card} {verdict}ed: moved to {to}"),
                None if done["did"]["failed"] == true => {
                    format!(
                        "{card} failed: it stays in {}, with why in its history",
                        text(&done["did"], "stays")
                    )
                }
                None => format!("{card} passed: that is said on it"),
            });
        }
        Some("away") => {
            let line = args.need(2, "the line to put away, by its id")?;
            let away = client.post(&format!("/api/inbox/{}/away", encode(line)), json!({})).await?;
            show(client, &away, || format!("put {} away{}", text(&away["line"], "id"), waiting(&away)));
        }
        Some(other) => {
            return Err(format!(
                "`{other}` is not something done with an inbox; `{} help inbox` says what is",
                brand::CLI
            ));
        }
    }
    Ok(())
}

/// Does one thing with every card a line lists (`told::all`), and says which it was done with and which refused.
async fn all(client: &Client, line: &str, asked: Value, (does, did): (&str, &str)) -> Result<(), String> {
    let done = client.post(&format!("/api/inbox/{}/cards", encode(line)), asked).await?;
    show(client, &done, || {
        let cards: Vec<&str> = list(&done["cards"]).iter().filter_map(Value::as_str).collect();
        let first = match cards.is_empty() {
            true => format!("no card was left to {does}"),
            false => format!("{did} {}", cards.join(", ")),
        };
        let refused = list(&done["refused"])
            .iter()
            .map(|one| format!("not {}: {}", text(one, "card"), text(one, "why")));
        std::iter::once(first).chain(refused).collect::<Vec<_>>().join("\n")
    });
    Ok(())
}

/// What whoever asks saved of what was said (`saved`, a window at a time),
/// and a message or an inbox line saved or taken off it (`save <id>`, `unsave <id>`).
pub async fn saved(client: &Client, args: &Args) -> Result<(), String> {
    let (after, limit, cli) = (args.value("after"), args.value("limit").unwrap_or("40"), brand::CLI);
    if let Some(doing @ ("save" | "unsave")) = args.word(0) {
        let id = args.need(
            1,
            "the message, by its id as `read` lists it, or the line, by its id as `inbox` lists it",
        )?;
        let how = if doing == "save" { reqwest::Method::PUT } else { reqwest::Method::DELETE };
        let done = client.call(how, &format!("/api/saved/{}", encode(id)), None).await?;
        show(client, &done, || match (doing, done["changed"] == true) {
            ("save", true) => format!("saved {id}; `{cli} saved` lists what you saved"),
            ("save", false) => format!("{id} was saved already"),
            (_, true) => format!("{id} is saved no longer"),
            _ => format!("{id} was not saved"),
        });
        return Ok(());
    }
    let before = after.map(|after| format!("&before={}", encode(after))).unwrap_or_default();
    let found = client.get(&format!("/api/saved?limit={limit}{before}")).await?;
    show(client, &found, || {
        let lines: Vec<String> = list(&found["saved"]).iter().map(told::printed::saved).collect();
        let last = list(&found["saved"]).last().filter(|_| found["more"] == true);
        let more = last.map(|last| format!("\nmore: {cli} saved --after {}", saved_id(last)));
        match lines.is_empty() {
            true => format!(
                "nothing is saved; `{cli} save <message>` or `{cli} save <line>` saves one to come back to"
            ),
            false => format!("{}{}", lines.join("\n"), more.unwrap_or_default()),
        }
    });
    Ok(())
}

/// The id one of the list is saved by: its message's, or its line's.
fn saved_id(one: &Value) -> &str {
    one["message"]["id"].as_str().or(one["line"]["id"].as_str()).unwrap_or_default()
}

/// Writes a conversation to one or several people and agents: its
/// subject, and what is first said in it.
pub async fn to(client: &Client, args: &Args) -> Result<(), String> {
    let who = args.need(1, "who it is to: a handle, or several with commas between (`nell,scout`)")?;
    let to: Vec<&str> = who.split(',').map(str::trim).filter(|one| !one.is_empty()).collect();
    let words = args.rest(2);
    if words.is_empty() {
        return Err("missing what is said: the words after who it is to".into());
    }
    let asked = json!({ "to": to, "subject": args.value("subject"), "text": words });
    let written = client.post("/api/inbox/conversations", asked).await?;
    show(client, &written, || {
        let channel = &written["channel"];
        let with: Vec<&str> = list(&channel["members"]).iter().map(|one| text(one, "name")).collect();
        format!(
            "wrote `{}` to {}: it is in the inbox of each, and is read and answered by its id\n\
             {cli} read {id} | {cli} post {id} <words...>",
            text(channel, "title"),
            with.join(", "),
            id = text(channel, "id"),
            cli = brand::CLI
        )
    });
    Ok(())
}
