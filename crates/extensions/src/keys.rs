//! The keys an agent's program is handed, as they are said on its slot
//! and held for one turn: which variable each is under, and how what the
//! program says is written down without them. Which secret is read for
//! each, and from where, is the agents' (`agents::keys`, which says why).

use std::collections::BTreeMap;

use kernel::{Error, Result};

/// Whether `name` can be a variable an agent is handed a key under: a
/// variable's name, and not one of the application's own.
fn is_variable(name: &str) -> bool {
    let shaped = name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
        && name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
    let own = ["PATH", "HOME"].contains(&name)
        || name.starts_with(&format!("{}_", brand::ENV_PREFIX))
        || name.starts_with("FACTORY_");
    shaped && !own
}

/// What a slot is told to be handed, as it is written (`REMOTE_TOKEN=remote-bot`,
/// the variable and then the secret's name): each variable with the secret
/// it is handed.
pub fn said(pairs: &[String]) -> Result<BTreeMap<String, String>> {
    let mut handed = BTreeMap::new();
    for pair in pairs.iter().map(|pair| pair.trim()).filter(|pair| !pair.is_empty()) {
        let wrong = |why: &str| {
            Error::invalid(format!(
                "`{pair}` does not say a key an agent is handed: {why}. It is written `VARIABLE=name`, the variable its program reads and the name the factory keeps the secret under, as in `REMOTE_TOKEN=remote-bot`"
            ))
        };
        let (variable, name) = pair.split_once('=').ok_or_else(|| wrong("there is no `=` in it"))?;
        let (variable, name) = (variable.trim(), name.trim());
        if !is_variable(variable) {
            return Err(wrong(&format!("`{variable}` cannot be a variable of its program's environment")));
        }
        if name.is_empty() || name != kernel::text::slug(name) {
            return Err(wrong(&format!("`{name}` cannot be what a secret is kept under")));
        }
        handed.insert(variable.to_string(), name.to_string());
    }
    Ok(handed)
}

/// The keys one turn is handed, read as it starts.
#[derive(Default)]
pub struct Keys {
    /// The variable, the name the secret is kept under, and its value.
    pub held: Vec<(String, String, String)>,
    /// The variables of its environment marked for agents, each under its
    /// own name with its value as text: not secrets, and not taken out of
    /// what the program says.
    pub plain: Vec<(String, String)>,
}

impl Keys {
    /// What the program's environment gains.
    pub fn env(&self) -> impl Iterator<Item = (String, String)> + '_ {
        let plain = self.plain.iter().cloned();
        plain.chain(self.held.iter().map(|(variable, _, value)| (variable.clone(), value.clone())))
    }

    /// The variables, for the agent to be told what it holds: the keys,
    /// and what of its environment is marked for it.
    pub fn variables(&self) -> Vec<String> {
        let plain = self.plain.iter().map(|(variable, _)| variable.clone());
        plain.chain(self.held.iter().map(|(variable, _, _)| variable.clone())).collect()
    }

    /// The same as [`Keys::unsaid`] for something that has the program's
    /// environment and not this: each variable a key is in, and what the
    /// key is said as in its place.
    pub fn unsay(&self) -> Vec<(String, String)> {
        self.held.iter().map(|(variable, name, _)| (variable.clone(), hosting::unsaid::mark(name))).collect()
    }

    /// What the program said, with each key it was handed taken out: one
    /// that repeats its key, in an answer or in what it fails with, would
    /// otherwise have it written down with the turn.
    pub fn unsaid(&self, said: &str) -> String {
        // One rule for what is looked for and what is written in its
        // place, for a key an agent is handed as for one a step is.
        let handed = self.held.iter().map(|(_, name, value)| (value.clone(), hosting::unsaid::mark(name)));
        hosting::unsaid::Unsaid::of(handed).from(said)
    }
}
