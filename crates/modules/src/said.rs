//! What a loaded behaviour says of itself, read and checked as it is
//! loaded, and the words a kind of kept text goes by.
//!
//! A behaviour of the program's own gives its meta as a value; one loaded
//! gives it as JSON (a script's `var meta`, a module's `meta` export),
//! which is read here into `behaviour::Meta` with every way it can be
//! wrong said in a sentence: its name, the kinds of its settings and that
//! every default fits, that what it hears is plain equalities, that its
//! outcomes and actions are names. Whether each action it may decide is
//! one of the registry's is for whoever runs it, which knows them.

use std::collections::BTreeMap;

use behaviour::{Kind, Meta};
use serde_json::{Value, json};

/// The most characters a behaviour's name, or a version's, may have.
pub const MOST_NAME: usize = 80;

/// The kinds a setting may be.
pub const SETTING_KINDS: &[&str] = &["text", "number", "flag", "list", "table", "any"];

/// Whose events what it hears may be: its own project's (where nothing
/// is said), every project's, its own and its children's, those of
/// what it is attached to, or those of its tree: whatever was started
/// under the same root as it was.
pub const SCOPES: &[&str] = &["project", "fleet", "own", "target", "tree"];

/// What a meta may say.
const FIELDS: &[&str] = &[
    "name",
    "version",
    "description",
    "takes",
    "hears",
    "does",
    "ends",
    "words",
    "cases",
    "holds",
    "requires",
    "says",
    "starts",
    "one_at_a_time",
    "stops",
    "held",
    "goes_on",
    "keeps_nothing",
    "env",
    "on_fail",
    "takes_more",
    "uses",
    "carried",
    "asked_as_carried",
    "labels",
    "process_name",
    "steps",
];

/// What a run begun by asking on a timer hears: the answer, as it changed.
const POLLED: &str = "poll.changed";

/// The word a kind is kept and said by.
pub fn kind_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Script => "script",
        Kind::TypeScript => "typescript",
        Kind::Module => "module",
    }
}

/// The kind a word says, or the sentence that names those there are.
pub fn kind_of(word: &str) -> Result<Kind, String> {
    match word {
        "script" | "js" | "javascript" => Ok(Kind::Script),
        "typescript" | "ts" => Ok(Kind::TypeScript),
        "module" | "wat" | "wasm" => Ok(Kind::Module),
        other => {
            Err(format!("`{other}` is no kind of blueprint; a blueprint is a script, typescript or a module"))
        }
    }
}

/// The kind a file's name says by its ending, where it says one.
pub fn kind_of_file(name: &str) -> Option<Kind> {
    let ending = name.rsplit_once('.')?.1.to_ascii_lowercase();
    match ending.as_str() {
        "js" | "mjs" => Some(Kind::Script),
        "ts" | "mts" => Some(Kind::TypeScript),
        "wat" => Some(Kind::Module),
        _ => None,
    }
}

fn name_of(what: &str, value: &Value) -> Result<String, String> {
    let Some(text) = value.as_str() else {
        return Err(format!("its {what} is {value}, where it is a name"));
    };
    if text.is_empty() || text.chars().count() > MOST_NAME || text.chars().any(char::is_whitespace) {
        return Err(format!(
            "its {what} `{text}` is not a name: one is 1 to {MOST_NAME} characters, with no space"
        ));
    }
    Ok(text.to_string())
}

fn names(what: &str, value: Option<&Value>) -> Result<Vec<String>, String> {
    match value {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(all)) => {
            let mut found: Vec<String> = Vec::new();
            for one in all {
                let name = name_of(what, one)?;
                if found.contains(&name) {
                    return Err(format!("it names `{name}` twice in its {what}s"));
                }
                found.push(name);
            }
            Ok(found)
        }
        Some(other) => Err(format!("its {what}s are {other}, where they are a list of names")),
    }
}

/// What whoever applies it must hold (`requires`): scopes the system checks, none held only while elevated.
fn required(value: Option<&Value>) -> Result<Vec<String>, String> {
    let said = names("required scope", value)?;
    match said.iter().find(|scope| !behaviour::requires_well(scope)) {
        Some(wrong) => Err(behaviour::requires_wrong(wrong)),
        None => Ok(said),
    }
}

/// The topics it says itself (`says`): each written out, and none only the system says. Read so that a copy of what
/// ships can be loaded with all that one says of itself; it gives a loaded one nothing (`Meta::says`).
fn says(value: Option<&Value>) -> Result<Vec<String>, String> {
    let said = names("topic", value)?;
    let own =
        |topic: &str| !behaviour::RESERVED_TOPICS.contains(&topic.split('.').next().unwrap_or_default());
    match said.iter().find(|topic| !behaviour::is_topic(topic) || !own(topic)) {
        Some(wrong) => Err(format!(
            "it says the topic `{wrong}`, which is none of a blueprint's own: each of `says` is a topic written out, \
             lowercase words joined by dots, in no namespace only the system publishes under"
        )),
        None => Ok(said),
    }
}

/// The blueprints it starts itself (`starts`), each named with no version; read as [`says`] is.
fn starts(value: Option<&Value>) -> Result<Vec<String>, String> {
    let said = names("blueprint started", value)?;
    match said.iter().find(|name| name.contains(['@', '*'])) {
        Some(wrong) => {
            Err(format!("it starts `{wrong}`: each of `starts` is one blueprint's name, with no version"))
        }
        None => Ok(said),
    }
}

/// The actions a meta may decide, and of them those it uses only where they are here, written with a `?` after
/// (`"code.run?"`): a mark on the name keeps `does` a list of names wherever it is read or written, where a mapping
/// for one would make every reader of a meta read two shapes.
fn actions(value: Option<&Value>) -> Result<(Vec<String>, Vec<String>), String> {
    let (mut does, mut optional) = (Vec::new(), Vec::new());
    for named in names("action", value)? {
        let name = named.strip_suffix('?').unwrap_or(&named).to_string();
        if name.is_empty() || name.ends_with('?') {
            return Err(format!(
                "its action `{named}` is not a name: one it uses only where it is ends in one `?`"
            ));
        }
        if does.contains(&name) {
            return Err(format!("it names `{name}` twice in its actions"));
        }
        if name != named {
            optional.push(name.clone());
        }
        does.push(name);
    }
    Ok((does, optional))
}

fn list<'a>(what: &str, value: Option<&'a Value>) -> Result<&'a [Value], String> {
    match value {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(all)) => Ok(all),
        Some(other) => Err(format!("its `{what}` is {other}, where it is a list")),
    }
}

/// Whether `value` is a setting of the kind `kind` may have.
fn fits(kind: &str, value: &Value) -> bool {
    matches!(
        (kind, value),
        (_, Value::Null)
            | ("any", _)
            | ("text", Value::String(_))
            | ("table", Value::Object(_))
            | ("number", Value::Number(_))
            | ("flag", Value::Bool(_))
            | ("list", Value::Array(_))
    )
}

/// A kind of setting with its article: `a text`, `an int`.
fn a(kind: &str) -> String {
    match kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
        true => format!("an {kind}"),
        false => format!("a {kind}"),
    }
}

fn setting(value: &Value) -> Result<Value, String> {
    let name = name_of("setting's name", &value["name"])?;
    let kind = value["kind"].as_str().unwrap_or("text");
    // A kind a behaviour that ships says of a setting (`int`, `duration`)
    // is one too, so that one written from what it says of itself says the same.
    let typed = behaviour::ValueType::parse(kind).filter(|_| !SETTING_KINDS.contains(&kind));
    if !SETTING_KINDS.contains(&kind) && typed.is_none() {
        return Err(format!(
            "its setting `{name}` is of the kind `{kind}`, which is none; one is {}",
            SETTING_KINDS.join(", ")
        ));
    }
    let default = value.get("default").cloned().unwrap_or(Value::Null);
    // What fits it: the kind a script says of its own, or the runner's type.
    let fitting = |value: &Value| match typed {
        Some(typed) => value.is_null() || typed.accepts(value),
        None => fits(kind, value),
    };
    if !fitting(&default) {
        return Err(format!("its setting `{name}` is {} and its default {default} is not one", a(kind)));
    }
    // The values it may be, where it says it is one of a few.
    let choices = match value.get("choices") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(choices)) => choices.clone(),
        Some(other) => {
            return Err(format!("its setting `{name}` may be {other}, where that is a list of values"));
        }
    };
    let sentence =
        value.get("sentence").or_else(|| value.get("says")).and_then(Value::as_str).unwrap_or_default();
    // What a person reads it as where it is asked, in words; its name where it says none (card 1572).
    let label = match value.get("label") {
        None | Some(Value::Null) => "",
        Some(Value::String(label)) => label.trim(),
        Some(other) => {
            return Err(format!("its setting `{name}` is labelled {other}, where that is a few words"));
        }
    };
    // One with no default must be said, unless it says it need not be.
    let optional = value.get("optional").and_then(Value::as_bool).unwrap_or(false);
    // Each of the values it may be is one of its kind, and so is its default.
    if let Some(wrong) = choices.iter().find(|choice| choice.is_null() || !fitting(choice)) {
        return Err(format!(
            "its setting `{name}` is {} and one of its choices, {wrong}, is not one",
            a(kind)
        ));
    }
    if !default.is_null() && !choices.is_empty() && !choices.contains(&default) {
        return Err(format!(
            "its setting `{name}` may be one of its choices only, and its default {default} is none"
        ));
    }
    // What it names, where it says it names something there is (`offers: "blueprints"`, card 1865).
    let offers = match value.get("offers") {
        None | Some(Value::Null) => None,
        Some(Value::String(offers)) if behaviour::OFFERS.contains(&offers.as_str()) => Some(offers.as_str()),
        Some(other) => {
            return Err(format!(
                "its setting `{name}` offers {other}, which is none; one is {}",
                behaviour::OFFERS.join(", ")
            ));
        }
    };
    // The cells of a row it is handed that name some (`offers_in: ["does"]`, card 1892).
    let cells = value.get("offers_in").cloned().unwrap_or(Value::Null);
    let offers_in: Vec<String> = match cells {
        Value::Null => Vec::new(),
        cells => serde_json::from_value(cells.clone()).map_err(|_| {
            format!("its setting `{name}` offers in {cells}, where that is a list of a row's cells, by name")
        })?,
    };
    // And the words said there for something else, by the setting or the cell (`words: { does: ["work"] }`).
    let words = value.get("words").cloned().unwrap_or(Value::Null);
    let words: BTreeMap<String, Vec<String>> = match words {
        Value::Null => BTreeMap::new(),
        words => serde_json::from_value(words.clone()).map_err(|_| {
            format!(
                "its setting `{name}` has the words {words}, where those are a list for itself or for a row's cell, \
                 each by its name"
            )
        })?,
    };
    let default = if default.is_null() { None } else { Some(default) };
    Ok(json!({
        "name": name, "kind": kind, "default": default, "sentence": sentence, "optional": optional,
        "choices": choices, "label": label, "offers": offers, "offers_in": offers_in, "words": words,
    }))
}

fn hears(value: &Value) -> Result<Value, String> {
    // What is heard at a time of day says the time, and no topic.
    let at = match value.get("at") {
        None | Some(Value::Null) => None,
        Some(Value::String(at)) if !at.trim().is_empty() => Some(at.clone()),
        Some(other) => return Err(format!("it hears at {other}, where that is a time of day with its zone")),
    };
    // What is heard by asking on a timer says what it asks, and no topic.
    let asks = value.get("poll").is_some_and(|poll| !poll.is_null());
    let on = match (&at, value.get("on")) {
        (None, None | Some(Value::Null)) if asks => POLLED.to_string(),
        (Some(at), None | Some(Value::Null)) => format!("at {at}"),
        (Some(at), Some(Value::String(on))) if on.is_empty() => format!("at {at}"),
        _ => name_of("topic heard", &value["on"])?,
    };
    let held = match value.get("where") {
        None | Some(Value::Null) => serde_json::Map::new(),
        Some(Value::Object(fields)) => fields.clone(),
        Some(other) => {
            return Err(format!(
                "what it hears of `{on}` is held to {other}, where that is fields and values"
            ));
        }
    };
    if let Some((field, to)) = held.iter().find(|(_, to)| to.is_object() || to.is_array()) {
        return Err(format!(
            "what it hears of `{on}` holds `{field}` to {to}: a field is held only equal to one plain value"
        ));
    }
    let turn = match value.get("turn") {
        None | Some(Value::Null) => None,
        Some(turn) => Some(name_of("turn", turn)?),
    };
    let scope = match value.get("scope") {
        None | Some(Value::Null) => None,
        Some(Value::String(scope)) if SCOPES.contains(&scope.as_str()) => Some(scope.as_str()),
        Some(other) => {
            return Err(format!(
                "what it hears of `{on}` is heard in the scope {other}, which is none; one is {}",
                SCOPES.join(", ")
            ));
        }
    };
    let outside = value.get("outside").and_then(Value::as_bool).unwrap_or(false);
    // Nothing outside is of its tree: said both, it would hear nothing, and say so to nobody.
    if outside && scope == Some("tree") {
        return Err(format!(
            "what it hears of `{on}` is said from outside (`outside: true`) and heard only of its own tree \
             (`scope: tree`), and nothing said from outside is of its tree: say one of the two"
        ));
    }
    // What its handler is called, where it says (a text's handler's name).
    let name = match value.get("name") {
        None | Some(Value::Null) => None,
        Some(name) => Some(name_of("handler's name", name)?),
    };
    let on = if at.is_some() { String::new() } else { on };
    let poll = match value.get("poll") {
        None | Some(Value::Null) => None,
        Some(poll) => Some(polled(&on, poll)?),
    };
    // A condition of its settings under which it is paused, keeping its place (`params.paused`), read as it would be.
    let paused = match value.get("paused") {
        None | Some(Value::Null) => None,
        Some(Value::String(paused)) if !paused.trim().is_empty() => {
            runs::holes::Cond::parse(paused).map_err(|unread| {
                format!("what it hears of `{on}` is paused by `{paused}`, which cannot be read: {unread}")
            })?;
            Some(paused.clone())
        }
        Some(other) => {
            return Err(format!(
                "what it hears of `{on}` is paused by {other}, where that is a condition of its settings, as \
                 `params.paused`"
            ));
        }
    };
    Ok(json!({
        "on": on, "at": at, "where": held, "turn": turn, "scope": scope, "outside": outside, "name": name,
        "poll": poll, "paused": paused,
    }))
}

/// What a behaviour asks on a timer to hear something that cannot say.
fn polled(on: &str, value: &Value) -> Result<Value, String> {
    let every = value.get("every").and_then(Value::as_str).unwrap_or_default();
    let digits = every.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 || !["s", "m", "h"].contains(&&every[digits..]) {
        return Err(format!(
            "what it asks to hear `{on}` says `every` {}, where that is how often, as `1m`",
            value["every"]
        ));
    }
    let does = name_of("action it asks on a timer", &value["do"])?;
    let with = match value.get("with") {
        None | Some(Value::Null) => json!({}),
        Some(with) if with.is_object() => with.clone(),
        Some(other) => {
            return Err(format!(
                "what it asks of `{does}` on a timer is asked with {other}, where that is fields and values"
            ));
        }
    };
    Ok(json!({ "every": every, "do": does, "with": with }))
}

fn stop(value: &Value) -> Result<Value, String> {
    let does = name_of("action done as it stops", &value["do"])?;
    let with = match value.get("with") {
        None | Some(Value::Null) => json!({}),
        Some(with) if with.is_object() => with.clone(),
        Some(other) => {
            return Err(format!(
                "what it does of `{does}` as it stops is done with {other}, where that is fields and values"
            ));
        }
    };
    Ok(json!({ "do": does, "with": with }))
}

/// What is done as a run of it fails: an action it may decide, with what
/// it is done with, as a Rust behaviour's `on_fail` says it.
fn on_fail(value: &Value, does: &[String]) -> Result<Value, String> {
    let action = name_of("action done as a run of it fails", &value["do"])?;
    if !does.contains(&action) && !behaviour::OWN.contains(&action.as_str()) {
        return Err(format!(
            "it is to `{action}` as a run of it fails, which is not among what it may decide"
        ));
    }
    let with = match value.get("with") {
        None | Some(Value::Null) => json!({}),
        Some(with) if with.is_object() => with.clone(),
        Some(other) => {
            return Err(format!(
                "what it does of `{action}` as a run of it fails is done with {other}, where that is fields and values"
            ));
        }
    };
    Ok(json!({ "do": action, "with": with }))
}

fn case(nth: usize, value: &Value) -> Result<Value, String> {
    let (Some(view), Some(answer)) = (value.get("view"), value.get("answer")) else {
        return Err(format!("its case {} has no `view` and `answer`, which every case has", nth + 1));
    };
    let name = value["name"].as_str().unwrap_or_default();
    Ok(json!({ "name": name, "view": view, "answer": answer }))
}

/// What every step is run with in its environment: each name a text, or a
/// secret named (`{ "secret": "${params.key}" }`).
fn environment(value: Option<&Value>) -> Result<Value, String> {
    let fields = match value {
        None | Some(Value::Null) => return Ok(json!({})),
        Some(Value::Object(fields)) => fields,
        Some(other) => return Err(format!("its `env` is {other}, where it is names and what each is")),
    };
    for (name, is) in fields {
        let secret =
            is.as_object().is_some_and(|is| is.len() == 1 && is.get("secret").is_some_and(Value::is_string));
        if !is.is_string() && !secret {
            return Err(format!(
                "its `env` says `{name}` is {is}, where that is a text or a secret named as {{ \"secret\": \"…\" }}"
            ));
        }
    }
    Ok(Value::Object(fields.clone()))
}

/// What is attached to its instance (`uses`): each a `key` of its own, the
/// behaviour started beside it, and what that is handed.
fn attached(value: Option<&Value>) -> Result<Value, String> {
    let mut keys = std::collections::BTreeSet::new();
    let mut read = Vec::new();
    for one in list("uses", value)? {
        let key = name_of("key of what it uses", &one["key"])?;
        let behaviour = name_of("blueprint it uses", &one["blueprint"])?;
        let with = match one.get("with") {
            None | Some(Value::Null) => json!({}),
            Some(Value::Object(with)) => Value::Object(with.clone()),
            Some(other) => {
                return Err(format!("what it hands `{behaviour}` is {other}, where it is settings"));
            }
        };
        if !keys.insert(key.clone()) {
            return Err(format!("it uses two things under the key `{key}`"));
        }
        read.push(json!({ "key": key, "blueprint": behaviour, "with": with }));
    }
    Ok(Value::Array(read))
}

/// What a meta says in a sentence, where it says one.
fn sentence(what: &str, value: Option<&Value>) -> Result<String, String> {
    match value {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(said)) => Ok(said.trim().to_string()),
        Some(other) => Err(format!("its `{what}` is {other}, where it is a sentence")),
    }
}

/// Whether a meta says something is so, where it says.
fn flag(what: &str, value: Option<&Value>) -> Result<bool, String> {
    match value {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(said)) => Ok(*said),
        Some(other) => Err(format!("its `{what}` is {other}, where it is `true` or `false`")),
    }
}

/// A meta as a loaded behaviour gives it, or the sentence that refuses it.
/// A version it does not say is left empty, for whoever loads it to say.
pub fn meta(value: &Value) -> Result<Meta, String> {
    let Some(fields) = value.as_object() else {
        return Err(format!("its meta is {value}, where it is an object that says its name"));
    };
    if let Some(field) = fields.keys().find(|key| !FIELDS.contains(&key.as_str())) {
        let (last, all) = FIELDS.split_last().expect("a meta says something");
        return Err(format!(
            "its meta says `{field}`, which a meta does not: it says {} and {last}",
            all.join(", ")
        ));
    }
    let name = name_of("name", &value["name"])?;
    let version = match value.get("version") {
        None | Some(Value::Null) => String::new(),
        Some(Value::Number(number)) => number.to_string(),
        Some(version) => name_of("version", version)?,
    };
    let mut takes: Vec<Value> = Vec::new();
    for one in list("takes", value.get("takes"))? {
        let one = setting(one)?;
        if takes.iter().any(|had| had["name"] == one["name"]) {
            return Err(format!("it names the setting `{}` twice", one["name"].as_str().unwrap_or_default()));
        }
        takes.push(one);
    }
    let heard = list("hears", value.get("hears"))?.iter().map(hears).collect::<Result<Vec<_>, _>>()?;
    let mut called = std::collections::BTreeSet::new();
    if let Some(twice) =
        heard.iter().filter_map(|one| one["name"].as_str()).find(|name| !called.insert(*name))
    {
        return Err(format!("it calls two of what it hears `{twice}`: each handler's name is its own"));
    }
    let cases = list("cases", value.get("cases"))?
        .iter()
        .enumerate()
        .map(|(nth, one)| case(nth, one))
        .collect::<Result<Vec<_>, _>>()?;
    let around = |field: &str| list(field, value.get(field))?.iter().map(stop).collect::<Result<Vec<_>, _>>();
    let (stops, held, goes_on) = (around("stops")?, around("held")?, around("goes_on")?);
    let (does, optional) = actions(value.get("does"))?;
    let failing = list("on_fail", value.get("on_fail"))?
        .iter()
        .map(|one| on_fail(one, &does))
        .collect::<Result<Vec<_>, _>>()?;
    let read = json!({
        "name": name,
        "version": version,
        "takes": takes,
        "hears": heard,
        "does": does,
        "optional": optional,
        "ends": names("outcome", value.get("ends"))?,
        "words": names("words file", value.get("words"))?,
        "cases": cases,
        "holds": names("permission", value.get("holds"))?,
        "requires": required(value.get("requires"))?,
        "says": says(value.get("says"))?,
        "starts": starts(value.get("starts"))?,
        "one_at_a_time": value.get("one_at_a_time").and_then(Value::as_bool).unwrap_or(false),
        "stops": stops,
        "held": held,
        "goes_on": goes_on,
        "keeps_nothing": value.get("keeps_nothing").and_then(Value::as_bool).unwrap_or(false),
        "env": environment(value.get("env"))?,
        "on_fail": failing,
        "takes_more": value.get("takes_more").and_then(Value::as_bool).unwrap_or(false),
        "uses": attached(value.get("uses"))?,
        "description": sentence("description", value.get("description"))?,
        "carried": flag("carried", value.get("carried"))?,
        // Whether it is asked, shown what it was, as it is given its settings anew: the stages that ship say so, and
        // a project's own copy of one is to be asked as they are (card 1857).
        "asked_as_carried": flag("asked_as_carried", value.get("asked_as_carried"))?,
        // What each of its processes is labelled (`pipeline`), to be found by and listed so (card 858).
        "labels": names("label", value.get("labels"))?,
        // What each of its processes is called where a person sees it (`${params.pipeline}`, card 901).
        "process_name": sentence("process_name", value.get("process_name"))?,
        // Its steps laid out, by flow, for a process's page (card 904).
        "steps": laid_out(value.get("steps"))?,
    });
    serde_json::from_value(read).map_err(|error| format!("its meta cannot be read: {error}"))
}

/// Its steps laid out (`steps`): by flow, a list of each step's `key` and
/// what it `says`, or nothing.
fn laid_out(given: Option<&Value>) -> Result<Value, String> {
    let Some(given) = given.filter(|given| !given.is_null()) else { return Ok(json!({})) };
    let said = "`steps` lays out a flow's steps by its name (`main`, or what it hears), each a list of `{ key, says }`";
    let Value::Object(flows) = given else { return Err(said.to_string()) };
    let mut laid = serde_json::Map::new();
    for (flow, steps) in flows {
        let Value::Array(steps) = steps else { return Err(said.to_string()) };
        let mut each = Vec::new();
        for one in steps {
            let key = one.get("key").and_then(Value::as_str).filter(|key| !key.is_empty());
            let says = one.get("says").map_or(Some(""), Value::as_str);
            let (Some(key), Some(says)) = (key, says) else { return Err(said.to_string()) };
            each.push(json!({ "key": key, "says": says }));
        }
        laid.insert(flow.clone(), Value::Array(each));
    }
    Ok(Value::Object(laid))
}

/// A meta as JSON, as [`meta`] reads it back.
pub fn meta_json(meta: &Meta) -> Value {
    serde_json::to_value(meta).unwrap_or(Value::Null)
}
