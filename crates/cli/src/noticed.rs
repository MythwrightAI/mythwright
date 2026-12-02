//! Commands about one's own bell: the notices of what happened, a window
//! at a time, read; the kinds of notice and which of them ring, for one
//! person or a project; and, for whoever manages the factory, a kind made.

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{list, show, text};

/// One notice as it is printed: its id, whether it was read, its words and
/// what it opens; a line of something said or followed as the inbox's.
fn printed(line: &Value) -> String {
    if line["kind"] != "notice" {
        return crate::inbox::printed(line);
    }
    let waits = if line["read"].is_null() { "unread" } else { "read  " };
    let times = line["count"].as_u64().filter(|times| *times > 1).map(|times| format!(" ({times} times)"));
    let (id, says, about) = (text(line, "id"), text(line, "says"), text(line, "about"));
    format!("{id}  {waits}  {says}  ({about}){}", times.unwrap_or_default())
}

/// One kind as it is printed: its name, whether it rings for whoever asks,
/// what it is called, what it is said from, and who chose.
fn kind_printed(kind: &Value) -> String {
    let said = |on: bool| if on { "on" } else { "off" };
    let chose = match (&kind["mine"], &kind["project"]) {
        (Value::Bool(mine), _) => format!("  (you chose {})", said(*mine)),
        (_, Value::Bool(project)) => format!("  (the project chose {})", said(*project)),
        _ => String::new(),
    };
    let from = match text(kind, "topic") {
        "" => "the inbox's own lines".to_string(),
        topic => format!("from {topic}"),
    };
    let told = if kind["told_now"] == true { "on " } else { "off" };
    format!("{}  {told}  {}  [{from}]{chose}", text(kind, "kind"), text(kind, "label"))
}

pub async fn notices(client: &Client, args: &Args) -> Result<(), String> {
    // Every flag is read before anything is asked.
    let (project, everybody, all, after) =
        (args.value("project"), args.has("everybody"), args.has("all"), args.value("after"));
    let (limit, remove, whom) = (args.value("limit"), args.has("remove"), args.value("whom"));
    let asked = ["label", "topic", "fits", "says", "opens"].map(|flag| (flag, args.value(flag)));
    let (own, not_own, on, off) = (args.has("own"), args.has("not-own"), args.has("on"), args.has("off"));
    let cli = brand::CLI;
    match args.word(1) {
        None | Some("list") => {
            let before = after.map(|after| format!("&before={}", encode(after))).unwrap_or_default();
            let path = format!("/api/notices?limit={}&all={all}{before}", limit.unwrap_or("40"));
            let found = client.get(&path).await?;
            show(client, &found, || {
                let lines = list(&found["lines"]);
                let last = lines.last().filter(|_| found["more"] == true);
                let more = last.map(|last| format!("\nmore: {cli} notices --after {}", text(last, "id")));
                let printed: Vec<String> = lines.iter().map(printed).collect();
                match lines.is_empty() {
                    true => "nothing has rung your bell".to_string(),
                    false => format!(
                        "{}\n{} unread{}",
                        printed.join("\n"),
                        found["unread"],
                        more.unwrap_or_default()
                    ),
                }
            });
        }
        Some("read") => {
            let path = match (args.word(2), all) {
                (Some(line), false) => format!("/api/inbox/{}/read", encode(line)),
                (None, true) => "/api/notices/read".to_string(),
                _ => {
                    return Err(format!(
                        "say which notice was read, by its id as `{cli} notices` lists it, or --all"
                    ));
                }
            };
            let read = client.post(&path, json!({})).await?;
            show(client, &read, || {
                let left = read["notices"].as_u64().or(read["unread"].as_u64());
                let left = left.map(|left| format!("; {left} unread")).unwrap_or_default();
                match read["read"].as_u64() {
                    Some(1) => format!("1 notice read{left}"),
                    Some(lines) => format!("{lines} notices read{left}"),
                    None => format!("read {}{left}", text(&read["line"], "id")),
                }
            });
        }
        Some("kinds") => {
            let of = project.map(|project| format!("?project={}", encode(project))).unwrap_or_default();
            let found = client.get(&format!("/api/notices/kinds{of}")).await?;
            show(client, &found, || {
                list(&found["kinds"]).iter().map(kind_printed).collect::<Vec<_>>().join("\n")
            });
        }
        Some(choice @ ("on" | "off" | "usual")) => {
            let kind = args.need(2, "the kind of notice, by its name as `notices kinds` lists it")?;
            let told = if choice == "usual" { Value::Null } else { json!(choice == "on") };
            let body = json!({ "told": told, "project": project, "whole": everybody });
            let path = format!("/api/notices/chosen/{}", encode(kind));
            let chosen = client.call(Method::PUT, &path, Some(body)).await?;
            show(client, &chosen, || {
                let whose = match (everybody, project) {
                    (true, Some(project)) => format!("everybody of {project}"),
                    (false, Some(project)) => format!("you, in {project}"),
                    _ => "you".to_string(),
                };
                match choice {
                    "usual" => format!("{kind}: {whose} as it stands without a choice"),
                    _ => format!("{kind}: {choice} for {whose}"),
                }
            });
        }
        Some("kind") => {
            let kind = args.need(2, "the kind of notice, by its name")?;
            let path = format!("/api/notices/kinds/{}", encode(kind));
            if remove {
                let gone = client.call(Method::DELETE, &path, None).await?;
                show(client, &gone, || format!("took the kind {kind} away"));
                return Ok(());
            }
            let mut body: serde_json::Map<String, Value> = asked
                .into_iter()
                .filter_map(|(flag, value)| Some((flag.to_string(), json!(value?))))
                .collect();
            if let Some(whom) = whom {
                body.insert("whom".into(), json!(whom.split(',').map(str::trim).collect::<Vec<_>>()));
            }
            for (said, yes, no) in [("own", own, not_own), ("told", on, off)] {
                if yes || no {
                    body.insert(said.into(), json!(yes));
                }
            }
            let made = client.call(Method::PUT, &path, Some(Value::Object(body))).await?;
            // Said as `notices kinds` says it, with its words.
            show(client, &made, || {
                format!("{}  says: {}", kind_printed(&made["kind"]), text(&made["kind"], "says"))
            });
        }
        Some(other) => {
            return Err(format!(
                "`{other}` is not something done with notices; `{cli} help notices` says what is"
            ));
        }
    }
    Ok(())
}
