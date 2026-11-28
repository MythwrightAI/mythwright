//! `example`: the examples that came with the program, and one loaded
//! into the factory.
//!
//! Which there are and what each holds is the daemon's to say: a program
//! somebody unpacked has no checkout beside it, so nothing is copied by
//! hand.

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{list, show, text};

/// Names in a sentence: `a`, `a` and `b`, `a`, `b` and `c`.
fn named(names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    match quoted.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => quoted.join(""),
    }
}

/// `example list | example add <name>`.
pub async fn example(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let names = |value: &serde_json::Value, key: &str| -> Vec<String> {
        list(&value[key])
            .iter()
            .filter_map(|one| {
                one.as_str().map(str::to_string).or_else(|| one["name"].as_str().map(str::to_string))
            })
            .collect()
    };
    match args.word(1) {
        None | Some("list") => {
            let found = client.get("/api/examples").await?;
            show(client, &found, || {
                let mut lines = Vec::new();
                for one in list(&found) {
                    let behaviours = names(one, "behaviours");
                    let behaviours: Vec<&str> = behaviours.iter().map(String::as_str).collect();
                    lines.push(format!("{}  {}", text(one, "name"), text(one, "says")));
                    lines.push(format!("    its behaviours: {}", named(&behaviours)));
                }
                lines.push(format!("`{cli} example add <name>` loads one's behaviours into the factory."));
                lines.join("\n")
            });
            Ok(())
        }
        Some("add") => {
            let name = args.need(2, "the example to load; `example list` says which there are")?;
            let done = client.post(&format!("/api/examples/{}", encode(name)), serde_json::json!({})).await?;
            show(client, &done, || {
                let loaded: Vec<String> = list(&done["behaviours"])
                    .iter()
                    .map(|one| {
                        let was = if one["new"] == true { "" } else { ", kept already" };
                        format!("`{}` ({}{was})", text(one, "name"), text(one, "version"))
                    })
                    .collect();
                let loaded: Vec<&str> = loaded.iter().map(String::as_str).collect();
                format!(
                    "The example `{name}` is loaded: {}, each the factory's own and current. Read one with `{cli} \
                     behaviour show <name>`, start one with `{cli} apply <name> --project <project>`, and change \
                     one by loading another text under its name (`{cli} behaviour load <file>`); `{cli} help \
                     example` says how it is tried.",
                    loaded.join(", ")
                )
            });
            Ok(())
        }
        Some(other) => {
            Err(format!("`example {other}` is not something `example` does; `{cli} help example`"))
        }
    }
}
