//! `form read|send|senders <project> <form>`: a form (card 926), as the client reads, fills in and shares it. A form is
//! found by its id among its project's tables (`GET /api/forms/{project}/{form}`), and named as whoever it lets in
//! reads it; it is sent as a person in a session, never as a key.

use serde_json::{Map, Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::records::between_commas;
use crate::work::{list, show, text};

/// The form `id` of `project`, as whoever asks reads it.
async fn read(client: &Client, project: &str, id: &str) -> Result<Value, String> {
    client.get(&format!("/api/forms/{}/{}", encode(project), encode(id))).await
}

/// Each `field=value` as its question's kind takes it: a number, a flag, a list between commas, or words.
fn answered(pairs: &[&str], form: &Value) -> Result<Map<String, Value>, String> {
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
            Some("list") => Value::Array(between_commas(value)),
            _ => json!(value),
        };
        answers.insert(field.to_string(), value);
    }
    Ok(answers)
}

pub async fn form(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let (project, id) = (args.need(2, "the project")?, args.need(3, "the form's id, `form_…`")?);
    let form = read(client, project, id).await?;
    let at = format!("/api/forms/{}/{}/{}", encode(project), encode(&text(&form, "table")), encode(id));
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
            let answers = answered(&pairs.iter().map(String::as_str).collect::<Vec<_>>(), &form)?;
            let sent = client.post(&at, json!({ "answers": answers })).await?;
            (sent, Some(text(&form, "thanks")).filter(|one| !one.is_empty()).unwrap_or("Sent.").to_string())
        }
        Some("senders") => {
            let senders = json!({ "senders": args.words_from(4) });
            let said = client.call(reqwest::Method::PUT, &format!("{at}/senders"), Some(senders)).await?;
            let who: Vec<&str> =
                list(&said["view"]["form"]["senders"]).iter().filter_map(Value::as_str).collect();
            (said.clone(), format!("who may send it: {}", who.join(", ")))
        }
        _ => return Err(format!("say `{cli} form read`, `send` or `senders`: `{cli} help form` says each")),
    };
    show(client, &said, || line);
    Ok(())
}
