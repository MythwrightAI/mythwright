//! What the MCP door (the command line's `mcp`) lets an app run: the commands that
//! act on the factory, as the agent the door was started as, and nothing
//! that acts on this machine or would hand out a credential.
//!
//! It is a list of what is offered rather than of what is not, so that a
//! command added to the program later is not offered to an app's model
//! until somebody has said it acts only on the factory. What the agent may
//! do there is still its slot's to say, as for any command it runs: the
//! door decides only which commands reach the factory at all.
//!
//! Beyond the commands, a few flags and words make this program itself
//! read or write a file of this machine (`--from`, `--out`, `record
//! attach`, ...), or say whom it acts as and where (`--as`, `--url`): those
//! are refused whatever the command, since the door's model is not the
//! person at the machine, and the agent and the factory are the door's own.

use crate::args::Args;

/// The commands an app may run through the door, by the word each is
/// typed as and its other words. Each acts on the factory and nothing
/// else; what the agent's slot holds decides the rest.
const OFFERED: &[&str] = &[
    "help",
    "version",
    "status",
    "whoami",
    "project",
    "projects",
    "git",
    "file",
    "files",
    "design",
    "workspace",
    "workspaces",
    "fleet",
    "apply",
    "processes",
    "process",
    "stop",
    "runs",
    "run",
    "logs",
    "memory",
    "actions",
    "example",
    "examples",
    "channel",
    "channels",
    "bots",
    "read",
    "post",
    "attachment",
    "inbox",
    "to",
    "ask",
    "asked",
    "approve",
    "decline",
    "working",
    "board",
    "record",
    "records",
    "page",
    "pages",
    "follow",
    "unfollow",
    "following",
    "trash",
    "agent",
    "agents",
    "extension",
    "extensions",
    "package",
    "packages",
    "code",
    "part",
    "search",
    "events",
    "emit",
    "api",
    "metrics",
    "compare",
    "comparisons",
    "blueprint",
    "blueprints",
    "services",
    "flag",
    "flags",
    "settings",
    "group",
    "groups",
    "give",
    "keymap",
];

/// Commands that are not offered, with why: said in place of the plain
/// refusal, so that the model can tell the person what to do instead.
const REFUSED: &[(&[&str], &str)] = &[
    (
        &["up", "serve", "down", "open", "repack", "apart"],
        "starts, stops, opens or moves this machine's factory itself",
    ),
    (
        &["profiles", "env", "environments", "profile", "names", "name"],
        "is about the factories on this machine and how they are reached",
    ),
    (&["docs", "store", "credential"], "works on this machine and not in the factory"),
    (&["register", "login", "logout"], "signs this machine in or out"),
    (
        &["key", "keys", "invite", "member", "members"],
        "hands out credentials, says who opens what or changes what the installation is",
    ),
    (
        &["secret", "secrets", "signin", "signins", "caller", "callers", "issuer", "issuers"],
        "reads or sets credentials",
    ),
    (&["device", "devices"], "joins or hands out the devices of a fleet"),
    (&["study"], "is asked at a terminal, a key at a time"),
    (&["mcp"], "is this door itself"),
];

/// Flags that say whom a command acts as and where: the door's own.
const WHO_AND_WHERE: &[&str] = &["as", "token", "url", "config", "profile", "env"];

/// Flags with which this program reads or writes a file of this machine.
const LOCAL_FILES: &[&str] = &["from", "out", "attach", "file", "view"];

/// Whether the door runs the command these words are, and why not where
/// it does not: a sentence for the model to read.
pub fn refused(words: &[String]) -> Option<String> {
    let cli = brand::CLI;
    let args = match Args::parse(words.iter().cloned()) {
        Ok(args) => args,
        Err(why) => return Some(format!("{why}.")),
    };
    let Some(command) = args.word(0) else {
        return Some(format!(
            "No command was given: give its words, as [\"help\"], which lists every command of `{cli}`."
        ));
    };
    let terminal =
        format!("A person runs it in a terminal, if it is wanted; `{cli} help` lists what is offered.");
    if let Some((_, why)) = REFUSED.iter().find(|(names, _)| names.contains(&command)) {
        return Some(format!("`{cli} {command}` is not run through this door: it {why}. {terminal}"));
    }
    if !OFFERED.contains(&command) {
        return Some(format!(
            "`{command}` is no command offered through this door. `{cli} help` lists the commands; those that act \
             on this machine rather than the factory are left out."
        ));
    }
    if let Some(flag) = WHO_AND_WHERE.iter().copied().find(|flag| args.has(flag)) {
        return Some(format!(
            "`--{flag}` is not given here: every command is run as this door's agent, at its factory, and no other."
        ));
    }
    if let Some(flag) = LOCAL_FILES.iter().copied().find(|flag| args.has(flag)) {
        return Some(format!(
            "`--{flag}` names a file of this machine, which this door neither reads nor writes. Give what is to be \
             written as `input`, which the command reads on standard input where it takes `-` or nothing (as \
             `file write` does), or leave it to its own output."
        ));
    }
    let second = args.word(1);
    let local = match (command, second) {
        ("agent" | "agents", Some(word @ ("invite" | "join" | "leave"))) => {
            Some(format!("`agent {word}` hands out, takes or gives up an agent's credential"))
        }
        ("record" | "records", Some("attach")) => {
            Some("`record attach` reads files of this machine".to_string())
        }
        ("blueprint" | "blueprints", Some("load")) => {
            Some("`blueprint load` reads a file of this machine".to_string())
        }
        // A package's folder is read here; one that came with the program
        // is named, and the daemon has it.
        ("extension" | "extensions" | "package" | "packages", Some("add"))
            if args.word(2).is_some_and(|wanted| wanted.contains(['/', '\\', '.'])) =>
        {
            Some("`package add` with a folder reads that folder of this machine".to_string())
        }
        ("design", Some("publish")) if args.has("to") => {
            Some("`design publish --to` writes files of this machine".to_string())
        }
        _ => None,
    };
    if let Some(why) = local {
        return Some(format!("{why}, and is not run through this door. {terminal}"));
    }
    stays(command, second, &args)
}

/// The longest `agent connect --wait` the door runs, in seconds: within the two minutes it gives a command, with room
/// for the program to start and say what came.
pub const DOOR_WAITS_AT_MOST: u64 = 110;

/// A command that stays and prints as things happen, which the door would cut off unanswered at two minutes:
/// refused with what to ask instead, once and again later (card 1157, E5 of `docs/design/external-agents.md`).
fn stays(command: &str, second: Option<&str>, args: &Args) -> Option<String> {
    let cli = brand::CLI;
    let once = "a command here is answered once it has ended";
    let waiting = format!(
        "ask `{cli} agent connect --waiting` for what waits for this door's agent, and again later for what was \
         told since"
    );
    if matches!((command, second), ("agent" | "agents", Some("connect"))) && !args.has("waiting") {
        // A wait that ends within the two minutes is answered (card 1373).
        let seconds = args.value("wait").and_then(|said| said.trim().parse::<u64>().ok());
        if args.has("wait") && seconds.is_some_and(|seconds| seconds <= DOOR_WAITS_AT_MOST) {
            return None;
        }
        let most = DOOR_WAITS_AT_MOST;
        return Some(match args.has("wait") {
            true => format!(
                "`agent connect --wait` here waits at most {most} seconds, since {once} and the door gives a command \
                 two minutes: ask `{cli} agent connect --wait {most}`, and again when it ends."
            ),
            false => format!(
                "`agent connect` stays and prints each line as it is told, and {once}: {waiting}; or ask `{cli} agent \
                 connect --wait {most}`, which ends once something is told or {most} seconds pass."
            ),
        });
    }
    if !args.has("follow") {
        return None;
    }
    Some(match command {
        "events" => format!(
            "`events --follow` never ends, and {once}: ask `{cli} events --limit 20` for what happened last."
        ),
        "inbox" => format!(
            "`inbox --follow` never ends, and {once}: {waiting}, or `{cli} inbox` for every line of the inbox."
        ),
        _ => format!(
            "`{command} --follow` never ends, and {once}: ask it without `--follow`, and again later."
        ),
    })
}
