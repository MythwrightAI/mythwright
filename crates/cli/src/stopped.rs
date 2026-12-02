//! What `agent stop` says of what waited for the agent it stopped, as the
//! daemon answered (`DELETE /api/agents/{name}`, card 721).

use serde_json::Value;

use crate::args::Args;
use crate::client::Client;
use crate::work::show;

/// `agent stop <name> [--idle | --queue fail|keep|hand_on]`.
pub async fn stop(client: &Client, args: &Args) -> Result<(), String> {
    let name = args.need(2, "the agent's name")?;
    let how = match (args.has("idle"), args.value("queue")) {
        (true, Some(_)) => {
            return Err("`--idle` finishes what waits, so `--queue` says nothing with it".into());
        }
        (true, None) => "?idle=true".to_string(),
        (false, Some(queue)) => format!("?queue={queue}"),
        (false, None) => String::new(),
    };
    let stopped = client.call(reqwest::Method::DELETE, &format!("/api/agents/{name}{how}"), None).await?;
    show(client, &stopped, || match stopped["leaving"] == true {
        true => format!("{name} takes no more work, and stops when it has finished what it has in hand"),
        false => said(name, &stopped),
    });
    Ok(())
}

/// One line for each thing that became of what waited.
pub fn said(name: &str, stopped: &Value) -> String {
    let count = |key: &str| stopped[key].as_u64().unwrap_or(0);
    let handed = stopped["handed"].as_array().cloned().unwrap_or_default();
    let mut lines = vec![format!("{name} has stopped")];
    match stopped["queue"].as_str().unwrap_or("fail") {
        "fail" if count("failed") > 0 => {
            lines.push(format!("{} waiting for it {} failed", count("failed"), were(count("failed"))));
        }
        "keep" | "hand_on" if count("kept") > 0 => lines.push(format!(
            "{} waiting for it {} kept, and {} taken when it is added back",
            count("kept"),
            were(count("kept")),
            if count("kept") == 1 { "is" } else { "are" }
        )),
        _ => {}
    }
    for one in handed {
        let (turn, to) = (one["turn"].as_str().unwrap_or_default(), one["to"].as_str().unwrap_or_default());
        lines.push(format!("{turn} was handed on to {to}"));
    }
    lines.join("\n")
}

fn were(count: u64) -> &'static str {
    if count == 1 { "was" } else { "were" }
}
