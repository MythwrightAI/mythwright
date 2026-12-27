//! `board route`: a card sent to another stage than its merge's router
//! would send it, with why. One riding a train whose gates are running
//! goes there once its train lands. And `board train cancel`: a stage's
//! train whose gates run, cancelled, its cards back to gathering.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{show, text};

pub async fn route(client: &Client, args: &Args) -> Result<(), String> {
    let (id, to) =
        (args.need(2, "the card")?, args.need(3, "the stage it goes to, by its title or its column")?);
    let path = format!("/api/board/items/{}/route", encode(id));
    let routed = client.post(&path, json!({ "to": to, "why": args.value("why") })).await?;
    show(client, &routed, || text(&routed, "says").to_string());
    Ok(())
}

pub async fn train(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(2) {
        Some("cancel") => {}
        _ => return Err("what of the train? `board train cancel <project> <stage> [--why TEXT]`".into()),
    }
    let (project, stage) =
        (args.need(3, "the project")?, args.need(4, "the stage, by its title or its column")?);
    let path = format!("/api/board/{}/trains/{}/cancel", encode(project), encode(stage));
    let cancelled = client.post(&path, json!({ "why": args.value("why") })).await?;
    show(client, &cancelled, || text(&cancelled, "says").to_string());
    Ok(())
}

/// `board review`: what a card's review is under, a field at a line, each
/// with where it comes from: the card's own, its column's, or the default;
/// and `board asks`, the same of where what its worker asks goes.
pub async fn review(client: &Client, args: &Args) -> Result<(), String> {
    if args.word(1) == Some("asks") {
        return asks(client, args).await;
    }
    let id = args.need(2, "the card")?;
    let mut laid = client.get(&format!("/api/board/items/{}/review", encode(id))).await?;
    // What its worker handed back, and what its work changed, as the card's Details show them over its fields.
    // Each only where whoever asks may read it: a key that holds the board and not the project's files is told the rest.
    laid["handed"] = handed_back(client, id).await.unwrap_or(Value::Null);
    let diff = client.get(&format!("/api/board/items/{}/diff", encode(id))).await.unwrap_or(Value::Null);
    laid["stat"] = diff["worked"]["stat"]
        .as_str()
        .and_then(|stat| stat.lines().last())
        .map_or(Value::Null, |last| json!(last.trim()));
    show(client, &laid, || {
        let stage = laid["stage"].as_str().map(|stage| format!(" in {stage}")).unwrap_or_default();
        let mut lines = vec![format!("{id} is reviewed{stage}:")];
        for cell in laid["cells"].as_array().into_iter().flatten() {
            let from = match cell["from"].as_str() {
                Some("card") => "this card's",
                Some("column") => "its column's",
                _ => "the default",
            };
            let value = match &cell["value"] {
                Value::String(said) => said.clone(),
                other => other.to_string(),
            };
            lines.push(format!("  {:<8} {value:<10} {from}", text(cell, "name")));
        }
        if let Some(stat) = laid["stat"].as_str() {
            lines.push(format!("its work changed: {stat} (`board diff {id}` shows it)"));
        }
        if let Some(handed) = laid["handed"].as_object() {
            let who = handed.get("by").and_then(Value::as_str).unwrap_or("its worker");
            lines.push(format!("{who} handed it back:"));
            for line in handed.get("says").and_then(Value::as_str).unwrap_or_default().lines() {
                lines.push(format!("  {line}").trim_end().to_string());
            }
        }
        if laid["person"] == true {
            let pass = text(&laid, "pass");
            let merges = if laid["by_hand"] == "merge" { ", merging its branch" } else { "" };
            lines.push(format!(
                "it waits on a person: `board approve {id}` passes it to {pass}{merges}; `board move {id} <column> --note TEXT` sends it back"
            ));
        }
        lines.join("\n")
    });
    Ok(())
}

/// What a card's worker handed back last, as it was said on the card (`std/asks`): its words and who said them;
/// nothing where it has said none there.
async fn handed_back(client: &Client, id: &str) -> Result<Value, String> {
    let read = client.get(&format!("/api/records/{}/history", encode(id))).await?;
    let lines = read["history"].as_array().cloned().unwrap_or_default();
    let last = lines.iter().rev().find(|line| {
        line["topic"] == "record.commented"
            && line["data"]["through"].as_str().is_some_and(|through| through.starts_with("std/asks"))
    });
    Ok(match last {
        Some(line) => json!({ "by": line["who"], "says": line["data"]["body"] }),
        None => Value::Null,
    })
}

/// `board approve <card>`: a card that waits on a person passed by them, as Approve on the card does: moved to
/// where its stage hands what passes (the row's `pass`), which merges its branch where the row says so. Where no
/// stage of its project reviews, it is approved as Pass in an inbox message approves one. With `--seen <commit>`, the
/// commit `board diff` said it read, only while its branch is there, and that commit is what is merged.
pub async fn approve(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the card")?;
    let mut asked = json!({});
    args.value("seen").inspect(|seen| asked["seen"] = json!(seen));
    let laid = client.get(&format!("/api/board/items/{}/review", encode(id))).await?;
    let done = client.post(&format!("/api/board/items/{}/approve", encode(id)), asked).await?;
    show(client, &done, || match done["did"]["moved"].as_str() {
        Some(to) => {
            let merges = if laid["by_hand"] == "merge" && laid["pass"] == to {
                ": its branch is merged into the project's as it is passed"
            } else {
                ""
            };
            format!("{id} is approved, and went to {to}{merges}")
        }
        None => format!("{id} is approved, and stays in {}", text(&done["card"], "status")),
    });
    Ok(())
}

/// `board asks`: where what a card's worker asks or reports for a person
/// goes, a field at a line, each with where it comes from, and who leads
/// the card now.
async fn asks(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the card")?;
    let laid = client.get(&format!("/api/board/items/{}/asks", encode(id))).await?;
    show(client, &laid, || {
        let stage = laid["stage"].as_str().map(|stage| format!(" (worked in {stage})")).unwrap_or_default();
        let mut lines = vec![format!("what {id}'s worker asks or reports for a person{stage}:")];
        for cell in laid["cells"].as_array().into_iter().flatten() {
            let from = match cell["from"].as_str() {
                Some("card") => "this card's",
                Some("column") => "its column's",
                _ => "the default",
            };
            let wrong = cell["wrong"].as_str().map(|why| format!(" ({why})")).unwrap_or_default();
            lines.push(format!("  {:<11} {:<8} {from}{wrong}", text(cell, "name"), text(cell, "value")));
        }
        let lead = match (laid["lead"].as_str(), laid["lead_is"].as_str()) {
            (Some(lead), Some("follows")) => format!("{lead}, which follows its comments"),
            (Some(lead), _) => format!("{lead}, which it is given to"),
            (None, _) => "nobody".to_string(),
        };
        lines.push(format!("  its lead is {lead}"));
        lines.join("\n")
    });
    Ok(())
}

/// `board diff <card> [--whole]`: what a card's work changed on its own
/// branch, its commits and git's summary, and with `--whole` the change
/// itself; `board talking <card>`: which agents follow what is said on it;
/// `board holding <project>`: who has each of its cards just now.
pub async fn talked(client: &Client, args: &Args) -> Result<(), String> {
    if args.word(1) == Some("holding") {
        return holding(client, args).await;
    }
    if args.word(1) == Some("rules") {
        return rules(client, args).await;
    }
    if args.word(1) == Some("members") {
        return crate::membered::members(client, args).await;
    }
    let id = args.need(2, "the card")?;
    if args.word(1) == Some("talking") {
        let talk = client.get(&format!("/api/board/items/{}/talking", encode(id))).await?;
        show(client, &talk, || {
            let following: Vec<&str> =
                talk["following"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            match (following.as_slice(), talk["follows"] == true) {
                (_, false) => format!(
                    "agents named on {id} answer only where they are named: its board has them follow nothing"
                ),
                ([], true) => format!("no agent follows what is said on {id}"),
                (some, true) => format!(
                    "{} follow{} what is said on {id}",
                    some.join(", "),
                    if some.len() == 1 { "s" } else { "" }
                ),
            }
        });
        return Ok(());
    }
    let whole = if args.has("whole") { "&whole=true" } else { "" };
    let diff = client.get(&format!("/api/board/items/{}/diff?named=true{whole}", encode(id))).await?;
    show(client, &diff, || {
        let worked = &diff["worked"];
        // What landed with its id in its words, the branch gone or there never having been one.
        let named = diff["named"].as_array().into_iter().flatten();
        let named: Vec<String> = named
            .map(|one| {
                let commit: String = text(one, "commit").chars().take(10).collect();
                format!("  {commit} {}", text(one, "subject"))
            })
            .collect();
        if worked.is_null() && !named.is_empty() {
            return format!("{id} has no branch of its own now; commits that name it:\n{}", named.join("\n"));
        }
        if worked.is_null() {
            return text(&diff, "said").to_string();
        }
        let mut lines = vec![format!("{id} is worked on {}:", text(worked, "branch"))];
        for one in worked["commits"].as_array().into_iter().flatten() {
            let commit: String = text(one, "commit").chars().take(10).collect();
            lines.push(format!("  {commit} {}", text(one, "subject")));
        }
        lines.push(text(worked, "stat").to_string());
        // Said whole, and before a patch that may be long: what is passed by it is this and nothing after it.
        let head = text(worked, "head");
        if !head.is_empty() {
            let cli = brand::CLI;
            lines.push(format!(
                "read at {head}; `{cli} board approve {id} --seen {head}` passes exactly that"
            ));
        }
        if let Some(patch) = worked["patch"].as_str().filter(|patch| !patch.is_empty()) {
            lines.push(String::new());
            lines.push(patch.trim_end().to_string());
            if worked["cut"] == true {
                lines.push("(cut here: the whole of it is the branch's)".to_string());
            }
        }
        lines.join("\n")
    });
    Ok(())
}

/// `board holding <project>`: who has each card of a board just now, a
/// line each: the agent whose turn on it is not over, by its conversation,
/// and whether it waits in that agent's queue; and the work done for a card
/// that is no agent's (its command, its merge, its train).
async fn holding(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, "the project")?;
    let held = client.get(&format!("/api/board/{}/holding", encode(project))).await?;
    show(client, &held, || {
        let mut lines: Vec<String> = Vec::new();
        for turn in held["turns"].as_array().into_iter().flatten() {
            let how = if turn["waiting"] == true { "waits for" } else { "is with" };
            lines.push(format!(
                "  {:<12} {how} {} ({})",
                text(turn, "card"),
                text(turn, "slot"),
                text(turn, "thread")
            ));
        }
        for work in held["work"].as_array().into_iter().flatten() {
            let what = match text(work, "what") {
                "command" => "its command is running",
                "merge" => "is being merged",
                "gates" => "its train's gates are running",
                _ => "waits in its merge train",
            };
            for card in work["cards"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                lines.push(format!("  {card:<12} {what}"));
            }
        }
        match lines.is_empty() {
            true => format!("nobody has a card of {project} just now"),
            false => lines.join("\n"),
        }
    });
    Ok(())
}

/// `board rules <project>`: what the factory's bot does with the cards of
/// each column, a rule a sentence, and what a rule that moves cards into a
/// column says there.
async fn rules(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, "the project")?;
    let ruled = client.get(&format!("/api/board/{}/rules", encode(project))).await?;
    show(client, &ruled, || {
        let mut lines: Vec<String> = Vec::new();
        for column in ruled["columns"].as_array().into_iter().flatten() {
            lines.push(text(column, "column").to_string());
            let rules: Vec<&Value> = column["rules"].as_array().into_iter().flatten().collect();
            let brings: Vec<&str> =
                column["brings"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            if rules.is_empty() && brings.is_empty() {
                lines.push("  no rule".to_string());
            }
            for rule in rules {
                lines.push(format!("  {} ({})", text(rule, "says"), text(rule, "row")));
                for said in [&rule["state"], &rule["wrong"]].into_iter().filter_map(Value::as_str) {
                    lines.push(format!("    {said}"));
                }
                for waits in rule["waits"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                    lines.push(format!("    {waits}"));
                }
            }
            for said in brings {
                lines.push(format!("  {said}."));
            }
        }
        lines.join("\n")
    });
    Ok(())
}
