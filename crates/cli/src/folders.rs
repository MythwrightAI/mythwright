//! `folders`: the folders of this machine whose files are opened from a
//! table, and who reads each (`hosting::machine`).

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{list, show, text};

fn listed(all: &Value) -> String {
    match list(&all["folders"]) {
        [] => format!("no folder's files are read; `{} folders add <folder>` adds one", brand::CLI),
        folders => {
            let line = |one: &Value| format!("{}  read by {}", text(one, "folder"), text(one, "reader"));
            folders.iter().map(line).collect::<Vec<_>>().join("\n")
        }
    }
}

pub async fn folders(client: &Client, args: &Args) -> Result<(), String> {
    let all = match args.word(1) {
        Some("read") => return commanded::seldom::read(client, args).await,
        None | Some("list") => client.get("/api/machine/folders").await?,
        Some("add") => {
            let folder = args.need(2, "the folder, from the top (`/…`)")?;
            let body = json!({ "folder": folder, "reader": args.value("reader") });
            client.call(Method::PUT, "/api/machine/folders", Some(body)).await?
        }
        Some("remove") => {
            let folder = encode(args.need(2, "the folder, as `folders` lists it")?);
            client.call(Method::DELETE, &format!("/api/machine/folders?folder={folder}"), None).await?
        }
        Some(other) => {
            return Err(format!(
                "`folders` does: list, add <folder> [--reader <scope|group:<id>>], remove <folder>, read <file>; not `{other}`"
            ));
        }
    };
    show(client, &all, || listed(&all));
    Ok(())
}
