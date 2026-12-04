//! `tree <workspace> [folder|name|move|link|unlink ...]`: a workspace's tree (card 865, G3), printed as the side panel
//! draws it for whoever this terminal is signed in as, or changed one operation at a time. Each change is made against
//! the implied nodes the tree drew at its top, read first, as the client's are.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::show;

pub async fn tree(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let Some(workspace) = args.word(1) else {
        return Err(format!("say which workspace: `{cli} tree <workspace>` (`{cli} help tree`)"));
    };
    let path = format!("/api/workspaces/{}/tree", encode(workspace));
    let at = |mut op: Value| {
        op["into"] = args.value("in").map_or(Value::Null, |into| json!(into));
        op["before"] = args.value("before").map_or(Value::Null, |before| json!(before));
        op
    };
    let words = args.words_from(3);
    let op = match args.word(2) {
        None => {
            let found = client.get(&path).await?;
            show(client, &found, || drawn(&found));
            return Ok(());
        }
        Some("folder") => at(json!({ "op": "folder", "name": words.join(" ") })),
        Some("name") => json!({ "op": "name", "folder": args.word(3), "name": args.words_from(4).join(" ") }),
        Some("move") => at(json!({ "op": "move", "nodes": words })),
        Some("link") => at(json!({ "op": "link", "address": args.word(3) })),
        Some("unlink") => {
            let link = args.word(3).map(|said| {
                if said.starts_with("link:") { said.to_string() } else { format!("link:{said}") }
            });
            json!({ "op": "unlink", "link": link })
        }
        Some(other) => {
            return Err(format!(
                "`{other}` is nothing a tree does: folder, name, move, link or unlink (`{cli} help tree`)"
            ));
        }
    };
    let now = client.get(&path).await?;
    let mut asked = op;
    asked["seen"] = json!(top(&now));
    let found = client.post(&path, asked).await?;
    show(client, &found, || drawn(&found));
    Ok(())
}

/// The implied nodes drawn at the top: what an operation is made against.
fn top(tree: &Value) -> Vec<String> {
    let items = tree["items"].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .filter_map(|item| item["thing"].as_str())
        .filter(|key| !key.starts_with("link:"))
        .map(str::to_string)
        .collect()
}

/// The tree a line a node, folders by their id and name with what is in them under them.
fn drawn(tree: &Value) -> String {
    fn lines(items: &Value, depth: usize, out: &mut Vec<String>) {
        for item in items.as_array().into_iter().flatten() {
            let indent = "  ".repeat(depth);
            match item["folder"].as_str() {
                Some(id) => {
                    out.push(format!("{indent}{id}  {}/", item["name"].as_str().unwrap_or_default()));
                    lines(&item["items"], depth + 1, out);
                }
                None => out.push(format!("{indent}{}", item["thing"].as_str().unwrap_or_default())),
            }
        }
    }
    let mut out = Vec::new();
    lines(&tree["items"], 0, &mut out);
    for gone in tree["gone"].as_array().into_iter().flatten() {
        out.push(format!("gone for good, to unlink: {}", gone.as_str().unwrap_or_default()));
    }
    if out.is_empty() { "nothing in this workspace yet".to_string() } else { out.join("\n") }
}
