//! What has run, read from a terminal: the runs there are, one of them
//! step by step, and what its steps printed.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, ago, now_ms, table};
use crate::shown::{list, show, step_rows, text};

pub async fn runs(client: &Client, args: &Args) -> Result<(), String> {
    let instance = args.value("process").map(|id| format!("instance={id}&")).unwrap_or_default();
    let found =
        client.get(&format!("/api/runs?{instance}limit={}", args.value("limit").unwrap_or("20"))).await?;
    show(client, &found, || {
        let now = now_ms();
        let rows: Vec<Vec<String>> = list(&found["runs"])
            .iter()
            .map(|run| {
                vec![
                    text(run, "id").into(),
                    text(run, "flow").into(),
                    text(run, "status").into(),
                    ago(now, run["started"].as_i64().unwrap_or(now)),
                    unwritten(run, now).unwrap_or_else(|| text(run, "error").into()),
                ]
            })
            .collect();
        if rows.is_empty() { "no runs yet".to_string() } else { table(&rows) }
    });
    Ok(())
}

pub async fn run(client: &Client, args: &Args) -> Result<(), String> {
    let found = client.get(&format!("/api/runs/{}", args.need(1, "the run's id")?)).await?;
    show(client, &found, || {
        let mut lines = vec![format!(
            "run {} {} {} (instance {})",
            text(&found, "id"),
            text(&found, "flow"),
            text(&found, "status"),
            text(&found, "instance")
        )];
        lines.push(step_rows(&found));
        if let Some(error) = found["error"].as_str() {
            lines.push(format!("error: {error}"));
        }
        lines.extend(unwritten(&found, now_ms()));
        lines.extend(kept_from(&found));
        lines.extend(unread(&found));
        lines.extend(let_go(&found));
        lines.join("\n")
    });
    Ok(())
}

/// What is said of a run whose steps cannot be read back from the archive: why, and, to somebody it is kept from who
/// is shown what is left of it once elevated, that they are.
fn unread(run: &Value) -> Option<String> {
    let why = run["archived"]["unread"].as_str()?;
    let whole = match run["kept_from"] == true {
        true => "it cannot be read whole, and is kept from everybody until it can",
        false => "this is what is left of it, and not the whole run",
    };
    let once = run["once_elevated"].as_str().map(|once| format!(". {once}")).unwrap_or_default();
    Some(format!("{whole}: {why}{once}"))
}

/// What is said of a run that reads as going on because the journal does
/// not take how it ended, or what came of a step of it.
fn unwritten(run: &Value, now: i64) -> Option<String> {
    let of = run.get("unwritten").filter(|of| of.is_object())?;
    Some(format!(
        "{} could not be written down ({}): tried again since {}, and it reads as running until then",
        text(of, "what"),
        text(of, "why"),
        ago(now, of["since"].as_i64().unwrap_or(now))
    ))
}

/// What is said of a run whose steps' detail was let go.
fn let_go(run: &Value) -> Option<String> {
    run["let_go"].as_str().map(|said| format!("{}{}.", said[..1].to_uppercase(), &said[1..]))
}

/// What is said of a run something of which is kept from whoever asks.
fn kept_from(run: &Value) -> Option<String> {
    (run["kept_from"] == true).then(|| {
        "what set this run off is kept from you, and with it what its steps printed, what they gave and why \
         any failed"
            .to_string()
    })
}

/// What a step's log says, a line each: what it printed as it is, what it
/// printed as an error after `!`, and what the factory said of it after `#`.
fn log_lines(log: &Value) -> Vec<String> {
    list(&log["lines"])
        .iter()
        .map(|line| match text(line, "stream") {
            "e" => format!("! {}", text(line, "text")),
            "s" => format!("# {}", text(line, "text")),
            _ => text(line, "text").to_string(),
        })
        .collect()
}

/// One step's log; or, with no step named, the run step by step: each
/// step's log and what it gave. In a factory started with `--handed` a
/// step's log begins with what it was handed.
pub async fn logs(client: &Client, args: &Args) -> Result<(), String> {
    let (keep, folder) = (args.value("keep"), args.value("folder"));
    let said = ["received-kept", "stuck-after", "runs-whole", "runs-deleted"].map(|flag| args.value(flag));
    if keep.is_some() || folder.is_some() || said.iter().any(Option::is_some) || args.word(1).is_none() {
        return kept(client, keep, folder, said).await;
    }
    let run = args.need(1, "the run's id")?;
    if let Some(step) = args.word(2) {
        let found = client.get(&format!("/api/runs/{run}/steps/{step}/log")).await?;
        show(client, &found, || log_lines(&found).join("\n"));
        return Ok(());
    }
    let found = client.get(&format!("/api/runs/{run}")).await?;
    let kept = kept_from(&found);
    let mut steps = Vec::new();
    for step in list(&found["steps"]) {
        let name = text(step, "step");
        // The log of a step of a run kept from whoever asks is not there for them.
        let log = match kept {
            Some(_) => json!({}),
            None => client.get(&format!("/api/runs/{run}/steps/{name}/log")).await?,
        };
        steps.push(
            json!({ "step": name, "status": step["status"], "log": log["lines"], "gave": step["output"] }),
        );
    }
    let whole = json!({ "run": run, "steps": steps });
    show(client, &whole, || {
        let mut lines = Vec::new();
        for step in &steps {
            lines.push(format!("{} ({})", text(step, "step"), text(step, "status")));
            lines.extend(log_lines(&json!({ "lines": step["log"] })).iter().map(|line| format!("  {line}")));
            if !step["gave"].is_null() {
                lines.push(format!("  gave: {}", step["gave"]));
            }
        }
        lines.extend(kept.clone());
        lines.extend(unread(&found));
        lines.extend(let_go(&found));
        if lines.is_empty() { "this run has no steps yet".to_string() } else { lines.join("\n") }
    });
    Ok(())
}

/// `logs --keep <days>|always --folder <folder>|usual --received-kept
/// <bytes>|usual`, any of them; alone, how long runs' steps' detail is
/// kept, where it is written and how much of what each step received.
async fn kept(
    client: &Client,
    keep: Option<&str>,
    folder: Option<&str>,
    said: [Option<&str>; 4],
) -> Result<(), String> {
    let found = match (keep, folder, said.iter().any(Option::is_some)) {
        (None, None, false) => client.get("/api/system/logs").await?,
        _ => {
            let mut asked = json!({});
            if let Some(keep) = keep {
                asked["days"] = number_or(keep, &["always"], "`--keep` is a number of days, or `always`")?;
            }
            if let Some(folder) = folder {
                asked["folder"] = json!(folder);
            }
            let flags = [
                (
                    "received_kept",
                    "`--received-kept` is a number of bytes, 0 for none, or `usual`",
                    &["usual"][..],
                ),
                ("stuck_after", "`--stuck-after` is a whole number of times, or `usual`", &["usual"][..]),
                (
                    "runs_whole",
                    "`--runs-whole` is a number of days, `always` or `usual`",
                    &["always", "usual"][..],
                ),
                (
                    "runs_deleted",
                    "`--runs-deleted` is a number of days, `never` or `usual`",
                    &["never", "usual"][..],
                ),
            ];
            for ((name, wrong, words), value) in flags.into_iter().zip(said) {
                if let Some(value) = value {
                    asked[name] = number_or(value, words, wrong)?;
                }
            }
            client.post("/api/system/logs", asked).await?
        }
    };
    show(client, &found, || {
        let how_long = match found["days"].as_u64() {
            Some(1) => {
                "What runs' steps printed, and what was said of each as it went, is kept for a day, and let \
                        go of after; what each run came to is kept for ever."
                    .to_string()
            }
            Some(days) => format!(
                "What runs' steps printed, and what was said of each as it went, is kept for {days} days, and let \
                 go of after; what each run came to is kept for ever."
            ),
            None => "What runs' steps printed is kept for ever.".to_string(),
        };
        let mut lines = vec![how_long];
        lines.push(match found["folder"].as_str() {
            Some(folder) => format!("It is written in {folder}."),
            None => format!("It is written in the data folder, {}.", text(&found, "usual")),
        });
        lines.push(match found["received_kept"].as_u64() {
            Some(0) => "Of what each step received, nothing is kept once it has ended.".to_string(),
            Some(bytes) => format!("Of what each step received, {bytes} bytes are kept once it has ended."),
            None => String::new(),
        });
        if let Some(times) = found["stuck_after"].as_u64() {
            lines.push(format!(
                "A step still running is stuck past {times} times as long as it usually takes, and never sooner \
                 than ten seconds."
            ));
        }
        lines.push(match found["runs_whole"].as_u64() {
            Some(days) => format!(
                "A run is whole for {days} days; its steps are then packed into its project's archive."
            ),
            None => "Every run is kept whole.".to_string(),
        });
        lines.push(match (found["runs_deleted"].as_u64(), found["deleting_from"].as_i64()) {
            (Some(days), Some(from)) => format!(
                "A packed run is deleted, through the Trash, {days} days after it ended, and none before {}.",
                kernel::flags::day_of(from)
            ),
            (Some(days), None) => format!(
                "A packed run is deleted, through the Trash, {days} days after it ended; the first night that finds \
                 one due says so in your inbox, and deletes none for 14 days."
            ),
            (None, _) => "No run is ever deleted.".to_string(),
        });
        lines.retain(|line| !line.is_empty());
        let before: Vec<&str> = list(&found["before"]).iter().filter_map(Value::as_str).collect();
        if !before.is_empty() {
            lines.push(format!("What was written before is read where it is: {}.", before.join(", ")));
        }
        if let Some(went) = found["let_go"].as_object() {
            let count = |name: &str| went.get(name).and_then(Value::as_u64).unwrap_or(0);
            lines.push(match (count("events"), count("files")) {
                (0, 0) => "Nothing was old enough to let go of now.".to_string(),
                (events, files) => {
                    format!("Let go of now: {events} events and {files} files of {} bytes.", count("bytes"))
                }
            });
        }
        if let (Some(by), Some(at)) = (found["by"].as_str(), found["at"].as_i64()) {
            lines.push(format!("said by {by}, {}", ago(now_ms(), at)));
        }
        lines.join("\n")
    });
    Ok(())
}

/// What a flag says: a whole number, or one of `words`; refused in `wrong` and what was said.
fn number_or(said: &str, words: &[&str], wrong: &str) -> Result<Value, String> {
    match said.parse::<u64>() {
        Ok(number) => Ok(json!(number)),
        Err(_) if words.contains(&said) => Ok(json!(said)),
        Err(_) => Err(format!("{wrong}: not `{said}`")),
    }
}
