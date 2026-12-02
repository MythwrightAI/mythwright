//! What a turn's program says it is setting out to do: its list of tasks,
//! each with its words and how far it has got, as the program itself
//! publishes it, read by its package's rules.
//!
//! Nothing here asks a program for such a list or says how one should be
//! kept: where a program publishes none, nothing is read. Programs keep one
//! in two ways, and a rule reads either. Some say the whole list each time
//! it changes (`plan`: the list, and each task's words and state read from
//! it); others say one task at a time, made or changed by its id (`task`).
//! The plan read so far is the turn's, and is said to whoever follows the
//! turn each time it changes.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::checked::Check;
use crate::reading::expr;
use crate::reading::template::Template;

/// What is called with a turn's list of tasks each time it changes.
pub type Planned = std::sync::Arc<dyn Fn(&[Task]) + Send + Sync>;

/// How far a task has got.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Pending,
    /// Being done now.
    Doing,
    Done,
}

/// One task of a turn's plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    /// What the program calls it, where it says one task at a time: how a
    /// later line names the task it changes. Nobody else is shown it.
    #[serde(skip)]
    pub id: Option<String>,
    /// What is to be done, in the program's words.
    pub words: String,
    pub state: State,
}

/// What a rule's state says: one of the three, or `gone` for a task taken
/// off the list. Anything else says nothing.
enum Said {
    Is(State),
    Gone,
}

fn said(state: Option<Value>) -> Option<Said> {
    match state.as_ref().map(expr::display).as_deref() {
        Some("pending") => Some(Said::Is(State::Pending)),
        Some("doing") => Some(Said::Is(State::Doing)),
        Some("done") => Some(Said::Is(State::Done)),
        Some("gone") => Some(Said::Gone),
        _ => None,
    }
}

/// A rule's `plan`: the whole list, each time it is said.
pub(crate) struct Whole {
    /// The list in the line; each element is `task` in the rest.
    tasks: Template,
    words: Template,
    state: Option<Template>,
}

/// A rule's `task`: one task, made or changed by its id.
pub(crate) struct One {
    id: Template,
    words: Option<Template>,
    state: Option<Template>,
}

/// Reads a rule's `plan` as written at `at`.
pub(crate) fn whole(check: &mut Check, at: &str, said: Option<&Value>) -> Option<Whole> {
    let map = check.fields(at, said?, &["tasks", "words", "state"])?;
    let tasks = check.template(&format!("{at}.tasks"), map.get("tasks"));
    let words = check.template(&format!("{at}.words"), map.get("words"));
    let state = check.template(&format!("{at}.state"), map.get("state"));
    if tasks.is_none() || words.is_none() {
        check.problem(at, "needs `tasks`, the list in the line, and `words`, what each task is called");
    }
    Some(Whole { tasks: tasks?, words: words?, state })
}

/// Reads a rule's `task` as written at `at`.
pub(crate) fn one(check: &mut Check, at: &str, said: Option<&Value>) -> Option<One> {
    let map = check.fields(at, said?, &["id", "words", "state"])?;
    let id = check.template(&format!("{at}.id"), map.get("id"));
    let words = check.template(&format!("{at}.words"), map.get("words"));
    let state = check.template(&format!("{at}.state"), map.get("state"));
    if id.is_none() {
        check.problem(at, "needs `id`: what the program calls the task, by which a later line changes it");
    }
    Some(One { id: id?, words, state })
}

/// A template's value, or nothing where it does not apply to this line.
fn value(template: Option<&Template>, at: &Map<String, Value>) -> Option<Value> {
    template?.render(at).ok().filter(|value| !value.is_null())
}

/// The words a template comes to, where they are some.
fn words(template: Option<&Template>, at: &Map<String, Value>) -> Option<String> {
    let said = value(template, at)?;
    let words = expr::display(&said).trim().to_string();
    (!words.is_empty()).then_some(words)
}

impl Whole {
    /// The list this line says, where it says one.
    pub(crate) fn read(&self, at: &Map<String, Value>) -> Option<Vec<Task>> {
        let Some(Value::Array(tasks)) = value(Some(&self.tasks), at) else { return None };
        let mut scope = at.clone();
        let mut plan = Vec::new();
        for task in tasks {
            scope.insert("task".to_string(), task);
            let Some(words) = words(Some(&self.words), &scope) else { continue };
            let state = match said(value(self.state.as_ref(), &scope)) {
                Some(Said::Is(state)) => state,
                // A task taken off the list is not on it.
                Some(Said::Gone) => continue,
                None => State::Pending,
            };
            plan.push(Task { id: None, words, state });
        }
        Some(plan)
    }
}

impl One {
    /// Makes or changes the task this line says in `plan`: whether it did.
    /// A task it has not seen made, and names no words for, is passed
    /// over: there is nothing to call it.
    pub(crate) fn apply(&self, at: &Map<String, Value>, plan: &mut Vec<Task>) -> bool {
        let Some(id) = words(Some(&self.id), at) else { return false };
        let named = words(self.words.as_ref(), at);
        let state = said(value(self.state.as_ref(), at));
        let there = plan.iter().position(|task| task.id.as_deref() == Some(id.as_str()));
        match (there, state) {
            (Some(at), Some(Said::Gone)) => {
                plan.remove(at);
                true
            }
            (None, Some(Said::Gone)) => false,
            (Some(at), state) => {
                let task = &mut plan[at];
                let was = task.clone();
                if let Some(words) = named {
                    task.words = words;
                }
                if let Some(Said::Is(state)) = state {
                    task.state = state;
                }
                *task != was
            }
            (None, state) => {
                let Some(words) = named else { return false };
                let state = match state {
                    Some(Said::Is(state)) => state,
                    _ => State::Pending,
                };
                plan.push(Task { id: Some(id), words, state });
                true
            }
        }
    }
}
