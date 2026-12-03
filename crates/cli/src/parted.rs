//! `part`: the parts this factory runs, as files of its application
//! project (`help part`). What a part is and what becomes of one is the
//! daemon's; what is here is the words a person or an agent types:
//!
//! ```text
//! part                                   every part, and how it stands
//! part show <path>                       one part, and where it waits, what the card says
//! part take|keep|leave|hand <path>       what becomes of one whose new version waits
//! part set-up [--internal <project>]     the workspace offered to a factory from before, or
//! part decline                           turned down
//! part css [on|off]                      the factory's own stylesheet, and its switch
//! part start                             the start screen, and whether its file is used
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
            let mut asked = json!({ "set_up": set_up });
            if let Some(internal) = args.value("internal") {
                asked["internal"] = json!(internal);
            }
            let answered = client.post("/api/parts/workspace", asked).await?;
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
        Some("css") => {
            let stands = match args.word(2) {
                None => client.get("/api/parts/css").await?,
                Some(word @ ("on" | "off")) => {
                    client
                        .call(reqwest::Method::PUT, "/api/parts/css", Some(json!({ "on": word == "on" })))
                        .await?
                }
                Some(other) => {
                    return Err(format!(
                        "`{other}` is not something `{} part css` does: on, off, or nothing to say how it stands",
                        brand::CLI
                    ));
                }
            };
            show(client, &stands, || styled(&stands));
        }
        Some("start") => {
            let stands = client.get("/api/parts/start").await?;
            show(client, &stands, || started(&stands));
        }
        Some(other) => {
            return Err(format!(
                "`{other}` is not something `{} part` does: show, take, keep, leave, hand, set-up, decline, css or start",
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
            "the {product} workspace is offered: `{} part set-up` gives it, `{} part decline` turns it down{}",
            brand::CLI,
            brand::CLI,
            makes(&listed["makes"])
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

/// What setting the workspace up would make, and a project of the
/// internal one's kind it could take in place of making one.
fn makes(makes: &Value) -> String {
    let made: Vec<&str> =
        [&makes["application"], &makes["internal"]].iter().filter_map(|name| name.as_str()).collect();
    let mut said = match made.as_slice() {
        [] => String::new(),
        names => format!("\nit would make the projects {}", names.join(" and ")),
    };
    if let Some(like) = list(&makes["internal_like"]).first().and_then(Value::as_str) {
        said.push_str(&format!(
            "\n`{like}` can be the internal project in place of a new one: `{} part set-up --internal {like}`",
            brand::CLI
        ));
    }
    said
}

/// How the factory's own stylesheet stands, in a line.
fn styled(stands: &Value) -> String {
    let path = text(stands, "path");
    let switched = match stands["on"].as_bool() {
        Some(false) => format!("switched off: no page wears it (`{} part css on` puts it back)", brand::CLI),
        _ => format!("switched on: every page wears it (`{} part css off` takes it off)", brand::CLI),
    };
    match (stands["there"].as_bool(), stands["project"].as_str()) {
        (Some(true), Some(project)) => format!("{path} of {project}, {switched}"),
        (_, Some(project)) => format!("{path} of {project} is not there; {switched}"),
        _ => format!("this factory has no application project to hold {path}; {switched}"),
    }
}

/// How the start screen stands, in a line, and its sections, a line each.
fn started(stands: &Value) -> String {
    let path = text(stands, "path");
    let head = match (stands["standing"].as_str(), stands["project"].as_str()) {
        (Some("refused"), Some(project)) => format!(
            "{path} of {project} is not shown: {}",
            stands["why"].as_str().unwrap_or("it cannot be read")
        ),
        (Some("own"), Some(project)) => {
            format!("{path} of {project}: this factory's own, shown in every window")
        }
        (_, Some(project)) => format!("{path} of {project}: as it ships"),
        _ => format!("this factory has no application project to hold {path}: it is as it ships"),
    };
    let mut lines = vec![head];
    for section in list(&stands["screen"]["sections"]) {
        let title = section["title"].as_str().map(|title| format!(" {title}")).unwrap_or_default();
        let more = match section["kind"].as_str() {
            Some("buttons") => {
                let commands: Vec<&str> =
                    list(&section["buttons"]).iter().filter_map(|one| one["command"].as_str()).collect();
                format!(": {}", commands.join(", "))
            }
            Some("recent" | "pinned") => format!(", {}", section["count"]),
            _ => String::new(),
        };
        lines.push(format!("  {}{title}{more}", text(section, "kind")));
    }
    lines.join("\n")
}
