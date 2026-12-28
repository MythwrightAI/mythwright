//! The factory's small durable state (`kv`) of one database, carried as a
//! project is given another id ([`super::rewrite`], in its write).
//!
//! **By its key**, whatever kind it is, so that one that comes later is
//! carried with no word here: a key that is the id, or begins with it and a
//! `/` or a line break. But where the keys of a kind are the names of
//! something else ([`CALLED`]), one that reads like the id is an agent, a
//! blueprint of the factory's or the like that is called the same, and is
//! left. Three kinds say the project in their key another way ([`keys`]).
//!
//! **In what is kept**, only where a kind is known to say the project there
//! ([`SAYS`], and a workspace's tree): what is kept holds people's own words
//! too, which stay as they were written.
//!
//! What is under the project in the side panel (`projects::under`) follows
//! it as its old id is made an alias, and is not here.

use projects::{local, newid};
use rusqlite::{Transaction, params};
use serde_json::{Value, json};

use super::{address_carried, each, scope_carried, topic_carried};

/// The versions of blueprints, and which a project runs of its own
/// (`modules::kept`, a crate after this one, so its words are said here).
const VERSIONS: &str = "behaviours";
const OWN: &str = "behaviours.own";
/// What blueprints put into the search (`search::own`).
const PUT: &str = "search.own";

/// The kinds whose keys are the names of something other than a project, or
/// begin with one: a blueprint of the factory's, an agent, a program, a
/// caller, a comparison, a device, a setup, a resource type, a host.
const CALLED: &[&str] = &[
    newid::RENAMING,
    "behaviours.current",
    "agent.connected",
    "agent.local.names",
    "agent.model",
    "agent.models",
    "agent.session",
    "agent.worked",
    "extension.retired",
    "extension.switches",
    people::membered::HELD,
    people::callers::KEPT_AS,
    "compared",
    "compared.once",
    "compared.went",
    "gateway.devices",
    "gateway.seen",
    "names",
    "project.setups",
    studio::typedrule::KEPT,
];

/// What a word that names the project `from` says once it is `to`; nothing
/// for one that does not name it.
type Carry = fn(word: &str, from: &str, to: &str) -> Option<String>;

/// Where a kind says the project in what it keeps: the kind, the field (a
/// word, or a list of them) and how a word of it names one.
const SAYS: &[(&str, &str, Carry)] = &[
    // Whom a version was first loaded for, and who ran it and does no more: who is shown it (card 1853).
    (VERSIONS, "project", id),
    (VERSIONS, "ran", id),
    (OWN, "project", id),
    (PUT, "project", id),
    (PUT, "reference", address_carried),
    // The place an agent of outside was let into, which its slot's project is held to as its key is used.
    (local::KEYS, "project", id),
    ("agent.plans", "project", id),
    ("comments.owed", "project", id),
    ("compared", "project", id),
    // The factory's own parts: the projects that hold them.
    ("parts", "application", id),
    ("parts", "internal", id),
    // As a pipeline's topic and a key's scopes are.
    (people::callers::KEPT_AS, "topic", topic),
    ("gateway.devices", "scopes", scope),
];

fn id(word: &str, from: &str, to: &str) -> Option<String> {
    (word == from).then(|| to.to_string())
}

fn topic(word: &str, from: &str, to: &str) -> Option<String> {
    Some(topic_carried(word, from, to)).filter(|now| now != word)
}

fn scope(word: &str, from: &str, to: &str) -> Option<String> {
    Some(scope_carried(word, from, to)).filter(|now| now != word)
}

/// The keys that say the project `from`, saying `to`: how many.
pub(super) fn keys(transaction: &Transaction, from: &str, to: &str) -> rusqlite::Result<usize> {
    let length = from.chars().count() as i64 + 1;
    let mut carried = transaction.execute(
        "UPDATE OR REPLACE kv SET key = ?2 || substr(key, ?3) \
         WHERE (key = ?1 OR substr(key, 1, ?3) IN (?1 || '/', ?1 || char(10))) \
         AND namespace NOT IN (SELECT value FROM json_each(?4))",
        params![from, to, length, json!(CALLED).to_string()],
    )?;
    // What a project runs of its own is by the project, a space and the name; what was put into the search, by its
    // reference.
    for (kind, was, now) in
        [(OWN, format!("{from} "), format!("{to} ")), (PUT, format!("own:{from}/"), format!("own:{to}/"))]
    {
        carried += transaction.execute(
            "UPDATE OR REPLACE kv SET key = ?3 || substr(key, ?4 + 1) \
             WHERE namespace = ?1 AND substr(key, 1, ?4) = ?2",
            params![kind, was, now, was.chars().count() as i64],
        )?;
    }
    // And where its branches were last seen, which what moved since is worked out from.
    let noted = places::branches::noted_key;
    carried += transaction.execute(
        "UPDATE OR REPLACE kv SET key = ?3 WHERE namespace = ?1 AND key = ?2",
        params![places::branches::NAMESPACE, noted(from), noted(to)],
    )?;
    Ok(carried)
}

/// What is kept that says the project `from`, saying `to`: how many.
pub(super) fn values(transaction: &Transaction, from: &str, to: &str) -> rusqlite::Result<usize> {
    let changed = |kind: &str, change: &dyn Fn(&mut Value) -> bool| {
        each(transaction, "kv", "value", &format!(" AND namespace = '{kind}'"), from, |kept| {
            let mut read: Value = serde_json::from_str(kept).ok()?;
            change(&mut read).then(|| read.to_string())
        })
    };
    let mut carried = 0;
    for (kind, field, carry) in SAYS {
        carried += changed(kind, &|kept| match kept.get_mut(*field) {
            Some(Value::Array(words)) => {
                words.iter_mut().fold(false, |changed, word| said(word, *carry, from, to) | changed)
            }
            Some(word) => said(word, *carry, from, to),
            None => false,
        })?;
    }
    carried += changed(studio::workspaces::TREE, &|tree| arranged(tree, from, to))?;
    Ok(carried)
}

/// Carries `word` as `carry` does, where it is one that names the project: whether it did.
fn said(word: &mut Value, carry: Carry, from: &str, to: &str) -> bool {
    let Some(now) = word.as_str().and_then(|word| carry(word, from, to)) else { return false };
    *word = json!(now);
    true
}

/// The kinds of address that name a project, or begin with one
/// (`resources::addresses`): any other names a thing by a name of its own.
const OF_A_PROJECT: &[&str] = &["project:", "repository:", "table:", "record:", "library:"];

/// Has every node of a workspace's tree that is the project, or a link to
/// it or to something of it, name it by `to`: whether one did.
fn arranged(node: &mut Value, from: &str, to: &str) -> bool {
    let thing: Carry = |key, from, to| {
        let (link, address) = key.strip_prefix("link:").map_or(("", key), |address| ("link:", address));
        let its = OF_A_PROJECT.iter().any(|kind| address.starts_with(kind));
        its.then(|| address_carried(address, from, to)).flatten().map(|now| format!("{link}{now}"))
    };
    let mut changed = node.get_mut("thing").is_some_and(|key| said(key, thing, from, to));
    for item in node.get_mut("items").and_then(Value::as_array_mut).into_iter().flatten() {
        changed |= arranged(item, from, to);
    }
    changed
}
