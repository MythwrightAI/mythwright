//! `form read|send|sent|senders <project> <form>`: a form (card 926), as the client reads, fills in and shares it. A form is
//! found by its id among its project's tables (`GET /api/forms/{project}/{form}`), and named as whoever it lets in
//! reads it; it is sent as a person in a session, never as a key.

use serde_json::{Map, Value, json};

use crate::args::Args;
use crate::client::{Client, ago, encode, now_ms};
use crate::work::{list, show, text};

/// The form `id` of `project`, as whoever asks reads it.
async fn read(client: &Client, project: &str, id: &str) -> Result<Value, String> {
    client.get(&format!("/api/forms/{}/{}", encode(project), encode(id))).await
}

/// Each `field=value` as its question's kind takes it: a number, a flag, a list, or words.
fn answered(pairs: &[&str], form: &Value, literal: bool) -> Result<Map<String, Value>, String> {
    let mut answers = Map::new();
    for pair in pairs {
        let (field, value) = pair
            .split_once('=')
            .ok_or_else(|| format!("`{pair}` should be `field=value`, as in `name=Ada`"))?;
        let kind =
            list(&form["questions"]).iter().find(|one| one["field"] == field).map(|one| text(one, "kind"));
        let value = match kind {
            _ if value.is_empty() => continue,
            Some("number") => serde_json::from_str(value).map_or_else(|_| json!(value), Value::Number),
            Some("flag") => value.parse::<bool>().map_or_else(|_| json!(value), Value::Bool),
            Some("list") => kernel::text::field_list(field, value, "list", literal)?,
            _ => json!(value),
        };
        answers.insert(field.to_string(), value);
    }
    Ok(answers)
}

/// One send of what you sent: how long ago, and each answer as `field=value`.
fn one_sent(one: &Value) -> String {
    let answers = one["answers"].as_object().into_iter().flatten();
    let said: Vec<String> = answers
        .map(|(field, value)| format!("{field}={}", value.as_str().map_or(value.to_string(), str::to_string)))
        .collect();
    format!("{}  {}", ago(now_ms(), one["at"].as_i64().unwrap_or(0)), said.join(", "))
}

pub async fn form(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let (project, id) = (args.need(2, "the project")?, args.need(3, "the form's id, `form_…`")?);
    let before = args.value("before").map(|seq| format!("?before={}", encode(seq))).unwrap_or_default();
    let literal = args.word(1) == Some("send") && args.has("literal");
    let form = read(client, project, id).await?;
    let at = format!("/api/forms/{}/{}/{}", encode(project), encode(text(&form, "table")), encode(id));
    let (said, line) = match args.word(1) {
        Some("read") => {
            let asked: Vec<String> = list(&form["questions"])
                .iter()
                .map(|one| {
                    format!("{}{}", text(one, "field"), if one["required"] == true { "*" } else { "" })
                })
                .collect();
            let line =
                format!("{} ({}): asks {}", text(&form, "title"), text(&form, "table"), asked.join(", "));
            (form.clone(), line)
        }
        Some("send") => {
            let pairs = args.words_from(4);
            let answers = answered(&pairs.iter().map(String::as_str).collect::<Vec<_>>(), &form, literal)?;
            let sent = client.post(&at, json!({ "answers": answers })).await?;
            (sent, Some(text(&form, "thanks")).filter(|one| !one.is_empty()).unwrap_or("Sent.").to_string())
        }
        Some("sent") => {
            let read = client.get(&format!("{at}/sent{before}")).await?;
            let mut lines: Vec<String> = list(&read["sent"]).iter().map(one_sent).collect();
            if lines.is_empty() {
                lines.push("You have sent nothing through it.".to_string());
            }
            if let Some(last) = list(&read["sent"]).last().filter(|_| read["more"] == true) {
                lines.push(format!("Older ones: `{cli} form sent {project} {id} --before {}`.", last["seq"]));
            }
            (read, lines.join("\n"))
        }
        Some("senders") => {
            let senders = json!({ "senders": args.words_from(4) });
            let said = client.call(reqwest::Method::PUT, &format!("{at}/senders"), Some(senders)).await?;
            let who: Vec<&str> =
                list(&said["view"]["form"]["senders"]).iter().filter_map(Value::as_str).collect();
            (said.clone(), format!("who may send it: {}", who.join(", ")))
        }
        _ => {
            return Err(format!(
                "say `{cli} form read`, `send`, `sent` or `senders`: `{cli} help form` says each"
            ));
        }
    };
    show(client, &said, || line);
    Ok(())
}
