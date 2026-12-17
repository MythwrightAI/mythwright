//! The factory's own settings, each set once and seldom again, as Settings in the client sets them: which unfinished
//! features are on (`/api/experiments`), what every page says across its top (`/api/system/across`), how long
//! elevated access lasts (`/api/system/elevation`), whether views are kept, the factory's and one's own
//! (`/api/system/views`, `/api/me/views`), how long Agent requests are kept (`/api/agents/requests/kept`), whether
//! site icons are fetched (`/api/icons`), whether the client's frame timings are kept (`/api/client/frames/kept`),
//! how long the Trash keeps things (`/api/system/trash`) and the profile's variables (`/api/profile/vars`); and one's
//! own clock (`/api/clock`). Each is a door to its route, which decides who may read or change it.

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode, table};
use crate::shown::{list, show, text};

/// `factory [experiments|experiment|across|elevation|views|requests|icons|frames|trash|vars] ...`.
pub async fn factory(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        None => overview(client).await,
        Some("experiments") => experiments(client).await,
        Some("experiment") => experiment(client, args).await,
        Some("across") => across(client, args).await,
        Some("elevation") => elevation(client, args).await,
        Some("views") => views(client, args).await,
        Some("requests") => requests(client, args).await,
        Some("icons") => icons(client, args).await,
        Some("frames") => frames(client, args).await,
        Some("trash") => trash(client).await,
        Some("vars") => vars(client).await,
        Some(other) => Err(format!(
            "`{other}` is no setting of the factory's: `{cli} factory` lists them, and `{cli} help factory` says each",
            cli = brand::CLI
        )),
    }
}

/// Whether a value said `on` or `off` is on, or why it is neither.
fn on_off(word: &str) -> Result<bool, String> {
    match word {
        "on" => Ok(true),
        "off" => Ok(false),
        other => Err(format!("say `on` or `off`, and `{other}` is neither")),
    }
}

fn said_on(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// Every setting as it stands, one a line; one that cannot be read says why.
async fn overview(client: &Client) -> Result<(), String> {
    // Each read as whoever asks may read it: one that is not theirs, or not here, says why, and the rest are said.
    let experiments = client.get("/api/experiments").await;
    let elevation = client.get("/api/system/elevation").await;
    let views = client.get("/api/system/views").await;
    let requests = client.get("/api/agents/requests/kept").await;
    let icons = client.get("/api/icons").await;
    let frames = client.get("/api/client/frames/kept").await;
    let trash = client.get("/api/system/trash").await;
    let kept = |read: &Result<Value, String>| read.as_ref().ok().cloned().unwrap_or(Value::Null);
    let all = json!({
        "experiments": kept(&experiments), "elevation": kept(&elevation), "views": kept(&views),
        "requests": kept(&requests), "icons": kept(&icons), "frames": kept(&frames), "trash": kept(&trash),
    });
    show(client, &all, || {
        let row = |name: &str, read: &Result<Value, String>, said: &dyn Fn(&Value) -> String| {
            vec![name.to_string(), read.as_ref().map_or_else(|why| why.clone(), said)]
        };
        let on = |read: &Value| {
            let on: Vec<&str> = list(&read["experiments"])
                .iter()
                .filter(|one| one["on"] == true)
                .map(|one| text(one, "name"))
                .collect();
            if on.is_empty() { "none on".to_string() } else { format!("on: {}", on.join(", ")) }
        };
        let rows = vec![
            row("experiments", &experiments, &on),
            row("elevation", &elevation, &|read| format!("{} minutes", read["minutes"])),
            row("views", &views, &|read| {
                format!("kept {}, yours {}", said_on(read["kept"] == true), said_on(read["own"] == true))
            }),
            row("requests", &requests, &|read| format!("kept {} days", read["days"])),
            row("icons", &icons, &|read| format!("fetched {}", said_on(read["fetching"] == true))),
            row("frames", &frames, &|read| format!("kept {}", said_on(read["kept"] == true))),
            row("trash", &trash, &trash_said),
        ];
        table(&rows)
    });
    Ok(())
}

/// The unfinished features, each with whether it is on and what it is.
async fn experiments(client: &Client) -> Result<(), String> {
    let read = client.get("/api/experiments").await?;
    show(client, &read, || listed_experiments(&read));
    Ok(())
}

fn listed_experiments(read: &Value) -> String {
    let all = list(&read["experiments"]);
    if all.is_empty() {
        return "nothing unfinished may be turned on in this program".to_string();
    }
    let rows: Vec<Vec<String>> = all
        .iter()
        .map(|one| {
            vec![
                text(one, "name").to_string(),
                said_on(one["on"] == true).to_string(),
                text(one, "says").to_string(),
            ]
        })
        .collect();
    table(&rows)
}

/// `factory experiment <name> on|off`.
async fn experiment(client: &Client, args: &Args) -> Result<(), String> {
    let name = args.need(2, "the experiment, by its name as `factory experiments` lists it")?;
    let on = on_off(args.need(3, "`on` or `off`")?)?;
    let path = format!("/api/experiments/{}", encode(name));
    let now = client.call(Method::PUT, &path, Some(json!({ "on": on }))).await?;
    show(client, &now, || format!("{name} is {}\n{}", said_on(on), listed_experiments(&now)));
    Ok(())
}

/// `factory across [<words...> | --quiet | --unquiet]`: what every page says across its top.
async fn across(client: &Client, args: &Args) -> Result<(), String> {
    let words = args.words_from(2).join(" ");
    let asked = match (words.is_empty(), args.has("quiet"), args.has("unquiet")) {
        (false, false, false) => json!({ "says": words }),
        (true, true, false) => json!({ "quiet": true }),
        (true, false, true) => json!({ "quiet": false }),
        _ => {
            return Err(format!(
                "say what every page is to say across its top (`{cli} factory across <words...>`), that it may \
                 stop (`--quiet`), or that it is to say it again (`--unquiet`): one of the three",
                cli = brand::CLI
            ));
        }
    };
    let now = client.post("/api/system/across", asked).await?;
    show(client, &now, || match (now["quiet"] == true, now["across"]["says"].as_str()) {
        (true, _) => "nothing is said across the top of every page".to_string(),
        (false, Some(says)) => format!("every page says across its top: {says}"),
        (false, None) => "every page says across its top what the factory says of itself".to_string(),
    });
    Ok(())
}

/// `factory elevation [<minutes>]`: how long elevated access lasts.
async fn elevation(client: &Client, args: &Args) -> Result<(), String> {
    let now = match args.word(2) {
        None => client.get("/api/system/elevation").await?,
        Some(minutes) => {
            let minutes: u64 = minutes
                .parse()
                .map_err(|_| format!("say how many minutes, and `{minutes}` is not a number"))?;
            client.call(Method::PUT, "/api/system/elevation", Some(json!({ "minutes": minutes }))).await?
        }
    };
    show(client, &now, || format!("elevated access lasts {} minutes from when it is given", now["minutes"]));
    Ok(())
}

/// `factory views [on|off] [--mine]`: whether the factory keeps who looks at what, or whether one's own looking is.
async fn views(client: &Client, args: &Args) -> Result<(), String> {
    let mine = args.has("mine");
    let now = match (args.word(2), mine) {
        (None, false) => client.get("/api/system/views").await?,
        (None, true) => client.get("/api/me/views").await?,
        (Some(word), false) => {
            client.call(Method::PUT, "/api/system/views", Some(json!({ "kept": on_off(word)? }))).await?
        }
        (Some(word), true) => {
            client.call(Method::PUT, "/api/me/views", Some(json!({ "keep": on_off(word)? }))).await?
        }
    };
    show(client, &now, || {
        format!(
            "the factory keeps who looks at what: {}; what you look at is kept: {}",
            said_on(now["kept"] == true),
            said_on(now["own"] == true)
        )
    });
    Ok(())
}

/// `factory requests [<days>]`: how long Agent requests are kept.
async fn requests(client: &Client, args: &Args) -> Result<(), String> {
    let now = match args.word(2) {
        None => client.get("/api/agents/requests/kept").await?,
        Some(days) => {
            let days: u64 =
                days.parse().map_err(|_| format!("say how many days, and `{days}` is not a number"))?;
            client.call(Method::PUT, "/api/agents/requests/kept", Some(json!({ "days": days }))).await?
        }
    };
    show(client, &now, || format!("Agent requests are kept {} days (at most {})", now["days"], now["most"]));
    Ok(())
}

/// `factory icons [on|off]`: whether site icons are fetched for links and bookmarks.
async fn icons(client: &Client, args: &Args) -> Result<(), String> {
    let now = match args.word(2) {
        None => client.get("/api/icons").await?,
        Some(word) => {
            client.call(Method::PUT, "/api/icons/fetching", Some(json!({ "on": on_off(word)? }))).await?
        }
    };
    show(client, &now, || format!("site icons fetched: {}", said_on(now["fetching"] == true)));
    Ok(())
}

/// `factory frames [on|off]`: whether what pages measure of their frames is kept as rows of Client frames.
async fn frames(client: &Client, args: &Args) -> Result<(), String> {
    let now = match args.word(2) {
        None => client.get("/api/client/frames/kept").await?,
        Some(word) => {
            client.call(Method::PUT, "/api/client/frames/kept", Some(json!({ "on": on_off(word)? }))).await?
        }
    };
    show(client, &now, || format!("the client's frame timings kept: {}", said_on(now["kept"] == true)));
    Ok(())
}

fn trash_said(read: &Value) -> String {
    match read["days"].as_u64() {
        Some(0) => "nothing kept".to_string(),
        Some(days) => format!("kept {days} days"),
        None => "kept until deleted for good".to_string(),
    }
}

/// How long the Trash keeps things; `trash --keep` changes it.
async fn trash(client: &Client) -> Result<(), String> {
    let read = client.get("/api/system/trash").await?;
    show(client, &read, || {
        format!("the Trash: {} (`{} trash --keep DAYS|always` changes it)", trash_said(&read), brand::CLI)
    });
    Ok(())
}

/// The variables of this factory's profile; `profile set` and `unset` change them.
async fn vars(client: &Client) -> Result<(), String> {
    let read = client.get("/api/profile/vars").await?;
    show(client, &read, || {
        let vars = read["vars"].as_object().cloned().unwrap_or_default();
        let profile = read["profile"].as_str().unwrap_or("the usual");
        if vars.is_empty() {
            return format!("the profile {profile} has no variables");
        }
        let rows: Vec<Vec<String>> = vars
            .iter()
            .map(|(name, value)| {
                vec![name.clone(), value.as_str().map_or_else(|| value.to_string(), str::to_string)]
            })
            .collect();
        format!("the profile {profile}:\n{}", table(&rows))
    });
    Ok(())
}

/// `clock [<zone>] [--hours 12h|24h]`: the zone one's times are written in, and on what clock; what is not said is
/// kept as it was.
pub async fn clock(client: &Client, args: &Args) -> Result<(), String> {
    let (zone, hours) = (args.word(1), args.value("hours"));
    let now = match (zone, hours) {
        (None, None) => client.get("/api/clock").await?,
        _ => {
            let kept = client.get("/api/clock").await?;
            let mut asked = kept["clock"].as_object().cloned().unwrap_or_default();
            asked.retain(|key, _| key == "zone" || key == "hours");
            if let Some(zone) = zone {
                asked.insert("zone".into(), json!(zone));
            }
            if let Some(hours) = hours {
                asked.insert("hours".into(), json!(hours));
            }
            client.call(Method::PUT, "/api/clock", Some(Value::Object(asked))).await?
        }
    };
    show(client, &now, || {
        let clock = &now["clock"];
        match clock["zone"].as_str() {
            Some(zone) => format!("your times are written in {zone}, on a {} clock", text(clock, "hours")),
            None => format!(
                "you keep no zone: times are written as the browser is set (`{} clock <zone>`)",
                brand::CLI
            ),
        }
    });
    Ok(())
}
