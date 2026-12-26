//! An agent a factory does not start (`agents::external`): `agent
//! invite` and `agent hears`, by whoever may add agents; `agent join` and
//! `agent leave`, by whoever is to be that agent, wherever its program runs.
//!
//! The invitation is shown once and the credential never: `join` keeps
//! it where a command asked as that agent finds it (`crate::joined`),
//! and prints where, not what.

use agents::external::ago;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, now_ms};
use crate::shown::{list, show, text};

/// How long from `now` until `until`, in the words an invitation is said in.
fn within(until: i64, now: i64) -> String {
    match (until - now) as f64 / 3_600_000.0 {
        hours if hours < 1.5 => "hour".to_string(),
        hours if hours < 47.5 => format!("{} hours", hours.round()),
        hours => format!("{} days", (hours / 24.0).round()),
    }
}

/// How an external agent stands and what it holds, in a line of the
/// list of agents: nothing of a program is said of it there.
pub fn standing(agent: &Value, now: i64) -> String {
    let holds: Vec<&str> = list(&agent["scopes"]).iter().filter_map(Value::as_str).collect();
    // What one was invited with where nothing was said, before card 870:
    // what an agent usually holds, and its own inbox; and since, its inbox alone.
    let usual: Vec<&str> = kernel::principal::AGENT_SCOPES.iter().copied().chain(["inbox"]).collect();
    let same = |of: &[&str]| holds.len() == of.len() && of.iter().all(|scope| holds.contains(scope));
    let holds = match (same(&usual), same(&["inbox"])) {
        (true, _) => "what an agent usually does, and its own inbox".to_string(),
        (_, true) => "its own inbox alone".to_string(),
        _ => holds.join(", "),
    };
    format!("{}; holds {holds}{}", stands(agent, now), hearing(agent))
}

/// Which kinds of line of its inbox it is delivered, where that is not every kind (`agent hears`).
fn hearing(agent: &Value) -> String {
    let hears: Vec<&str> = list(&agent["hears"]).iter().filter_map(Value::as_str).collect();
    match hears.is_empty() {
        true => String::new(),
        false => format!("; delivered only {} lines", hears.join(", ")),
    }
}

/// `agent hears <name> <kinds>`: which kinds of line of its inbox an external agent is delivered, as a list
/// (`named,given`), or `every`; with no kinds, what it is delivered now. Set by whoever may change agents.
pub async fn hears(client: &Client, args: &Args) -> Result<(), String> {
    let name = args.need(2, "the agent's name")?;
    let delivered = |agent: &Value| {
        let hears: Vec<&str> = list(&agent["hears"]).iter().filter_map(Value::as_str).collect();
        match hears.is_empty() {
            true => format!("{name} is delivered every kind of line of its inbox"),
            false => format!("{name} is delivered only {} lines of its inbox", hears.join(", ")),
        }
    };
    let Some(asked) = args.word(3) else {
        let found = client.get("/api/agents").await?;
        let agent = list(&found["agents"]).iter().find(|agent| text(agent, "name") == name).cloned();
        let agent = agent.ok_or_else(|| format!("there is no agent called `{name}`"))?;
        show(client, &json!({ "name": name, "hears": agent["hears"] }), || delivered(&agent));
        return Ok(());
    };
    let kinds: Vec<&str> = match asked {
        "every" => Vec::new(),
        kinds => kinds.split(',').map(str::trim).filter(|kind| !kind.is_empty()).collect(),
    };
    let path = format!("/api/agents/{name}");
    let changed = client.call(reqwest::Method::PATCH, &path, Some(json!({ "hears": kinds }))).await?;
    show(client, &changed, || {
        format!("{} from the next line told; its inbox keeps every line", delivered(&changed))
    });
    Ok(())
}

/// `agent grace <name> <duration>`: how long an external agent stays connected after its last stream closes before it
/// is said away (card 1373), `usual` for the usual; with none, what it is now. Set by whoever may change agents.
pub async fn grace(client: &Client, args: &Args) -> Result<(), String> {
    let name = args.need(2, "the agent's name")?;
    let said = |agent: &Value| match agent["grace"].as_u64() {
        None => format!(
            "{name} stays connected for {}, the usual, after its last stream closes, and is then away",
            kernel::duration::format(agents::external::GRACE.as_millis() as u64)
        ),
        Some(0) => format!("{name} is away as soon as its last stream closes"),
        Some(ms) => format!(
            "{name} stays connected for {} after its last stream closes, and is then away",
            kernel::duration::format(ms)
        ),
    };
    let Some(asked) = args.word(3) else {
        let found = client.get("/api/agents").await?;
        let agent = list(&found["agents"]).iter().find(|agent| text(agent, "name") == name).cloned();
        let agent = agent.ok_or_else(|| format!("there is no agent called `{name}`"))?;
        show(client, &json!({ "name": name, "grace": agent["grace"] }), || said(&agent));
        return Ok(());
    };
    let path = format!("/api/agents/{name}");
    let changed = client.call(reqwest::Method::PATCH, &path, Some(json!({ "grace": asked }))).await?;
    show(client, &changed, || format!("{}, from the next time it closes", said(&changed)));
    Ok(())
}

/// `agent active-for [<duration>]`: how long after its last request an external agent with no stream open reads as
/// working (card 1490), `usual` for the usual and `0s` for never; with none, what it is now. Set by whoever may
/// change agents.
pub async fn active_for(client: &Client, args: &Args) -> Result<(), String> {
    const PATH: &str = "/api/agents/presence/active-for";
    let said = |answer: &Value| match answer["active_for"].as_u64() {
        Some(0) => {
            "an external agent is working never: it is connected while a stream is open, and otherwise away"
                .to_string()
        }
        Some(ms) => format!(
            "an external agent with no stream open reads as working for {}{} after its last request, and is then \
             away",
            kernel::duration::format(ms),
            if answer["usual"].as_u64() == Some(ms) { ", the usual," } else { "" }
        ),
        None => "the factory did not say how long".to_string(),
    };
    let Some(asked) = args.word(2) else {
        let found = client.get(PATH).await?;
        show(client, &found, || said(&found));
        return Ok(());
    };
    let changed = client.call(reqwest::Method::PUT, PATH, Some(json!({ "active_for": asked }))).await?;
    show(client, &changed, || format!("{}, from now", said(&changed)));
    Ok(())
}

/// `agent role <name> <role>`: the role a seat of a review or a council is given an external agent by (card 1336),
/// `none` for none; with no role, what it sits in now. Set by whoever may change agents.
pub async fn role(client: &Client, args: &Args) -> Result<(), String> {
    let name = args.need(2, "the agent's name")?;
    let said = |agent: &Value| match text(agent, "role") {
        "" => format!("{name} sits in no role: a seat is given it only by its name"),
        role => {
            format!("{name} sits in the role {role}: a seat of a review or a council of it may be given it")
        }
    };
    let Some(asked) = args.word(3) else {
        let found = client.get("/api/agents").await?;
        let agent = list(&found["agents"]).iter().find(|agent| text(agent, "name") == name).cloned();
        let agent = agent.ok_or_else(|| format!("there is no agent called `{name}`"))?;
        show(client, &json!({ "name": name, "role": agent["role"] }), || said(&agent));
        return Ok(());
    };
    let role = if asked == "none" { "" } else { asked };
    let path = format!("/api/agents/{name}");
    let changed = client.call(reqwest::Method::PATCH, &path, Some(json!({ "role": role }))).await?;
    show(client, &changed, || said(&changed));
    Ok(())
}

/// `agent program <name> <program>`: the program an external agent works with (card 1346), a word of the person's,
/// `none` for none known; with no program, what it works with now. Set by whoever may change agents.
pub async fn program(client: &Client, args: &Args) -> Result<(), String> {
    let name = args.need(2, "the agent's name")?;
    let said = |agent: &Value| match text(agent, "program") {
        "" => format!(
            "{name} says no program: a review row's `another_program` keeps it off only its own work, and it \
             may sit on any program's"
        ),
        program => format!(
            "{name} works with {program}: a review row's `another_program` keeps it off what {program} worked, \
             and anything on {program} off what it worked"
        ),
    };
    let Some(asked) = args.word(3) else {
        let found = client.get("/api/agents").await?;
        let agent = list(&found["agents"]).iter().find(|agent| text(agent, "name") == name).cloned();
        let agent = agent.ok_or_else(|| format!("there is no agent called `{name}`"))?;
        show(client, &json!({ "name": name, "program": agent["program"] }), || said(&agent));
        return Ok(());
    };
    let program = if asked == "none" { String::new() } else { args.rest(3) };
    let path = format!("/api/agents/{name}");
    let changed = client.call(reqwest::Method::PATCH, &path, Some(json!({ "program": program }))).await?;
    show(client, &changed, || said(&changed));
    Ok(())
}

/// `agent seats`, asked as an external agent: each seat waiting for it to answer, the oldest first, with what it
/// is asked whole.
pub async fn seats(client: &Client) -> Result<(), String> {
    let found = client.get("/api/agent/seats").await?;
    show(client, &found, || {
        let seats = list(&found["seats"]);
        if seats.is_empty() {
            return "No seat waits for an answer".to_string();
        }
        let now = now_ms();
        let each: Vec<String> = seats
            .iter()
            .map(|seat| {
                let choose: Vec<&str> = list(&seat["options"]).iter().filter_map(Value::as_str).collect();
                let choose = match choose.is_empty() {
                    true => "answered in words".to_string(),
                    false => format!("choose {}", choose.join(" or ")),
                };
                let until = match seat["until"].as_i64() {
                    Some(until) if until > now => format!(", within the next {}", within(until, now)),
                    Some(_) => ", its time is up".to_string(),
                    None => String::new(),
                };
                let turn = text(seat, "turn");
                format!(
                    "{turn}: {choose}{until}\n{}\n  `{} agent answer {turn} <choice> <why>`",
                    text(seat, "prompt"),
                    brand::CLI
                )
            })
            .collect();
        each.join("\n\n")
    });
    Ok(())
}

/// `agent answer <turn> [<choice>] [<words>...]`, asked as an external agent: its answer to a seat. The choice is
/// the first word where it is one the seat offers; the words are read from standard input where none are given.
pub async fn answer(client: &Client, args: &Args) -> Result<(), String> {
    let turn = args.need(2, "the seat's turn, as `agent seats` says it")?;
    let found = client.get("/api/agent/seats").await?;
    let seat =
        list(&found["seats"]).iter().find(|seat| text(seat, "turn") == turn).cloned().unwrap_or_default();
    let offered: Vec<&str> = list(&seat["options"]).iter().filter_map(Value::as_str).collect();
    let first = args.word(3).unwrap_or_default();
    let (choice, from) = match offered.iter().any(|one| one.eq_ignore_ascii_case(first)) {
        true => (Some(first), 4),
        false => (None, 3),
    };
    let mut words = args.rest(from);
    if words.trim().is_empty() && !std::io::IsTerminal::is_terminal(&std::io::stdin()) {
        words = std::io::read_to_string(std::io::stdin()).map_err(|why| format!("standard input: {why}"))?;
    }
    let body = json!({ "words": words, "choice": choice });
    let ended = client.post(&format!("/api/agent/seats/{turn}"), body).await?;
    show(client, &ended, || match ended["decision"].as_str() {
        Some(decision) => format!("{turn} is answered: {decision}"),
        None => format!("{turn} is answered"),
    });
    Ok(())
}

/// Whether a joined external agent is connected, working, or when it last was either: connected says an event stream
/// is open under its credential, and no more; working, that it asked something under it within `agent active-for`
/// with none open (`help invite`, card 1490).
fn present(external: &Value, now: i64) -> String {
    let (connected, worked) = (external["last_connected"].as_i64(), external["last_worked"].as_i64());
    if external["connected"].as_i64().is_none() && external["working"].as_i64().is_none() {
        match worked {
            Some(worked) if connected.is_none_or(|connected| worked > connected) => {
                return format!("away, last working {}", ago(worked, now));
            }
            _ => {}
        }
    }
    match (external["connected"].as_i64(), connected) {
        (Some(_), _) => "connected".to_string(),
        (None, _) if external["working"].as_i64().is_some() => "working".to_string(),
        (None, Some(last)) if external["until_stopped"] == true => {
            format!("away, last connected {} until the factory stopped", ago(last, now))
        }
        (None, Some(last)) => format!("away, last connected {}", ago(last, now)),
        (None, None) => "away, never connected".to_string(),
    }
}

fn stands(agent: &Value, now: i64) -> String {
    let external = &agent["external"];
    match (external["joined"] == true, external["invited_until"].as_i64()) {
        (true, Some(until)) => format!(
            "joined, {}; invited again, good for the next {}",
            present(external, now),
            within(until, now)
        ),
        (true, None) => format!("joined, {}", present(external, now)),
        (false, Some(until)) => format!("invited, has yet to join: good for the next {}", within(until, now)),
        (false, None) => {
            format!("not joined: `{} agent invite {}` lets it in", brand::CLI, text(agent, "name"))
        }
    }
}

/// What is said when something is said again of an external agent.
pub fn said_again(agent: &Value) -> String {
    let holds: Vec<&str> = list(&agent["scopes"]).iter().filter_map(Value::as_str).collect();
    format!(
        "{name} is an external agent, which this factory does not start. It holds: {holds}\n\
         What it holds is so from the next thing it asks; `{cli} agent list` says whether it has joined",
        name = text(agent, "name"),
        holds = holds.join(", "),
        cli = brand::CLI
    )
}

pub async fn invite(client: &Client, args: &Args) -> Result<(), String> {
    let scopes = args.values("scope");
    let body = json!({
        "name": args.need(2, "a name for the agent")?,
        "project": args.value("project"),
        "scopes": if scopes.is_empty() { Value::Null } else { json!(scopes) },
        "expires": args.value("expires"),
        // Where it starts: a template's holds, and its own inbox (card 870).
        "template": args.value("template"),
        // The role a seat of a review or a council may be given it by (card 1336).
        "role": args.value("role"),
        // The program it works with, a word of the person's (card 1346).
        "program": args.value("program"),
    });
    let invited = client.post("/api/agent/invite", body).await?;
    show(client, &invited, || {
        let (cli, agent) = (brand::CLI, &invited["agent"]);
        let name = text(agent, "name");
        let holds: Vec<&str> = list(&agent["scopes"]).iter().filter_map(Value::as_str).collect();
        // The invitation on a line of its own, and beside it the command
        // that reads one from standard input: written into the command,
        // it would be in the history of every shell it was pasted into.
        [
            format!("`{name}` is invited, as an agent this factory does not start. Its invitation, shown this once:"),
            format!("  {}", text(&invited, "invitation")),
            "Whoever is to be that agent runs, where its program runs,".to_string(),
            format!("  {cli} agent join --url {}", client.url),
            "and gives it the invitation when it asks: read so, it is in no shell's history.".to_string(),
            format!(
                "It lets that agent in once, within the next {}. Pass it on as you would a password.",
                within(invited["expires"].as_i64().unwrap_or(0), now_ms())
            ),
            format!("Joined, its commands are asked as it: `{cli} --as {name} --url {} ...`", client.url),
            format!("It holds: {}", holds.join(", ")),
        ]
        .join("\n")
    });
    Ok(())
}

pub async fn join(client: &Client, args: &Args) -> Result<(), String> {
    // Given as a word; or, so that it need be in no shell's history, on
    // standard input: `agent join -`, or with nothing after it.
    let invitation = match args.word(2).filter(|given| *given != "-") {
        Some(given) => given.to_string(),
        None => {
            // Asked for where somebody is there to be asked.
            if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                eprint!("invitation: ");
            }
            let mut read = String::new();
            std::io::stdin()
                .read_line(&mut read)
                .map_err(|err| format!("could not read the invitation from standard input: {err}"))?;
            read.trim().to_string()
        }
    };
    if invitation.is_empty() {
        return Err("an invitation is needed: give it after `agent join`, or on standard input".into());
    }
    // The program it works with, said by the agent where its invitation said none (card 1346).
    let asked =
        json!({ "invitation": invitation, "program": args.value("program"), "model":args.value("model") });
    let joined = client.post("/api/agent/join", asked).await?;
    let (name, token) = (text(&joined, "agent"), text(&joined, "token"));
    if name.is_empty() || token.is_empty() {
        return Err(format!("what answers at {} did not answer as a factory lets an agent in", client.url));
    }
    // Kept before anything is said: the credential is answered once.
    let kept = crate::joined::keep(name, &client.url, token)?;
    let instructions = instructions(name, &client.url);
    // Said without the credential, as JSON too.
    let said = json!({
        "agent": name,
        "url": client.url,
        "scopes": joined["scopes"],
        "project": joined["project"],
        "program": joined["program"], "model":joined["model"], "needs_model":joined["needs_model"], "ask":joined["ask"],
        "kept": kept,
        "instructions": instructions,
    });
    show(client, &said, || {
        let cli = brand::CLI;
        let holds: Vec<&str> = list(&joined["scopes"]).iter().filter_map(Value::as_str).collect();
        let mut lines = vec![
            format!("joined {} as the agent `{name}`", client.url),
            joined["ask"].as_str().map(str::to_string).unwrap_or_else(|| format!("Model {}", text(&joined,"model"))),
            format!(
                "Its credential is kept in {}, which only you can read; it is not shown.",
                kept.display()
            ),
            format!("A command is asked as it with `--as`: `{cli} --as {name} --url {} whoami`", client.url),
            format!(
                "(or with `{}={name}` in the environment). It holds: {}",
                brand::env_var("AGENT"),
                holds.join(", ")
            ),
            String::new(),
            "A coding agent that is to work as it needs only these lines in the instructions its program reads \
             (AGENTS.md, or its program's own file of them):"
                .to_string(),
            String::new(),
        ];
        lines.extend(instructions.lines().map(|line| format!("  {line}")));
        lines.push(String::new());
        lines.push(format!(
            "An app that cannot run commands (a chat app with no terminal) is given `{cli} mcp --as {name} --url {}` \
             instead (`{cli} help mcp`).",
            client.url
        ));
        lines.join("\n")
    });
    Ok(())
}

/// What a coding agent's standing instructions need, to work in the
/// factory at `url` as the agent `name`: where it is, who it is there,
/// the one command, whose help says the rest, and how it waits for what it
/// is told, bounded, as a program that asks and ends can (card 1374).
fn instructions(name: &str, url: &str) -> String {
    let (cli, product) = (brand::CLI, brand::DISPLAY);
    [
        format!("A {product} factory is at {url}, and you are its agent `{name}`."),
        format!("Act on it with its command line, as that agent: `{cli} --as {name} --url {url} <command>`."),
        format!(
            "`{cli} --as {name} --url {url} help` lists every command; `help <command>` says one in full."
        ),
        format!(
            "What you do there is said to be done by `{name}`, and what waits for you is in its `inbox`."
        ),
        "For several steps or work past the interval in `working after`, use `working set` and mark lines doing or done. Skip short answers.".into(),
        format!(
            "To wait for what you are told, run `{cli} --as {name} --url {url} agent connect --wait 110`: it prints \
             what waits, or the next thing told within 110 seconds, and ends; run it again to wait again."
        ),
    ]
    .join("\n")
}

pub async fn leave(client: &Client, _args: &Args) -> Result<(), String> {
    let Some(name) = &client.agent else {
        return Err(format!(
            "which agent leaves is said by its name: `{} --as <agent> --url <address> agent leave`",
            brand::CLI
        ));
    };
    // The factory is told first: the credential is nobody's from then,
    // whatever is kept of it anywhere. One the factory no longer takes
    // (it was stopped, or invited again and joined elsewhere) is
    // forgotten here all the same.
    match client.post("/api/agent/leave", Value::Null).await {
        Ok(_) => {
            crate::joined::forget(name, &client.url);
            println!(
                "`{name}` has left {}: its credential is nobody's, and is forgotten here. It is let in again by \
                 an invitation",
                client.url
            );
        }
        // Nothing was withdrawn, so nothing is forgotten: asked again
        // once the factory answers, the credential is still here to
        // give up.
        Err(why) if Client::is_unreachable(&why) => {
            return Err(format!("{why}. Nothing was withdrawn there, and the credential is still kept here"));
        }
        Err(why) => {
            crate::joined::forget(name, &client.url);
            println!(
                "the factory at {} would not take `{name}`'s credential ({why}); what was kept here is forgotten",
                client.url
            );
        }
    }
    Ok(())
}
