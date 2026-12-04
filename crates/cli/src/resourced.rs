//! `resource <address> [--open]`: what an address names (card 865, G1; `resources`), as the daemon resolves it for
//! whoever this terminal is signed in as, and told `--open`, the page that opens it, in a browser, signed in.

use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{show, text};

pub async fn resource(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let Some(address) = args.word(1) else {
        return Err(format!(
            "say which address: `{cli} resource table:shop/notes`, `{cli} resource project:shop` (`{cli} help resource`)"
        ));
    };
    let opens = args.has("open");
    let found = client.get(&format!("/api/resources/{}", encode(address))).await?;
    show(client, &found, || said(&found));
    // The client opens the address itself, as the daemon resolves it for whoever it is signed in as there.
    if opens {
        crate::opened::open_at(client, args, &format!("/resource/{}", encode(address))).await?;
    }
    Ok(())
}

/// What an address names, a line of each.
fn said(found: &Value) -> String {
    let group = match text(found, "group") {
        "" => "none".to_string(),
        group => group.to_string(),
    };
    format!(
        "{} {}\ncalled {}\nin {group}\nopens at {}",
        text(found, "type"),
        text(found, "address"),
        text(found, "name"),
        text(found, "open")
    )
}
