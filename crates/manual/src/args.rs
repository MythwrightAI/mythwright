//! Command-line arguments, parsed by hand.
//!
//! The grammar is small (`<words...> [--flag] [--name value]`), so a parser
//! library would cost more to compile than this file is long.
//!
//! A flag is taken only by a command that reads it. What a command reads
//! is noted as it asks (`has`, `value`, `values`), and a flag
//! that was given and never asked for is refused before anything is sent
//! (`Heed::check`, which the client asks before its first request) and,
//! for a command that sends nothing, as it ends: a program from before a
//! switch was answered as though all were well, having done what it was
//! asked without it. So a command reads every flag it takes before it
//! sends anything, and a program built to be tested holds it to that.
//!
//! It came out of `cli`, its one user, when that was at its ceiling, and
//! is offered there under the name it had (`cli`'s `args`).

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Flags that are followed by a value. Anything else starting with `--` is
/// a switch. What one command takes otherwise is in `BY_COMMAND`.
const TAKES_VALUE: &[&str] = &[
    "url",
    "config",
    // A project begun from a brief, its interview, and its git history.
    "brief",
    "blueprint",
    "branch",
    // Extra rounds on a board move, a code block time limit, and the words across every page.
    "give",
    "seconds",
    "banner",
    // The factory's settings of its counts: the folders a build makes, how long a count is fresh, the floor between
    // two (`storage counting --built target,dist --fresh 60 --floor 60`).
    "built",
    "fresh",
    "floor",
    // A clock of twelve hours or of twenty-four (`clock --hours 24h`).
    "hours",
    // The id a project is to have (`project rename --id`).
    "id",
    // How long a grant lasts and how many uses it holds (`grant give`), and the grant a post is made under (`post --grant`).
    "days",
    "uses",
    "ends-when",
    "grant",
    // The template an agent is made from, and what one saved is offered as (`agent add --template`, `agent template save --title`).
    "template",
    "title",
    // What `table column` asks of a column: whether a relation shows on what it names, a dependency's start, a button's press.
    "show-on",
    // A column added as a copy of another (`table columns add --like`).
    "like",
    // What an automation goes by and does, as JSON (`automation add --if … --then …`).
    "if",
    "then",
    // Why a card moved to its board's last column was closed, and the card it duplicates (`board move --closed-as`).
    "closed-as",
    // The commit of a card's branch that was looked at (`board approve --seen`, `board move --seen`).
    "seen",
    // A line in the syntax of issue trackers' search a board's cards are held to (`board <project> --query`).
    "query",
    // A window of a table's rows: how it is sorted, words searched for, the fields each row is handed with, and what
    // is counted of the view (`table rows`, `table counted --figures points:sum`).
    "sort",
    "find",
    "fields",
    "figures",
    // A table's history held to a span and a row (`table activity --until … --record …`).
    "until",
    "record",
    // How many of a service's last lines are read (`services log --tail`), and where a window of a file of this
    // machine ends (`folders read --upto`).
    "tail",
    "upto",
    // What a project's telemetry is held to, and the signal of its captures (`telemetry set`, `telemetry captured`).
    "level",
    "written",
    "received",
    "events",
    "tables",
    "capture",
    "capture-days",
    "capture-bytes",
    "redaction",
    "signal",
    // A theme's colours, its light version's and its look, as JSON (`theme make --colours …`); not `look`, which
    // `agent remove`, `project remove` and `repack` take as a switch.
    "colours",
    "light",
    "looks",
    // What a saved request of the API says (`api save … --method … --check … --sent-as …`); not `--as`, which every
    // command takes.
    "method",
    "check",
    "notes",
    "sent-as",
    // The relation whose rows name a row (`record named <record> --table … --field …`).
    "table",
    "duplicate-of",
    "show-chart",
    "blocked-start",
    "freed",
    "button",
    // What an option of a choice means and its longer name (`table column --describe c=... --option-label c=...`).
    "describe",
    "option-label",
    // A kind of notice: of which events, to whom, in what words, opening what (`inbox kind`).
    "fits",
    "opens",
    "says",
    "whom",
    // A colour and an icon, of a page's icon (`page icon`) and of a board's kind (`board kinds add`), and a kind's description.
    "colour",
    "description",
    "icon",
    // A board's hierarchy of card types, as one of those offered (`board hierarchy --preset`).
    "preset",
    // A page's cover from a picture of its project's library, and how far down it the band shows (`page cover`).
    "library",
    "position",
    // The article a page links to whose words a comment quotes (`record comment --on <quote> --article <url>`).
    "article",
    "line",
    "lines",
    // A visual of a page: the heading of the section it is of, one made before asked for again, and the changes asked (`page visualise`); not `asked`, which `compare` takes as a switch.
    "heading",
    "again",
    "changes",
    // A visual being made, stopped with its agent's turn (`page visualise --stop`).
    "stop",
    // A node selected, of a change asked of a project's designer (`design ask --select <file>#<path>`), and the node a
    // comment is pinned on (`design pin --node`).
    "select",
    "node",
    // The turn whose answer a designer's card is taken up from, and how many more it may be asked (`design recover`).
    "turn",
    "card",
    "retries",
    "workers",
    // How long a way in to a page lasts, in seconds (`serve`, `up`).
    "way-lasts",
    "env",
    "profile",
    "token",
    "data",
    "from",
    "db",
    "listen",
    "note",
    // What is said with an answer to a page's question (`page decide --comment`).
    "comment",
    "attach",
    "out",
    "ui",
    "projects",
    "packages",
    "device",
    "adapter",
    "view",
    "version",
    // The SHA-256 a package's folder or archive is to have (`package add --sha256`).
    "sha256",
    "path",
    "without",
    "project",
    "app",
    "card",
    "environment",
    "workspace",
    "reach",
    // A group a new agent or an invited person is put in (`agent add --group`, `invite --group`).
    "group",
    // Where keys are bound (`keymap set`).
    "context",
    "param",
    "key",
    // Whom an issuer may vouch for, how long a session it opens lasts, and whom a statement it signs is of (`issuer`).
    "vouch",
    "session",
    "subject",
    "body",
    "status",
    "field",
    "channel",
    "model",
    "permission",
    "kind",
    "limit",
    "topics",
    "since",
    // Words a history is held to (`history --words`).
    "words",
    "by",
    "allow",
    "process",
    "label",
    "scope",
    "email",
    "name",
    "password",
    "invite",
    "before",
    "step",
    "grows",
    "against",
    "holds",
    "over",
    "most",
    "least",
    "why",
    "reply-to",
    "mark",
    "thread",
    "label",
    "instructions",
    "command",
    "signin",
    "reads",
    "git",
    "changes",
    "walls",
    // Whether a factory runs programs on its own machine (`up --runs nothing`).
    "runs",
    "for",
    "file",
    "folder",
    "at-once",
    "at",
    "expires",
    "topic",
    "secret",
    "setup",
    "header",
    "prefix",
    "encoding",
    "signed",
    "time-header",
    "time-prefix",
    "within",
    "role",
    // The program an external agent works with (`agent invite`, `agent join`; card 1346).
    "program",
    // How many seconds `agent connect` waits for something told (card 1373).
    "wait",
    "of",
    "way",
    "share",
    "with",
    "often",
    "per",
    "also",
    "goes",
    "lands",
    "keep",
    // How many bytes of what each step received are kept once it has ended (`logs --received-kept`).
    "received-kept",
    // How many times its usual time a step may take before it is said to be stuck (`logs --stuck-after`).
    "stuck-after",
    // For how many days a run stays whole before its steps are packed into its project's archive (`logs --runs-whole`).
    "runs-whole",
    // After how many days a packed run is deleted, through the Trash (`logs --runs-deleted`).
    "runs-deleted",
    "count",
    "prompt",
    "to",
    "member",
    "agent",
    "as",
    "subject",
    "on",
    "after",
    "under",
    "reason",
    "part",
    "why",
    "in",
    // A channel or a page shown under a project by a link, or no longer (`project outline --link-to`, `--unlink`; not `--link`, which `open` takes as a switch).
    "link-to",
    "unlink",
    "rename",
    "set",
    "remove",
    "follows",
    "may",
    "turns",
    // How many of a channel's messages an agent is shown with a new one (`channel limits`).
    "shown",
    "cost",
    "notify",
    "filter",
    "answer",
    // The project taken as the internal one (`part set-up --internal`).
    "internal",
    // What stopping an agent does to what waits for it, and the order it takes that in (`agent add`, `agent stop --queue`).
    "on-stop",
    "order",
    "queue",
    // Where an agent of no project works (`agent add --works own|asked`).
    "works",
    // The blueprints an agent's slot activates (`agent add|set --activates`, card 1204).
    "activates",
    // Who reads the files of a folder of this machine (`folders add --reader`).
    "reader",
    // When a file kept in sync is read again by itself (`connect --when every 1h`).
    "when",
];

/// The flags one command takes otherwise than `TAKES_VALUE` says of every
/// other: the command by each of its words, the flag, and whether it is
/// followed by a value there.
const BY_COMMAND: &[(&[&str], &str, bool)] = &[
    // Storage takes a duration (`storage counting --fresh 60`), and a provider's models are asked for afresh.
    (&["package", "packages", "extension", "extensions"], "fresh", false),
    // A saved request says its check (`api save --check`), and an install only looks.
    (&["install"], "check", false),
    // A kind of notice turned on, or taken away (`inbox kind <kind> --on`, `--remove`), beside the words a comment is
    // on (`record comment --on <quote>`) and a folder removed (`project outline --remove <path>`).
    (&["inbox"], "on", false),
    (&["inbox"], "remove", false),
    // The version a device links in, and the link a window opens at, beside a link printed (`open --link`).
    (&["device", "devices"], "link", true),
    (&["desktop"], "link", true),
];

/// Whether `--name` is followed by a value after the command `command`.
fn takes_value(command: Option<&str>, name: &str) -> bool {
    BY_COMMAND
        .iter()
        .find(|(commands, flag, _)| *flag == name && command.is_some_and(|word| commands.contains(&word)))
        .map_or_else(|| TAKES_VALUE.contains(&name), |(_, _, valued)| *valued)
}

/// The flags every command takes: which daemon, as whom, how it is said,
/// and how many threads this program works on. They are read before the
/// command is (`Client::new`, `serve::workers`), or by the commands that
/// talk to no daemon where they mean something to them. `--env` is the
/// old spelling of `--profile`, and is taken without being said.
/// They are said once, with the rest of what the command line says of
/// itself (`manual`), so that `help --json` says the same.
pub use crate::EVERYWHERE;

#[derive(Debug, Default)]
pub struct Args {
    words: Vec<String>,
    flags: Vec<(String, Option<String>)>,
    heed: Arc<Heed>,
}

/// Which flags the command being run has asked for, and whether it has
/// begun to act on them.
#[derive(Debug, Default)]
pub struct Heed {
    /// The command as it was typed, for the sentence that refuses.
    command: String,
    given: Vec<String>,
    asked: Mutex<BTreeSet<String>>,
    /// Something was sent, or the command began: from here on a flag that
    /// was not asked for already can no longer change what it does.
    begun: AtomicBool,
    refused: Mutex<Option<String>>,
}

impl Args {
    pub fn parse(raw: impl IntoIterator<Item = String>) -> Result<Args, String> {
        let typed: Vec<String> = raw.into_iter().collect();
        let mut args = Args::default();
        let mut given = Vec::new();
        let mut raw = typed.into_iter();
        while let Some(arg) = raw.next() {
            let Some(flag) = arg.strip_prefix("--") else {
                args.words.push(arg);
                continue;
            };
            if flag.is_empty() {
                // `--` ends the flags: the rest is words, whatever it looks like.
                args.words.extend(raw);
                break;
            }
            let (name, inline) = match flag.split_once('=') {
                Some((name, value)) => (name, Some(value.to_string())),
                None => (flag, None),
            };
            let value = match inline {
                Some(value) => Some(value),
                None if takes_value(args.word(0), name) => {
                    Some(raw.next().ok_or_else(|| format!("`--{name}` needs a value"))?)
                }
                None => None,
            };
            if !given.iter().any(|said| said == name) {
                given.push(name.to_string());
            }
            args.flags.push((name.to_string(), value));
        }
        // The command is said by its word and the word after it where that
        // reads as one of its own (`agent add`), and not as a file, a
        // behaviour's name or anything else it is handed (`apply std/board`).
        let word = |word: &&String| word.chars().all(|letter| letter.is_ascii_lowercase() || letter == '-');
        let said: Vec<&str> = args
            .words
            .first()
            .into_iter()
            .chain(args.words.get(1).filter(word))
            .map(String::as_str)
            .collect();
        let command = said.join(" ");
        args.heed = Arc::new(Heed { command, given, ..Heed::default() });
        Ok(args)
    }

    /// What is noted of the flags this command asks for, which whatever
    /// sends for it is handed (`Client::new`).
    pub fn heed(&self) -> Arc<Heed> {
        Arc::clone(&self.heed)
    }

    /// The word at `index`, counting from the command itself.
    pub fn word(&self, index: usize) -> Option<&str> {
        self.words.get(index).map(String::as_str)
    }

    /// The word at `index`, or an error saying what was expected there.
    pub fn need(&self, index: usize, what: &str) -> Result<&str, String> {
        self.word(index).ok_or_else(|| format!("missing {what}"))
    }

    /// Every word from `index` on, joined: for a message or a title typed
    /// without quotes.
    pub fn rest(&self, index: usize) -> String {
        self.words.get(index..).unwrap_or_default().join(" ")
    }

    /// Every word from `index` on, each by itself.
    pub fn words_from(&self, index: usize) -> Vec<String> {
        self.words.get(index..).unwrap_or_default().to_vec()
    }

    pub fn has(&self, name: &str) -> bool {
        self.heed.note(name);
        self.flags.iter().any(|(flag, _)| flag == name)
    }

    /// The value of the last `--name`.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.heed.note(name);
        self.flags.iter().rev().find(|(flag, _)| flag == name).and_then(|(_, value)| value.as_deref())
    }

    /// The values of every `--name`, in order.
    pub fn values(&self, name: &str) -> Vec<&str> {
        self.heed.note(name);
        self.flags.iter().filter(|(flag, _)| flag == name).filter_map(|(_, value)| value.as_deref()).collect()
    }
}

impl Heed {
    /// Notes that the command asked for `--name`. Asked for the first time
    /// once the command has begun, it was asked too late to be refused
    /// where it was given and nobody read it: a program built to be tested
    /// says so, which is the hold on every command reading its flags first.
    fn note(&self, name: &str) {
        let first = self.asked.lock().unwrap_or_else(|held| held.into_inner()).insert(name.to_string());
        if first
            && cfg!(debug_assertions)
            && self.begun.load(Ordering::Relaxed)
            && !EVERYWHERE.contains(&name)
        {
            panic!(
                "`{}` asked for `--{name}` after it had begun: a command reads every flag it takes before it \
                 sends anything, or one that is given is refused as never asked for (crates/cli/src/args.rs)",
                self.named()
            );
        }
    }

    /// Whether every flag given was asked for. Asked before anything is
    /// sent, and from then on the command has begun: what it asks for
    /// afterwards was asked too late. Once it refuses it refuses always,
    /// so that a command that went on past a failure sends nothing more.
    pub fn check(&self) -> Result<(), String> {
        if let Some(refused) = self.refused() {
            return Err(refused);
        }
        let unasked = self.unasked();
        if unasked.is_empty() {
            self.begun.store(true, Ordering::Relaxed);
            return Ok(());
        }
        let refusal = self.refusal(&unasked);
        *self.refused.lock().unwrap_or_else(|held| held.into_inner()) = Some(refusal.clone());
        Err(refusal)
    }

    /// The sentence that refused, where something was refused.
    pub fn refused(&self) -> Option<String> {
        self.refused.lock().unwrap_or_else(|held| held.into_inner()).clone()
    }

    fn unasked(&self) -> Vec<&str> {
        let asked = self.asked.lock().unwrap_or_else(|held| held.into_inner());
        self.given
            .iter()
            .map(String::as_str)
            .filter(|name| !EVERYWHERE.contains(name) && !asked.contains(*name))
            .collect()
    }

    fn refusal(&self, unasked: &[&str]) -> String {
        let flags = |names: &[&str]| names.iter().map(|name| format!("`--{name}`")).collect::<Vec<_>>();
        let said = |names: Vec<String>, and: &str| match names.split_last() {
            Some((last, [])) => last.clone(),
            Some((last, rest)) => format!("{} {and} {last}", rest.join(", ")),
            None => String::new(),
        };
        let everywhere: Vec<&str> = EVERYWHERE.iter().copied().filter(|name| *name != "env").collect();
        let everywhere = said(flags(&everywhere), "and");
        let asked = self.asked.lock().unwrap_or_else(|held| held.into_inner());
        let own: Vec<&str> =
            asked.iter().map(String::as_str).filter(|name| !EVERYWHERE.contains(name)).collect();
        let takes = match own.is_empty() {
            true => format!("it takes only the flags every command takes ({everywhere})"),
            false => format!(
                "it takes {}, besides the flags every command takes ({everywhere})",
                said(flags(&own), "and")
            ),
        };
        let help = match self.command.split(' ').next().filter(|word| !word.is_empty()) {
            Some(word) => format!("`{} help {word}` says what it does", brand::CLI),
            None => format!("`{} help` lists every command", brand::CLI),
        };
        format!(
            "`{}` takes no {}, so nothing was sent: {takes}. {help}",
            self.named(),
            said(flags(unasked), "or")
        )
    }

    /// The command as it was typed, by its first two words.
    fn named(&self) -> String {
        format!("{} {}", brand::CLI, self.command).trim_end().to_string()
    }
}
