//! The factory's own emoji (card 1253): `emoji list` says each with who
//! added it, `emoji add <name> <file>` adds one with the picture in the
//! file, and `emoji remove <name>` removes one into the Trash.

use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

/// One as `emoji list` says it: `:shipit:  image/png, 4 KB, added by Mira`.
fn said(one: &Value) -> String {
    let bytes = one["bytes"].as_u64().unwrap_or_default();
    format!(
        ":{}:  {}, {} KB, added by {}",
        text(one, "name"),
        text(one, "kind"),
        bytes.div_ceil(1024),
        text(one, "by_name")
    )
}

/// `emoji`, `emoji list`, `emoji add <name> <file>`, `emoji remove <name>`.
pub async fn emoji(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1).unwrap_or("list") {
        "list" => {
            let found = client.get("/api/emoji").await?;
            show(client, &found, || {
                let all: Vec<String> = list(&found["emoji"]).iter().map(said).collect();
                match all.is_empty() {
                    true => format!(
                        "the factory has no emoji of its own yet; `{} emoji add <name> <file>` adds one",
                        brand::CLI
                    ),
                    false => all.join("\n"),
                }
            });
        }
        "add" => {
            let name = args.need(2, "the emoji's name, as `shipit`")?;
            let file = args.need(3, "the file of its picture: a PNG, GIF, WebP or SVG")?;
            let bytes = std::fs::read(file).map_err(|err| format!("cannot read {file}: {err}"))?;
            let added = client.upload(&format!("/api/emoji?name={}", encode(name)), bytes).await?;
            show(client, &added, || {
                format!(
                    "added :{}: ({}); write it as :{}: in a message, a comment or a page, or react with it",
                    text(&added["emoji"], "name"),
                    text(&added["emoji"], "kind"),
                    text(&added["emoji"], "name")
                )
            });
        }
        "remove" => {
            let name = args.need(2, "the emoji's name, as `shipit`")?;
            let name = name.trim_matches(':');
            let done =
                client.call(reqwest::Method::DELETE, &format!("/api/emoji/{}", encode(name)), None).await?;
            show(client, &done, || match done["trash"].as_str() {
                Some(trash) => format!(
                    "removed :{name}: into the Trash ({trash}); where it is written it reads as :{name}: until it \
                     is given back (`{} trash restore {trash}`)",
                    brand::CLI
                ),
                None => format!("removed :{name}: for good, as this factory keeps nothing deleted"),
            });
        }
        other => {
            return Err(format!(
                "`emoji {other}` is no command; `emoji list`, `emoji add <name> <file>` and `emoji remove <name>` are"
            ));
        }
    }
    Ok(())
}
