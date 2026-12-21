//! What a test wrote as a behaviour's text, played as a behaviour of the
//! test's own: a script that decides the text's steps one after another,
//! under their names, with what each was written to be done with.
//!
//! Much of this suite was written when work was a text: a few steps that
//! do the action a test is about, and read what the one before gave
//! (`${steps.add.out.id}`). The program runs no text now. So the rig reads
//! such a text as the manifest of a package is read (the same syntax,
//! `extensions::reading::syntax`), and loads what it says as JavaScript
//! (`POST /api/behaviours`), which the node then applies by name: the
//! actions, their arguments and what they give are what the test was
//! about, and they are done by a behaviour as anything is.
//!
//! What is read: `blueprint`, `params` (each a mapping of `type`,
//! `default`, `required`, or a default alone), `state`, `env`, `durable`,
//! `one_at_a_time`, `steps` (each `do` with `with`, or `call`/`spawn` with
//! `as` and `with`; `when`, `allow_failure`, `timeout`, `retry`, `env`, `device`,
//! `environment`, `labels`, and `for_each`, decided as `each`),
//! `on` (each handler's `event`, `for`, `when`, `turn`, `scope`,
//! `outside`, `at`, and its `steps` or one step written in its place) and
//! `outputs`, `permissions` (what it holds) and `uses`. Steps are done in the order they are written, one at a
//! time. Anything else a text could say (hooks, a handler that fires every so often) is refused, so that a
//! test that rested on it says so and is put right by hand.

use extensions::reading::syntax::{self, Node, Value as Read};
use serde_json::{Map, Value, json};

/// The words of a step or a handler that are read, beside those that say
/// what it does.
const STEP: &[&str] = &[
    "do",
    "with",
    "call",
    "spawn",
    "as",
    "when",
    "allow_failure",
    "timeout",
    "retry",
    "env",
    "environment",
    "labels",
    "for_each",
    "device",
    "description",
    "needs",
];
const HANDLER: &[&str] = &["event", "for", "when", "turn", "scope", "outside", "at", "steps", "description"];
const TOP: &[&str] = &[
    "blueprint",
    "version",
    "description",
    "params",
    "state",
    "env",
    "durable",
    "one_at_a_time",
    "steps",
    "on",
    "outputs",
    "permissions",
    "uses",
];

fn entries(node: &Node) -> Vec<(&str, &Node)> {
    node.as_map()
        .map(|entries| entries.iter().map(|one| (one.key.as_str(), &one.value)).collect())
        .unwrap_or_default()
}

fn refused(where_: &str, known: &[&str], node: &Node) -> Result<(), String> {
    for (key, _) in entries(node) {
        if !known.contains(&key) {
            return Err(format!("{where_} says `{key}`, which a blueprint of the suite's own does not do"));
        }
    }
    Ok(())
}

/// A step as the script reads it, and the actions it does.
fn step(key: &str, node: &Node, does: &mut Vec<String>) -> Result<Value, String> {
    refused(&format!("the step `{key}`"), STEP, node)?;
    let mut step = Map::new();
    for (word, value) in entries(node) {
        step.insert(word.to_string(), value.to_json());
    }
    if let Some(Value::String(action)) = step.get("do") {
        does.push(action.clone());
    }
    Ok(Value::Object(step))
}

fn steps(node: Option<&Node>, does: &mut Vec<String>) -> Result<Value, String> {
    let mut all = Vec::new();
    for (key, one) in node.map(entries).unwrap_or_default() {
        all.push(json!([key, step(key, one, does)?]));
    }
    Ok(Value::Array(all))
}

/// What a text's `uses` attaches: each a name, or a mapping of `blueprint`
/// and `with`.
fn uses(node: Option<&Node>) -> Value {
    let mut all = Vec::new();
    for (key, one) in node.map(entries).unwrap_or_default() {
        let used = one.to_json();
        let (behaviour, with) = match &used {
            Value::String(name) => (name.clone(), json!({})),
            other => (other["blueprint"].as_str().unwrap_or_default().to_string(), other["with"].clone()),
        };
        let with = if with.is_object() { with } else { json!({}) };
        all.push(json!({ "key": key, "blueprint": behaviour, "with": with }));
    }
    Value::Array(all)
}

/// The kind of setting a text's type is.
fn kind_of(said: &Value) -> &'static str {
    match said.as_str().unwrap_or_default() {
        "string" | "text" => "text",
        "integer" | "int" | "number" | "float" => "number",
        "boolean" | "bool" | "flag" => "flag",
        "list" | "array" => "list",
        "object" | "map" | "table" => "table",
        _ => "any",
    }
}

/// What `text` is called, and the script it is played as.
pub fn script(text: &str) -> Result<(String, String), String> {
    let tree =
        syntax::parse(text).map_err(|err| format!("the test's text does not read: {}", err.message))?;
    refused("the test's text", TOP, &tree)?;
    let top: Vec<(&str, &Node)> = entries(&tree);
    let get = |word: &str| top.iter().find(|(key, _)| *key == word).map(|(_, node)| *node);
    let name = match get("blueprint").map(|node| &node.value) {
        Some(Read::Str(name)) => name.clone(),
        _ => return Err("the test's text says no `blueprint`".into()),
    };
    let mut does = Vec::new();
    let main = steps(get("steps"), &mut does)?;
    let mut takes = Vec::new();
    for (param, said) in get("params").map(entries).unwrap_or_default() {
        let mut setting = json!({ "name": param, "kind": "any" });
        match said.as_map() {
            Some(_) => {
                let mut required = false;
                for (word, value) in entries(said) {
                    match word {
                        "type" => setting["kind"] = json!(kind_of(&value.to_json())),
                        "default" => setting["default"] = value.to_json(),
                        "required" => required = value.to_json() == true,
                        "description" => setting["says"] = value.to_json(),
                        "enum" => setting["choices"] = value.to_json(),
                        _ => {}
                    }
                }
                if setting.get("default").is_none() && !required {
                    setting["optional"] = json!(true);
                }
            }
            None => setting["default"] = said.to_json(),
        }
        takes.push(setting);
    }
    let (mut hears, mut handlers) = (Vec::new(), Vec::new());
    for (handler, said) in get("on").map(entries).unwrap_or_default() {
        let words: Vec<(&str, &Node)> = entries(said);
        let word = |w: &str| words.iter().find(|(key, _)| *key == w).map(|(_, node)| node.to_json());
        let inline = words
            .iter()
            .any(|(key, _)| STEP.contains(key) && !HANDLER.contains(key) && *key != "description");
        let mut heard = json!({ "name": handler });
        match (word("event"), word("at")) {
            (Some(topic), _) => heard["on"] = topic,
            (None, Some(at)) => heard["at"] = at,
            _ => return Err(format!("the handler `{handler}` hears no event, and is no blueprint's")),
        }
        for (from, to) in [("for", "where"), ("turn", "turn"), ("scope", "scope"), ("outside", "outside")] {
            if let Some(value) = word(from) {
                heard[to] = value;
            }
        }
        hears.push(heard);
        let flow = if inline {
            let mut own = Map::new();
            for (key, value) in &words {
                if STEP.contains(key) && *key != "when" {
                    own.insert(key.to_string(), value.to_json());
                }
            }
            if let Some(Value::String(action)) = own.get("do") {
                does.push(action.clone());
            }
            json!([[handler, own]])
        } else {
            for (key, _) in &words {
                if !HANDLER.contains(key) {
                    return Err(format!(
                        "the handler `{handler}` says `{key}`, which a blueprint of the suite's own does not do"
                    ));
                }
            }
            steps(words.iter().find(|(key, _)| *key == "steps").map(|(_, node)| *node), &mut does)?
        };
        handlers.push(json!([handler, { "when": word("when"), "steps": flow }]));
    }
    does.retain(|one| !OWN.contains(&one.as_str()) && one != "noop");
    does.sort();
    does.dedup();
    let durable = get("durable").map(Node::to_json) != Some(json!(false));
    let mut meta = json!({
        "name": name,
        "takes": takes,
        "hears": hears,
        "does": does,
        "ends": ["ok"],
        "keeps_nothing": !durable,
        "one_at_a_time": get("one_at_a_time").map(Node::to_json) == Some(json!(true)),
        "env": get("env").map(Node::to_json).unwrap_or(json!({})),
        // What a text listed under `permissions` is what the behaviour holds.
        "holds": get("permissions").map(Node::to_json).unwrap_or(json!([])),
    });
    if let Some(version) = get("version") {
        // A version the text gives itself is the behaviour's.
        meta["version"] = version.to_json();
    }
    if let Some(used) = get("uses") {
        // What a text attached is attached to the behaviour's instance.
        meta["uses"] = uses(Some(used));
    }
    let plan = json!({
        "steps": main,
        "on": handlers,
        "state": get("state").map(Node::to_json).unwrap_or(json!({})),
        "outputs": get("outputs").map(Node::to_json).unwrap_or(json!({})),
    });
    Ok((name, format!("var meta = {meta};\nvar PLAN = {plan};\n{PLAYED}")))
}

/// What a behaviour decides that is the runner's own, and no action.
const OWN: &[&str] =
    &["emit", "set", "keep", "drop", "wait", "start", "call", "stop", "measure", "log", "fail"];

/// What the script does with its plan.
const PLAYED: &str = include_str!("texted.js");
