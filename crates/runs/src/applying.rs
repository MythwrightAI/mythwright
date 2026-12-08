//! What is asked of the conductor when a behaviour is applied, and what it
//! answers, with how an instance came to what was applied over it (`Took`).
//! Out of `runner`, which offers each under the name it had.

use behaviour::Labels;
use kernel::{Fields, Principal};

/// A request to start, or apply again, an instance of a behaviour.
#[derive(Clone, Debug)]
pub struct Apply {
    /// The behaviour's name (`std/review`, `std/review@12`), looked up
    /// unless `source` is given.
    pub behaviour: String,
    /// The source it is given instead, as an instance keeps it
    /// (`behaviour:std/review@12`).
    pub source: Option<String>,
    pub params: Fields,
    /// The instance's name within its parent. Defaults to the behaviour's name.
    pub key: Option<String>,
    pub parent: Option<String>,
    /// The instance to attach to, for what is started by `uses`.
    pub target: Option<String>,
    pub project: Option<String>,
    pub principal: Principal,
    /// Run the steps again even if nothing changed.
    pub force: bool,
    /// What everything measured under the instance also carries.
    pub labels: Labels,
    /// The environment of its project's the instance is to run under,
    /// where somebody asks for one: what a step starts, and what an
    /// instance applies for itself, run under that instance's
    /// (`runner::environs`).
    pub environment: Option<String>,
    /// What looks after it, where it is applied at the top and whoever
    /// applies it says: the installed answer (`runner::Supervisors`) is
    /// not asked then. Nothing for what is applied under a parent.
    pub supervisor: Option<String>,
}

impl Apply {
    pub fn new(behaviour: impl Into<String>, principal: Principal) -> Self {
        Self {
            behaviour: behaviour.into(),
            source: None,
            params: Fields::new(),
            key: None,
            parent: None,
            target: None,
            project: None,
            principal,
            force: false,
            labels: Labels::new(),
            environment: None,
            supervisor: None,
        }
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Applied {
    pub instance: String,
    /// The run that was started, if one was. Where what was asked for is
    /// what the instance is in the middle of, nothing was started and this
    /// is the run that is going, for whoever asked to wait on.
    pub run: Option<String>,
    /// A new instance was created.
    pub created: bool,
    /// Something was different from what was already running.
    pub changed: bool,
    /// For an instance that was there and now runs something else: how it
    /// came to it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub took: Option<Took>,
}

/// How an instance came to what was applied over it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Took {
    /// Its steps ran again.
    Again,
    /// It was carried over: what the text says under `on_update` was done
    /// in place of its steps.
    Carried,
    /// It took the text where it was, and nothing was run again.
    InPlace,
}
