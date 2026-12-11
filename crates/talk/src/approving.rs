//! `approve <ask>` and `decline <ask> [--why WORDS]` said to the factory's
//! bot: a change somebody asked for (`docs/approvals.md`), or a run that
//! waits to be let go on, decided by whoever said it, as `mw approve` and
//! `mw decline` decide it. Each is the daemon's own route asked as them
//! (`/api/asked/<ask>/approve`), so who may decide is the route's to say:
//! a person who could make the change as things stand, never whoever
//! asked for it, and, where the change takes elevated access, one who has
//! confirmed it is them (the route's refusal asks them to, as it does
//! anywhere). What is answered is what was given and to whom; where the
//! record's table is kept private, not what changed, since everybody in
//! the channel reads the answer.

use kernel::Principal;
use serde_json::{Value, json};

use crate::asking::{Here, kept_private};
use crate::bidden::{Routes, Verb, ask};
use crate::commanded::{held, list, part, plain, text};
use crate::taken::Said;

/// Approves (`approve`) or declines the ask `said` names, as `who`.
pub(crate) async fn run(
    routes: &dyn Routes,
    who: &Principal,
    here: &Here<'_>,
    approve: bool,
    said: &Said,
) -> Result<String, String> {
    let id = part(said.word("ask"), "an ask")?.to_string();
    let path = format!("/api/asked/{id}");
    // Shown first, so that one of another project's is said to be, in this one's channel, before anything is decided.
    let found = ask(routes, who, Verb::Get, path.clone(), None).await?;
    held(here.within, &found, &format!("`{id}` is another project's"))?;
    let (verb, body) = match approve {
        true => ("approve", json!({})),
        false => ("decline", json!({ "why": said.flag("why") })),
    };
    let decided = ask(routes, who, Verb::Post, format!("{path}/{verb}"), Some(body)).await?;
    let private = match decided["kind"] == "go" {
        true => false,
        false => kept_private(routes, who, text(&decided, "project"), text(&decided, "collection")).await?,
    };
    Ok(answer(&decided, &who.name, private))
}

/// What is said of an ask as the route answered it once decided: by whom,
/// what was given (or not) and to whom. `private`: its table is kept
/// private, and what changed is not said.
fn answer(ask: &Value, you: &str, private: bool) -> String {
    let id = text(ask, "ask");
    let asker = text(&ask["asker"], "name");
    let by = match text(&ask["decided"], "name") {
        "" => "the factory".to_string(),
        name if name == you => format!("you ({name})"),
        name => name.to_string(),
    };
    let why = match text(&ask["decided"], "why") {
        "" => String::new(),
        why => format!(" They are told why: {why}"),
    };
    let status = text(ask, "status");
    if ask["kind"] == "go" {
        let run = format!("`{}`'s run `{}`", text(ask, "blueprint"), text(ask, "run"));
        return match status {
            "approved" => format!("`{id}` is approved by {by}: {run} goes on, as {asker} asked."),
            "declined" => format!("`{id}` is declined by {by}: {run} goes no further.{why}"),
            "expired" => {
                format!("`{id}` was not decided in its time and goes no further: {run} was not let on.")
            }
            "withdrawn" => format!("`{id}` was withdrawn: {run} asks no more."),
            other => format!("`{id}` is {other}."),
        };
    }
    let record = text(ask, "record");
    let of = format!("`{record}` ({})", text(ask, "collection"));
    let cells: Vec<String> = list(&ask["cells"])
        .iter()
        .map(|cell| format!("`{}` to {}", text(cell, "name"), shown(&cell["after"])))
        .collect();
    let what = match private {
        true => format!(
            "the change of {of} it asked for (its table is kept private, so what changed is read where you read it)"
        ),
        false => format!("{} on {of}", cells.join(", ")),
    };
    match status {
        "approved" => format!(
            "`{id}` is approved by {by}: {asker} is given {what}. It is made as {asker}, its history says who approved it, and {asker} is told."
        ),
        "declined" => format!("`{id}` is declined by {by}: {asker} is not given {what}, and is told.{why}"),
        "stale" => format!(
            "`{id}` is stale: {of} was changed since {asker} asked, so nothing was made. {asker} asks again if it is still wanted."
        ),
        "expired" => format!("`{id}` was not decided in seven days and has expired: nothing was made."),
        "withdrawn" => format!("`{id}` was withdrawn by whoever asked: nothing was made."),
        other => format!("`{id}` is {other}."),
    }
}

/// A cell's value as it is said: nothing, or what it is in a few words.
fn shown(value: &Value) -> String {
    match value {
        Value::Null => "nothing".to_string(),
        other => format!("`{}`", plain(other)),
    }
}
