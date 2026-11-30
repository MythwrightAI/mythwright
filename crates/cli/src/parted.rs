//! `part`: the parts this factory runs, as files of its application
//! project (`help part`). What a part is and what becomes of one is the
//! daemon's; what is here is the words a person or an agent types:
//!
//! ```text
//! part                                   every part, and how it stands
//! part show <path>                       one part, and where it waits, what the card says
//! part take|keep|leave|hand <path>       what becomes of one whose new version waits
//! part set-up | decline                  the workspace offered to a factory from before
//! ```

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{list, show, text};

pub async fn run(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        None | Some("list") => {
            let listed = client.get("/api/parts").await?;
            show(client, &listed, || said(&listed));
        }
        Some("show") => {
            let path = args.need(2, "the part, by where it is in the application project")?;
            let shown = client.get(&format!("/api/parts/part?path={}", encode(path))).await?;
            show(client, &shown, || {
                let says = shown["says"].as_str().or(shown["file"].as_str()).unwrap_or_default();
                format!("{path}  {} {}\n\n{says}", text(&shown, "kind"), text(&shown, "standing"))
            });
        }
        Some(how @ ("take" | "keep" | "leave" | "hand")) => {
            let path = args.need(2, "the part, by where it is in the application project")?;
            let settled = client.post("/api/parts/settle", json!({ "path": path, "how": how })).await?;
            show(client, &settled, || match settled["said"].as_str().filter(|said| !said.is_empty()) {
                Some(said) => said.to_string(),
                None => format!("{path}: {how}"),
            });
        }
        Some(answer @ ("set-up" | "decline")) => {
            let set_up = answer == "set-up";
            let answered = client.post("/api/parts/workspace", json!({ "set_up": set_up })).await?;
            show(client, &answered, || match set_up {
                true => format!(
                    "the {} workspace is set up: {} holds the parts this factory runs, and {} is yours",
                    brand::DISPLAY,
                    text(&answered, "application"),
                    text(&answered, "internal")
                ),
                false => format!("the {} workspace is not offered again", brand::DISPLAY),
            });
        }
        Some(other) => {
            return Err(format!(
                "`{other}` is not something `{} part` does: show, take, keep, leave, hand, set-up or decline",
                brand::CLI
            ));
        }
    }
    Ok(())
}

/// Each part not as it ships, a line each, under how the factory stands.
fn said(listed: &Value) -> String {
    let product = brand::DISPLAY;
    let mut lines = vec![match listed["workspace"].as_str() {
        Some("given") => format!("the {product} workspace: {} holds the parts", text(listed, "application")),
        Some("offered") => format!(
            "the {product} workspace is offered: `{} part set-up` gives it, `{} part decline` turns it down",
            brand::CLI,
            brand::CLI
        ),
        Some("declined") => format!("the {product} workspace was turned down"),
        _ => format!("this factory has no {product} workspace"),
    }];
    let changed: Vec<&Value> =
        list(&listed["parts"]).iter().filter(|part| part["standing"] != "shipped").collect();
    for part in &changed {
        let card = part["card"].as_str().map(|card| format!("  {card}")).unwrap_or_default();
        lines.push(format!("{}  {}{card}", text(part, "path"), text(part, "standing")));
    }
    let all = list(&listed["parts"]).len();
    if all > 0 {
        lines.push(format!("{} of {all} parts as they ship", all - changed.len()));
    }
    lines.join("\n")
}
