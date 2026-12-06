//! `member`: who opens which project and workspace (decision 0012), said and read by whoever manages the factory.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::show;
use manual::read::members as lines;

pub async fn member(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    match args.word(1) {
        None | Some("list") => {
            let kept = client.get("/api/members").await?;
            show(client, &kept, || lines(&kept));
        }
        Some(verb @ ("name" | "unname")) => {
            let project = encode(args.need(2, "the project")?);
            let who = args.words_from(3);
            if who.is_empty() {
                return Err(format!(
                    "missing who: a person's handle or email, `agent:<name>` or `group:<id>` (`{cli} help member`)"
                ));
            }
            for one in who {
                let at = format!("/api/projects/{project}/members/{}", encode(&one));
                let method = if verb == "name" { reqwest::Method::PUT } else { reqwest::Method::DELETE };
                let done = client.call(method, &at, None).await?;
                show(client, &done, || {
                    format!(
                        "{} {} {project}",
                        text(&done, "member"),
                        if verb == "name" { "named on" } else { "taken off" }
                    )
                });
            }
        }
        Some(verb @ ("put" | "take")) => {
            let workspace = encode(args.need(2, "the workspace")?);
            let who = args.need(3, "who: a person's handle or email, `agent:<name>` or `group:<id>`")?;
            let at = format!("/api/workspaces/{workspace}/members/{}", encode(who));
            let done = match verb {
                "put" => {
                    let reach =
                        if args.has("named") { "named" } else { args.value("reach").unwrap_or("whole") };
                    client.call(reqwest::Method::PUT, &at, Some(json!({ "reach": reach }))).await?
                }
                _ => client.call(reqwest::Method::DELETE, &at, None).await?,
            };
            show(client, &done, || match verb {
                "put" => format!("{} is in {workspace}, {}", text(&done, "member"), text(&done, "reach")),
                _ => format!("{} is out of {workspace}", text(&done, "member")),
            });
        }
        Some(verb @ ("open" | "close")) => {
            let project = encode(args.need(2, "the project")?);
            let body = json!({ "open_to_workspace": verb == "open" });
            let done = client
                .call(reqwest::Method::PATCH, &format!("/api/projects/{project}/reach"), Some(body))
                .await?;
            show(client, &done, || match verb {
                "open" => format!("{project} is open to its workspace's members"),
                _ => format!("{project} is closed to its workspace: only who is named on it opens it"),
            });
        }
        Some(other) => {
            return Err(format!(
                "`{cli} member {other}` is not a command: `{cli} help member` says which there are"
            ));
        }
    }
    Ok(())
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}
