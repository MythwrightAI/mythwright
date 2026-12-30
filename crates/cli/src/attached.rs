//! What is attached to a record, a card included: a file attached, what a
//! record carries, one taken away; and anything attached read, to a record
//! or to a message, as whoever asks may read what it is attached to.

use std::io::Write;

use reqwest::Method;
use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, encode, table};
use crate::work::{show, text};

/// How big something is, in words.
fn sized(size: u64) -> String {
    match size {
        size if size >= 1024 * 1024 => format!("{:.1} MB", size as f64 / (1024.0 * 1024.0)),
        size if size >= 1024 => format!("{} KB", size.div_ceil(1024)),
        size => format!("{size} bytes"),
    }
}

/// `record attach`, `record attachments` and `record detach`.
pub async fn record(client: &Client, args: &Args, doing: &str) -> Result<(), String> {
    let id = args.need(2, "the record")?;
    let at = format!("/api/records/{}/attachments", encode(id));
    match doing {
        "attach" => {
            let files = args.words_from(3);
            if files.is_empty() {
                return Err(format!(
                    "missing what to attach: `{} record attach <record> <file>...`",
                    brand::CLI
                ));
            }
            let says = args.value("says");
            let marks = args.values("mark");
            for file in &files {
                let bytes =
                    std::fs::read(file).map_err(|err| format!("cannot read {file} to attach it: {err}"))?;
                let name =
                    std::path::Path::new(file).file_name().map(|name| name.to_string_lossy().into_owned());
                let mut path = format!("{at}?name={}", encode(&name.unwrap_or_else(|| file.to_string())));
                if let Some(head) = says {
                    path.push_str(&format!("&says={}", encode(head)));
                }
                if !marks.is_empty() {
                    path.push_str(&format!("&marks={}", encode(&serde_json::json!(marks).to_string())));
                }
                let kept = client.upload(&path, bytes).await?;
                show(client, &kept, || {
                    let size = sized(kept["size"].as_u64().unwrap_or_default());
                    format!("attached {} ({size}) to {id} as {}", text(&kept, "name"), text(&kept, "id"))
                });
            }
        }
        "detach" => {
            let which = args.need(3, "what is attached, by its id")?;
            let gone = client.call(Method::DELETE, &format!("{at}/{}", encode(which)), None).await?;
            let name = text(&gone["attachment"], "name");
            show(client, &gone, || match gone["trash"].as_str() {
                Some(trash) => format!(
                    "moved {name} of {id} to the Trash as `{trash}`; `{} trash restore {trash}` gives it back",
                    brand::CLI
                ),
                None => format!("took {name} away from {id}"),
            });
        }
        _ => {
            let listed = client.get(&at).await?;
            show(client, &listed, || {
                let rows: Vec<Vec<String>> = listed["attachments"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|one| {
                        vec![
                            text(one, "id").to_string(),
                            text(one, "name").to_string(),
                            sized(one["size"].as_u64().unwrap_or_default()),
                            text(one, "who").to_string(),
                        ]
                    })
                    .collect();
                let head = ["id", "name", "size", "by"].map(str::to_string).to_vec();
                match rows.is_empty() {
                    true => format!("nothing is attached to {id}"),
                    false => table(&[vec![head], rows].concat()),
                }
            });
        }
    }
    Ok(())
}

/// `attachment <id> [--out FILE]`: what is attached, to a record or to a
/// message, written to standard output or to a file; and `attachment remove
/// <message> <id>`, which takes it off a message.
pub async fn attachment(client: &Client, args: &Args) -> Result<(), String> {
    // `attachment keep <id> <project> <path>`: a copy kept as a project's file.
    if args.word(1) == Some("keep") {
        return commanded::spoken::keep(client, args).await;
    }
    // `attachment remove <message> <id>`: taken off the message, a copy into the Trash (card 1067).
    if args.word(1) == Some("remove") {
        let (message, id) =
            (args.need(2, "the message")?, args.need(3, "what is attached to it, by its id")?);
        let at = format!("/api/messages/{}/attachments/{}", encode(message), encode(id));
        let gone = client.call(Method::DELETE, &at, None).await?;
        let trash = gone["trash"].as_str().map(|trash| format!("; the copy is in the Trash as `{trash}`"));
        show(client, &gone, || format!("took {id} off {message}{}", trash.unwrap_or_default()));
        return Ok(());
    }
    if let Some(op @ ("mark" | "unmark")) = args.word(1) {
        let id = args.need(2, "the attachment")?;
        let lines = args.need(3, "the line or range")?;
        let mut body = serde_json::json!({"lines":lines});
        if op == "mark" {
            body["why"] = Value::String(args.rest(4));
        } else {
            body["remove"] = Value::Bool(true);
        }
        let result = client.post(&format!("/api/attachments/{}/marks", encode(id)), body).await?;
        show(client, &result, || format!("{op}ed {id} at {lines}"));
        return Ok(());
    }
    let out = args.value("out").map(str::to_string);
    let id = args.need(1, "what is attached, by its id")?;
    let lines = args.value("lines");
    let marked = args.has("marked");
    if marked || lines.is_some() {
        if out.is_some() || (marked && lines.is_some()) {
            return Err("Choose one of --marked, --lines and --out.".into());
        }
        let mut at = format!("/api/attachments/{}/marks", encode(id));
        if let Some(spec) = lines {
            at.push_str(&format!("?lines={}", encode(spec)));
        }
        let view = client.get(&at).await?;
        show(client, &view, || render(&view));
        return Ok(());
    }
    // An agent held to its commands may write in its work alone.
    let or = "leave `--out` out to have it printed";
    let out = out.map(|file| commanded::written::file(&file, or).map(|place| (file, place))).transpose()?;
    let bytes = client.bytes(&format!("/api/attachments/{}", encode(id))).await?;
    match out {
        Some((file, place)) => {
            place.write(&bytes, false).map_err(|err| format!("cannot write {file}: {err}"))?;
            show(client, &Value::Null, || format!("wrote {} to {file}", sized(bytes.len() as u64)));
        }
        None => {
            let mut out = std::io::stdout().lock();
            out.write_all(&bytes)
                .and_then(|()| out.flush())
                .map_err(|err| format!("writing it out failed: {err}"))?;
        }
    }
    Ok(())
}

fn render(view: &Value) -> String {
    let mut out = Vec::new();
    if !text(view, "says").is_empty() {
        out.push(text(view, "says").to_string());
    }
    let fold = |count| format!("… {count} {} folded", if count == 1 { "line" } else { "lines" });
    let mut next = 1;
    for line in view["lines"].as_array().into_iter().flatten() {
        let n = line["number"].as_u64().unwrap_or_default();
        if view.get("total").is_some() && n > next {
            out.push(fold(n - next));
        }
        let mut words = format!("{n}  {}", text(line, "text"));
        for m in view["marks"].as_array().into_iter().flatten() {
            if m["first"].as_u64() <= Some(n) && m["last"].as_u64() >= Some(n) {
                words.push_str(&format!("  — {}", text(m, "why")));
            }
        }
        out.push(words);
        next = n + 1;
    }
    if let Some(total) = view["total"].as_u64().filter(|total| *total >= next) {
        out.push(fold(total + 1 - next));
    }
    for c in view["comments"].as_array().into_iter().flatten() {
        out.push(format!("{}  #{} {}", c["number"], c["comment"]["seq"], text(&c["comment"], "said")));
    }
    out.join("\n")
}
