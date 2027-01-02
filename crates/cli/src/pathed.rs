//! `board path <card> [field=value...]`: where a card has been and where
//! it is expected to go, as the daemon lays it out
//! (`GET /api/board/items/{id}/path`), written down: each stay a line,
//! with the whole of what it was sent back, passed or left with where
//! that is more than a line, and the agents' turns taken there under it
//! as `board cost` writes a turn; then what is expected from where it is as a tree, each step under the
//! one it follows with the condition of its edge, the first saying why the
//! card waits where it does (`waits` in what the daemon answers, which
//! that sentence is made from). A field given of its
//! review policy or where its worker's questions go is tried over the
//! card, and nothing is changed. Under where it is now, what is being
//! done there: an agent's turn in hand and the last step it said, the
//! agents it waits for, or who holds it and the last they said on it. With
//! `--log`, what the program of the turn in hand printed as it worked
//! (`GET /api/board/items/{id}/turns/{turn}/log`), as its Stages tab opens
//! it. Worked out not at all here.

use serde_json::Value;

use crate::args::Args;
use crate::client::{Client, encode, now_ms, table, took};
use crate::work::{list, show, text};

/// A column as a line names it: its first letter a capital.
fn called(column: &str) -> String {
    let mut letters = column.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

pub async fn path(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the card")?;
    let mut tried = Vec::new();
    for pair in args.words_from(3) {
        let (name, value) = pair.split_once('=').ok_or_else(|| {
            format!("`{pair}` is no field to try: give each as `field=value`, as `seats=3`")
        })?;
        tried.push(format!("{}={}", encode(name), encode(value)));
    }
    let query = if tried.is_empty() { String::new() } else { format!("?{}", tried.join("&")) };
    let log = args.has("log");
    let laid = client.get(&format!("/api/board/items/{}/path{query}", encode(id))).await?;
    if log {
        let turns = list(&laid["now"]["turns"]);
        let Some(turn) = turns.iter().find(|turn| turn["waiting"] != true) else {
            return Err(format!("no agent has {id} in hand just now, so there is no turn's log to read"));
        };
        let at = format!("/api/board/items/{}/turns/{}/log", encode(id), encode(text(turn, "turn")));
        let read = client.get(&at).await?;
        show(client, &read, || {
            list(&read["lines"]).iter().map(|line| text(line, "text")).collect::<Vec<_>>().join("\n")
        });
        return Ok(());
    }
    show(client, &laid, || written(id, &laid, now_ms()));
    Ok(())
}

/// What is being done with it where it is now, in a line, where anything is.
fn doing(now: &Value, at: i64) -> Option<String> {
    let turns = list(&now["turns"]);
    let last = |of: &Value| match text(&of["last"], "words") {
        "" => String::new(),
        words => format!(": {words}"),
    };
    if let Some(turn) = turns.iter().find(|turn| turn["waiting"] != true) {
        let since = turn["since"].as_i64().unwrap_or(at);
        return Some(format!(
            "{} has it in hand, for {}{} (its log: --log)",
            text(turn, "slot"),
            took(at - since),
            last(turn)
        ));
    }
    if let Some(turn) = turns.first() {
        let ahead = turn["ahead"].as_i64().filter(|ahead| *ahead > 0);
        return Some(format!(
            "waiting for {}{}",
            text(turn, "slot"),
            ahead.map(|ahead| format!(", {ahead} ahead")).unwrap_or_default()
        ));
    }
    let holder = &now["holder"];
    (!holder.is_null()).then(|| format!("held by {}{}", text(holder, "who"), last(holder)))
}

/// How a stay ended, in a few words, with what it was said with.
fn went(stay: &Value) -> String {
    let words = text(stay, "words");
    let with = |said: &str| match words.is_empty() {
        true => said.to_string(),
        false => format!("{said}: {}", words.lines().next().unwrap_or_default()),
    };
    match text(stay, "went") {
        "passed" => with("passed"),
        "back" => with("sent back"),
        "left" => with("left for a person"),
        "asked" => with("asked"),
        "asks" => with("waits on an answer to"),
        _ => String::new(),
    }
}

/// How far in what is said under a stay's line stands, under what it says after its column.
const STAY_IN: &str = "             ";

fn written(id: &str, laid: &Value, now: i64) -> String {
    let mut lines = vec![format!("{id} has been:")];
    for stay in list(&laid["past"]) {
        let who: Vec<&str> = list(&stay["who"]).iter().filter_map(Value::as_str).collect();
        let mut parts: Vec<String> = Vec::new();
        if stay["now"] == true {
            parts.push("now".into());
        }
        match text(stay, "came") {
            "added" => parts.push(format!("added by {}", text(stay, "by"))),
            "back" => parts.push(format!("sent back by {}", text(stay, "by"))),
            "given" => parts.push(format!("given more rounds by {}", text(stay, "by"))),
            _ => {}
        }
        if !who.is_empty() {
            parts.push(who.join(", "));
        }
        let ended = went(stay);
        if !ended.is_empty() {
            parts.push(ended);
        }
        if let Some(round) = stay["round"].as_u64().filter(|round| *round > 0) {
            parts.push(format!("round {round}"));
        }
        let since = stay["since"].as_i64().unwrap_or(0);
        let long = match stay["until"].as_i64() {
            Some(until) if since > 0 => took(until - since),
            None if since > 0 => format!("for {}", took(now - since)),
            _ => String::new(),
        };
        lines.push(
            format!("  {:<10} {:<64} {long}", called(text(stay, "column")), parts.join(" · "))
                .trim_end()
                .into(),
        );
        // The rest of what it left with, where the line above said only its first.
        let words = text(stay, "words");
        if words.trim().lines().count() > 1 {
            lines.extend(words.trim().lines().map(|line| format!("{STAY_IN}{line}").trim_end().to_string()));
        }
        let turns: Vec<Vec<String>> = list(&stay["turns"]).iter().map(crate::spent::row).collect();
        if !turns.is_empty() {
            lines.extend(table(&turns).lines().map(|line| format!("{STAY_IN}{line}").trim_end().to_string()));
        }
    }
    for plan in list(&laid["plans"]) {
        lines.push(summary(plan));
    }
    if let Some(doing) = doing(&laid["now"], now) {
        lines.push(format!("  now: {doing}"));
    }
    let steps = list(&laid["expected"]);
    if steps.is_empty() {
        lines.push(format!("nothing more is expected of {id}: it is finished"));
        return lines.join("\n");
    }
    lines.push(format!("{id} is expected to go:"));
    under(steps, "now", 1, &mut lines);
    lines.join("\n")
}

/// The steps that follow `after`, each a line under it, and theirs under it.
fn under(steps: &[Value], after: &str, depth: usize, lines: &mut Vec<String>) {
    for step in steps.iter().filter(|step| step["after"] == after) {
        let when = text(step, "when");
        let when = if when.is_empty() { String::new() } else { format!("{when} → ") };
        let again = if step["again"] == true { " (back where it has been)" } else { "" };
        lines.push(format!(
            "{}{when}{}: {}{again}",
            "  ".repeat(depth),
            called(text(step, "column")),
            text(step, "says")
        ));
        for also in list(&step["also"]).iter().filter_map(Value::as_str) {
            lines.push(format!("{}  {also}", "  ".repeat(depth)));
        }
        under(steps, text(step, "id"), depth + 1, lines);
    }
}

fn summary(plan: &Value) -> String {
    let age = if plan["live"] == true { text(plan, "age") } else { "ended" };
    let stale = if plan["stale"] == true { " · unchanged" } else { "" };
    format!("{} · {} ({age}{stale})", text(plan, "slot"), text(plan, "line"))
}

pub async fn working(client: &Client, args: &Args) -> Result<(), String> {
    let action = args.need(1, "an agent name, set, doing, done, clear or after")?;
    let words = args.words_from(2);
    if action == "after" && words.len() <= 1 {
        let path = "/api/agent/working-after";
        let response = if let Some(value) = words.first() {
            client.call(reqwest::Method::PUT, path, Some(serde_json::json!({"working_after":value}))).await?
        } else {
            client.get(path).await?
        };
        show(client, &response, || {
            kernel::duration::format(response["working_after"].as_u64().unwrap_or_default())
        });
    } else if matches!(action, "set" | "doing" | "done" | "clear") {
        let mut body =
            serde_json::json!({"action":action,"turn":args.value("turn"),"card":args.value("card")});
        match (action, words.as_slice()) {
            ("set", lines) => body["lines"] = serde_json::json!(lines),
            ("doing" | "done", [line]) => {
                body["line"] = serde_json::json!(line.parse::<u64>().map_err(|_| "Number the lines from 1.")?)
            }
            ("clear", []) => (),
            _ => return Err("Give one line number for doing or done, and no number for clear.".into()),
        }
        let response = client.post("/api/agent/working", body).await?;
        show(client, &response, || {
            if response["plan"].is_null() { "List cleared.".into() } else { summary(&response["plan"]) }
        });
    } else if words.is_empty() {
        let response = client.get(&format!("/api/agents/{}/working", encode(action))).await?;
        show(client, &response, || {
            let mut lines = Vec::new();
            for plan in list(&response["working"]) {
                lines.push(summary(plan));
                for (i, t) in list(&plan["tasks"]).iter().enumerate() {
                    lines.push(format!("  {}. {} · {}", i + 1, text(t, "words"), text(t, "state")));
                }
            }
            if lines.is_empty() { format!("{action} has no live list.") } else { lines.join("\n") }
        });
    } else {
        return Err("Give one agent name or ask for help working.".into());
    }
    Ok(())
}
