//! How a package's program is started for one turn: the arguments and the
//! variables its manifest says for what the slot asks (`turn`). It came out
//! of [`crate::extension`] when that file was at its ceiling.

use serde_json::{Value, json};

use crate::adapter::Turn;
use crate::extension::{Args, Extension, holds, scope};
use crate::reading::expr;
use crate::reading::template;

/// What `entries` come to for `turn`: those whose condition holds, in order.
pub(crate) fn args_for(entries: &[Args], turn: &Value) -> Vec<String> {
    let at = scope("turn", turn.clone());
    let mut out = Vec::new();
    for entry in entries.iter().filter(|entry| holds(&entry.when, &at)) {
        let items = match &entry.each {
            None => vec![None],
            Some(each) => match each.render(&at) {
                Ok(Value::Array(items)) => items.into_iter().map(Some).collect(),
                _ => Vec::new(),
            },
        };
        for item in items {
            let mut at = at.clone();
            if let Some(item) = item {
                at.insert("item".into(), item);
            }
            for arg in &entry.args {
                out.push(template::render(arg, &at).map(|value| expr::display(&value)).unwrap_or_default());
            }
        }
    }
    out
}

impl Extension {
    /// The arguments for one turn. An entry that says `each` is passed once
    /// for every element of that list, the element being `item` in its
    /// arguments, and not at all for an empty one: so a list the slot says
    /// (`turn.commands`) can be put to a program one flag at a time.
    pub(crate) fn turn_args(&self, turn: &Value, log: &dyn Fn(&str)) -> Vec<String> {
        let mut args = turn.clone();
        let excluded = &self.wall.rule_excludes;
        if !excluded.is_empty() && turn["permission"] != "full" {
            for key in ["reads", "changes"] {
                if let Some(paths) = args[key].as_array_mut() {
                    paths.retain(|value| {
                        let path = value.as_str().unwrap_or_default();
                        if let Some(c) = path.chars().find(|c| c.is_control() || excluded.contains(*c)) {
                            log(&format!(
                                "Left {path:?} out of the path rules because {} treats {c:?} as special.",
                                self.title
                            ));
                            return false;
                        }
                        true
                    });
                }
            }
        }
        args_for(&self.args, &args)
    }

    /// What its program is started with for `turn`, as the package says:
    /// its arguments, in order. A package's examples hold it to them.
    pub fn started_with(&self, turn: &Turn) -> Vec<String> {
        self.turn_args(&Self::turn_value(turn), &*turn.progress)
    }

    /// What a turn looks like to a manifest's expressions.
    pub(crate) fn turn_value(turn: &Turn) -> Value {
        json!({
            "slot": turn.slot,
            "system": turn.system,
            "prompt": turn.prompt,
            "session": turn.session,
            "model": turn.model,
            "permission": turn.permission_mode,
            // The file of settings the factory made of the person's, where
            // its package lists what goes along (`crate::goesby`).
            "settings": turn.settings.as_ref().map(|at| at.to_string_lossy()),
            // Which kind of sign-in the factory handed it, for a program that
            // is told in its arguments too how to take one: the kind alone,
            // since arguments are there for the whole machine to read.
            "signin": turn.signin.map(crate::handed::Kind::name),
            "workdir": turn.workdir.to_string_lossy(),
            "reads": turn.reads,
            "changes": turn.changes,
            "lane_git": turn.behind.as_ref().map(|wall| wall.shown.lane_git()).unwrap_or_default(),
            // The factory's own command: what it is called, and where it is
            // for this program.
            "cli": brand::CLI,
            "cli_path": turn.cli.as_ref().map(|at| at.to_string_lossy()),
            "web": turn.web,
            // Whether its agent is asked to list its steps before it
            // starts: where its program keeps such a list only when told
            // to, its package says how it is told.
            "steps": turn.steps,
            // The commands it may run unasked: only under `edit`, where they
            // are more than its mode lets it; under any other an empty list
            // (`crate::commands::handed`).
            "commands": crate::commands::handed(&turn.permission_mode, &turn.commands),
        })
    }

    /// The variables its program is started with for `turn` beside what
    /// any is, as the package says.
    pub(crate) fn turn_env(&self, turn: &Value) -> Vec<(String, String)> {
        let at = scope("turn", turn.clone());
        let mut out = Vec::new();
        for entry in self.env.iter().filter(|entry| holds(&entry.when, &at)) {
            for (name, holds) in &entry.set {
                let said = holds.render(&at).map(|value| expr::display(&value)).unwrap_or_default();
                out.push((name.clone(), said));
            }
        }
        out
    }

    /// The variables its program is started with for `turn` beside what
    /// any is, as the package says: its examples hold it to them.
    pub fn started_with_env(&self, turn: &Turn) -> Vec<(String, String)> {
        self.turn_env(&Self::turn_value(turn))
    }
}
