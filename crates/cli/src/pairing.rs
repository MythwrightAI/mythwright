//! Resolve one running installation before normal credential resolution.
//! Place keys never enter the general command client's credential store.
use crate::{
    args::Args,
    client::{Client, config_dir, data_dir},
    work::{list, show},
};
use serde_json::{Value, json};
use std::{fs, io::Write, path::Path, time::Duration};

const REVIEW: &str = "/api/agent/review";

pub async fn review(client: &Client, args: &Args) -> Result<(), String> {
    let body: Value = serde_json::from_str(args.word(2).unwrap_or("{}")).map_err(|e| e.to_string())?;
    let answer = client.post(REVIEW, body).await?;
    println!("{answer:#}");
    Ok(())
}

/// `agent root <project> [<name>]`: who leads a project from outside the
/// factory and what a root agent may do there, or `<name>` made that agent.
/// Both are the reviewing route's, asked as Team asks it: the choice is sent
/// with the revision and the scopes just answered, so a team that changed in
/// between refuses it.
pub async fn root(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, "the project")?;
    let ask = || client.post(REVIEW, json!({ "action": "team", "project": project }));
    let asked = ask().await.map_err(|why| match Client::is_unreachable(&why) {
        true => why,
        false => format!(
            "who leads `{project}` is for a person to see and choose, signed in on this machine, who opens that \
             project and holds what its root agent would: {why}"
        ),
    })?;
    let (team, cli) = (&asked["team"], brand::CLI);
    let was = team["root"].as_str();
    let may = |scopes: &Value| list(scopes).iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ");
    let Some(name) = args.word(3) else {
        show(client, &asked, || match was {
            Some(root) => format!(
                "{root} is the root agent of {project}{}, and hears what names nobody in its channel\nit may there: {}",
                if asked["away"] == true { ", away just now" } else { "" },
                may(&team["scopes"])
            ),
            None if team["revision"] == 0 => format!(
                "{project} has no root agent, and nobody was let in there with Allow yet: the first to join leads it \
                 (`{cli} agent join --app {} --name NAME --project {project}`)\na root agent may there: {}",
                brand::ID,
                may(&asked["root_scopes"])
            ),
            None => format!(
                "{project} has no root agent: choose one of those let in there with Allow (`{cli} agent root \
                 {project} <name>`)\na root agent may there: {}",
                may(&asked["root_scopes"])
            ),
        });
        return Ok(());
    };
    if was == Some(name) {
        show(client, team, || format!("{name} is the root agent of {project} already: nothing was changed"));
        return Ok(());
    }
    let choice = json!({
        "action": "promote", "project": project, "name": name,
        "revision": team["revision"], "scopes": asked["root_scopes"],
    });
    let now = match client.post(REVIEW, choice).await {
        Ok(now) => now,
        Err(why) if Client::is_unreachable(&why) => return Err(why),
        // One refusal for several reasons: which it was is seen by asking again.
        Err(why) => {
            let again = ask().await.map_err(|_| why.clone())?;
            return Err(if again["team"] != *team || again["root_scopes"] != asked["root_scopes"] {
                format!(
                    "{name} was not made the root agent of {project}: its team changed meanwhile. See how it stands \
                     (`{cli} agent root {project}`), and choose again"
                )
            } else {
                format!(
                    "{name} cannot be the root agent of {project}: only an agent let in to that project with Allow, \
                     whose place there has not ended, can be. Nothing was changed ({why})"
                )
            });
        }
    };
    show(client, &now, || {
        let steps_down = was.map_or(String::new(), |was| {
            format!(", and {was} steps down, keeping the channel or card it was let in to")
        });
        format!(
            "{name} is the root agent of {project} now{steps_down}\nit may there: {}",
            may(&now["scopes"])
        )
    });
    Ok(())
}

fn save(path: &Path, value: Value) -> std::io::Result<()> {
    let mut options = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.create_new(true).write(true).open(path)?;
    file.write_all(value.to_string().as_bytes())?;
    file.sync_all()
}
fn read(path: &Path) -> Result<Value, String> {
    serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}
struct Engine {
    http: reqwest::Client,
    url: String,
}
impl Engine {
    async fn post(&self, path: &str, body: Value) -> Result<Value, String> {
        let response = self
            .http
            .post(format!("{}{path}", self.url))
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !response.status().is_success() {
            return Err(format!("The local engine refused the request ({})", response.status()));
        }
        response.json().await.map_err(|e| e.to_string())
    }
}

pub async fn local(args: &Args) -> Result<(), String> {
    if ["AGENT", "TOKEN_FILE"].iter().any(|k| std::env::var_os(brand::env_var(k)).is_some()) {
        return Err("An agent started by the factory already has a place.".into());
    }
    let app = kernel::joined::named(args.value("app").ok_or("Name the app.")?, brand::CLI)?;
    let name = kernel::joined::named(
        args.value("name").ok_or("Give --name followed by the agent name.")?,
        brand::CLI,
    )?;
    let joining = args.word(1) == Some("join");
    let mut body = if joining {
        if args.word(2).is_some() {
            return Err("Use an invitation or --app separately.".into());
        }
        json!({"name":name,"program":args.value("program").unwrap_or(name),"project":args.value("project"),"channel":args.value("channel"),"card":args.value("card")})
    } else {
        let mut v: Value = serde_json::from_str(args.word(3).unwrap_or("{}")).map_err(|e| e.to_string())?;
        if !v.is_object() {
            return Err("Give a JSON object.".into());
        }
        v["action"] = json!(args.word(2).unwrap_or("status"));
        v
    };
    args.heed().check()?;
    let mut data = data_dir();
    if app != brand::ID {
        data.pop();
        data = data.join(app).join("engine").join("data");
    }
    let addr = api::folder::served(&data)
        .filter(|a| a.ip().is_loopback())
        .ok_or("Open the app on this machine first.")?;
    let own = link::own::Own::kept(&data).map_err(|e| e.to_string())?;
    let id = link::own::fingerprint(&own.link().map_err(|e| e.to_string())?.public);
    let folder = config_dir().join("places").join(app);
    let pin = folder.join(".identity");
    let path = folder.join(format!("{name}.json"));
    let engine = Engine {
        url: format!("http://{addr}"),
        http: link::tls::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|e| e.to_string())?,
    };
    let challenge = kernel::id::secret();
    let response = engine.post("/api/agent/local", json!({"challenge":challenge})).await?;
    if response["answer"] != own.proves_engine(&challenge) {
        return Err("The running engine does not match this app.".into());
    }
    if pin.exists() && read(&pin)? != id {
        return Err("The app identity changed. Pair it again explicitly.".into());
    }
    if !joining {
        let kept = read(&path)?;
        if kept["id"] != id {
            return Err("This place belongs to another installation.".into());
        }
        body["key"] = kept["key"].clone();
        let answer = engine.post("/api/agent/place", body).await?;
        println!("{answer:#}");
        return Ok(());
    }
    if path.exists() {
        return Err("A local credential already exists for this name. Use agent place to check it.".into());
    }
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let asked = engine.post("/api/agent/local", body).await?;
    let code = asked["code"]
        .as_str()
        .filter(|s| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()))
        .ok_or("Missing comparison code.")?;
    let proof = asked["proof"].as_str().ok_or("Missing claim proof.")?;
    eprintln!("Joining {app} at {addr} ({id}) as {name}. Compare {code} in the app before choosing Allow.");
    // Save before claiming. A lost success response can be recovered with status.
    if !pin.exists() {
        save(&pin, json!(id)).map_err(|e| e.to_string())?;
    }
    save(&path, json!({"id":id,"key":proof})).map_err(|e| e.to_string())?;
    loop {
        if api::folder::served(&data) != Some(addr) {
            return Err("The app stopped during pairing.".into());
        }
        let result = engine.post("/api/agent/local", json!({"proof":proof,"wait":true})).await?;
        match result["status"].as_str() {
            Some("joined") => {
                println!("{}", result["place"]);
                return Ok(());
            }
            Some("waiting") => continue,
            _ => {
                fs::remove_file(&path).map_err(|e| e.to_string())?;
                return Err("The request expired without approval.".into());
            }
        }
    }
}
