//! `profiles`: the factories on this device that have a profile, a name
//! such as `prod` or `dev1` (`env` before 0.1.0, which is still taken).
//!
//! Each writes itself into a list as it starts: what it is called, where
//! its data is and where it listens. This reads the list and asks each
//! address whether the factory is there, which is all that is known of one
//! factory from outside it. Nothing is asked as anyone: no credential is
//! in the list, and none is sent.

use std::process::ExitCode;
use std::time::Duration;

use api::registry::{Factory, Registry};
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{table, url_of};

/// How long a factory is given to say it is there. It is on this device.
const PATIENCE: Duration = Duration::from_secs(2);

/// Whether the factory is answering where it last listened: `Ok` when it
/// is, and otherwise what is there instead.
async fn answering(http: &reqwest::Client, factory: &Factory) -> Result<(), &'static str> {
    let asked = http.get(format!("{}/api/meta", url_of(factory.address))).timeout(PATIENCE).send().await;
    let Ok(response) = asked else { return Err("not running") };
    let meta: Value = response.json().await.unwrap_or(Value::Null);
    // `environment` is what a program before 0.1.0 answers it as.
    if meta["profile"].as_str().or(meta["environment"].as_str()) == Some(&factory.name) {
        Ok(())
    } else {
        // It stopped, and something else has its address since.
        Err("not running (something else answers there)")
    }
}

pub async fn list(args: &Args) -> ExitCode {
    let json = args.has("json");
    // A flag nobody reads is refused before anything is done (`main` says it).
    if args.heed().check().is_err() {
        return ExitCode::from(2);
    }
    let factories = match Registry::of_this_user().factories() {
        Ok(factories) => factories,
        Err(err) => {
            eprintln!("error: {}", err.message);
            return ExitCode::FAILURE;
        }
    };
    // Every profile's factory is on this device, asked over plain HTTP: no roots for TLS are read for them.
    let http = match link::tls::for_address("http://127.0.0.1") {
        Ok(http) => http,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let mut listed = Vec::new();
    for factory in &factories {
        listed.push((factory, answering(&http, factory).await));
    }
    if json {
        let entries: Vec<Value> = listed
            .iter()
            .map(|(factory, answering)| {
                json!({
                    "name": factory.name,
                    "url": url_of(factory.address),
                    "answering": answering.is_ok(),
                    "data": factory.data,
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&json!({ "profiles": entries })).unwrap_or_default());
        return ExitCode::SUCCESS;
    }
    if listed.is_empty() {
        println!(
            "no factory on this device has a profile yet; `{} up --profile dev1` starts one called dev1",
            brand::CLI
        );
        return ExitCode::SUCCESS;
    }
    let rows: Vec<Vec<String>> = listed
        .iter()
        .map(|(factory, answering)| {
            vec![
                factory.name.clone(),
                url_of(factory.address),
                answering.map_or_else(|why| why.to_string(), |()| "answering".to_string()),
                format!("data in {}", factory.data.display()),
            ]
        })
        .collect();
    println!("{}", table(&rows));
    ExitCode::SUCCESS
}

/// `profile reset NAME`: that profile started over (`api::startover`),
/// asked twice: its name, then yes. Asked of no daemon: the factory the
/// command line would talk to is never the one started over.
pub async fn reset(args: &Args) -> ExitCode {
    let fail = |message: &str| {
        eprintln!("error: {message}");
        ExitCode::FAILURE
    };
    let Some(name) = args.word(2).map(str::to_string) else {
        return fail(&format!("say which profile to start over: `{} profile reset <name>`", brand::CLI));
    };
    // The factory this command line talks to, where it is one of this device's; and how it is said.
    let asking = crate::serve::place(args).ok().map(|(_, data)| data);
    let json = args.has("json");
    if args.heed().check().is_err() {
        return ExitCode::from(2);
    }
    if let Err(err) = api::profile::check_name(&name) {
        return fail(&err.message);
    }
    // Where it keeps its data: as the factories on this device say, else where a factory of that name would.
    let listed = Registry::of_this_user().named(&name).unwrap_or_default();
    let data = match listed.as_slice() {
        [] => crate::client::data_dir_of(&name),
        [one] => one.data.clone(),
        _ => {
            return fail(&format!(
                "more than one factory on this device is called `{name}`: nothing was done"
            ));
        }
    };
    let usual = crate::client::data_dir();
    let stamped = api::profile::Stamp::read(&data).ok().flatten().map(|stamp| stamp.profile);
    if let Some(why) = api::startover::refused(&name, &data, &usual, asking.as_deref(), stamped.as_deref()) {
        return fail(&why);
    }
    eprintln!(
        "Starting `{name}` over stops it where it is running and puts its data folder, {}, aside, dated, \
         beside where it is. Its next start is a first start.",
        data.display()
    );
    match crate::work::ask(&format!("Type `{name}` to go on"), false) {
        Ok(said) if said.trim() == name => {}
        Ok(_) => return fail("that is not its name: nothing was done"),
        Err(why) => return fail(&why),
    }
    match crate::work::ask("Its accounts, projects and channels go with it. Sure? (yes)", false) {
        Ok(said) if said.trim().eq_ignore_ascii_case("yes") => {}
        Ok(_) => return fail("not yes: nothing was done"),
        Err(why) => return fail(&why),
    }
    let now = crate::client::now_ms();
    match api::startover::start_over(&name, &data, &usual, asking.as_deref(), now).await {
        Ok(aside) => {
            if json {
                println!("{}", json!({ "profile": name, "data": data, "aside": aside }));
            } else {
                println!(
                    "`{name}` is started over: its data is at {} now, and `{} up --profile {name}` starts it new",
                    aside.display(),
                    brand::CLI
                );
            }
            ExitCode::SUCCESS
        }
        Err(err) => fail(&err.message),
    }
}

/// `profile set <name> <value>` and `profile unset <name>...`: some of the
/// variables of the factory's profile changed through `std/profile`, the
/// rest left as they are, with nothing else restated. A value is read as
/// JSON where it is a number, true or false, and is text otherwise.
pub async fn change(client: &crate::client::Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    let params = match args.word(1) {
        Some("set") => {
            let name = args.need(2, "the name of the variable")?;
            let said = args.words_from(3).join(" ");
            if said.is_empty() {
                return Err(format!("say what `{name}` is: `{cli} profile set {name} <value>`"));
            }
            let value = match serde_json::from_str::<Value>(&said) {
                Ok(plain @ (Value::Number(_) | Value::Bool(_))) => plain,
                _ => Value::String(said),
            };
            json!({ "set": { name: value } })
        }
        _ => {
            let names = args.words_from(2);
            if names.is_empty() {
                return Err(format!(
                    "say which variable is no longer to be set: `{cli} profile unset <name>`"
                ));
            }
            json!({ "unset": names })
        }
    };
    let body = json!({ "blueprint": "std/profile", "params": params, "wait": true });
    let applied = client.post("/api/apply", body).await?;
    let finished = &applied["finished"];
    if finished["status"] != "ok" {
        return crate::applied::applied_as(client, &applied);
    }
    let outputs = &finished["outputs"];
    let names = |key: &str| -> Vec<String> {
        outputs[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
    };
    commanded::shown::show(client, &applied, || {
        let (set, changed, removed, all) = (names("set"), names("changed"), names("removed"), names("names"));
        let mut lines = Vec::new();
        for name in set.iter().chain(&changed) {
            lines.push(format!("`{name}` is {} now", params["set"][name]));
        }
        for name in &removed {
            lines.push(format!("`{name}` is no longer set"));
        }
        if lines.is_empty() {
            lines.push("nothing changed: it was so already".to_string());
        }
        let now = if all.is_empty() { "none".to_string() } else { all.join(", ") };
        lines.push(format!("the profile's variables: {now}"));
        lines.join("\n")
    });
    Ok(())
}
