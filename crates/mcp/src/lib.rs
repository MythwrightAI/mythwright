//! `mcp`: the command line as one MCP tool, for an app that cannot run
//! commands (a desktop chat app with no terminal).
//!
//! An agent acts on the factory by running the command line, which needs
//! no tool schemas in its prompt and is what a person can run to see what
//! it saw (`docs/architecture.md`, *The command line, not MCP*). This is a
//! door for what has no terminal to run it in, and so is kept thin: one
//! tool, which runs one command of this program as an agent that joined
//! from this machine (the command line's `joined`) and answers what it printed. Every
//! command is this same program started again, never a shell, so that
//! what the app's model did is exactly what `--as <name>` would have done
//! at a terminal, held to that agent's slot.
//!
//! It speaks over standard input and output, a message a line, and listens
//! on no address. Both eras of the protocol are answered: a request that
//! says its version in `_meta` (2026-07-28 and after) is answered by
//! itself, and one that begins with `initialize` (2025-11-25 and before)
//! agrees a version for the process, as the specification's backward
//! compatibility asks of a server that serves both.
//!
//! It knows nothing of the rest of the workspace but the product's name
//! (`brand`): who it acts as, where, the version it reports and which
//! commands it refuses are handed to it by the command line (`Asked`).

use std::collections::HashMap;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use std::io::{BufRead, Write};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};

/// The versions answered request by request, the newest first.
const MODERN: &[&str] = &["2026-07-28"];

/// The versions an `initialize` may agree on, the newest first.
const LEGACY: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// How long one command may run before it is stopped and what it printed
/// by then is answered: a command that waits (`apply` waits for its run)
/// is not let hold the app's turn for longer.
const TAKES_AT_MOST: Duration = Duration::from_secs(120);

/// How much of what a command printed is answered: more than this is more
/// than a model's turn wants to read, and it is told how to ask for less.
const PRINTS_AT_MOST: usize = 60_000;

/// How much text an app may hand a command on its standard input.
const INPUT_AT_MOST: usize = 4 << 20;

const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const SERVER_INFO_KEY: &str = "io.modelcontextprotocol/serverInfo";

/// What the command line hands the door: who it acts as and where, the version it reports, and which commands it
/// refuses (those that act on this machine rather than the factory).
pub struct Asked {
    /// The agent that joined this factory from this machine, where one was said (`--as`).
    pub agent: Option<String>,
    /// Where the factory is.
    pub url: String,
    /// The version of the program, as the daemon's place says it.
    pub version: String,
    /// Says why a command's words are refused here, or nothing where they are run.
    pub refused: fn(&[String]) -> Option<String>,
}

/// Who the door acts as, and where.
struct Door {
    agent: String,
    url: String,
    version: String,
    refused: fn(&[String]) -> Option<String>,
    /// This program, started again for each command.
    program: std::path::PathBuf,
}

impl Door {
    fn info(&self) -> Value {
        json!({
            "name": brand::CLI,
            "title": format!("{} command line", brand::DISPLAY),
            "version": self.version,
        })
    }

    fn instructions(&self) -> String {
        format!(
            "A {product} factory is at {url}, and you act in it as its agent `{agent}`, with the one tool `{cli}`, \
             which runs one command of its command line as that agent. Call it with [\"help\"] first: it lists \
             every command, and [\"help\", \"<command>\"] says one in full. For several steps or work past the interval \
             in `working after`, use `working set` and mark lines doing or done. Skip short answers.",
            product = brand::DISPLAY,
            url = self.url,
            agent = self.agent,
            cli = brand::CLI
        )
    }

    fn tool(&self) -> Value {
        let cli = brand::CLI;
        json!({
            "name": cli,
            "title": format!("{} command line", brand::DISPLAY),
            "description": format!(
                "Runs one `{cli}` command in the {product} factory at {url}, as the agent `{agent}`, and returns \
                 what it printed. Give the words after `{cli}`, as [\"board\", \"shop\"]. Start with [\"help\"], \
                 which lists every command; [\"help\", \"<command>\"] says one in full. Commands that act on this \
                 machine rather than the factory are refused.",
                product = brand::DISPLAY,
                url = self.url,
                agent = self.agent
            ),
            "inputSchema": {
                "type": "object",
                "properties": {
                    "args": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": format!("The command's words, each one item, without `{cli}` itself."),
                    },
                    "input": {
                        "type": "string",
                        "description": "Text handed to the command on standard input, for the few that read it \
                                        (`file write`, `api ... --body -`).",
                    },
                },
                "required": ["args"],
                "additionalProperties": false,
            },
        })
    }
}

/// How the requests of this process are answered: each by the version it
/// says, or by the one `initialize` agreed.
#[derive(Clone, Copy, PartialEq)]
enum Era {
    Modern,
    Legacy,
}

/// Serves the protocol on standard input and output until standard input
/// ends.
pub async fn serve(asked: Asked) -> Result<(), String> {
    let Asked { agent, url, version, refused } = asked;
    let Some(agent) = agent else {
        return Err(format!(
            "`{cli} mcp` acts as an agent that joined this factory from this machine: say which, `{cli} mcp --as \
             <name> --url {url}` (`{cli} help mcp`). An agent joins with `{cli} agent join` (`{cli} help invite`)",
            cli = brand::CLI,
        ));
    };
    let program = std::env::current_exe()
        .map_err(|err| format!("this program could not say where it is, to run its commands again: {err}"))?;
    let door = Arc::new(Door { agent, url, version, refused, program });
    eprintln!(
        "{} mcp: answering on standard input and output as `{}` at {}; it ends when standard input does",
        brand::CLI,
        door.agent,
        door.url
    );

    // What is answered goes out a line at a time from one place, so that
    // answers to calls running side by side are never interleaved. The
    // standard streams are read and written on threads of their own, as
    // blocking files are: the runtime here is not built with its own.
    let (send, sent) = std::sync::mpsc::channel::<Value>();
    let writer = std::thread::spawn(move || {
        let mut out = std::io::stdout().lock();
        for message in sent {
            if writeln!(out, "{message}").and_then(|()| out.flush()).is_err() {
                break;
            }
        }
    });
    let (given, mut read) = tokio::sync::mpsc::unbounded_channel::<String>();
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        let mut line = Vec::new();
        loop {
            line.clear();
            match input.read_until(b'\n', &mut line) {
                Ok(0) | Err(_) => break,
                // Not UTF-8 is not JSON, and is answered as a parse error.
                Ok(_) => {
                    if given.send(String::from_utf8_lossy(&line).into_owned()).is_err() {
                        break;
                    }
                }
            }
        }
    });

    let running: Arc<Mutex<HashMap<String, tokio::task::AbortHandle>>> = Arc::default();
    let mut era: Option<Era> = None;
    while let Some(line) = read.recv().await {
        if line.trim().is_empty() {
            continue;
        }
        let message: Value = match serde_json::from_str(&line) {
            Ok(message) => message,
            Err(err) => {
                let _ = send.send(error(&Value::Null, -32700, &format!("Parse error: {err}"), None));
                continue;
            }
        };
        let id = message.get("id").cloned();
        let method = message.get("method").and_then(Value::as_str);
        let Some(method) = method.filter(|_| message["jsonrpc"] == "2.0") else {
            // What answers a request of ours: this door asks none.
            let answer = message.get("result").is_some() || message.get("error").is_some();
            if !answer {
                let why = "Invalid Request: a message is a JSON-RPC 2.0 request or notification";
                let _ = send.send(error(&id.unwrap_or(Value::Null), -32600, why, None));
            }
            continue;
        };
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        // A notification is answered nothing.
        let Some(id) = id else {
            if method == "notifications/cancelled" {
                let asked = params.get("requestId").map(Value::to_string);
                if let Some(handle) = asked.and_then(|asked| running.lock().ok()?.remove(&asked)) {
                    handle.abort();
                }
            }
            continue;
        };
        if !(id.is_string() || id.is_number()) {
            let _ = send.send(error(
                &Value::Null,
                -32600,
                "Invalid Request: an id is a string or a number",
                None,
            ));
            continue;
        }
        if method == "ping" {
            let _ = send.send(answer(&id, json!({}), era.unwrap_or(Era::Legacy), &door));
            continue;
        }
        if method == "initialize" {
            let asked = params["protocolVersion"].as_str().unwrap_or_default();
            let agreed = LEGACY.iter().find(|version| **version == asked).unwrap_or(&LEGACY[0]);
            era = Some(Era::Legacy);
            let result = json!({
                "protocolVersion": agreed,
                "capabilities": { "tools": {} },
                "serverInfo": door.info(),
                "instructions": door.instructions(),
            });
            let _ = send.send(answer(&id, result, Era::Legacy, &door));
            continue;
        }
        let this = match said_era(&params, era, method == "server/discover") {
            Ok(this) => this,
            Err(refusal) => {
                let _ = send.send(with_id(refusal, &id));
                continue;
            }
        };
        match method {
            "server/discover" => {
                let result = json!({
                    "supportedVersions": MODERN,
                    "capabilities": { "tools": {} },
                    "instructions": door.instructions(),
                });
                let _ = send.send(answer(&id, result, Era::Modern, &door));
            }
            "tools/list" => {
                let _ = send.send(answer(&id, json!({ "tools": [door.tool()] }), this, &door));
            }
            "tools/call" => {
                let name = params["name"].as_str().unwrap_or_default();
                if name != brand::CLI {
                    let why = format!("Unknown tool: `{name}`; the one tool here is `{}`", brand::CLI);
                    let _ = send.send(error(&id, -32602, &why, None));
                    continue;
                }
                let (door, send, key) = (Arc::clone(&door), send.clone(), id.to_string());
                let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
                let done = Arc::clone(&running);
                // Put on the list before it can end, which takes it off:
                // the list is held until it is on.
                let Ok(mut list) = running.lock() else { continue };
                let task = tokio::spawn({
                    let key = key.clone();
                    async move {
                        let (text, failed) = called(&door, &arguments).await;
                        let result =
                            json!({ "content": [{ "type": "text", "text": text }], "isError": failed });
                        // A call cancelled is answered nothing: it is
                        // taken off the list as it is cancelled.
                        if done.lock().map(|mut running| running.remove(&key).is_some()).unwrap_or(false) {
                            let _ = send.send(answer(&id, result, this, &door));
                        }
                    }
                });
                list.insert(key, task.abort_handle());
            }
            other => {
                let _ = send.send(error(&id, -32601, &format!("Method not found: `{other}`"), None));
            }
        }
    }
    // Standard input ended: the app is done with this door. What is still
    // running is stopped with the command it runs.
    for (_, handle) in
        running.lock().map(|mut running| running.drain().collect::<Vec<_>>()).unwrap_or_default()
    {
        handle.abort();
    }
    drop(send);
    let _ = tokio::task::spawn_blocking(move || writer.join()).await;
    Ok(())
}

/// Which era a request is answered in: the version its `_meta` says, or
/// the one `initialize` agreed. A refusal, where it says neither or says
/// a version that is not answered here.
fn said_era(params: &Value, era: Option<Era>, discovering: bool) -> Result<Era, Value> {
    let meta = &params["_meta"];
    match meta[VERSION_KEY].as_str() {
        Some(version) if MODERN.contains(&version) => match meta[CAPABILITIES_KEY].is_object() || discovering
        {
            true => Ok(Era::Modern),
            false => Err(error(
                &Value::Null,
                -32602,
                &format!("Invalid params: `_meta` says no `{CAPABILITIES_KEY}`"),
                None,
            )),
        },
        Some(version) => Err(error(
            &Value::Null,
            -32022,
            "Unsupported protocol version",
            Some(json!({ "supported": MODERN, "requested": version })),
        )),
        None if discovering => Ok(Era::Modern),
        None => match era {
            Some(era) => Ok(era),
            None => Err(error(
                &Value::Null,
                -32602,
                &format!(
                    "Invalid params: a request says its protocol version in `_meta` (`{VERSION_KEY}`), or the \
                     connection begins with `initialize`"
                ),
                Some(json!({ "supported": MODERN.iter().chain(LEGACY).collect::<Vec<_>>() })),
            )),
        },
    }
}

fn answer(id: &Value, mut result: Value, era: Era, door: &Door) -> Value {
    if era == Era::Modern {
        result["resultType"] = json!("complete");
        result["_meta"] = json!({ SERVER_INFO_KEY: door.info() });
    }
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn error(id: &Value, code: i64, message: &str, data: Option<Value>) -> Value {
    let mut error = json!({ "code": code, "message": message });
    if let Some(data) = data {
        error["data"] = data;
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": error })
}

fn with_id(mut refusal: Value, id: &Value) -> Value {
    refusal["id"] = id.clone();
    refusal
}

/// What a call of the tool comes to: the text answered, and whether it
/// failed. What it was given that is not as the tool says is a failure of
/// the call, said so that the model can ask again.
async fn called(door: &Door, arguments: &Value) -> (String, bool) {
    let words = arguments["args"].as_array().and_then(|words| {
        words.iter().map(|word| word.as_str().map(str::to_string)).collect::<Option<Vec<String>>>()
    });
    let Some(words) = words else {
        return ("`args` is the command's words, a list of strings, as [\"help\"].".to_string(), true);
    };
    let input = match &arguments["input"] {
        Value::Null => None,
        Value::String(input) if input.len() <= INPUT_AT_MOST => Some(input.clone()),
        Value::String(_) => {
            return (
                format!("`input` is longer than this door hands a command ({INPUT_AT_MOST} bytes)."),
                true,
            );
        }
        _ => return ("`input` is text, handed to the command on standard input.".to_string(), true),
    };
    if let Some(refusal) = (door.refused)(&words) {
        return (refusal, true);
    }
    run(door, &words, input).await
}

/// Runs this program again with the words, as the door's agent at its
/// factory, and answers what it printed.
async fn run(door: &Door, words: &[String], input: Option<String>) -> (String, bool) {
    let mut command = tokio::process::Command::new(&door.program);
    if let Some(folder) = brand::config_override() {
        command.env(brand::env_var("CONFIG"), folder);
    }
    command.arg("--as").arg(&door.agent).arg("--url").arg(&door.url).args(words);
    // Who it acts as is said by the flags and nothing else.
    for name in ["TOKEN", "TOKEN_FILE", "AGENT", "URL", "PROFILE", "ENV"] {
        command.env_remove(brand::env_var(name));
    }
    command
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(err) => return (format!("the command could not be started: {err}"), true),
    };
    if let (Some(input), Some(mut stdin)) = (input, child.stdin.take()) {
        tokio::spawn(async move {
            let _ = stdin.write_all(input.as_bytes()).await;
        });
    }
    let out = tokio::spawn(kept(child.stdout.take()));
    let err = tokio::spawn(kept(child.stderr.take()));
    let ended = tokio::time::timeout(TAKES_AT_MOST, child.wait()).await;
    let status = match ended {
        Ok(Ok(status)) => Some(status),
        Ok(Err(_)) | Err(_) => {
            let _ = child.kill().await;
            None
        }
    };
    let (out, err) = (out.await.unwrap_or_default(), err.await.unwrap_or_default());
    said(&out, &err, status)
}

/// What a stream printed, up to what is answered, and how much it was.
#[derive(Default)]
struct Printed {
    kept: Vec<u8>,
    whole: usize,
}

async fn kept(stream: Option<impl AsyncRead + Unpin>) -> Printed {
    let mut printed = Printed::default();
    let Some(mut stream) = stream else { return printed };
    let mut chunk = vec![0u8; 16 * 1024];
    while let Ok(read) = stream.read(&mut chunk).await {
        if read == 0 {
            break;
        }
        let room = PRINTS_AT_MOST.saturating_sub(printed.kept.len());
        printed.kept.extend_from_slice(&chunk[..read.min(room)]);
        printed.whole += read;
    }
    printed
}

/// The text a call answers, from what the command printed and how it
/// ended (`None`: it was stopped, unfinished).
fn said(out: &Printed, err: &Printed, status: Option<std::process::ExitStatus>) -> (String, bool) {
    let mut text = String::from_utf8_lossy(&out.kept).trim_end().to_string();
    let errors = String::from_utf8_lossy(&err.kept).trim_end().to_string();
    if !errors.is_empty() {
        if !text.is_empty() {
            text.push_str("\n\n");
        }
        text.push_str(&errors);
    }
    let mut notes = Vec::new();
    for (printed, what) in [(out, "standard output"), (err, "its errors")] {
        if printed.whole > printed.kept.len() {
            notes.push(format!(
                "What it printed to {what} was cut after {PRINTS_AT_MOST} of its {} bytes: ask for less, as with \
                 `--limit`, or of one project or card at a time.",
                printed.whole
            ));
        }
    }
    let failed = match status {
        Some(status) if status.success() => false,
        Some(status) => {
            let code = status.code().map_or("none".to_string(), |code| code.to_string());
            notes.push(format!("The command failed (exit status {code})."));
            true
        }
        None => {
            notes.push(format!(
                "The command was stopped after {} seconds, unfinished; what it printed by then is above. One that \
                 waits for what it started (`apply`) is asked not to (`--no-wait`) and looked at after.",
                TAKES_AT_MOST.as_secs()
            ));
            true
        }
    };
    if text.is_empty() && notes.is_empty() {
        text = "(It printed nothing, and succeeded.)".to_string();
    }
    for note in notes {
        if !text.is_empty() {
            text.push_str("\n\n");
        }
        text.push_str(&note);
    }
    (text, failed)
}
