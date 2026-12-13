//! `decide`: a question asked in a channel's message answered where it is said (card 1372). With the message alone it
//! lists the message's questions, each with its choices, its answer and what was said under it; with a question's
//! block and a choice (several split by `|` where it takes many), or `--comment` words of one's own, it answers it. A
//! page's are answered by `page decide`, the same way.

use serde_json::json;

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show};
use crate::topics::decided_line;

fn usage() -> String {
    format!("usage: {} decide <message> [<block> [<choice>...] [--comment TEXT]]", brand::CLI)
}

pub async fn decide(client: &Client, args: &Args) -> Result<(), String> {
    let message = args.word(1).ok_or_else(usage)?;
    let Some(block) = args.word(2) else {
        let read = client.get(&format!("/api/messages/{}/decided", encode(message))).await?;
        show(client, &read, || {
            let blocks = list(&read["blocks"]);
            match blocks.is_empty() {
                true => format!("{message} asks nothing: its words hold no `decide` block"),
                false => blocks.iter().map(decided_line).collect::<Vec<_>>().join("\n"),
            }
        });
        return Ok(());
    };
    let (choice, comment) = (args.rest(3), args.value("comment"));
    if choice.is_empty() && comment.is_none() {
        return Err(usage());
    }
    let asked =
        json!({ "block": block, "choice": (!choice.is_empty()).then_some(choice), "comment": comment });
    let done = client.post(&format!("/api/messages/{}/decide", encode(message)), asked).await?;
    show(client, &done, || decided_line(&done["block"]));
    Ok(())
}
