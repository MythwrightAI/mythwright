//! The fleet's tables, declared: the team (`agents`) and the board's rows
//! (`stages`, `segments`, `actions`), each as `collection.ensure` takes
//! it, word for word what `std/fleet`'s text declared. These are
//! settings: rows that say what exists and who does what, mirrored by the
//! project's settings files (`teams/<project>.toml`, `boards/…`), with
//! nothing worked out here. What each field means is in the text this
//! stands in for (`blueprints/std/fleet.bp`) and `docs/working/fleet.md`.

use serde_json::{Value, json};

/// What every table of the fleet's keeps of each row's history.
fn history(commented: bool) -> Value {
    let mut said = json!({
        "record.created": "{actor} added it",
        "record.updated": "{actor} changed its {changed}",
        "record.asked": "{actor} asked to change its {cells}[: {why}]",
        "record.ask.declined": "{actor} declined a change of it[: {why}]",
        "record.removed": "{actor} took it away",
    });
    if commented {
        said["record.commented"] = json!("{actor} said: {body}");
    }
    said
}

/// What writing `usual` or `none` into an agent's row's `activates` takes: applying what ships for every agent
/// (`agents::reacting::BASE`), which one starts and the other stops.
const USUAL_TAKES: &str = "run:std/agent-reactions";

/// The fleet's choices, offered to whoever fills a cell.
const ROLES: [&str; 3] = ["architect", "worker", "reviewer"];
const PICKS: [&str; 4] = ["first", "turn", "least", "rank"];

/// Who is in the fleet: a row is so many agents of one role.
pub fn agents(project: &Value) -> Value {
    json!({
        "name": "agents",
        "project": project,
        "takes": "agents:write",
        "beside": "board",
        "groups": [
            { "Who they are": ["role", "count", "rank"] },
            { "What they are told": ["prompt", "told", "listens", "plans"] },
            { "What they may ask": ["holds"] },
            { "How their program works": ["permission", "commands", "adapter", "model", "outlives", "web", "steps"] },
            { "How their work waits": ["order", "on_stop"] },
            { "What their program can reach": ["wall", "reads", "changes", "git", "secrets", "signins", "environment"] },
            { "What they activate": ["activates"] },
        ],
        "fields": {
            "title": { "type": "text", "required": true },
            "role": { "type": "text", "suggests": ROLES },
            // As many as a role can bring up of one row's name
            // (`deciding::counted`): more is refused where it is written,
            // not taken and then failed where the fleet is arranged.
            "count": {
                "type": "number", "least": 0, "most": deciding::counted::MOST,
                "beyond": format!(
                    "a row brings up {} agents at most: for more, add another row of the same role, whose \
                     agents work with these as one",
                    deciding::counted::MOST
                ),
            },
            "rank": { "type": "number" },
            "adapter": { "type": "text" },
            "model": { "type": "text" },
            // Its program's own approval mode, in that program's words (`acceptEdits`) or as the factory's word it
            // stands for, which is what the agent is checked against as it is brought up (card 918). Any word but
            // `read` and `edit` may hold it to nothing, so it takes `shell`, as `full` always did.
            "permission": {
                "type": "text", "suggests": ["read", "edit", "full"], "takes": { "full": "shell", "*": "shell" },
                "stands": true,
            },
            "holds": {
                "type": "list",
                "takes": "each",
                "unsaid": ["projects", "channels", "board", "records", "blueprints:read", "agents:read", "fleet:read", "search"],
            },
            "wall": { "type": "choice", "of": ["on", "off"], "takes": { "off": "shell" }, "stands": true },
            "reads": { "type": "list", "takes": "shell", "stands": true },
            "changes": { "type": "list", "takes": "shell", "stands": true },
            "git": { "type": "choice", "of": ["off", "read", "commit", "write"] },
            "secrets": { "type": "list", "takes": "secrets:use", "stands": true },
            "signins": { "type": "list", "takes": "secrets:use", "stands": true },
            "environment": { "type": "text", "takes": "environments:secrets", "stands": true },
            "outlives": { "type": "choice", "of": ["on", "off"], "takes": { "on": "shell" } },
            "web": { "type": "choice", "of": ["on", "off"], "takes": { "on": "shell" } },
            // The commands its program may run unasked under `edit` (card 483): one that runs the project's own code
            // runs whatever an agent wrote there, so naming them takes `shell`, as `full` does.
            "commands": { "type": "list", "takes": "shell", "stands": true },
            "steps": { "type": "choice", "of": ["on", "off"] },
            // What stopping one does to what waits for it, and the order
            // each takes it in (`docs/working/agents.md`, *What waits for an agent*).
            "on_stop": { "type": "choice", "of": ["fail", "keep", "hand_on"] },
            "order": { "type": "choice", "of": ["oldest", "people_first", "cards_first"] },
            // The blueprints each of its agents activates beyond the hard rules (decision 0026): each by its name,
            // `usual` for those that ship for every agent and `none` alone for nothing; empty, the usual. One named is
            // applied as whoever applied the fleet, so writing each takes applying it, of whoever writes it: by its
            // name (`run:<name>`) or any (`blueprints:run`, decision 0034); `usual`, `none` and leaving it empty
            // take applying those that ship for every agent, which they start or stop (std/fleet 37).
            "activates": {
                "type": "list",
                "takes": { "each": "run", "usual": USUAL_TAKES, "none": USUAL_TAKES },
                "unsaid": ["usual"],
                "stands": true,
            },
            "listens": { "type": "flag" },
            "plans": { "type": "flag" },
            "told": { "type": "text" },
            "prompt": { "type": "text" },
        },
        "views": { "agents": { "kind": "table" } },
        "history": history(true),
    })
}

/// What is done with a card: a row is a column, and what the agents of a
/// role do with the cards there.
pub fn stages(project: &Value) -> Value {
    json!({
        "name": "stages",
        "project": project,
        "takes": "agents:write",
        "steers": "agents",
        "beside": "board",
        "about": "column",
        "fields": {
            "title": { "type": "text", "required": true, "takes": "board:write", "stands": true },
            "column": { "type": "text" },
            "does": { "type": "text", "suggests": ["plan", "work", "review"] },
            "role": { "type": "text", "suggests": ROLES },
            "picks": { "type": "choice", "of": PICKS },
            "seats": { "type": "number" },
            "needed": { "type": "number" },
            "seating": { "type": "choice", "of": ["together", "each"] },
            "decides": { "type": "choice", "of": ["enough", "all"] },
            // For a review: whether a seat is never given to the program that worked the card (card 1337), and how
            // long an external agent's seat is waited for (card 1336).
            "another_program": { "type": "flag" },
            "seat_waits": { "type": "text", "suggests": ["1d", "4h"] },
            "next": { "type": "choice", "of": ["first", "last", "priority"] },
            "at_once": { "type": "number" },
            "next_after": { "type": "choice", "of": ["handed", "merged"] },
            "review": { "type": "text", "suggests": ["std/review"] },
            "proposal": { "type": "text", "suggests": ["std/proposal"] },
            "pass": { "type": "text" },
            "fail": { "type": "text" },
            "rounds": { "type": "number" },
            "most": { "type": "number" },
            "merge": { "type": "flag", "takes": { "true": "projects:write" }, "stands": true },
            "by_hand": { "type": "choice", "of": ["leave", "merge"] },
            "merges": { "type": "text", "suggests": ["std/merge-each", "std/merge-train"], "takes": "projects:write" },
            "into": { "type": "text", "takes": "projects:write" },
            "routes": { "type": "text", "suggests": ["std/next-column"] },
            "reroute": { "type": "choice", "of": ["new", "waiting", "unlanded"] },
            "after": { "type": "text", "takes": "shell" },
            "after_fail": { "type": "choice", "of": ["card", "revert"] },
            "size": { "type": "number" },
            "wait": { "type": "text" },
            "gates": { "type": "text", "takes": "shell" },
            "on_fail": { "type": "choice", "of": ["back", "fix"] },
            "fixer": { "type": "text" },
            // How many times at most, where each says nothing: a card
            // given again for being nearly done or out of time, a card
            // gathered onto a branch that moved, a check that never exited
            // begun, a train gathered in one run; and how many files that
            // conflict are named to whoever works a card
            // (`docs/working/fleet.md`, *Limits a stage says*).
            "again_most": { "type": "number" },
            "regather_most": { "type": "number" },
            "rerun_most": { "type": "number" },
            "train_most": { "type": "number" },
            "conflicts_named": { "type": "number" },
            // How a card's branch goes into the project's, what the commit
            // that puts it there says, and what the branch is called, each
            // a template of the card's `${item}` and `${title}`
            // (`docs/working/fleet.md`, *Limits a stage says*).
            "merge_as": { "type": "choice", "of": ["merge", "squash", "rebase"], "takes": "projects:write" },
            "message": { "type": "text", "suggests": ["${item}: ${title}"] },
            "branch": { "type": "text", "suggests": ["lane/${item}"] },
            "in_flight": { "type": "choice", "of": ["finish", "restart"] },
            "reports": { "type": "choice", "of": ["trouble", "verdicts"] },
            "after_restart": { "type": "choice", "of": ["again", "leave"] },
            "restarts": { "type": "number" },
            "refused_means": { "type": "choice", "of": ["note", "blocked"] },
            // Where what a worker asks or reports for a person goes
            // (`deciding::asks`): a card may say each for itself.
            "asks_first": { "type": "choice", "of": ["card", "channel"] },
            "asks_wait": { "type": "text", "suggests": ["1h", "never"] },
            "asks_then": { "type": "choice", "of": ["channel", "nowhere"] },
            "asks_lead": { "type": "choice", "of": ["on", "off"] },
            "moved_away": { "type": "choice", "of": ["stop", "finish"] },
            // The rule the row is, as people see it (`deciding::rules`):
            // who moves its cards on, whether it is paused, and who a card
            // it takes is given to.
            "driven": { "type": "text", "suggests": deciding::rules::DRIVEN_WORDS },
            "paused": { "type": "flag" },
            "gives": { "type": "choice", "of": deciding::rules::GIVES_WORDS },
            "gives_to": { "type": "list" },
            // Which cards the stage is for, in the words `gives_to` fits a card by
            // (`deciding::passing`, card 1145): a card it is not for passes through.
            "only": { "type": "list" },
            "skip": { "type": "list" },
            "finish": { "type": "list" },
            "later": { "type": "list" },
            "lasts": { "type": "text" },
        },
        "views": { "stages": { "kind": "table" } },
        "history": history(true),
    })
}

/// What more is done with a card where it is: a row is one small thing,
/// the stage whose list it is in, and where in that list.
pub fn segments(project: &Value) -> Value {
    json!({
        "name": "segments",
        "project": project,
        "takes": "agents:write",
        "steers": "agents",
        "beside": "board",
        "fields": {
            "title": { "type": "text", "required": true },
            "stage": { "type": "text" },
            "order": { "type": "number" },
            "does": { "type": "text", "suggests": ["std/run", "std/tests"] },
            "role": { "type": "text" },
            "picks": { "type": "choice", "of": PICKS },
            "seats": { "type": "number" },
            "needed": { "type": "number" },
            "ends": { "type": "list" },
            "yes": { "type": "text" },
            "no": { "type": "text" },
            "rounds": { "type": "number" },
            "command": { "type": "text", "takes": "shell", "stands": true },
            "with": { "type": "list", "takes": ["shell", "secrets:use"], "stands": true },
            "record_to": { "type": "text", "takes": "shell", "stands": true, "suggests": ["test-runs"] },
            "warn_after": { "type": "text", "suggests": ["20m"] },
            // How long the command may run before it is stopped, and how many cards run it at once (a pool's
            // places), for a gate that runs the project's tests (`std/tests`).
            "stop_after": { "type": "text", "suggests": ["1h"] },
            "at_once": { "type": "number", "least": 0 },
            // How many characters of the end of what a failing command
            // printed its card goes back with, and how many times at most
            // its turn is given again for being nearly done.
            "tail": { "type": "number" },
            "again_most": { "type": "number" },
            "item": { "type": "text" },
            "labelled": { "type": "text" },
            "part_of": { "type": "text" },
            // The kind of parent to finish with its last part. Empty leaves it alone.
            "finish_parts": { "type": "text", "takes": "board:write", "stands": true },
            // A row that is a gate guards a column (`typed::guards`): a card is taken from before it to it or past
            // it only by its stage's list gone through to its end, by whoever `who` names, or closed for a reason
            // `closes` names; `because` is said with it, and `refused` is what a move it holds is told. Each is the
            // row's to say: nothing names a column.
            "guards": { "type": "text" },
            "who": { "type": "list" },
            "closes": { "type": "list" },
            "because": { "type": "text" },
            "refused": { "type": "text" },
            // What a card must have written on it to come into that column, whoever moves it: its fields, each by its
            // name, with the least number of characters after a colon where there is one. A row that says this, and no
            // stage and nobody in `who`, refuses nothing else.
            "requires": { "type": "list" },
            // Turned on, what a card is refused for is told to whoever moved it and kept from its comments.
            "unsaid": { "type": "flag" },
            // What the project's conductor runs to check a card that went past it, as itself, and where such a
            // card is put back (`std/ready`): naming a blueprint to run takes applying any.
            "ready": { "type": "text", "takes": "blueprints:run", "suggests": ["std/ready"] },
            "back_to": { "type": "text" },
        },
        "views": { "segments": { "kind": "table" } },
        "history": history(true),
    })
}

/// What is pressed on a card in a column, as a button.
pub fn actions(project: &Value) -> Value {
    json!({
        "name": "actions",
        "project": project,
        "model": "action",
        "takes": "agents:write",
        "beside": "board",
        "about": "column",
        "fields": {
            "title": { "type": "text", "required": true },
            "name": { "type": "text" },
            "column": { "type": "text" },
            "who": { "type": "choice", "of": ["anyone", "person"] },
            "scope": { "type": "text" },
            "holds": { "type": "flag" },
            "again": { "type": "flag" },
            "says": { "type": "text" },
        },
        "views": { "actions": { "kind": "table" } },
        "history": history(false),
    })
}

/// Who is in the fleet when it is first made: the rows the project's
/// `agents` starts with, and what is done with a card.
pub fn first_agents() -> Value {
    json!([
        {
            "title": "architect", "role": "architect", "count": 1, "wall": "on", "listens": true, "plans": true,
            "told": "You are an architect of this project. People talk changes over with you in its channel, and you plan them; you do not make them yourself. Ask what you need to know before you plan. Where a change would time, record, schedule, check or automate something, plan it with what the factory's own command already does (`measure`, `emit` with a pipeline that fills a table, the project's blueprints and their triggers, `page`, `api`); plan a script only where it cannot, and say so. `measure` follows the slot’s command rules. Ask a person on the card for any refused command.",
        },
        {
            "title": "worker", "role": "worker", "count": 1, "wall": "on", "permission": "edit",
            "told": "You work the cards of this project's board, one at a time. Do what the card asks and no more, and say plainly what you did and what is left.",
        },
        {
            "title": "reviewer", "role": "reviewer", "count": 0, "wall": "on", "permission": "read",
            "told": "You look over work others did on the cards of this project's board. You change nothing yourself. You say what is wrong exactly enough for whoever did the work to put it right, or that nothing is.",
        },
    ])
}

/// What is done with a card when the fleet is first made.
pub fn first_stages() -> Value {
    json!([
        { "title": "work", "column": "ready", "does": "work", "role": "worker", "pass": "review" },
        {
            "title": "review", "column": "review", "does": "review", "role": "reviewer", "pass": "done",
            "fail": "doing", "rounds": 2, "merge": true, "in_flight": "finish",
        },
    ])
}

/// The gate a fleet lays in where its project names a test command (`tests` of `std/fleet`): the project's tests
/// run where cards are worked once the work is kept (`std/tests` at 25, between keeping at 20 and sending at 30), and
/// nothing goes on to `review` unless they passed, kept in `test-runs`. A failing card goes back to whoever worked it
/// (the owner's default, 2026-12-15: "tests must be passing", with the output), twice at most, then is left for a
/// person; closing it as not planned or a duplicate passes. Every cell a setting: the fleet's `gate` stands in for
/// all of it.
pub fn first_gate() -> Value {
    json!([
        {
            "title": "Tests", "stage": "work", "order": 25, "does": "std/tests", "guards": "review",
            "closes": ["not-planned", "duplicate"], "record_to": "test-runs", "rounds": 2, "stop_after": "1h",
            "at_once": 1,
        },
    ])
}

/// What a new project asks of cards entering Ready and which parents finish with their parts.
pub fn first_segments() -> Value {
    json!([
        {
            "title": "Details", "guards": "ready", "requires": ["body"], "closes": ["not-planned", "duplicate"],
            "because": "whoever works it goes by what it says",
        },
        { "title": "Finish epics", "finish_parts": "Epic" },
    ])
}

/// `rows` of a gate, each that says no command given `command`: the project's test command, said once.
pub fn gated(rows: &Value, command: &str) -> Value {
    let mut rows = rows.as_array().cloned().unwrap_or_default();
    for row in &mut rows {
        let said = row.get("command").and_then(Value::as_str).is_some_and(|said| !said.trim().is_empty());
        if let (false, Some(cells)) = (said, row.as_object_mut()) {
            cells.insert("command".into(), json!(command.trim()));
        }
    }
    Value::Array(rows)
}

/// A table a behaviour that ships declares, as [`declared`] lists it.
pub struct Declared {
    /// The behaviour that declares it, by name.
    pub behaviour: &'static str,
    /// The table.
    pub name: &'static str,
    /// Its fields, as `collection.ensure` takes them.
    pub fields: Value,
    /// What it keeps of each row's history, and in what words.
    pub history: Value,
}

/// Each table a behaviour that ships declares and a project keeps, by
/// the behaviour that declares it, with the fields and the words of its
/// history it declares now: what such a table made by an earlier version
/// is given of them as the daemon starts, where it lacks them
/// (`setup::grown`). A table is the fleet's, or the board's, where the
/// instance that declared it runs that behaviour; one somebody else
/// declared under the same name is not.
pub fn declared() -> Vec<Declared> {
    let fleet = |name: &'static str, table: Value| Declared {
        behaviour: crate::fleet::NAME,
        name,
        fields: table["fields"].clone(),
        history: table["history"].clone(),
    };
    vec![
        Declared {
            behaviour: crate::board::NAME,
            name: "board",
            fields: crate::board::fields(json!(crate::board::COLUMNS)),
            history: crate::board::history(),
        },
        Declared {
            behaviour: crate::board::NAME,
            name: crate::board::KINDS,
            fields: crate::board::kind_fields(),
            history: crate::board::kinds_table()["history"].clone(),
        },
        Declared {
            behaviour: crate::board::NAME,
            name: crate::board::RELEASES,
            fields: crate::board::release_fields(),
            history: crate::board::releases_table()["history"].clone(),
        },
        fleet("agents", agents(&Value::Null)),
        fleet("stages", stages(&Value::Null)),
        fleet("segments", segments(&Value::Null)),
        fleet("actions", actions(&Value::Null)),
    ]
}
