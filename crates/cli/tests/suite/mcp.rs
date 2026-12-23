//! The MCP door, with the real program: an outside agent joins, an app
//! starts `mcp` as it and talks to it on standard input and output, both
//! eras of the protocol are answered, its one tool runs commands as that
//! agent and refuses what acts on this machine, and it ends when its
//! standard input does. What waits for the agent is asked for once and
//! answered, and what would stay and follow is refused with what to ask
//! instead (card 1157, E5 of `docs/design/external-agents.md`).

use std::path::Path;
use std::process::Stdio;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout};

use crate::external::{handed, invitation};
use crate::fleets::{event_after, now};
use crate::{Rig, command_in, run_in, scratch, soon};

/// `mcp` started as an app starts it, with its standard streams to talk on.
struct Door {
    child: Child,
    input: Option<ChildStdin>,
    lines: Lines<BufReader<ChildStdout>>,
    asked: i64,
}

impl Door {
    async fn start(home: &Path, url: &str, agent: &str) -> Door {
        let mut command = command_in(home, url, &["mcp", "--as", agent, "--url", url]);
        command
            .arg("--config")
            .arg(home.join("config").join(brand::ID))
            .env("XDG_CONFIG_HOME", home.join("unused"));
        // Started in the home, so that whatever is left of it is ended
        // with the home's (`Ended`); and ended with the test however it ends.
        command
            .current_dir(home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        let mut child = command.spawn().unwrap();
        let input = child.stdin.take();
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        Door { child, input, lines, asked: 0 }
    }

    /// Started, and begun as an app begins it: `initialize`, and then that it was.
    async fn begun(home: &Path, url: &str, agent: &str) -> Door {
        let mut door = Door::start(home, url, agent).await;
        let begun = door
            .ask(
                "initialize",
                json!({ "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "an app", "version": "1" } }),
            )
            .await;
        assert_eq!(begun["result"]["protocolVersion"], "2025-11-25", "{begun}");
        door.send(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).await;
        door
    }

    async fn send(&mut self, message: Value) {
        let input = self.input.as_mut().expect("standard input is still open");
        input.write_all(format!("{message}\n").as_bytes()).await.unwrap();
        input.flush().await.unwrap();
    }

    /// The next message it writes, which is one line of JSON.
    async fn read(&mut self) -> Value {
        let line = soon("a message from the door", self.lines.next_line()).await.unwrap();
        let line = line.expect("the door wrote a message before it ended");
        serde_json::from_str(&line).unwrap_or_else(|err| panic!("not one JSON message ({err}): {line}"))
    }

    /// A request, and what answers it.
    async fn ask(&mut self, method: &str, params: Value) -> Value {
        self.asked += 1;
        let id = self.asked;
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })).await;
        let answer = self.read().await;
        assert_eq!(answer["id"], id, "{answer}");
        assert_eq!(answer["jsonrpc"], "2.0", "{answer}");
        answer
    }

    /// The tool called with `args`: the text it answered, and whether it
    /// is marked as an error.
    async fn call(&mut self, args: &[&str]) -> (String, bool) {
        let answer =
            self.ask("tools/call", json!({ "name": brand::CLI, "arguments": { "args": args } })).await;
        let result = &answer["result"];
        assert_eq!(result["content"][0]["type"], "text", "{answer}");
        (result["content"][0]["text"].as_str().unwrap().to_string(), result["isError"] == true)
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_app_with_no_terminal_works_as_a_joined_agent_through_one_tool_and_nothing_of_the_machine() {
    let rig = Rig::signed_in().await;
    let (cli, product) = (brand::CLI, brand::DISPLAY);
    rig.run(&["project", "create", "shop", "--bare"]).await.ok();
    rig.run(&["apply", "std/board", "--project", "shop"]).await.ok();
    let printed =
        rig.run(&["agent", "invite", "walls", "--project", "shop", "--template", "helper"]).await.ok();
    let home = scratch("mcp");
    #[cfg(unix)]
    let _ended = crate::Ended(&home);

    // Joined, it is told the lines a coding agent's instructions need,
    // how it waits, and what an app with no terminal is given instead.
    let joined = handed(&home, &rig.url, &["agent", "join"], &invitation(&printed)).await;
    assert_eq!(joined.code, 0, "{}{}", joined.out, joined.err);
    for line in [
        format!("  A {product} factory is at {}, and you are its agent `walls`.", rig.url),
        format!(
            "  Act on it with its command line, as that agent: `{cli} --as walls --url {} <command>`.",
            rig.url
        ),
        format!("`{cli} mcp --as walls --url {}`", rig.url),
        // And how it waits for what it is told, bounded, as a program that asks and ends can (card 1374).
        format!("`{cli} --as walls --url {} agent connect --wait 110`", rig.url),
    ] {
        assert!(joined.out.contains(&line), "`{line}` is not said:\n{}", joined.out);
    }

    let mut door = Door::start(&home, &rig.url, "walls").await;

    // Asked before it is told which version, it says how to tell it.
    let early = door.ask("tools/list", json!({})).await;
    assert_eq!(early["error"]["code"], -32602, "{early}");
    assert!(early["error"]["message"].as_str().unwrap().contains("initialize"), "{early}");

    // The handshake of 2025-11-25 and before: the version asked is agreed.
    let begun = door
        .ask(
            "initialize",
            json!({
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": { "name": "a chat app", "version": "1" },
            }),
        )
        .await;
    let result = &begun["result"];
    assert_eq!(result["protocolVersion"], "2025-11-25", "{begun}");
    assert!(result["capabilities"]["tools"].is_object(), "{begun}");
    assert!(
        result["capabilities"].get("resources").is_none() && result["capabilities"].get("prompts").is_none()
    );
    assert_eq!(result["serverInfo"]["name"], cli, "{begun}");
    assert!(result["instructions"].as_str().unwrap().contains("its agent `walls`"), "{begun}");
    door.send(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).await;
    assert_eq!(door.ask("ping", json!({})).await["result"], json!({}));

    // One tool, which teaches the model to begin with its help.
    let listed = door.ask("tools/list", json!({})).await;
    let tools = listed["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 1, "{listed}");
    assert_eq!(tools[0]["name"], cli);
    assert_eq!(tools[0]["inputSchema"]["required"], json!(["args"]));
    let description = tools[0]["description"].as_str().unwrap();
    assert!(
        description.contains("Start with [\"help\"]") && description.contains("`walls`"),
        "{description}"
    );

    let (help, failed) = door.call(&["help"]).await;
    assert!(!failed && help.starts_with(&format!("{product}: a software factory")), "{help}");

    // What it does is done as the agent, in the factory.
    let (who, failed) = door.call(&["whoami"]).await;
    assert!(!failed && who.starts_with("walls (agent:walls)"), "{who}");
    let (made, failed) = door.call(&["board", "add", "shop", "Oil", "the", "hinges"]).await;
    assert!(!failed, "{made}");
    let card = made.split_whitespace().nth(1).unwrap().to_string();
    let (board, failed) = door.call(&["board", "shop"]).await;
    assert!(!failed && board.contains(&format!("{card}  Oil the hinges")), "{board}");
    let history = rig.run(&["board", "history", &card]).await.ok();
    assert!(history.lines().next().unwrap_or_default().contains("walls"), "{history}");
    // What it is given to write goes in on standard input.
    let written = door
        .ask(
            "tools/call",
            json!({ "name": cli, "arguments": { "args": ["file", "write", "shop", "notes.md"], "input": "# Notes\n" } }),
        )
        .await;
    assert_eq!(written["result"]["isError"], false, "{written}");
    assert_eq!(door.call(&["file", "read", "shop", "notes.md"]).await, ("# Notes".to_string(), false));

    // A command that fails says so, with its error and how it ended.
    let (failure, failed) = door.call(&["board", "move", "shop-999", "doing"]).await;
    assert!(failed && failure.contains("error:") && failure.contains("exit status 1"), "{failure}");

    // What acts on this machine, or would act as another, is refused
    // with a sentence, and nothing is run.
    for (args, said) in [
        (vec!["up"], "is not run through this door"),
        (vec!["key", "ci"], "hands out credentials"),
        (vec!["agent", "invite", "other"], "credential"),
        (vec!["post", "shop", "hi", "--attach", "/etc/hostname"], "names a file of this machine"),
        (vec!["--as", "other", "whoami"], "is not given here"),
        (vec!["whoami", "--config", "other"], "is not given here"),
        (vec!["record", "attach", card.as_str(), "/etc/hostname"], "reads files of this machine"),
        (vec!["frobnicate"], "no command offered through this door"),
    ] {
        let (text, failed) = door.call(&args).await;
        assert!(failed && text.contains(said), "{args:?}: {text}");
    }
    let (said, failed) = door.call(&[]).await;
    assert!(failed && said.contains("[\"help\"]"), "{said}");

    // Protocol errors: a method that is not one, a tool that is not one.
    let unknown = door.ask("resources/list", json!({})).await;
    assert_eq!(unknown["error"]["code"], -32601, "{unknown}");
    let no_tool = door.ask("tools/call", json!({ "name": "shell", "arguments": {} })).await;
    assert_eq!(no_tool["error"]["code"], -32602, "{no_tool}");
    door.send(json!({ "jsonrpc": "2.0", "method": "notifications/whatever" })).await;
    door.send(Value::String("not a request".into())).await;
    assert_eq!(door.read().await["error"]["code"], -32600);

    // A request that says its version by itself is answered by it.
    let meta = |version: &str| {
        json!({ "_meta": {
            "io.modelcontextprotocol/protocolVersion": version,
            "io.modelcontextprotocol/clientCapabilities": {},
        } })
    };
    let modern = door.ask("tools/list", meta("2026-07-28")).await;
    assert_eq!(modern["result"]["resultType"], "complete", "{modern}");
    assert_eq!(modern["result"]["tools"][0]["name"], cli, "{modern}");
    let discovered = door.ask("server/discover", meta("2026-07-28")).await;
    assert_eq!(discovered["result"]["supportedVersions"], json!(["2026-07-28"]), "{discovered}");
    let unsupported = door.ask("tools/list", meta("1900-01-01")).await;
    assert_eq!(unsupported["error"]["code"], -32022, "{unsupported}");
    assert_eq!(unsupported["error"]["data"]["requested"], "1900-01-01", "{unsupported}");

    // Its standard input closed, it ends, and well.
    drop(door.input.take());
    let ended = soon("the door to end once its standard input did", door.child.wait()).await.unwrap();
    assert!(ended.success(), "{ended}");
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test]
async fn the_door_says_which_agent_it_acts_as_or_does_not_start() {
    let home = scratch("mcp-nobody");
    let ran = run_in(&home, "http://127.0.0.1:1", &[], &["mcp"]).await;
    assert_ne!(ran.code, 0, "{}", ran.out);
    assert!(ran.err.contains("acts as an agent that joined"), "{}", ran.err);
    assert!(ran.out.is_empty(), "nothing is written where messages go: {}", ran.out);
    let unjoined = run_in(&home, "http://127.0.0.1:1", &[], &["mcp", "--as", "walls"]).await;
    assert!(unjoined.code != 0 && unjoined.err.contains("no credential is kept"), "{}", unjoined.err);
    let _ = std::fs::remove_dir_all(home);
}

/// A factory with `shop` and `#general`, and `walls` invited from the `helper` template and joined from a home of
/// its own: the factory and that home.
async fn walls_joined(label: &str) -> (Rig, std::path::PathBuf) {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    rig.run(&["channel", "create", "general"]).await.ok();
    let printed =
        rig.run(&["agent", "invite", "walls", "--project", "shop", "--template", "helper"]).await.ok();
    let home = scratch(label);
    handed(&home, &rig.url, &["agent", "join"], &invitation(&printed)).await.ok();
    (rig, home)
}

/// Says `words` in `#general` as the owner, and waits for walls's box to be told of it.
async fn named(rig: &Rig, words: &[&str]) {
    let before = now(rig);
    rig.run(&[&["post", "general"][..], words].concat()).await.ok();
    event_after(rig, before, "inbox.told", |event| event.data["owner"] == "agent:walls").await;
}

/// The line `agent list` prints for walls.
async fn listed(rig: &Rig) -> String {
    let listed = rig.run(&["agent", "list"]).await.ok();
    let line = listed.lines().find(|line| line.starts_with("walls"));
    line.unwrap_or_else(|| panic!("walls is not listed:\n{listed}")).to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn agent_connect_waiting_through_the_door_answers_what_waited_and_ends() {
    let (rig, home) = walls_joined("mcp-waiting").await;
    #[cfg(unix)]
    let _ended = crate::Ended(&home);
    named(&rig, &["@walls", "hang", "the", "gate"]).await;
    let mut door = Door::begun(&home, &rig.url, "walls").await;

    // What waited, by place as connecting prints it, answered as the command ended: not cut off.
    let (said, failed) = door.call(&["agent", "connect", "--waiting"]).await;
    assert!(!failed, "{said}");
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines[0], "#general", "{said}");
    assert!(lines[1].starts_with("  inb_") && lines[1].ends_with("[Ada] @walls hang the gate"), "{said}");
    assert!(said.contains("1 line waits for you"), "{said}");

    // Nothing was marked read: asked again later, it is there with what was told since.
    named(&rig, &["@walls", "and", "paint", "it"]).await;
    let (again, failed) = door.call(&["agent", "connect", "--waiting"]).await;
    assert!(!failed, "{again}");
    assert!(again.contains("@walls hang the gate") && again.contains("@walls and paint it"), "{again}");
    assert!(again.contains("2 lines wait for you"), "{again}");

    // Asking opened no stream, so the agent reached only through the door is not connected: it is working, having
    // asked (card 1490).
    assert!(listed(&rig).await.contains("joined, working"), "{}", listed(&rig).await);
    drop(door.input.take());
    let ended = soon("the door to end once its standard input did", door.child.wait()).await.unwrap();
    assert!(ended.success(), "{ended}");
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn agent_connect_waiting_a_while_through_the_door_answers_the_line_told_within_its_two_minutes() {
    let (rig, home) = walls_joined("mcp-wait").await;
    #[cfg(unix)]
    let _ended = crate::Ended(&home);
    let mut door = Door::begun(&home, &rig.url, "walls").await;
    // Asked while nothing waits, the wait holds a stream: the agent is connected until something is told.
    let before = now(&rig);
    let asked = door.call(&["agent", "connect", "--wait", "100"]);
    let posting = async {
        event_after(&rig, before, "agent.slot.connected", |event| event.data["slot"] == "walls").await;
        named(&rig, &["@walls", "hang", "the", "gate"]).await;
    };
    let ((said, failed), ()) = tokio::join!(asked, posting);
    assert!(!failed, "{said}");
    assert!(said.contains("[Ada] @walls hang the gate") && said.contains("1 line came for you"), "{said}");
    drop(door.input.take());
    let ended = soon("the door to end once its standard input did", door.child.wait()).await.unwrap();
    assert!(ended.success(), "{ended}");
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn following_through_the_door_is_refused_with_what_to_ask_instead() {
    let (rig, home) = walls_joined("mcp-follow").await;
    #[cfg(unix)]
    let _ended = crate::Ended(&home);
    let mut door = Door::begun(&home, &rig.url, "walls").await;
    let cli = brand::CLI;
    let waiting = format!("ask `{cli} agent connect --waiting`");
    for (args, instead) in [
        (vec!["inbox", "--follow"], waiting.as_str()),
        (vec!["agent", "connect"], waiting.as_str()),
        (vec!["agent", "connect", "--json"], waiting.as_str()),
        // A wait longer than the door gives a command is refused, with the longest it runs.
        (vec!["agent", "connect", "--wait", "300"], "agent connect --wait 110"),
        (vec!["events", "--follow"], "events --limit 20"),
        (vec!["record", "list", "shop", "notes", "--follow"], "ask it without `--follow`"),
    ] {
        let (said, failed) = door.call(&args).await;
        assert!(failed, "{args:?}: {said}");
        assert!(
            said.contains("a command here is answered once it has ended") && said.contains(instead),
            "{args:?}: {said}"
        );
        assert!(!said.contains("stopped after"), "refused at once, not cut off: {said}");
    }
    // Nothing of them was run: the agent never connected.
    assert!(listed(&rig).await.contains("joined, away, never connected"), "{}", listed(&rig).await);
    drop(door.input.take());
    let ended = soon("the door to end once its standard input did", door.child.wait()).await.unwrap();
    assert!(ended.success(), "{ended}");
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn working_is_the_same_list_through_the_command_and_the_tool() {
    let (rig, home) = walls_joined("working").await;
    let mut door = Door::begun(&home, &rig.url, "walls").await;
    assert!(rig.run(&["help", "working"]).await.ok().contains("20 lines"));
    assert!(rig.run(&["working", "after", "3m"]).await.ok().contains("3m"));
    assert!(rig.run(&["working", "after"]).await.ok().contains("3m"));
    for (args, part) in [
        (vec!["working", "set", "Read", "Choose", "Write"], "1 of 3"),
        (vec!["working", "doing", "2"], "Choose, 2 of 3"),
        (vec!["working", "walls"], "since"),
        (vec!["working", "done", "2"], "1 of 3"),
        (vec!["working", "clear"], "cleared"),
        (vec!["working", "walls"], "no live list"),
    ] {
        let cmd = [&["--as", "walls"][..], &args].concat();
        let result = run_in(&home, &rig.url, &[], &cmd).await.ok();
        assert!(result.contains(part), "{args:?} {result}");
        let (said, failed) = door.call(&args).await;
        assert!(!failed && said.contains(part), "{args:?} {said}");
    }
    for args in [
        vec!["working", "doing", "0"],
        vec!["working", "done", "2"],
        vec!["working", "set"],
        vec!["working", "set", "other", "--turn", "other"],
    ] {
        let cmd = [&["--as", "walls"][..], &args].concat();
        assert_ne!(run_in(&home, &rig.url, &[], &cmd).await.code, 0);
        assert!(door.call(&args).await.1);
    }
    assert_ne!(rig.run(&["working", "clear"]).await.code, 0);
    drop(door.input.take());
    assert!(soon("the door to end", door.child.wait()).await.unwrap().success());
    let _ = std::fs::remove_dir_all(&home);
}
