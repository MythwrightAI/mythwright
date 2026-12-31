//! The small durable state (`kv`) of one database, carried as a project is
//! given another id ([`super::rewrite`], in its write).
//!
//! **By its key**, only where the kind is one a project is the key of
//! ([`KEYED`]), and only as that kind's keys say the project. Any other key
//! stays as it is, however it reads: a project may be called what an agent,
//! a workspace, a blueprint's folder or a setting of the factory's is.
//!
//! **In what is kept**, only where a kind is known to say the project there
//! ([`SAYS`], and a workspace's tree): what is kept holds people's own words
//! too, which stay as they were written.
//!
//! So a new kind that says a project is carried once it is written here, and
//! not before. This crate's suite reads the source for every kind there is
//! and fails for one that nobody has said is a project's or is not
//! (`tests/suite/kinds.rs`).
//!
//! What is under the project in the side panel (`projects::under`) follows
//! it as its old id is made an alias, and is not here.

use projects::local;
use rusqlite::{Transaction, params};
use serde_json::{Value, json};

use super::{address_carried, each, scope_carried, topic_carried};

/// The versions of blueprints, and which a project runs of its own
/// (`modules::kept`, a crate after this one, so its words are said here).
const VERSIONS: &str = "behaviours";
const OWN: &str = "behaviours.own";
/// What blueprints put into the search (`search::own`).
const PUT: &str = "search.own";

/// How the keys of a kind say their project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// The key is the id.
    Id,
    /// The key begins with the id and this, and says more.
    Then(&'static str),
    /// The key is this and the id.
    After(&'static str),
    /// The key begins with the first, the id and the second, and says more.
    Between(&'static str, &'static str),
}

/// Every kind a project is the key of, with how its keys say it: a kind
/// whose keys say it in two ways is here twice. The note of the change
/// itself (`projects::newid::RENAMING`) is by the old id and stays so: it is
/// what the old id is made an alias by.
pub const KEYED: &[(&str, Key)] = &[
    // By the id alone.
    (local::TEAM, Key::Id),
    (projects::own::NAMESPACE, Key::Id),
    ("board.columns", Key::Id),
    ("board.kinds.described", Key::Id),
    (places::branches::NAMESPACE, Key::Id),
    ("features.carried", Key::Id),
    ("otlp.setting", Key::Id),
    (kernel::outline::NAMESPACE, Key::Id),
    (kernel::topics::PARTS, Key::Id),
    (projects::under::PLACES, Key::Id),
    ("project.making", Key::Id),
    (projects::moving::OWED, Key::Id),
    (projects::moving::MOVING, Key::Id),
    (projects::newid::OWED, Key::Id),
    (projects::SETUP_OWED, Key::Id),
    ("services.held", Key::Id),
    (kernel::topics::visual::WRITTEN, Key::Id),
    // By the id and a `/`: a table, a feature, a file of settings, a night.
    (local::AUDIT, Key::Then("/")),
    ("collection.grown.left", Key::Then("/")),
    (studio::grown::OWED, Key::Then("/")),
    ("collection.grown.refused", Key::Then("/")),
    ("features.carried", Key::Then("/")),
    ("otlp.redacted", Key::Then("/")),
    ("project.texts.retired", Key::Then("/")),
    ("project.fleets.left", Key::Then("/")),
    (studio::roomed::RENAMED, Key::Then("/")),
    (studio::retired::RETIRED, Key::Then("/")),
    (studio::defaults::NAMESPACE, Key::Then("/")),
    ("runs.deleted.told", Key::Then("/")),
    ("settings", Key::Then("/")),
    ("watcher", Key::Then("/")),
    // By the id and a line break: what the runner keeps by project (`runs::beside`).
    (runs::beside::FITS, Key::Then("\n")),
    (runs::beside::FORKED, Key::Then("\n")),
    (runs::beside::PROJECT_ENVIRONMENTS, Key::Then("\n")),
    (runs::beside::PROJECT_ENVIRONMENTS_MEMBERS, Key::Then("\n")),
    // By the id and a space: the blueprints a project runs of its own, and what was last made of each one's file.
    ("behaviours.files", Key::Then(" ")),
    (OWN, Key::Then(" ")),
    // After a word of the kind's own: where its branches were last noted, and what was put into the search for it.
    (places::branches::NAMESPACE, Key::After("@noted/")),
    (PUT, Key::Between("own:", "/")),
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
    // The project a service outside was given to, whose members hear what it sends.
    (people::callers::KEPT_AS, "project", id),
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
    let mut carried = 0;
    for (kind, key) in KEYED {
        let (before, after, whole) = match *key {
            Key::Id => ("", "", true),
            Key::Then(after) => ("", after, false),
            Key::After(before) => (before, "", true),
            Key::Between(before, after) => (before, after, false),
        };
        let (was, now) = (format!("{before}{from}{after}"), format!("{before}{to}{after}"));
        carried += match whole {
            true => transaction.execute(
                "UPDATE OR REPLACE kv SET key = ?3 WHERE namespace = ?1 AND key = ?2",
                params![kind, was, now],
            )?,
            false => transaction.execute(
                "UPDATE OR REPLACE kv SET key = ?3 || substr(key, ?4 + 1) \
                 WHERE namespace = ?1 AND substr(key, 1, ?4) = ?2",
                params![kind, was, now, was.chars().count() as i64],
            )?,
        };
    }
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
