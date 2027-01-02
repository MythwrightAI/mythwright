//! Commands about a channel's invitations (card 278): `channel invite`,
//! which adds a person or invites them as the channel says, or makes an
//! invitation to register that brings whoever registers with it into the
//! channel; `channel invitations`, which lists those that wait and says
//! (or changes) how its invitations go, with the invitations to register
//! that name it; `channel uninvite`, which withdraws one, or takes the
//! channel from an invitation to register (card 1349); and `inbox accept` and `inbox decline`, from the line of
//! one's own box that asks.

use serde_json::{Value, json};

use crate::args::Args;
use crate::channels::{actor, called, which};
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

/// What adding somebody came to, as `channel add` and `channel invite` say it.
pub(crate) fn added(who: &str, channel: &Value) -> String {
    let came = match channel["invitation"].as_object() {
        Some(invitation) => format!(
            "{} is invited to {}, which asks first: they join it once they accept, from their inbox (invitation {})",
            invitation.get("name").and_then(Value::as_str).unwrap_or(who),
            called(channel),
            invitation.get("id").and_then(Value::as_str).unwrap_or_default()
        ),
        None => format!("{who} is in {}", called(channel)),
    };
    // Said by the door where they cannot open the channel yet.
    match channel["unopened"].as_str() {
        Some(unopened) => format!("{came}\n{unopened}."),
        None => came,
    }
}

pub async fn invited(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        Some("invite") => {
            // Every flag is read before anything is asked.
            let (email, expires) = (args.value("email"), args.value("expires"));
            let channel = which(client, args.need(2, "the channel")?).await?;
            match args.word(3) {
                Some(_) if email.is_some() || expires.is_some() => {
                    return Err("`--email` and `--expires` are of an invitation to register: say a person who has an \
                                account, or those, not both"
                        .into());
                }
                Some(word) => {
                    let who = actor(client, word).await?;
                    let at = format!("/api/channels/{}/members", encode(&channel));
                    let with = client.post(&at, json!({ "actor": who })).await?;
                    show(client, &with, || added(word, &with));
                }
                None => {
                    let asked = json!({ "email": email, "expires": expires, "channels": [channel] });
                    let made = client.post("/api/invites", asked).await?;
                    show(client, &made, || {
                        let into: Vec<&str> =
                            list(&made["channels"]).iter().filter_map(Value::as_str).collect();
                        format!(
                            "invitation code: {}\nThey register with `{} register --invite <code>`, and are added to {} \
                             or asked to join it, as it says then. It works until {}.",
                            text(&made, "code"),
                            brand::CLI,
                            into.join(", "),
                            kernel::clock::rfc3339(made["expires"].as_i64().unwrap_or(0))
                        )
                    });
                }
            }
        }
        Some("invitations") => {
            let channel = which(client, args.need(2, "the channel")?).await?;
            if let Some(how) = args.word(3) {
                let asks = match how {
                    "asked" => true,
                    "added" => false,
                    _ => {
                        return Err(
                            "say `asked`, for a person added to be asked first, or `added`, for them to be \
                                    added straight away"
                                .into(),
                        );
                    }
                };
                let path = format!("/api/channels/{}", encode(&channel));
                let now =
                    client.call(reqwest::Method::PATCH, &path, Some(json!({ "asks_first": asks }))).await?;
                show(client, &now, || match asks {
                    true => format!(
                        "a person added to {} is asked first from now, and joins it once they accept",
                        called(&now)
                    ),
                    false => format!("a person added to {} is added straight away from now", called(&now)),
                });
                return Ok(());
            }
            let read = client.get(&format!("/api/channels/{}/invitations", encode(&channel))).await?;
            show(client, &read, || {
                let how = match read["asks_first"] == true {
                    true => "a person added is asked first, and joins once they accept",
                    false => "a person added is added straight away",
                };
                let waiting: Vec<String> = list(&read["invitations"])
                    .iter()
                    .map(|one| {
                        format!(
                            "{}  {}, invited by {} until {}",
                            text(one, "id"),
                            text(one, "name"),
                            text(one, "by_name"),
                            kernel::clock::rfc3339(one["expires"].as_i64().unwrap_or(0))
                        )
                    })
                    .collect();
                // The invitations to register that name it (card 1349): by email, which only whoever reads people's
                // emails is shown.
                let registering = list(&read["registering"]).iter().map(|one| {
                    let who = match (one["email"].as_str(), one["for_email"] == true) {
                        (Some(email), _) => email.to_string(),
                        (None, true) => "somebody invited by email".to_string(),
                        (None, false) => "whoever registers with its code".to_string(),
                    };
                    format!(
                        "{}  {who}, to register, invited by {} until {}",
                        text(one, "id"),
                        text(one, "by_name"),
                        kernel::clock::rfc3339(one["expires"].as_i64().unwrap_or(0))
                    )
                });
                let waiting: Vec<String> = waiting.into_iter().chain(registering).collect();
                match waiting.is_empty() {
                    true => format!("{how}; no invitation waits"),
                    false => format!("{how}; waiting:\n{}", waiting.join("\n")),
                }
            });
        }
        _ => {
            let id = args.need(2, "the invitation, by its id as `channel invitations` lists it")?;
            // An invitation to register has the channel taken from it (card 1349), which is said with it.
            if id.starts_with("rinv_") {
                let named = args.need(3, "the channel to take from the invitation to register")?;
                let channel = which(client, named).await?;
                let at = format!("/api/channels/{}/registering/{}", encode(&channel), encode(id));
                let gone = client.call(reqwest::Method::DELETE, &at, None).await?;
                show(client, &gone, || match gone["withdrawn"] == true {
                    true => format!("the invitation to register {id} named nothing else, and is withdrawn"),
                    false => format!("the invitation to register {id} no longer brings anybody into {named}"),
                });
                return Ok(());
            }
            let gone = client
                .call(reqwest::Method::DELETE, &format!("/api/invitations/{}", encode(id)), None)
                .await?;
            show(client, &gone, || {
                let one = &gone["invitation"];
                format!("the invitation of {} to {} is withdrawn", text(one, "name"), hashed(one))
            });
        }
    }
    Ok(())
}

/// What an invitation's channel is called.
fn hashed(invitation: &Value) -> String {
    match invitation["kept"] == true {
        true => format!("`{}`", text(invitation, "channel_name")),
        false => format!("#{}", text(invitation, "channel_name")),
    }
}

/// `inbox accept` and `inbox decline`: the invitation a line of one's box asks, by the line's id or the invitation's.
pub async fn decided(client: &Client, args: &Args) -> Result<(), String> {
    // Asked only as `inbox accept` and `inbox decline` (`inbox.rs`).
    let doing = match args.word(1) {
        Some("decline") => "decline",
        _ => "accept",
    };
    let word = args.need(2, "the line that asks, by its id as `inbox` lists it, or the invitation's id")?;
    let id = match client.get(&format!("/api/inbox/{}", encode(word))).await {
        Ok(line) if line["kind"] == "invited" && line["why"] == "invited" => text(&line, "about").to_string(),
        Ok(_) => return Err(format!("`{word}` is no line that asks you to join a channel")),
        Err(_) => word.to_string(),
    };
    let done = client.post(&format!("/api/invitations/{}/{doing}", encode(&id)), json!({})).await?;
    show(client, &done, || {
        let one = &done["invitation"];
        match doing {
            "accept" => format!("you are in {} now", hashed(one)),
            _ => format!("you declined the invitation to {}", hashed(one)),
        }
    });
    Ok(())
}
