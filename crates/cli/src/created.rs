//! What `project create` says under a project it has just added: what
//! it was given beside its files, each with the command that reads it,
//! and what it was not, with why. And `fleet channel`, where a project's
//! fleet reports, which a project may be made with.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::Client;
use crate::work::{list, text};

/// What a project that was just added was given beside its files, and
/// what it was not, as lines to go under where it is.
pub fn given(project: &Value, bare: bool) -> String {
    // Whether what it was started with is its first commit, said first:
    // without one a card's work has no branch of its own.
    let first = match text(&project["first_commit"], "says") {
        "" => String::new(),
        says => format!("\n{says}"),
    };
    format!("{first}{}", beside(project, bare))
}

/// What it was given beside its files.
fn beside(project: &Value, bare: bool) -> String {
    let (id, cli) = (text(project, "id"), brand::CLI);
    if bare {
        return format!(
            "\nIt is bare, as asked: a board is `{cli} apply std/board --project {id}`, a fleet `{cli} fleet init {id}`, and a library `{cli} apply std/docs --project {id}`"
        );
    }
    let set_up = &project["set_up"];
    let mut lines = String::new();
    match (set_up["board"].is_string(), set_up["fleet"].is_string()) {
        (true, true) => lines.push_str(&format!(
            "\nIt has a board (`{cli} board {id}`) and a fleet, whose agents are `{cli} agent list` and whose tables are `{cli} record list {id} agents` and `{cli} record list {id} stages`"
        )),
        (true, false) => lines.push_str(&format!("\nIt has a board (`{cli} board {id}`)")),
        _ => {}
    }
    if set_up["fleet"].is_string() && project["reports"].is_string() {
        lines.push_str(&format!(
            "\nIts fleet reports in #{}, which it shares, and it has no channel of its own (`{cli} fleet channel {id}`)",
            text(project, "reports")
        ));
    }
    if set_up["docs"].is_string() {
        lines
            .push_str(&format!("\nIt has a library, its documents as pages (`{cli} record list {id} docs`)"));
    }
    if set_up["ab"].is_string() {
        lines.push_str(&format!(
            "\nIt has A/B testing, a card worked several ways at once (`{cli} record list {id} contests`)"
        ));
    }
    if set_up["environments"].is_string() {
        lines.push_str(&format!(
            "\nIt has environments, and whatever is applied for it says which it runs under (`{cli} project environment {id}`)"
        ));
    }
    for left in list(&set_up["left"]) {
        lines.push_str(&format!("\n{}", left.as_str().unwrap_or_default()));
    }
    lines
}

/// `fleet channel <project> [<channel> | --own]`: where the project's
/// fleet reports, or has it report in another channel, or in its own.
pub async fn reports(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let project = args.need(2, "which project")?;
    let path = format!("/api/projects/{}/fleet/channel", crate::client::encode(project));
    let (named, own) = (args.word(3), args.has("own"));
    if named.is_some() && own {
        return Err(format!(
            "`--own` is the project's own channel, and `{}` is another: say one or the other",
            named.unwrap_or_default()
        ));
    }
    if named.is_none() && !own {
        let said = client.get(&path).await?;
        crate::work::show(client, &said, || match said["channel"].as_str() {
            Some(channel) => format!("`{project}`'s fleet reports in #{channel}"),
            None => format!(
                "`{project}`'s fleet reports in its own channel; `{cli} fleet channel {project} <channel>` has it \
                 report in another"
            ),
        });
        return Ok(());
    }
    let said = client.call(reqwest::Method::PUT, &path, Some(json!({ "channel": named }))).await?;
    crate::work::show(client, &said, || {
        let at =
            said["channel"].as_str().map_or("its own channel".to_string(), |channel| format!("#{channel}"));
        match said["moved"].as_bool() {
            Some(true) => format!("`{project}`'s fleet reports in {at} now, and its agents are there"),
            _ => format!("`{project}`'s fleet reports in {at} already"),
        }
    });
    Ok(())
}
