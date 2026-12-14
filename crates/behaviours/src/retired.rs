//! Blueprints that ship no more, found only so that what was begun under
//! them ends cleanly (card 1414).
//!
//! `std/features`, `std/feature` and `std/feature-round` were the features
//! of a project, which are cards of its board now (`setup::featured`
//! carries them); `std/timed` and `std/timed-cards` kept how long each card
//! took, which every card says of itself now, and its board's Analytics
//! across them. Nothing begins any of them.
//!
//! An instance a program from before left running names one of them by
//! name and version, and an instance whose blueprint is found nowhere is
//! failed as the daemon starts. So each name and version that shipped last
//! is answered here by a blueprint that keeps nothing, which a starting
//! conductor stops with its runs, saying why ([`Meta::retired`]). Asked by
//! its name alone, as a new instance is begun or a project's own is loaded
//! in its place, it is found nowhere, and said to be retired.
//!
//! Kept for one release, as a factory that has started on this one has
//! stopped every such instance; then the names go, and this with them.

use std::sync::Arc;

use behaviour::{Behaviour, Behaviours, Failed, Meta};
use serde_json::{Value, json};

/// Each name and version that ships no more and may still be named by an
/// instance begun before, with what does its work now.
pub const RETIRED: &[(&str, &str, &str)] = &[
    ("std/features", "5", FEATURES),
    ("std/feature", "6", FEATURES),
    ("std/feature", "7", FEATURES),
    ("std/feature-round", "5", FEATURES),
    ("std/timed", "3", TIMED),
    ("std/timed-cards", "1", TIMED),
];

/// What does the work of a project's features now.
const FEATURES: &str = "a feature is a card of its project's board, of kind Feature, and the cards that are part of it \
                        say so (`part_of`)";

/// What does the work of a project's table of times now.
const TIMED: &str = "every card says when it came to each column and how long it was there, and its board's \
                     Analytics says it across them; the project's table of times is left as it was, to be read";

/// What answers for the blueprints that ship no more: each by its name and
/// a version from [`RETIRED`], and nothing by its name alone.
#[derive(Default)]
pub struct Retired;

impl Behaviours for Retired {
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        let retired = |one: &&(&str, &str, &str)| one.0 == name;
        let Some((_, _, now)) = RETIRED.iter().find(retired) else {
            return Err(format!("there is no blueprint called `{name}`"));
        };
        let Some(version) = version else {
            // Said so that it is what is said wherever else the name is looked for (`behaviour::Among`).
            return Err(format!("`{name}` was retired, and nothing begins it: {now}"));
        };
        match RETIRED.iter().find(|one| one.0 == name && one.1 == version) {
            Some((name, version, now)) => Ok(Arc::new(Stopping::new(name, version, now))),
            None => {
                Err(format!("there is no version {version} of the blueprint `{name}`: it was retired: {now}"))
            }
        }
    }
}

/// One of them, under its name and version: it keeps nothing, so a
/// starting conductor stops it, and asked anyway it ends at once.
pub struct Stopping {
    meta: Meta,
}

impl Stopping {
    fn new(name: &str, version: &str, now: &str) -> Stopping {
        let meta = Meta {
            name: name.into(),
            version: version.into(),
            description: format!("Retired: {now}."),
            keeps_nothing: true,
            retired: Some(now.into()),
            takes_more: true,
            ends: vec!["retired".into()],
            ..Meta::default()
        };
        Stopping { meta }
    }
}

impl Behaviour for Stopping {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, _view: &Value) -> Result<Value, Failed> {
        Ok(json!({ "end": "retired", "said": { "retired": self.meta.retired } }))
    }
}
