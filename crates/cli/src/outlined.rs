//! `project outline`: how a project's things are arranged in the side
//! panel, said and changed from a terminal. A folder is named by its path
//! of names from the top (`Insights/Runs`), whatever their capitals, and a
//! thing by its key (`board`, `table:test-runs`, `library:docs`, `repo`),
//! which is also how a thing is shown as something else (`--name board
//! --to Roadmap`) while everything goes on knowing it by its key. A
//! channel or a page that belongs elsewhere is shown under it by a link
//! (`--link-to channel:design`, `--link-to page:'Style guide'`), and taken out
//! again by `--unlink`, the channel or page staying as it was.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::show;

/// The key of a link to what `said` names (`channel:<name or id>`,
/// `page:<title or id>`, or a link's key itself), as whoever asks may read
/// it: one they may not read is refused as one that is not there.
async fn link_of(client: &Client, said: &str) -> Result<String, String> {
    if said.starts_with("link:") {
        return Ok(said.to_string());
    }
    let id = match said.split_once(':') {
        Some(("channel", name)) => {
            client.get(&format!("/api/channels/{}", encode(name))).await?["id"].clone()
        }
        Some(("page", title)) => {
            client.get(&format!("/api/pages/{}", encode(title))).await?["page"]["id"].clone()
        }
        _ => return Err(format!("say what is linked as `channel:<name>` or `page:<title>`, not `{said}`")),
    };
    let kind = if said.starts_with("channel:") { "channel" } else { "page" };
    Ok(format!("link:{kind}:{}", id.as_str().unwrap_or_default()))
}

/// What a link is called where it belongs, as the asker may read it: its key where that cannot be read.
async fn called(client: &Client, key: &str) -> String {
    let read = match key.split_once(':').and_then(|(_, rest)| rest.split_once(':')) {
        Some(("channel", id)) => {
            client.get(&format!("/api/channels/{}", encode(id))).await.ok().map(|found| {
                found["title"]
                    .as_str()
                    .map_or(format!("#{}", found["name"].as_str().unwrap_or(id)), str::to_string)
            })
        }
        Some(("page", id)) => client
            .get(&format!("/api/pages/{}", encode(id)))
            .await
            .ok()
            .map(|found| found["page"]["data"]["title"].as_str().unwrap_or("Untitled").to_string()),
        _ => None,
    };
    read.unwrap_or_else(|| key.to_string())
}

/// The id of the folder at `path` (names from the top, by `/`), where there is one.
fn folder_at(outline: &Value, path: &str) -> Option<String> {
    let mut items = outline["items"].as_array()?;
    let mut found = None;
    for name in path.split('/').map(str::trim).filter(|name| !name.is_empty()) {
        let folder = items.iter().find(|node| {
            node["folder"].is_string()
                && node["name"].as_str().is_some_and(|called| called.to_lowercase() == name.to_lowercase())
        })?;
        found = folder["folder"].as_str().map(str::to_string);
        items = folder["items"].as_array()?;
    }
    found
}

/// What a folder or a thing is said as in an operation: a folder by its id, a thing by its key.
fn node_of(outline: &Value, said: &str) -> String {
    folder_at(outline, said).unwrap_or_else(|| said.to_string())
}

fn folder_needed(outline: &Value, path: &str, id: &str) -> Result<String, String> {
    folder_at(outline, path).ok_or_else(|| {
        format!(
            "`{id}` has no folder `{path}` in its outline: `{} project outline {id}` says which it has",
            brand::CLI
        )
    })
}

/// Says, or changes, how a project's things are arranged.
pub async fn outline(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "which project")?.to_string();
    // `--put` is a switch and what is put are words, so that several follow it: one given it as `--put=<thing>` is
    // the first of them.
    let things: Vec<String> =
        args.values("put").into_iter().map(str::to_string).chain(args.words_from(3)).collect();
    let (making, putting, top, inside) =
        (args.value("folder"), args.has("put"), args.has("top"), args.value("in"));
    let (before, renaming, to) = (args.value("before"), args.value("rename"), args.value("to"));
    let (removing, forgetting, naming) = (args.value("remove"), args.has("forget"), args.value("name"));
    let (linking, unlinking) = (args.value("link-to"), args.value("unlink"));
    let alone = [renaming.is_some(), removing.is_some(), forgetting, naming.is_some(), unlinking.is_some()]
        .iter()
        .filter(|said| **said)
        .count();
    if alone > 1 || (alone == 1 && (making.is_some() || putting || linking.is_some())) {
        return Err("say one of `--rename`, `--name`, `--unlink`, `--remove` and `--forget` by itself".into());
    }
    if putting && linking.is_some() {
        return Err("say `--put <thing>...` or `--link-to <channel:name | page:title>`, not both".into());
    }
    if putting != !things.is_empty() {
        return Err("say what is put after `--put`: the keys of things (`table:test-runs`) or folders".into());
    }
    if top && inside.is_some() {
        return Err("say `--in <folder>` or `--top`, not both".into());
    }
    if (renaming.is_some() || naming.is_some()) != to.is_some() {
        return Err(
            "say `--rename <folder> --to <name>`, or `--name <thing> --to <name>` (`--to ''` to show it as it always was)"
                .into(),
        );
    }
    let address = format!("/api/projects/{id}/outline");
    let read = client.get(&address).await?;
    let mut outline = read["outline"].clone();
    // Its links to what was deleted for good, told to whoever may arrange it: unlinked, one is told no more.
    let mut gone: Vec<String> = read["gone"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|key| key.as_str().map(str::to_string))
        .collect();
    let mut said = Vec::new();
    if let Some(path) = making {
        // Each folder of the path that is not there is made, in the one before it.
        let mut into: Option<String> = None;
        let mut walked = String::new();
        for name in path.split('/').map(str::trim).filter(|name| !name.is_empty()) {
            walked = if walked.is_empty() { name.to_string() } else { format!("{walked}/{name}") };
            if let Some(there) = folder_at(&outline, &walked) {
                into = Some(there);
                continue;
            }
            let last = walked.len() == path.trim_matches('/').len();
            let before = if last && !putting { before.map(|before| node_of(&outline, before)) } else { None };
            let made = client
                .post(&address, json!({ "op": "make", "name": name, "into": into, "before": before }))
                .await?;
            into = made["done"]["made"].as_str().map(str::to_string);
            said.push(format!("made the folder `{walked}`"));
            outline = made["outline"].clone();
        }
    }
    if putting {
        let into = match inside {
            Some(path) => Some(folder_needed(&outline, path, &id)?),
            None => None,
        };
        let nodes: Vec<String> = things.iter().map(|said| node_of(&outline, said)).collect();
        let before = before.map(|before| node_of(&outline, before));
        let put = client
            .post(&address, json!({ "op": "put", "nodes": nodes, "into": into, "before": before }))
            .await?;
        said.push(format!(
            "put {} {}",
            things.join(", "),
            inside.map_or("at the top".to_string(), |path| format!("in `{path}`"))
        ));
        outline = put["outline"].clone();
    }
    if let Some(said_link) = linking {
        let into = match inside {
            Some(path) => Some(folder_needed(&outline, path, &id)?),
            None => None,
        };
        let key = link_of(client, said_link).await?;
        let before = before.map(|before| node_of(&outline, before));
        outline = client
            .post(&address, json!({ "op": "put", "node": key, "into": into, "before": before }))
            .await?["outline"]
            .clone();
        let at = inside.map_or("at the top".to_string(), |path| format!("in `{path}`"));
        said.push(format!("linked {} {at}, where it still belongs", called(client, &key).await));
    }
    if let Some(said_link) = unlinking {
        let key = link_of(client, said_link).await?;
        let name = called(client, &key).await;
        outline = client.post(&address, json!({ "op": "unlink", "thing": key })).await?["outline"].clone();
        gone.retain(|one| *one != key);
        said.push(format!("no longer shows {name}, which is where it belongs, as it was"));
    }
    if let (Some(path), Some(to)) = (renaming, to) {
        let folder = folder_needed(&outline, path, &id)?;
        outline =
            client.post(&address, json!({ "op": "rename", "folder": folder, "name": to })).await?["outline"]
                .clone();
        said.push(format!("called `{path}` {to}"));
    }
    if let (Some(thing), Some(to)) = (naming, to) {
        let named = client.post(&address, json!({ "op": "name", "thing": thing, "name": to })).await?;
        outline = named["outline"].clone();
        said.push(match to.trim() {
            "" => format!("showed `{thing}` as it always was"),
            to => format!("showed `{thing}` as {to}"),
        });
    }
    if let Some(path) = removing {
        let folder = folder_needed(&outline, path, &id)?;
        outline =
            client.post(&address, json!({ "op": "remove", "folder": folder })).await?["outline"].clone();
        said.push(format!("removed the folder `{path}`, what was in it where it was"));
    }
    if forgetting {
        outline = client.post(&address, json!({ "op": "forget" })).await?["outline"].clone();
        said.push("forgot how it was arranged".to_string());
    }
    let answer = json!({ "project": id, "outline": outline, "gone": gone });
    let mut names = Vec::new();
    for key in links(&outline["items"]) {
        names.push((key.clone(), called(client, &key).await));
    }
    show(client, &answer, || {
        let mut lines: Vec<String> = said.iter().map(|one| format!("`{id}`: {one}.")).collect();
        lines.push(drawn(&id, &outline, &names));
        if !gone.is_empty() {
            let keys: Vec<String> = gone.iter().map(|key| format!("`{key}`")).collect();
            lines.push(format!(
                "It links to what was deleted for good: {}. `{} project outline {id} --unlink <key>` takes one out.",
                keys.join(", "),
                brand::CLI
            ));
        }
        lines.join("\n")
    });
    Ok(())
}

/// The keys of every link an outline's items name, wherever they are.
fn links(items: &Value) -> Vec<String> {
    let mut found = Vec::new();
    for node in items.as_array().into_iter().flatten() {
        match node["thing"].as_str() {
            Some(key) if key.starts_with("link:") => found.push(key.to_string()),
            _ => found.extend(links(&node["items"])),
        }
    }
    found
}

/// The outline as lines, a folder's things under it, a link with what it links to is called (`names`).
fn drawn(id: &str, outline: &Value, names: &[(String, String)]) -> String {
    let lines = |items: &Value, depth: usize, out: &mut Vec<String>| walk(items, depth, out, names);
    fn walk(items: &Value, depth: usize, out: &mut Vec<String>, names: &[(String, String)]) {
        for node in items.as_array().into_iter().flatten() {
            let pad = "  ".repeat(depth + 1);
            match (node["folder"].as_str(), node["thing"].as_str()) {
                (Some(folder), _) => {
                    out.push(format!("{pad}{}/  ({folder})", node["name"].as_str().unwrap_or_default()));
                    walk(&node["items"], depth + 1, out, names);
                }
                (_, Some(thing)) => match (node["name"].as_str(), names.iter().find(|(key, _)| key == thing))
                {
                    (_, Some((_, called))) => out.push(format!("{pad}{thing}  (a link to {called})")),
                    (Some(name), None) => out.push(format!("{pad}{thing}  (shown as {name})")),
                    (None, None) => out.push(format!("{pad}{thing}")),
                },
                _ => {}
            }
        }
    }
    if outline.is_null() {
        return format!("`{id}` is shown as usual in the side panel: nobody has arranged it.");
    }
    let mut out = vec![format!("{id}, as it is arranged:")];
    lines(&outline["items"], 0, &mut out);
    out.push("and after these, in the usual order, whatever of it nobody placed.".to_string());
    out.join("\n")
}
