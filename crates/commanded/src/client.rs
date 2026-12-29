//! Talking to the daemon.
//!
//! The client finds the daemon and a credential the same way whether a
//! person or an agent is running it: a flag, then the environment, then the
//! session saved by `login`. An agent's slot sets the environment, with the
//! credential in a file it is pointed at rather than in a variable. An
//! agent a factory does not start, which joined it from this machine,
//! is asked for by its name (`--as`, or the environment's `AGENT`), and
//! its credential is the one kept for it here (`crate::joined`).
//!
//! A daemon is said by its address, or, for a factory that has a
//! profile, by what that is called: `--profile dev1` is the `dev1` factory
//! on this device. Signing in is to one factory, and the session with each
//! is kept apart from the others. A factory with a profile said by its
//! address is given its profile's session, once what answers there is
//! asked whether it is that factory (card 1376).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::{Args, Heed};

/// The header a request under a grant names it in.
pub const GRANT: &str = "x-grant";

pub struct Client {
    pub url: String,
    token: Option<String>,
    /// Print what the daemon said, as JSON, instead of a summary.
    pub json: bool,
    http: reqwest::Client,
    /// The factory that was asked for by its profile's name, when one was.
    named: Option<Named>,
    /// The agent this is asked as, where it is one that joined from this
    /// machine (`crate::joined`).
    pub agent: Option<String>,
    /// Which flags the command asked for: one given and never asked for
    /// is refused before anything is sent.
    heed: Arc<Heed>,
    /// The address of the daemon the session kept here is with, where it
    /// is another than this one's and so was not sent: said where this one
    /// asks for a sign-in, since signing in here puts this one's in its
    /// place.
    kept_with: Option<String>,
}

/// A factory found by what its profile is called.
struct Named {
    name: String,
    /// Its data folder, which is what it is on this device: a session is
    /// kept for that, not for the name, which another factory may be given.
    data: PathBuf,
    /// Whether what answers at its address has been asked what it is.
    asked: AtomicBool,
    /// Found by the address said, not asked for by name (card 1376): where
    /// something else answers there, nothing of it is sent and nothing is
    /// refused for it, as though it had not been found.
    by_address: bool,
    /// Whether what answers is it: false until asked, and where it is not.
    is_it: AtomicBool,
}

impl Named {
    fn new(name: String, data: PathBuf, by_address: bool) -> Named {
        Named { name, data, asked: AtomicBool::new(false), by_address, is_it: AtomicBool::new(false) }
    }
}

/// Where this user's settings for the product are kept.
pub fn config_dir() -> PathBuf {
    brand::config_dir()
}

/// Where the daemon keeps its data unless told otherwise (`api::profile::usual_data`).
pub fn data_dir() -> PathBuf {
    api::profile::usual_data()
}

/// Where a factory with a profile keeps its data unless told otherwise (`api::profile::data_of`).
pub fn data_dir_of(profile: &str) -> PathBuf {
    api::profile::data_of(profile)
}

/// Where the session with a factory is kept: one file for the daemon found
/// by its address, as there always was, and one for each factory found by
/// name, so that signing in to `dev1` leaves every other session alone.
fn session_path(profile: Option<&str>) -> PathBuf {
    match profile {
        Some(name) => config_dir().join("sessions").join(format!("{name}.json")),
        None => config_dir().join("session.json"),
    }
}

fn saved_session(profile: Option<&str>) -> Value {
    std::fs::read_to_string(session_path(profile))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(Value::Null)
}

fn env(name: &str) -> Option<String> {
    std::env::var(brand::env_var(name)).ok().filter(|value| !value.is_empty())
}

/// The registry has always followed links in the data folder. Older
/// daemons saved the spelling from the command line in the session.
/// Check the token locally before associating it with a folder, since
/// the same relative name can mean another factory on a later start.
pub async fn keep_profile(node: &api::Node) -> Result<(), String> {
    let Some(name) = node.profile() else { return Ok(()) };
    let saved = saved_session(Some(name));
    let (Some(old), Some(token)) = (saved["data"].as_str(), saved["token"].as_str()) else {
        return Ok(());
    };
    let old = Path::new(old);
    let data = &node.app.place.data;
    if old == data || (old.is_absolute() && kernel::whole::whole(old).as_ref().ok() != Some(data)) {
        return Ok(());
    }
    if node.app.studio.identity.authenticate(token).await.is_ok() {
        write_session(&node.url(), Some(name), data, token)?;
    }
    Ok(())
}

/// Keeps the session of the owner a daemon made as it first started, for
/// the command line of whoever started it (`serve`): where this home keeps
/// no session for that factory's place, or one with that very factory.
/// One kept with another daemon is never put out by it; what to do
/// instead is said.
pub fn keep_made(url: &str, profile: Option<&str>, data: &Path, token: &str) -> Result<(), String> {
    let saved = saved_session(profile);
    let theirs = match profile {
        Some(_) => saved["data"].as_str().is_some_and(|kept| Path::new(kept) != data),
        None => saved["url"].as_str().is_some_and(|kept| kept.trim_end_matches('/') != url),
    };
    if theirs && saved["token"].is_string() {
        return Err(format!(
            "this terminal is signed in to another factory, and is left so: `{} open` opens this one \
             signed in all the same, and `login --here` signs this terminal in to it",
            brand::CLI
        ));
    }
    write_session(url, profile, data, token)
}

fn write_session(url: &str, profile: Option<&str>, data: &Path, token: &str) -> Result<(), String> {
    let session = match profile {
        Some(_) => json!({ "url": url, "token": token, "data": data }),
        None => json!({ "url": url, "token": token }),
    };
    let path = session_path(profile);
    hosting::owned::write(&path, session.to_string().as_bytes())
        .map_err(|err| format!("could not keep the session in {}: {err}", path.display()))
}

/// The factory called `name` on this device, from the list each writes
/// itself into as it starts.
fn find(name: &str) -> Result<api::registry::Factory, String> {
    let cli = brand::CLI;
    api::profile::check_name(name).map_err(|err| err.message)?;
    let mut found = api::registry::Registry::of_this_user().named(name).map_err(|err| err.message)?;
    match found.len() {
        0 => Err(format!(
            "there is no `{name}` factory on this device. `{cli} env` lists the ones there are, and \
             `{cli} up --profile {name}` starts one"
        )),
        1 => Ok(found.remove(0)),
        count => {
            let lines: Vec<Vec<String>> = found
                .iter()
                .map(|factory| {
                    vec![
                        format!("  {}", url_of(factory.address)),
                        format!("data in {}", factory.data.display()),
                    ]
                })
                .collect();
            Err(format!(
                "there are {count} `{name}` factories on this device, and the name does not say which:\n{}\n\
                 Say which by its address: `{cli} --url <address> ...`",
                table(&lines)
            ))
        }
    }
}

/// The factory with a profile that last listened at `url` on this device,
/// where this home keeps a session with it: the one, and its session's
/// credential. None where none did, where more than one did and the
/// address does not say which, or where none of them is signed in to here.
fn profiled_at(url: &str) -> Option<(Named, String)> {
    let url = url.trim_end_matches('/');
    let found: Vec<(api::registry::Factory, String)> = api::registry::Registry::of_this_user()
        .factories()
        .ok()?
        .into_iter()
        .filter(|factory| url_of(factory.address) == url)
        .filter_map(|factory| {
            let saved = saved_session(Some(&factory.name));
            let same = saved["data"].as_str().is_some_and(|data| Path::new(data) == factory.data);
            let token = saved["token"].as_str().filter(|_| same)?.to_string();
            Some((factory, token))
        })
        .collect();
    let [(factory, token)] = <[_; 1]>::try_from(found).ok()?;
    Some((Named::new(factory.name, factory.data, true), token))
}

/// What the one factory with a profile that last listened at `url` is called, signed in to here or not: none where
/// its name is another's too, which `--profile` would not find it by.
fn profile_at(url: &str) -> Option<String> {
    let factories = api::registry::Registry::of_this_user().factories().ok()?;
    let at: Vec<&api::registry::Factory> =
        factories.iter().filter(|factory| url_of(factory.address) == url.trim_end_matches('/')).collect();
    let [one] = at.as_slice() else { return None };
    let alone = factories.iter().filter(|factory| factory.name == one.name).count() == 1;
    alone.then(|| one.name.clone())
}

/// Where a factory that listens on `address` is reached from this device.
pub fn url_of(address: std::net::SocketAddr) -> String {
    let mut address = address;
    if address.ip().is_unspecified() {
        let own: std::net::IpAddr = match address.ip() {
            std::net::IpAddr::V4(_) => std::net::Ipv4Addr::LOCALHOST.into(),
            std::net::IpAddr::V6(_) => std::net::Ipv6Addr::LOCALHOST.into(),
        };
        address.set_ip(own);
    }
    format!("http://{address}")
}

impl Client {
    /// Finds the daemon to talk to and who to talk to it as.
    ///
    /// By address, as always: `--url`, the environment, the saved session,
    /// the usual place. Or by what its profile is called (`--profile`),
    /// which is looked up among the factories on this device. A flag is
    /// taken over the environment's variables, and of two variables the
    /// address, which is the more exact: it is what an agent's slot is given.
    pub fn new(args: &Args) -> Result<Client, String> {
        let asked = match (args.value("url"), crate::profiled::flagged(args)) {
            (Some(_), Some(_)) => {
                return Err(
                    "`--url` says which daemon by its address and `--profile` by its name: give one".into()
                );
            }
            (None, Some(_)) => crate::profiled::asked(args),
            (Some(_), None) => None,
            (None, None) if env("URL").is_none() => crate::profiled::asked(args),
            (None, None) => None,
        };
        let flag_token = args.value("token").map(str::to_string);
        // Whether an address was said, by a flag or by the environment.
        let said_where = asked.is_some() || args.value("url").is_some() || env("URL").is_some();
        // Asked as an agent that joined from this machine: by a flag,
        // or by the environment where it says no credential itself (an
        // agent a factory starts is given a file, and that is its own).
        // Joining is asked as nobody: the invitation is what lets it in.
        let joining = matches!(args.word(0), Some("agent" | "agents")) && args.word(1) == Some("join");
        let as_agent = match (args.value("as"), &flag_token) {
            _ if joining => None,
            (Some(_), Some(_)) => {
                return Err(
                    "`--token` is a credential and `--as` names an agent whose credential is kept here: give one"
                        .into(),
                );
            }
            (Some(name), None) => Some(name.to_string()),
            (None, Some(_)) => None,
            (None, None) => env("AGENT").filter(|_| env("TOKEN_FILE").is_none() && env("TOKEN").is_none()),
        };
        // A credential said to be in a file is that file's and no other.
        // One that cannot be read is said: going on to whoever signed in
        // on this machine would have an agent whose own credential was
        // withdrawn act as its owner, and nobody told.
        let filed = match env("TOKEN_FILE").filter(|_| flag_token.is_none() && as_agent.is_none()) {
            Some(path) => match std::fs::read_to_string(&path) {
                Ok(token) => Some(token.trim().to_string()),
                Err(err) => {
                    return Err(format!(
                        "the credential this was given (`{}`, the file {path}) cannot be read: {err}. \
                         Nothing else was used in its place",
                        brand::env_var("TOKEN_FILE")
                    ));
                }
            },
            None => None,
        };
        let given_token = || filed.clone().or_else(|| env("TOKEN"));
        let mut kept_with = None;
        let (url, token, named) = match asked {
            Some(name) => {
                let factory = find(&name)?;
                let url = url_of(factory.address);
                let saved = saved_session(Some(&name));
                // A credential in the environment came with an address, if
                // one is there: it is that daemon's, and goes to no other.
                let theirs = env("URL").is_some_and(|other| other.trim_end_matches('/') != url);
                let token = flag_token.or_else(|| given_token().filter(|_| !theirs)).or_else(|| {
                    // Kept for a factory, not for a name: another factory
                    // that is given the name is not given the session.
                    let same = saved["data"].as_str().is_some_and(|data| Path::new(data) == factory.data);
                    saved["token"].as_str().filter(|_| same).map(str::to_string)
                });
                (url, token, Some(Named::new(name, factory.data, false)))
            }
            None => {
                let saved = saved_session(None);
                let url = args
                    .value("url")
                    .map(str::to_string)
                    .or_else(|| env("URL"))
                    .or_else(|| saved["url"].as_str().map(str::to_string))
                    .unwrap_or_else(|| brand::DEFAULT_URL.to_string());
                // The saved session is with the daemon it was saved for. One
                // that is said by another address may be another factory,
                // and is not handed it.
                let same = |one: &str, other: &str| one.trim_end_matches('/') == other.trim_end_matches('/');
                let kept = saved["url"].as_str().is_some_and(|saved| same(saved, &url));
                let token = flag_token
                    .or_else(given_token)
                    .or_else(|| saved["token"].as_str().filter(|_| kept).map(str::to_string));
                // Said by its address, a factory with a profile is signed in to under its profile's name
                // (card 1376): the session kept for the one that last listened there is taken, as `--profile`
                // takes it, and what answers there is asked whether it is that factory before it is sent.
                let (token, named) = match token {
                    Some(token) => (Some(token), None),
                    None if as_agent.is_none() && !joining => match profiled_at(&url) {
                        Some((named, token)) => (Some(token), Some(named)),
                        None => (None, None),
                    },
                    None => (None, None),
                };
                if named.is_none() {
                    let elsewhere = saved["url"].as_str().filter(|_| !kept && saved["token"].is_string());
                    kept_with = elsewhere.map(|other| other.trim_end_matches('/').to_string());
                }
                (url, token, named)
            }
        };
        let url = url.trim_end_matches('/').to_string();
        // An agent's credential is the one kept for it at that address,
        // or where none was said at the one address it joined; never
        // the session of whoever signed in on this machine.
        let (url, token) = match (&as_agent, joining) {
            (_, true) => (url, None),
            (Some(name), false) if said_where => {
                let token = crate::joined::kept_for(name, &url)?;
                (url, Some(token))
            }
            (Some(name), false) => {
                let (url, token) = crate::joined::only(name)?;
                (url, Some(token))
            }
            (None, false) => (url, token),
        };
        let http = link::tls::for_address(&url)?;
        Ok(Client {
            url,
            token,
            json: args.has("json"),
            http,
            named,
            agent: as_agent,
            heed: args.heed(),
            kept_with,
        })
    }

    /// The factory found by its profile's name, or by the address said
    /// where what answers there is it: none where that was found by its
    /// address and something else answers there.
    fn named_here(&self) -> Option<&Named> {
        self.named.as_ref().filter(|named| !named.by_address || named.is_it.load(Ordering::Relaxed))
    }

    /// The credential sent: none of a factory found by its address where something else answers there.
    fn sent_token(&self) -> Option<&String> {
        let elsewhere =
            self.named.as_ref().is_some_and(|named| named.by_address && self.named_here().is_none());
        self.token.as_ref().filter(|_| !elsewhere)
    }

    /// Remembers who is signed in, readable by this user only.
    pub fn save_session(&self, token: &str) -> Result<(), String> {
        let name = self.named_here().map(|named| named.name.as_str());
        let path = session_path(name);
        let session = match self.named_here() {
            Some(named) => json!({ "url": self.url, "token": token, "data": named.data }),
            None => json!({ "url": self.url, "token": token }),
        };
        // Whole, or a command reading it in the moment it is written
        // finds no session (`crate::owned`).
        hosting::owned::write(&path, session.to_string().as_bytes())
            .map_err(|err| format!("could not save the session to {}: {err}", path.display()))
    }

    pub fn forget_session(&self) {
        let _ = std::fs::remove_file(session_path(self.named_here().map(|named| named.name.as_str())));
    }

    /// What to run to start the daemon this is looking for.
    fn start_with(&self) -> String {
        match self.named_here() {
            Some(named) => format!("{} up --profile {}", brand::CLI, named.name),
            None => format!("{} up", brand::CLI),
        }
    }

    /// Makes sure that what answers at the address of a factory found by
    /// name is that factory, before anything is sent to it; and that the
    /// command asked for every flag it was given (`Heed::check`).
    ///
    /// The address is where the factory last listened. If it has stopped,
    /// something else may be listening there by now, and a credential must
    /// not be handed to whatever that is.
    async fn sure(&self) -> Result<(), String> {
        self.heed.check()?;
        let Some(named) = &self.named else { return Ok(()) };
        if named.asked.load(Ordering::Relaxed) {
            return Ok(());
        }
        let nothing = || {
            format!(
                "nothing is answering at {}, where the `{}` factory last listened; start it with `{}`",
                self.url,
                named.name,
                self.start_with()
            )
        };
        let response = self.http.get(format!("{}/api/meta", self.url)).send().await.map_err(|_| nothing())?;
        let meta: Value = response.json().await.unwrap_or(Value::Null);
        // `environment` is what a program before 0.1.0 answers it as.
        let called = meta["profile"].as_str().or(meta["environment"].as_str());
        if called != Some(&named.name) && named.by_address {
            // Said by its address, which another factory now has: what was kept for the one before is not sent.
            named.asked.store(true, Ordering::Relaxed);
            return Ok(());
        }
        if called != Some(&named.name) {
            let says = match called {
                Some(other) => format!("a `{other}` factory"),
                None if meta["id"] == brand::ID => "a factory with no profile".to_string(),
                None => "something else".to_string(),
            };
            return Err(format!(
                "the `{name}` factory last listened at {url}, and what answers there now is {says}. Nothing \
                 was sent to it. Start `{name}` again with `{start}`; if its address has been taken, give it \
                 another once with `--listen`",
                name = named.name,
                url = self.url,
                start = self.start_with(),
            ));
        }
        named.is_it.store(true, Ordering::Relaxed);
        named.asked.store(true, Ordering::Relaxed);
        Ok(())
    }

    /// Asks as whoever `token` is from here on, or as nobody, for this
    /// command alone: nothing is kept by it.
    pub fn ask_as(&mut self, token: Option<&str>) {
        self.token = token.map(str::to_string);
    }

    pub fn signed_in(&self) -> bool {
        self.sent_token().is_some()
    }

    pub async fn call(&self, method: Method, path: &str, body: Option<Value>) -> Result<Value, String> {
        let mut request = self.http.request(method, format!("{}{path}", self.url));
        if let Some(body) = body {
            request = request.json(&body);
        }
        self.answer(request).await
    }

    /// Sends a file as it is, for what takes one: something to attach.
    pub async fn upload(&self, path: &str, bytes: Vec<u8>) -> Result<Value, String> {
        self.answer(self.http.post(format!("{}{path}", self.url)).body(bytes)).await
    }

    /// Writes a file as it is, whatever is in it: a project's file, byte for byte.
    pub async fn put_bytes(&self, path: &str, bytes: Vec<u8>) -> Result<Value, String> {
        let request = self.http.put(format!("{}{path}", self.url));
        self.answer(request.header(reqwest::header::CONTENT_TYPE, "application/octet-stream").body(bytes))
            .await
    }

    /// What is answered as it is, whatever is in it: a project's file, byte for byte.
    pub async fn bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        let response = self.sent(self.http.get(format!("{}{path}", self.url))).await?;
        let status = response.status();
        let bytes = response.bytes().await.map_err(|err| format!("reading the answer failed: {err}"))?;
        if status.is_success() {
            return Ok(bytes.to_vec());
        }
        let text = String::from_utf8_lossy(&bytes).into_owned();
        Err(self.refused(status, serde_json::from_str(&text).unwrap_or(Value::String(text))).await)
    }

    async fn sent(&self, mut request: reqwest::RequestBuilder) -> Result<reqwest::Response, String> {
        self.sure().await?;
        if let Some(token) = self.sent_token() {
            request = request.bearer_auth(token);
        }
        // Which door it came through, kept with what it makes (card 1462): nothing it may do rests on it.
        request = request.header(served::carried::DOOR, served::carried::COMMAND_LINE);
        request.send().await.map_err(|err| {
            if err.is_connect() {
                format!("nothing is answering at {}; start the daemon with `{}`", self.url, self.start_with())
            } else {
                format!("the request to {} failed: {err}", self.url)
            }
        })
    }

    async fn answer(&self, request: reqwest::RequestBuilder) -> Result<Value, String> {
        let again = request.try_clone();
        let response = self.sent(request).await?;
        let status = response.status();
        // Refused for want of elevated access, by a person's session: this
        // one request asked again, elevated by itself by proving this
        // machine's data folder where it can, and said so.
        if status == reqwest::StatusCode::FORBIDDEN
            && let Some(again) = again
            && self.sent_token().map(String::as_str).is_some_and(|token| token.starts_with("ses_"))
        {
            let text = response.text().await.map_err(|err| format!("reading the answer failed: {err}"))?;
            let body: Value = serde_json::from_str(&text).unwrap_or(Value::String(text));
            if body["error"]["kind"] != "elevate" {
                return Err(self.refused(status, body).await);
            }
            let again = match self.data_proof(Ok(self.data_asked())).await {
                Ok((nonce, proof)) => {
                    eprintln!("elevated for this command, proved by this machine's data folder");
                    again.header(crate::elevated::ONCE, format!("{nonce}.{proof}"))
                }
                // Somebody at a terminal who cannot read the folder may
                // confirm with their password, which elevates the session.
                Err(_) if std::io::IsTerminal::is_terminal(&std::io::stdin()) => {
                    let password = crate::shown::ask("your password, to confirm it's you", true)?;
                    let asked = self.http.post(format!("{}/api/me/elevate", self.url));
                    let asked = asked.json(&json!({ "password": password }));
                    let answer = self.sent(asked).await?;
                    if !answer.status().is_success() {
                        let status = answer.status();
                        let said: Value = answer.json().await.unwrap_or(Value::Null);
                        return Err(self.refused(status, said).await);
                    }
                    again
                }
                Err(_) => return Err(self.refused(status, body).await),
            };
            let response = self.sent(again).await?;
            let status = response.status();
            let text = response.text().await.map_err(|err| format!("reading the answer failed: {err}"))?;
            let body: Value = serde_json::from_str(&text).unwrap_or(Value::String(text));
            return match status.is_success() {
                true => Ok(body),
                false => Err(self.refused(status, body).await),
            };
        }
        // Lines of JSON (a window of captured exports) are printed as they came, never read as one value.
        let lines = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .is_some_and(|kind| kind == "application/x-ndjson");
        let text = response.text().await.map_err(|err| format!("reading the answer failed: {err}"))?;
        let body: Value = if lines {
            Value::String(text)
        } else {
            serde_json::from_str(&text).unwrap_or(Value::String(text))
        };
        if status.is_success() {
            return Ok(body);
        }
        Err(self.refused(status, body).await)
    }

    /// What proves that this machine can read the data folder of the
    /// factory at this address: a nonce the daemon gave and what the
    /// installation's secret makes of it. The folder is the one asked for
    /// (`--data`, the profile, the usual place) where it is the one served
    /// at this address, else the one the daemon says it keeps its data in,
    /// which it says to a program on this machine.
    pub async fn data_proof(&self, data: Result<PathBuf, String>) -> Result<(String, String), String> {
        let asked = self.http.post(format!("{}/api/auth/once/asked", self.url)).json(&json!({})).send().await;
        let asked: Value = match asked {
            Ok(answer) => answer.json().await.unwrap_or(Value::Null),
            Err(_) => return Err(format!("nothing is answering at {}", self.url)),
        };
        let nonce = asked["nonce"].as_str().ok_or("the daemon gave nothing to prove")?.to_string();
        let serves =
            |folder: &Path| api::folder::served(folder).map(url_of).as_deref() == Some(self.url.as_str());
        let said = asked["data"].as_str().map(PathBuf::from);
        let Some(data) = data.ok().filter(|folder| serves(folder)).or(said.filter(|folder| serves(folder)))
        else {
            return Err(format!(
                "this command line cannot read the data folder of the factory served at {url}, which only \
                 whoever runs that factory, on its machine, can. Sign in (`{cli} login`), or say where it keeps \
                 its data (`--data <folder>`)",
                url = self.url,
                cli = brand::CLI
            ));
        };
        let proof = api::opened::proves(&data, &nonce).map_err(|err| err.message)?;
        Ok((nonce, proof))
    }

    /// Where this command line looks for the data folder of the factory it
    /// asks, to prove it can read it: the profile's, the one the
    /// environment says, or the usual place.
    pub fn data_asked(&self) -> PathBuf {
        match self.named_here() {
            Some(named) => named.data.clone(),
            None => env("DATA_DIR").map(PathBuf::from).unwrap_or_else(data_dir),
        }
    }

    /// What is said of an answer that refused, from what the daemon said.
    async fn refused(&self, status: reqwest::StatusCode, body: Value) -> String {
        let message = body["error"]["message"]
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| format!("the daemon answered {status}"));
        match status.as_u16() {
            // Asked as an agent that joined from here, and not taken:
            // said for what it is, and never as somebody to sign in.
            401 if self.agent.is_some() && self.token.is_some() => {
                let name = self.agent.as_deref().unwrap_or_default();
                format!(
                    "the credential kept on this machine for the agent `{name}` is not taken at {url} any more: \
                     the agent was stopped or taken away, or it joined again from somewhere else. An invitation \
                     lets it in again (`{cli} agent invite {name}` by whoever may add agents there, then \
                     `{cli} agent join --url {url}` here)",
                    url = self.url,
                    cli = brand::CLI
                )
            }
            401 if !self.signed_in() => {
                // A factory with a profile is signed in to under its name, also where it was said by its address.
                // One found by its address that is not what answers there names nothing.
                let profile = match &self.named {
                    Some(_) => self.named_here().map(|named| named.name.clone()),
                    None => profile_at(&self.url),
                };
                let to = match profile {
                    Some(name) => format!("{} --profile {name}", brand::CLI),
                    None => brand::CLI.to_string(),
                };
                // Where nobody is registered there is no account to sign in
                // to: sent to `login`, somebody on a device they had just
                // started was told their email and password matched none.
                if self.has_no_owner().await {
                    format!("{message} (`{to} register`: nobody is registered here yet)")
                } else if let Some(other) = &self.kept_with {
                    // Said, or a session that worked a moment ago reads as
                    // one that was lost: it was put in place of this one's
                    // by signing in to another daemon from this home.
                    format!(
                        "{message}: the session kept on this machine is with {other} and not {url}, since \
                         signing in to one daemon by its address puts its session in place of the other's \
                         (`{to} login --url {url}`)",
                        url = self.url
                    )
                } else {
                    format!("{message} (`{to} login`)")
                }
            }
            _ => message,
        }
    }

    /// Whether the daemon says nobody is registered at it yet. It is asked
    /// only once something was refused for want of a sign-in, with nothing
    /// sent beside the question; a daemon that does not say is taken to
    /// have an owner.
    async fn has_no_owner(&self) -> bool {
        let Ok(answered) = self.http.get(format!("{}/api/meta", self.url)).send().await else { return false };
        answered.json::<Value>().await.is_ok_and(|meta| meta["needs_setup"] == true)
    }

    /// Sends a request a form of the command line's catalogue made (`catalogue`), as the bot sends the same
    /// through the daemon's own routes: what it answered, or what refused it.
    pub async fn request(&self, request: &catalogue::Request) -> Result<Value, String> {
        let method = match request.verb {
            catalogue::Verb::Get => Method::GET,
            catalogue::Verb::Post => Method::POST,
            catalogue::Verb::Put => Method::PUT,
            catalogue::Verb::Patch => Method::PATCH,
            catalogue::Verb::Delete => Method::DELETE,
        };
        self.call(method, &request.path, request.body.clone()).await
    }

    pub async fn get(&self, path: &str) -> Result<Value, String> {
        self.call(Method::GET, path, None).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Result<Value, String> {
        self.call(Method::POST, path, Some(body)).await
    }

    /// Posts as an agent under a grant it holds (decision 0029): the
    /// request is its own, carrying the grant's id in `x-grant`.
    pub async fn post_granted(&self, path: &str, body: Value, grant: &str) -> Result<Value, String> {
        let request = self.http.post(format!("{}{path}", self.url)).header(GRANT, grant);
        self.answer(request.json(&body)).await
    }

    /// A POST whose successful answer may arrive one line at a time.
    pub(crate) async fn post_stream(&self, form: &catalogue::Request) -> Result<reqwest::Response, String> {
        let request = self.http.post(format!("{}{}", self.url, form.path)).json(&form.body);
        let response = self.sent(request).await?;
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        Err(self.refused(status, response.json().await.unwrap_or(Value::Null)).await)
    }

    /// Opens a long-lived response, such as the event stream.
    pub async fn stream(&self, path: &str) -> Result<reqwest::Response, String> {
        self.stream_or_gone(path).await.map_err(Unanswered::said)
    }

    /// The same, told apart from the daemon being gone, for whoever goes
    /// on asking until it is back.
    pub async fn stream_or_gone(&self, path: &str) -> Result<reqwest::Response, Unanswered> {
        self.reached(path).await
    }

    /// What is read where whoever asks goes on asking until the daemon is
    /// back (`inbox --follow`): told apart from the daemon being gone.
    pub async fn get_or_gone(&self, path: &str) -> Result<Value, Unanswered> {
        let response = self.reached(path).await?;
        response.json().await.map_err(|err| Unanswered::Gone(format!("reading the answer failed: {err}")))
    }

    /// A request answered well, or why not: the daemon not there (nothing
    /// answers, the connection broke, or what stands in front of it says
    /// it is not there), or there and refusing.
    async fn reached(&self, path: &str) -> Result<reqwest::Response, Unanswered> {
        let response = self.sent(self.http.get(format!("{}{path}", self.url))).await.map_err(|err| {
            match Client::is_unreachable(&err) || err.starts_with("the request to ") {
                true => Unanswered::Gone(err),
                false => Unanswered::Refused(err),
            }
        })?;
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        let text = response.text().await.unwrap_or_default();
        let said = self.refused(status, serde_json::from_str(&text).unwrap_or(Value::String(text))).await;
        match status.as_u16() {
            502..=504 => Err(Unanswered::Gone(said)),
            _ => Err(Unanswered::Refused(said)),
        }
    }

    /// Whether the daemon could not be reached at all, as opposed to
    /// answering with an error.
    pub fn is_unreachable(error: &str) -> bool {
        error.starts_with("nothing is answering")
    }
}

/// Why a request was not answered well, for whoever goes on asking until
/// the daemon is back: it was not there, or it refused.
pub enum Unanswered {
    Gone(String),
    Refused(String),
}

impl Unanswered {
    pub fn said(self) -> String {
        match self {
            Unanswered::Gone(said) | Unanswered::Refused(said) => said,
        }
    }
}

/// Percent-encodes a value for a query string.
pub fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Percent-encodes a value that is one segment of a path, `/` included: a scope that names a blueprint or a
/// topic with a `/` in it (`run:std/agent`) is one segment, where [`encode`] would make it two.
pub fn encode_segment(text: &str) -> String {
    encode(text).replace('/', "%2F")
}

pub use manual::printed::{ago, amount, grouped, now_ms, table, took};
