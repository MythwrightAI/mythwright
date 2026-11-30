//! `git show <project> <commit>`: one commit of a project's repository as
//! its view on the Git page shows it, as text: who wrote and committed it
//! and when, its parents, the branches that hold it, where a remote shows
//! it, its message, and the files it changed with what it changed of each.

use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, ago, encode, now_ms, table};
use crate::work::{list, show, text};

pub async fn git(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        Some("show") => {}
        Some(other) => {
            return Err(format!("`git {other}` is not a command; `{} help git` says what is", brand::CLI));
        }
        None => return Err(format!("say what of git: `{} git show <project> <commit>`", brand::CLI)),
    }
    let project = args.need(2, "the project")?;
    let commit = args.need(3, "the commit, by its id or the first seven letters of it or more")?;
    let shown =
        client.get(&format!("/api/projects/{}/git/commits/{}", encode(project), encode(commit))).await?;
    show(client, &shown, || said(&shown));
    Ok(())
}

fn said(shown: &Value) -> String {
    let now = now_ms();
    let who = |who: &Value| {
        format!(
            "{} <{}>, {}",
            text(who, "name"),
            text(who, "email"),
            ago(now, who["at"].as_i64().unwrap_or(0))
        )
    };
    let named = |values: &Value, key: &str| -> Vec<String> {
        list(values).iter().map(|one| text(one, key).to_string()).collect()
    };
    let parents: Vec<String> =
        list(&shown["parents"]).iter().filter_map(|one| one.as_str()).map(str::to_string).collect();
    let mut lines = vec![
        format!("commit {}", text(shown, "commit")),
        format!("author: {}", who(&shown["author"])),
        format!("committer: {}", who(&shown["committer"])),
        format!(
            "parents: {}",
            if parents.is_empty() { "none, the first".to_string() } else { parents.join(" ") }
        ),
    ];
    let branches = named(&shown["branches"], "name");
    lines.push(format!(
        "on: {}",
        if branches.is_empty() { "no branch".to_string() } else { branches.join(" ") }
    ));
    for hosted in list(&shown["hosted"]) {
        lines.push(format!("open on {}: {}", text(hosted, "host"), text(hosted, "link")));
    }
    lines.push(String::new());
    lines.extend(text(shown, "message").lines().map(|line| format!("    {line}")));
    let files: Vec<Vec<String>> = list(&shown["files"])
        .iter()
        .map(|file| {
            let path = match file["was"].as_str() {
                Some(was) => format!("{was} -> {}", text(file, "path")),
                None => text(file, "path").to_string(),
            };
            let counts = format!(
                "+{} -{}",
                file["added"].as_u64().unwrap_or(0),
                file["removed"].as_u64().unwrap_or(0)
            );
            vec![text(file, "how").to_string(), path, counts]
        })
        .collect();
    lines.push(String::new());
    lines.push(if files.is_empty() { "no file changed".to_string() } else { table(&files) });
    if let Some(more) = shown["more"].as_u64().filter(|more| *more > 0) {
        lines.push(format!("and {more} more"));
    }
    for file in list(&shown["files"]) {
        let patch = text(file, "patch");
        if !patch.is_empty() {
            lines.push(String::new());
            lines.push(patch.trim_end().to_string());
        }
    }
    if shown["cut"] == true {
        lines.push(String::new());
        lines.push("the change is longer than is shown, and was cut".to_string());
    }
    lines.join("\n")
}
