//! Adding an agent, from a template or from nothing, and the agent
//! templates themselves (card 870): `agent add`, `agent templates` and
//! `agent template show|save|vouch|remove`. A template is where a new
//! agent starts: what it gives is printed before the agent is added, and
//! a new agent told no scopes and no template holds nothing.

use std::io::IsTerminal;

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, table};
use crate::work::{ask, list, show, text};

/// `agent add <name> [...]`.
pub async fn add(client: &Client, args: &Args) -> Result<(), String> {
    // What its program signs in with, in order; said once for each,
    // or with commas. Left out, it stays as it was.
    let draws: Vec<&str> = args
        .values("signin")
        .into_iter()
        .flat_map(|said| said.split(','))
        .map(str::trim)
        .filter(|draw| !draw.is_empty())
        .collect();
    let signins = match (args.has("no-signin"), draws.is_empty()) {
        (true, _) => json!([]),
        (false, true) => Value::Null,
        (false, false) => json!(draws),
    };
    // Whether its program works behind a wall, and what it is shown
    // there besides its work. Left out, each stays as it was.
    let wall = match (args.has("wall"), args.has("no-wall")) {
        (true, true) => return Err("`--wall` and `--no-wall` cannot both be said".into()),
        (true, false) => json!(true),
        (false, true) => json!(false),
        (false, false) => Value::Null,
    };
    // Whether its program goes on without the daemon.
    let outlives = match (args.has("outlives"), args.has("no-outlives")) {
        (true, true) => return Err("`--outlives` and `--no-outlives` cannot both be said".into()),
        (true, false) => json!(true),
        (false, true) => json!(false),
        (false, false) => Value::Null,
    };
    // Whether its program may use the web unasked.
    let web = match (args.has("web"), args.has("no-web")) {
        (true, true) => return Err("`--web` and `--no-web` cannot both be said".into()),
        (true, false) => json!(true),
        (false, true) => json!(false),
        (false, false) => Value::Null,
    };
    // Whether it is asked to list its steps before it starts.
    let steps = match (args.has("steps"), args.has("no-steps")) {
        (true, true) => return Err("`--steps` and `--no-steps` cannot both be said".into()),
        (true, false) => json!(true),
        (false, true) => json!(false),
        (false, false) => Value::Null,
    };
    let shown = |flag: &str, none: &str| match (args.has(none), args.values(flag)) {
        (true, _) => json!([]),
        (false, said) if said.is_empty() => Value::Null,
        (false, said) => json!(said),
    };
    // What it holds, whole, said once for each thing; left out, an
    // agent that is there holds what it held, and a new one what its
    // template gives, else nothing. `--no-scopes` takes it all away.
    let scopes = args.values("scope");
    let holds = match (args.has("no-scopes"), scopes.is_empty()) {
        (true, false) => return Err("`--scope` and `--no-scopes` cannot both be said".into()),
        (true, true) => json!([]),
        (false, true) => Value::Null,
        (false, false) => json!(scopes),
    };
    let (template, groups) = (args.value("template"), args.values("group"));
    let sure = args.has("yes");
    let name = args.need(2, "the agent's name")?;
    let body = json!({
        "template": template,
        "name": name,
        "environment": args.value("environment"),
        "scopes": holds,
        "wall": wall,
        "outlives": outlives,
        "web": web,
        "steps": steps,
        "on_stop": args.value("on-stop"),
        "order": args.value("order"),
        "works": args.value("works"),
        "reads": shown("reads", "no-reads"),
        "changes": shown("changes", "no-changes"),
        "git": args.value("git"),
        "secrets": shown("secret", "no-secrets"),
        "adapter": args.value("adapter"),
        "project": args.value("project"),
        "channel": args.value("channel"),
        "model": args.value("model"),
        "instructions": args.value("instructions"),
        "permission_mode": args.value("permission"),
        "signins": signins,
        "role": args.value("role"),
        "groups": groups,
    });
    // Every flag is read before anything is sent: what the template gives is asked of the daemon only now.
    if let Some(template) = template {
        said_before(client, template, name, sure).await?;
    }
    let agent = client.post("/api/agents", body).await?;
    show(client, &agent, || {
        if agent["adapter"] == agents::EXTERNAL {
            return crate::external::said_again(&agent);
        }
        // What its program sees, in the daemon's words: with no
        // wall where the factory holds none, whatever it asked for.
        let sees = text(&agent["sees"], "how");
        let alone = match agent["outlives"] == true {
            true => "; its program goes on without the daemon, and is taken up where it is by the next",
            false => "",
        };
        let web = match agent["web"] == true {
            true => "; it may use the web unasked",
            false => "",
        };
        // What it holds is said where it was said, or a template said it:
        // it is the whole of it. A new one told nothing holds nothing, and is told so.
        let holds: Vec<&str> = list(&agent["scopes"]).iter().filter_map(Value::as_str).collect();
        let new = agent["said"].is_null();
        let holds = match (scopes.is_empty() && template.is_none(), holds.is_empty()) {
            (_, true) if !groups.is_empty() => {
                format!("\nIt holds what its groups hold: {}", groups.join(", "))
            }
            (_, true) if new || args.has("no-scopes") => format!(
                "\n`{name}` holds nothing: it answers what it is asked and asks nothing of the factory. Give it \
                 scopes (`--scope`) or start from a template (`{cli} agent templates`)",
                cli = brand::CLI
            ),
            (true, _) => String::new(),
            (false, _) => format!("\nIt holds: {}", holds.join(", ")),
        };
        format!(
            "{} is in, run by `{}`, {sees}{alone}{web}{holds}",
            text(&agent, "name"),
            text(&agent, "adapter")
        )
    });
    Ok(())
}

/// Prints what the template `name` gives the agent `agent` beyond holding
/// nothing, and asks at a terminal whether to go on, unless told `--yes`.
async fn said_before(client: &Client, name: &str, agent: &str, sure: bool) -> Result<(), String> {
    let found = client.get(&format!("/api/agent/templates/{name}")).await?;
    let template = &found["template"];
    let gives: Vec<String> =
        list(&template["gives"]).iter().filter_map(Value::as_str).map(|line| format!("  {line}")).collect();
    eprintln!("From the template {} (`{name}`), `{agent}`:\n{}", text(template, "title"), gives.join("\n"));
    if sure || !std::io::stdin().is_terminal() {
        return Ok(());
    }
    match ask("Add it? [y/N]", false)?.trim() {
        "y" | "Y" | "yes" => Ok(()),
        _ => Err(format!("`{agent}` was not added")),
    }
}

/// `agent templates`: every template, how it stands, and what it is for.
pub async fn templates(client: &Client, _args: &Args) -> Result<(), String> {
    let found = client.get("/api/agent/templates").await?;
    show(client, &found, || {
        let rows: Vec<Vec<String>> = list(&found["templates"])
            .iter()
            .map(|one| {
                vec![
                    text(one, "name").to_string(),
                    text(one, "title").to_string(),
                    standing(one),
                    match one["unfit"].as_str() {
                        Some(why) => format!("cannot be used: {why}"),
                        None => text(one, "says").to_string(),
                    },
                ]
            })
            .collect();
        format!(
            "{}\n`{cli} agent add <name> --template <template>` makes an agent from one; `{cli} agent template \
             show <template>` says it whole.",
            table(&rows),
            cli = brand::CLI
        )
    });
    Ok(())
}

/// How a template stands: whether it ships and is as it ships, whether it
/// is offered, and whether what it says now was vouched for.
fn standing(one: &Value) -> String {
    let whose = match (one["shipped"] == true, one["changed"] == true) {
        (true, false) => "ships",
        (true, true) => "ships, changed here",
        (false, _) => "the factory's own",
    };
    let vouched = match (one["vouched"] == true, one["changed"] == true) {
        (true, true) => format!("; vouched for by {}", text(one, "vouched_by")),
        (true, false) => String::new(),
        (false, _) => "; changed since it was vouched for".to_string(),
    };
    let hidden = if one["offered"] == false { "; not offered" } else { "" };
    format!("{whose}{vouched}{hidden}")
}

/// `agent template show|save|vouch|remove <template> [...]`.
pub async fn template(client: &Client, args: &Args) -> Result<(), String> {
    let path = |name: &str| format!("/api/agent/templates/{name}");
    match args.word(2) {
        Some("show") => {
            let name = args.need(3, "the template")?;
            let found = client.get(&path(name)).await?;
            show(client, &found, || said_whole(&found["template"]));
        }
        Some("save") => {
            let name = args.need(3, "the template")?;
            let title = args.value("title");
            let body = match (args.value("from"), args.value("file")) {
                (Some(agent), None) => json!({ "from": agent, "title": title }),
                (None, Some(file)) => {
                    json!({ "text": std::fs::read_to_string(file).map_err(|err| format!("{file}: {err}"))? })
                }
                _ => {
                    return Err(
                        "say what the template is saved from: `--from <agent>` or `--file <file>`".into()
                    );
                }
            };
            let saved = client.call(reqwest::Method::PUT, &path(name), Some(body)).await?;
            show(client, &saved, || format!("saved and vouched for:\n{}", said_whole(&saved["template"])));
        }
        Some("vouch") => {
            let name = args.need(3, "the template")?;
            let found = client.get(&path(name)).await?;
            // Shown whole before it is vouched for: what is vouched for is what it says.
            eprintln!("{}", said_whole(&found["template"]));
            let vouched = client.post(&format!("{}/vouch", path(name)), json!({})).await?;
            show(client, &vouched, || format!("`{name}` is vouched for: agents are made from it as it says"));
        }
        Some("remove") => {
            let name = args.need(3, "the template")?;
            let removed = client.call(reqwest::Method::DELETE, &path(name), None).await?;
            show(client, &removed, || format!("`{name}` is in the Trash"));
        }
        _ => {
            return Err(format!(
                "say what to do with a template: `{cli} agent template show|save|vouch|remove <template>`",
                cli = brand::CLI
            ));
        }
    }
    Ok(())
}

/// A template said whole: how it stands, what it gives, and its text.
fn said_whole(one: &Value) -> String {
    let gives: Vec<String> =
        list(&one["gives"]).iter().filter_map(Value::as_str).map(|line| format!("  {line}")).collect();
    let unfit = one["unfit"].as_str().map(|why| format!("\nIt cannot be used: {why}")).unwrap_or_default();
    format!(
        "{} (`{}`): {}\n{}\n{}{unfit}\n\n{}",
        text(one, "title"),
        text(one, "name"),
        standing(one),
        text(one, "says"),
        gives.join("\n"),
        text(one, "text").trim_end()
    )
}
