//! `note`: the private note whoever asks keeps on a member (a person or an
//! agent), read by nobody else, the member included (`people::noted`).
//! `note <who>` says it, `note <who> <words...>` keeps it in place of any
//! before, and `note <who> --clear` clears it.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{show, text};

/// `note <who> [words...] [--clear]`.
pub async fn note(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let clear = args.has("clear");
    let who = args.need(
        1,
        "who the note is about: a person's handle or email, an agent's name, or `user:<id>` or `agent:<name>`",
    )?;
    let words = args.words_from(2).join(" ");
    let at = format!("/api/notes/{}", encode(who));
    if clear {
        if !words.is_empty() {
            return Err(format!(
                "`--clear` clears the note, and takes no words beside it (`{cli} help note`)"
            ));
        }
        let done = client.call(reqwest::Method::DELETE, &at, None).await?;
        show(client, &done, || match done["cleared"].as_bool() {
            Some(true) => format!("cleared your private note on {}", text(&done, "member")),
            _ => format!("you keep no private note on {}", text(&done, "member")),
        });
        return Ok(());
    }
    let kept = match words.is_empty() {
        true => client.get(&at).await?,
        false => client.call(reqwest::Method::PUT, &at, Some(json!({ "note": words }))).await?,
    };
    show(client, &kept, || said(&kept));
    Ok(())
}

/// A note as `note` says it: its words, or that there is none and how one is kept.
fn said(kept: &Value) -> String {
    match kept["note"].as_str() {
        Some(note) => note.to_string(),
        None => format!(
            "you keep no private note on {}; `{} note {} <words...>` keeps one, which only you see",
            text(kept, "member"),
            brand::CLI,
            text(kept, "member")
        ),
    }
}
