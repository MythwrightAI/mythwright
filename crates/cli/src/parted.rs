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
//! part tools                             the tabs every channel's Tools panel comes with
//! part booting                           the loading screen, and what was left out of it
//! ```

use serde_json::json;

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{show, text};
use manual::read::{booting, parts as said, started, styled, tooled};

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
        Some("tools") => {
            let stands = client.get("/api/parts/tools").await?;
            show(client, &stands, || tooled(&stands));
        }
        Some("booting") => {
            let stands = client.get("/api/parts/booting").await?;
            show(client, &stands, || booting(&stands));
        }
        Some(other) => {
            return Err(format!(
                "`{other}` is not something `{} part` does: show, take, keep, leave, hand, set-up, decline, css, start, tools or booting",
                brand::CLI
            ));
        }
    }
    Ok(())
}
