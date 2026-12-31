//! Callers: the services outside that sign what they send.
//!
//! One is described here once, by the owner: the topic its calls are said
//! as, which secret it signs with, where in a call its signature is, and
//! the project whose members hear it. The secret itself is set as any other
//! is (`secret set`), and is named here, never given.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode, table};
use crate::work::{list, show, text};

/// The flags that say where a caller puts things, each with the name the
/// daemon knows it by.
const SAYS: &[(&str, &str)] = &[
    ("topic", "topic"),
    ("secret", "secret"),
    ("header", "header"),
    ("prefix", "prefix"),
    ("encoding", "encoding"),
    ("key", "key"),
    ("signed", "signed"),
    ("time-header", "time_header"),
    ("time-prefix", "time_prefix"),
    ("within", "within"),
];

/// Without which a caller is not described, and what each is.
const NEEDS: &[(&str, &str)] = &[
    ("topic", "the topic its calls are said as, such as `shop.paid`"),
    ("secret", "the name of the secret it signs with"),
    ("header", "the header its signature is sent in"),
];

/// What is said of a caller, as the daemon is told it: each flag that was
/// given; and whether that is its project alone, which changes nothing else
/// of it.
fn described(args: &Args) -> Result<(Value, bool), String> {
    let cli = brand::CLI;
    let mut described = json!({});
    for (flag, key) in SAYS {
        if let Some(value) = args.value(flag) {
            described[key] = json!(value);
        }
    }
    let (project, given, none) = (args.value("project"), args.has("project"), args.has("no-project"));
    let project = match (project, none) {
        (Some(_), true) => {
            return Err(
                "`--project` gives it to a project and `--no-project` to none: say one of them".into()
            );
        }
        (None, _) if given => return Err("`--project` says which project, by its id".into()),
        (Some(project), false) => Some(json!(project)),
        (None, true) => Some(Value::Null),
        (None, false) => None,
    };
    let alone = project.is_some() && described.as_object().is_some_and(|said| said.is_empty());
    if !alone && let Some((flag, what)) = NEEDS.iter().find(|(flag, _)| described.get(flag).is_none()) {
        return Err(format!("missing `--{flag}`: {what}. `{cli} help caller` shows one whole"));
    }
    if let Some(project) = project {
        described["project"] = project;
    }
    Ok((described, alone))
}

/// Whose what a caller sends is, in a few words.
fn whose(caller: &Value) -> String {
    match text(caller, "project") {
        "" => "of no project".into(),
        project => format!("of {project}"),
    }
}

/// What is said once a caller was set: where it is let in, and who hears it.
fn set(client: &Client, name: &str, made: &Value, alone: bool) -> String {
    let heard = match (text(made, "unplaced"), text(made, "project")) {
        ("", "") => "It is of no project.".to_string(),
        ("", project) => format!("What it sends is told to whoever opens `{project}`."),
        (unplaced, _) => format!("{unplaced}."),
    };
    if alone {
        return format!("{heard}\nEverything else of {name} is as it was.");
    }
    format!(
        "{name} is let in at {}{}\nGive the service that address. What it sends there is said as `{}` when it is \
         signed with `{}`, and refused when it is not.\n{heard}",
        client.url,
        text(made, "address"),
        text(made, "topic"),
        text(made, "secret"),
    )
}

/// The callers there are, and under them each that no project's members hear, with what gives it a project.
fn listed(client: &Client, found: &Value) -> String {
    let callers = list(&found["callers"]);
    if callers.is_empty() {
        return format!(
            "no service outside is let in by its signature. `{} help caller` says how one is",
            brand::CLI
        );
    }
    let rows: Vec<Vec<String>> = callers
        .iter()
        .map(|caller| {
            let timed = !text(caller, "time_header").is_empty() || !text(caller, "time_prefix").is_empty();
            vec![
                text(caller, "name").into(),
                format!("says {}", text(caller, "topic")),
                whose(caller),
                format!("signs with {}", text(caller, "secret")),
                match timed {
                    true => format!("good for {}", text(caller, "within")),
                    false => "says no time".into(),
                },
                format!("{}/in/{}", client.url, text(caller, "name")),
            ]
        })
        .collect();
    let mut said = table(&rows);
    for unplaced in callers.iter().map(|caller| text(caller, "unplaced")).filter(|one| !one.is_empty()) {
        said = format!("{}\n\n{unplaced}.", said.trim_end());
    }
    said
}

/// `caller list | set <name> --topic T --secret S --header H … [--project P] | set <name> --project P | remove <name>`.
pub async fn caller(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        None | Some("list") => {
            let found = client.get("/api/callers").await?;
            show(client, &found, || listed(client, &found));
            Ok(())
        }
        Some("set") => {
            let name = args.need(2, "the caller's name, such as `payments`")?;
            let (described, alone) = described(args)?;
            let path = format!("/api/callers/{}", encode(name));
            let made = client.call(reqwest::Method::PUT, &path, Some(described)).await?;
            show(client, &made, || set(client, name, &made, alone));
            Ok(())
        }
        Some("remove") => {
            let name = args.need(2, "the caller's name")?;
            client.call(reqwest::Method::DELETE, &format!("/api/callers/{}", encode(name)), None).await?;
            println!("{name} is gone, and its address answers nobody");
            Ok(())
        }
        Some(other) => Err(format!(
            "`caller {other}` is not a command; there are `list`, `set <name>` and `remove <name>`"
        )),
    }
}
