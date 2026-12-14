//! Commands about which news reaches one's own inbox: the kinds of notice
//! and which of them one is told, for oneself or a project; and, for
//! whoever manages the factory, a kind made (`inbox kinds`, `inbox on|off|usual`,
//! `inbox kind`). The notices themselves are lines of the inbox, listed,
//! read and put away as any line (`crate::inbox`; card 1307 took away the
//! bell that listed them apart).

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

/// `inbox kinds`, `inbox on|off|usual <kind>` and `inbox kind <kind>`: the
/// word after `inbox` says which.
pub async fn kinds(client: &Client, args: &Args) -> Result<(), String> {
    // Every flag is read before anything is asked.
    let (project, everybody, remove, whom) =
        (args.value("project"), args.has("everybody"), args.has("remove"), args.value("whom"));
    let asked = ["label", "topic", "fits", "says", "opens"].map(|flag| (flag, args.value(flag)));
    let (own, not_own, on, off) = (args.has("own"), args.has("not-own"), args.has("on"), args.has("off"));
    let cli = brand::CLI;
    match args.word(1) {
        Some("kinds") => {
            let of = project.map(|project| format!("?project={}", encode(project))).unwrap_or_default();
            let found = client.get(&format!("/api/inbox/kinds{of}")).await?;
            show(client, &found, || {
                list(&found["kinds"]).iter().map(told::printed::kind).collect::<Vec<_>>().join("\n")
            });
        }
        Some(choice @ ("on" | "off" | "usual")) => {
            let kind = args.need(2, "the kind of notice, by its name as `inbox kinds` lists it")?;
            let told = if choice == "usual" { Value::Null } else { json!(choice == "on") };
            let body = json!({ "told": told, "project": project, "whole": everybody });
            let path = format!("/api/inbox/chosen/{}", encode(kind));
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
            let path = format!("/api/inbox/kinds/{}", encode(kind));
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
            // Said as `inbox kinds` says it, with its words.
            show(client, &made, || {
                format!("{}  says: {}", told::printed::kind(&made["kind"]), text(&made["kind"], "says"))
            });
        }
        _ => {
            return Err(format!(
                "say `kinds`, `on`, `off`, `usual` or `kind` after `inbox`; `{cli} help inbox` says what each does"
            ));
        }
    }
    Ok(())
}
