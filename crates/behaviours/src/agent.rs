//! `std/agent`: one agent, its slot made and kept as its settings say, as
//! the shipped blueprint of the same name does it
//! (`blueprints/std/agent.bp`, version 2), decided in Rust.
//!
//! Its settings are the slot's: a role's agents are each one of these,
//! under the role (`std/role`), and an agent added by hand is one keyed by
//! its name (`api::byhand`). Applied, the agent is brought in and held by
//! the instance, which stops it as it is stopped; applied again with other
//! settings, the agent follows; applied with `leave`, it leaves.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{ACTIVATES_WORDS, Stands, Steps, ended, meta, naming, one_of, takes, wording};

pub const NAME: &str = "std/agent";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "One agent, its slot made and kept as its settings say.";
pub const VERSION: &str = "3";

/// The slot's settings, as the text's params say them.
pub fn settings() -> Vec<behaviour::Setting> {
    let (text, list) = (|default: &str| Some(json!(default)), || Some(json!([])));
    takes(&[
        ("name", "text", None, "What the agent is called: a name of its own in the whole factory."),
        ("role", "text", text(""), "The role it is in: a word, such as `worker`. None, if empty."),
        (
            "rank",
            "int",
            Some(json!(0)),
            "How it is ranked among those of its role, the higher before the lower.",
        ),
        ("instructions", "text", text(""), "What it is told on every turn."),
        ("adapter", "text", text(""), "What runs it; the device's usual, if empty."),
        ("model", "text", text(""), "Which model, where what runs it has a choice."),
        (
            "permission",
            "text",
            text("edit"),
            "Its program's own approval mode, in its words, or `read`, `edit` or `full`, the factory's words for them.",
        ),
        (
            "holds",
            "list",
            list(),
            "What its credential holds, as scopes; if empty, what an agent usually holds, unless `usual` is `off`.",
        ),
        (
            "usual",
            "text",
            text("on"),
            "Whether `holds` left empty means what an agent usually holds (`on`) or nothing (`off`, as for an agent added by hand).",
        ),
        (
            "template",
            "text",
            text(""),
            "The template it was made from, for reading only: nothing follows it. None, if empty.",
        ),
        (
            "wall",
            "text",
            text(""),
            "Whether its program works behind a wall: `on` or `off`. If empty, as it was.",
        ),
        ("reads", "list", list(), "What else its program may read behind its wall. Takes `shell`."),
        ("changes", "list", list(), "What else it may change there. Takes `shell`."),
        ("git", "text", text(""), "What its program may do with the project's repository behind its wall."),
        ("secrets", "list", list(), "The keys its program is handed, `VARIABLE=name`. Takes `secrets:use`."),
        ("signins", "list", list(), "What it draws its sign-in from, in order."),
        (
            "environment",
            "text",
            text(""),
            "The project environment it works under. If empty, the one it was applied under.",
        ),
        ("outlives", "text", text(""), "Whether its program goes on without the daemon: `on` or `off`."),
        ("web", "text", text(""), "Whether its program may use the web unasked: `on` or `off`."),
        (
            "commands",
            "list",
            list(),
            "The commands its program may run unasked under `edit`, each a program and its first words (`npm test`). Takes `shell`.",
        ),
        (
            "steps",
            "text",
            text(""),
            "Whether it is asked to list its steps before it starts: `on` or `off`. On, a sentence more is in what it is told.",
        ),
        (
            "on_stop",
            "text",
            text(""),
            "What stopping it does to what waits for it: `fail`, `keep` (taken when it is added back) or `hand_on` (to another of its role). If empty, as it was; a new one's fails.",
        ),
        (
            "order",
            "text",
            text(""),
            "The order it takes what waits in: `oldest`, `people_first` or `cards_first`. If empty, as it was; a new one's is the oldest first.",
        ),
        (
            "works",
            "text",
            text(""),
            "Where it works being of no project: `own` (its own folder, whatever it is asked about) or `asked` (the project of what each turn is about). If empty, as it was; a new one of no project works where it is asked.",
        ),
        ("joins", "text", text(""), "A channel it is brought into, to listen in; none, if empty."),
        (
            "reports",
            "text",
            text(""),
            "A channel it is in to say there what it is asked there; none, if empty.",
        ),
        (
            "activates",
            "list",
            list(),
            "The blueprints it activates, which decide what it does beyond the hard rules: `usual` for those that ship for every agent, `none` alone for nothing. If empty, the usual.",
        ),
        (
            "leave",
            "text",
            text(""),
            "Whether it leaves: empty, it is brought in; `finish` or `now`, it leaves.",
        ),
    ])
}

pub fn behaviour() -> Stands {
    let settings = one_of(settings(), "leave", &["", "finish", "now"]);
    let settings = access_and_queue(settings);
    let settings = one_of(settings, "usual", &["on", "off"]);
    let settings = one_of(settings, "works", &["", "own", "asked"]);
    let settings = wording(naming(settings, "activates"), "activates", "activates", ACTIVATES_WORDS);
    let mut meta = meta(NAME, VERSION, DESCRIPTION, settings, &["agent.ensure", "agent.stop"], &["agents"]);
    // It holds its slot as long as it stands: kept as it goes, as its text.
    meta.keeps_nothing = false;
    // Called by the agent's name where a person sees its process (card 901).
    meta.process_name = "${params.name}".into();
    Stands { meta, next }
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    match brought(&mut steps) {
        Some(()) => ended(json!({ "name": steps.about("name") })),
        None => steps.answer(),
    }
}

fn brought(steps: &mut Steps) -> Option<()> {
    let leave = steps.text("leave");
    if !leave.is_empty() {
        let with = json!({ "name": steps.about("name"), "idle": leave == "finish" });
        steps.must("left", "agent.stop", with)?;
        return Some(());
    }
    let a = |name: &str| steps.about(name);
    let with = json!({
        "name": a("name"), "role": a("role"), "rank": a("rank"), "instructions": a("instructions"),
        "adapter": a("adapter"), "model": a("model"), "permission_mode": a("permission"), "scopes": a("holds"),
        "usual": a("usual"),
        "wall": a("wall"), "reads": a("reads"), "changes": a("changes"), "git": a("git"),
        "secrets": a("secrets"), "signins": a("signins"), "outlives": a("outlives"), "web": a("web"),
        "commands": a("commands"), "steps": a("steps"), "on_stop": a("on_stop"), "order": a("order"), "works": a("works"), "channel": a("joins"),
        "reports": a("reports"), "environment": a("environment"), "activates": a("activates"),
    });
    steps.must("agent", "agent.ensure", with)?;
    Some(())
}

/// A role offers the same access and queue settings as an individual agent.
pub(crate) fn access_and_queue(mut settings: Vec<behaviour::Setting>) -> Vec<behaviour::Setting> {
    for name in ["wall", "outlives", "web", "steps"] {
        settings = one_of(settings, name, &["", "on", "off"]);
    }
    let settings = one_of(settings, "git", &["", "off", "read", "commit", "write"]);
    let settings = one_of(settings, "on_stop", &["", "fail", "keep", "hand_on"]);
    one_of(settings, "order", &["", "oldest", "people_first", "cards_first"])
}
