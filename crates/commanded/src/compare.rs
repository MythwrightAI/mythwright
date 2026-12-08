//! Comparisons: one behaviour started several ways, side by side.
//!
//! The daemon does the comparing (the crate `comparisons`); this says one
//! from the command line, and shows what was measured under each way
//! beside the others. It prints counts and times and says nothing of
//! which is better.

use serde_json::{Map, Value, json};

use crate::args::Args;
use comparisons::printed::{counting, shown, stands};

use crate::client::{Client, encode};
use crate::shown::{list, show};

/// The ways as the daemon is told them: each
/// `--way <way>[=<behaviour>[@<version>]]`, with its `--share <way>=<n>`
/// and every `--with <way>.<param>=<value>`. A way held to a version
/// starts the text that calls itself that, as the factory kept it; and
/// `--prompt <way>.<file>=<other file>` has a way read another file
/// where one is linked, each by its name in the library.
fn ways(args: &Args) -> Result<Vec<Value>, String> {
    let cli = brand::CLI;
    let mut ways: Vec<(String, Map<String, Value>)> = Vec::new();
    for said in args.values("way") {
        let (name, starts) = match said.split_once('=') {
            Some((name, starts)) => (name, Some(starts)),
            None => (said, None),
        };
        let mut way = Map::new();
        way.insert("name".into(), json!(name));
        if let Some(starts) = starts {
            // No behaviour's name has an `@` in it: what follows one is the version it is held to.
            let (starts, version) = match starts.rsplit_once('@') {
                Some((starts, version)) => (starts, Some(version)),
                None => (starts, None),
            };
            if !starts.is_empty() {
                way.insert("blueprint".into(), json!(starts));
            }
            if let Some(version) = version {
                way.insert("version".into(), json!(version));
            }
        }
        ways.push((name.to_string(), way));
    }
    if ways.is_empty() {
        return Err(format!(
            "say at least one way with `--way <name>`; `{cli} help compare` shows a comparison whole"
        ));
    }
    let of =
        |name: &str, flag: &str| format!("`--{flag}` names the way `{name}`, and there is no `--way {name}`");
    for said in args.values("share") {
        let share = said.split_once('=').and_then(|(name, share)| Some((name, share.parse::<u32>().ok()?)));
        let (name, share) = share.ok_or_else(|| format!("`--share {said}` should be `<way>=<number>`"))?;
        let way = ways.iter_mut().find(|(way, _)| way == name).ok_or_else(|| of(name, "share"))?;
        way.1.insert("share".into(), json!(share));
    }
    for said in args.values("with") {
        let parts = said.split_once('=').and_then(|(to, value)| Some((to.split_once('.')?, value)));
        let ((name, param), value) =
            parts.ok_or_else(|| format!("`--with {said}` should be `<way>.<param>=<value>`"))?;
        let way = ways.iter_mut().find(|(way, _)| way == name).ok_or_else(|| of(name, "with"))?;
        let with = way.1.entry("with").or_insert_with(|| json!({}));
        // Read as a param of an apply is: JSON where it parses, else text.
        with[param] = serde_json::from_str(value).unwrap_or_else(|_| json!(value));
    }
    for said in args.values("prompt") {
        let parts = said.split_once('=').and_then(|(to, other)| Some((to.split_once('.')?, other)));
        let ((name, linked), other) = parts.ok_or_else(|| {
            format!(
                "`--prompt {said}` should be `<way>.<file>=<other file>`: the way, the file a step links as the \
                 library calls it, and the file to read in its place, such as `--prompt \
                 strict.std/prompts/review-seat.md=prompts/strict.md`"
            )
        })?;
        let way = ways.iter_mut().find(|(way, _)| way == name).ok_or_else(|| of(name, "prompt"))?;
        let reads = way.1.entry("prompts").or_insert_with(|| json!({}));
        reads[linked] = json!(other);
    }
    Ok(ways.into_iter().map(|(_, way)| Value::Object(way)).collect())
}

/// The events to count, as the daemon is told them: each
/// `--count <name>=<topic>:<field of the thing>[:<field>+<field>[:<word>+<word>]]`,
/// the last what it came to that says the thing was accepted; or
/// `--count cards` for the usual ones of a board's cards, which is what
/// is asked where none is said and a thing is a card (`--per item`).
/// `--count none` counts nothing.
fn counts(args: &Args) -> Result<Value, String> {
    let said = args.values("count");
    if said == ["cards"] || (said.is_empty() && args.value("per") == Some("item")) {
        return Ok(json!("cards"));
    }
    if said == ["none"] {
        return Ok(json!([]));
    }
    fn words(said: &str) -> Vec<&str> {
        said.split('+').filter(|word| !word.is_empty()).collect()
    }
    let mut counts = Vec::new();
    for said in said {
        let parts = said.split_once('=').map(|(name, of)| (name, of.split(':').collect::<Vec<_>>()));
        let (name, topic, thing, by, accepts) = match parts.as_ref().map(|(name, of)| (*name, of.as_slice()))
        {
            Some((name, [topic, thing])) => (name, *topic, *thing, Vec::new(), Vec::new()),
            Some((name, [topic, thing, by])) => (name, *topic, *thing, words(by), Vec::new()),
            Some((name, [topic, thing, by, accepts])) => (name, *topic, *thing, words(by), words(accepts)),
            _ => {
                return Err(format!(
                    "`--count {said}` should be `<name>=<topic>:<field>[:<field>+<field>[:<word>+<word>]]`: what \
                     the count is called, the event, the field of it that says which thing it is about, the \
                     fields that say what it came to, and what of that says the thing was accepted, such as \
                     `--count moved=board.item.moved:id:from+to:done`"
                ));
            }
        };
        counts.push(json!({ "name": name, "topic": topic, "thing": thing, "by": by, "accepts": accepts }));
    }
    Ok(json!(counts))
}

/// The rule a comparison's shares change by, as the daemon is told it:
/// `--grows <way> --against <way> --holds <count>=<what it came to>
/// [--at-least] --over <n> --step <n> --most <n> [--least <n>]`, the last
/// three parts of a hundred. Nothing where none of it is said; what is wrong with it is
/// the daemon's to say, where it is given.
fn rule(args: &Args) -> Result<Option<Value>, String> {
    let cli = brand::CLI;
    let said = ["grows", "against", "holds", "over", "step", "most"].map(|flag| args.value(flag));
    let at_least = args.has("at-least");
    let least = args.value("least");
    if said.iter().all(Option::is_none) && !at_least && least.is_none() {
        return Ok(None);
    }
    let [Some(grows), Some(against), Some(holds), Some(over), Some(step), Some(most)] = said else {
        return Err(format!(
            "a rule says each of `--grows <way> --against <way> --holds <count>=<what it came to> --over <n> \
             --step <n> --most <n>`; `{cli} help compare` shows one whole"
        ));
    };
    let (count, came) = holds.split_once('=').ok_or_else(|| {
        format!("`--holds {holds}` should be `<count>=<what it came to>`, such as `verdict=failed`")
    })?;
    let number = |flag: &str, value: &str| {
        value.parse::<u32>().map_err(|_| format!("`--{flag} {value}` should be a whole number"))
    };
    Ok(Some(json!({
        "grows": grows, "against": against, "count": count, "came": came, "at_least": at_least,
        "over": number("over", over)?, "step": number("step", step)?, "most": number("most", most)?,
        "least": least.map(|least| number("least", least)).transpose()?,
    })))
}

/// `compare [list] | start <name> … | show <name> | share <name> <way>=<n>… | rule <name> … | end <name> [--goes <way>]`.
pub async fn compare(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    match args.word(1) {
        None | Some("list") => {
            let project =
                args.value("project").map(|p| format!("?project={}", encode(p))).unwrap_or_default();
            let found = client.get(&format!("/api/comparisons{project}")).await?;
            show(client, &found, || {
                let lines: Vec<String> = list(&found["comparisons"]).iter().map(stands).collect();
                match lines.is_empty() {
                    true => format!("nothing is being compared. `{cli} help compare` says how something is"),
                    false => lines.join("\n"),
                }
            });
            Ok(())
        }
        Some("start") => {
            let name = args.need(2, "what to call the comparison, such as `models`")?;
            let of = args.value("of").ok_or_else(|| {
                "missing `--of <blueprint>`: the blueprint whose starting is compared, such as `std/lane-round`"
                    .to_string()
            })?;
            let asked = json!({
                "name": name,
                "project": args.value("project"),
                "of": of,
                "per": args.value("per"),
                "also": args.values("also"),
                "ways": ways(args)?,
                "counts": counts(args)?,
                "asked": args.has("asked"),
                "rule": rule(args)?,
            });
            let made = client.post("/api/comparisons", asked).await?;
            let goes = match made["asked"].as_bool() == Some(true) {
                true => format!(
                    "a start of `{of}` whose params say `compared: {name}` and `way: <one of its ways>` goes that \
                     way and keeps to it; nothing else is its"
                ),
                false => format!("each thing `{of}` is started for goes one of its ways and keeps to it"),
            };
            show(client, &made, || {
                format!(
                    "{}\nFrom now, {goes}.{} \
                     `{cli} compare show {name}` sets what is measured under each beside the others; \
                     `{cli} compare end {name} [--goes <way>]` ends it.",
                    stands(&made),
                    counting(&made)
                )
            });
            Ok(())
        }
        Some("show") => {
            let name = args.need(2, "the comparison's name")?;
            let found = client.get(&format!("/api/comparisons/{}", encode(name))).await?;
            show(client, &found, || shown(&found));
            Ok(())
        }
        Some("end") => {
            let name = args.need(2, "the comparison's name")?;
            let path = format!("/api/comparisons/{}/end", encode(name));
            let ended = client.post(&path, json!({ "goes": args.value("goes") })).await?;
            show(client, &ended, || stands(&ended));
            Ok(())
        }
        Some("share") => {
            let name = args.need(2, "the comparison's name")?;
            let mut shares = Map::new();
            for said in args.words_from(3) {
                let share =
                    said.split_once('=').and_then(|(way, share)| Some((way, share.parse::<u32>().ok()?)));
                let (way, share) =
                    share.ok_or_else(|| format!("`{said}` should be `<way>=<share>`, such as `slate=1`"))?;
                shares.insert(way.to_string(), json!(share));
            }
            let path = format!("/api/comparisons/{}/shares", encode(name));
            let shared = client.post(&path, json!({ "shares": shares, "why": args.value("why") })).await?;
            show(client, &shared, || stands(&shared));
            Ok(())
        }
        Some("rule") => {
            let name = args.need(2, "the comparison's name")?;
            let rule = match args.has("none") {
                true => None,
                false => Some(rule(args)?.ok_or_else(|| {
                    format!("say the rule, or `--none` to take it away; `{cli} help compare` shows one whole")
                })?),
            };
            let path = format!("/api/comparisons/{}/rule", encode(name));
            let ruled = client.call(reqwest::Method::PUT, &path, Some(json!({ "rule": rule }))).await?;
            show(client, &ruled, || stands(&ruled));
            Ok(())
        }
        Some(other) => Err(format!(
            "`compare {other}` is not a command; there are `list`, `start <name>`, `show <name>`, `share <name>`, \
             `rule <name>` and `end <name>`"
        )),
    }
}
