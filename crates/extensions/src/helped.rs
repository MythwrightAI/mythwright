//! The helpers a turn's program started: other agents it handed a piece of its work to (what some programs call
//! subagents), each with the short description it gave the piece, and the tokens and cost of each where the program
//! says them, read by its package's rules (`helper`).
//!
//! Nothing here asks a program to start one or says how one is shown: a program whose package says no `helper`
//! starts none that the factory knows of. A rule names a helper by what the program calls it (`id`). A line that
//! names one not seen before, with `words`, starts it; a line that names one already started says what it took:
//! `tokens`, all it has taken so far as the program counts them, of which the last said is kept; or `adds`, what one
//! line adds to that, counted once for each value of `once` where the program repeats a figure over several lines.
//! A helper whose program says its whole (`tokens`) is that whole, and is never its lines added up as well. A line
//! that names a helper never started is passed over: there is nothing to call it.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::checked::Check;
use crate::reading::expr;
use crate::reading::template::Template;

/// One helper a turn started, as it is kept with the turn.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Helper {
    /// What it was given to do, in the program's words.
    pub words: String,
    /// All it read and wrote, as its program counts them; nothing where its program said nothing of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens: Option<u64>,
    /// What it cost, in dollars, where its program said; never taken for its having cost nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_usd: Option<f64>,
}

/// A rule's `helper`.
pub(crate) struct Rule {
    id: Template,
    words: Option<Template>,
    tokens: Option<Template>,
    adds: Option<Template>,
    once: Option<Template>,
    cost_usd: Option<Template>,
}

/// Reads a rule's `helper` as written at `at`.
pub(crate) fn read(check: &mut Check, at: &str, said: Option<&Value>) -> Option<Rule> {
    let map = check.fields(at, said?, &["id", "words", "tokens", "adds", "once", "cost_usd"])?;
    let mut field = |name: &str| check.template(&format!("{at}.{name}"), map.get(name));
    let (id, words, tokens, adds, once, cost_usd) =
        (field("id"), field("words"), field("tokens"), field("adds"), field("once"), field("cost_usd"));
    if id.is_none() {
        check.problem(
            at,
            "needs `id`: what the program calls the helper, by which a later line says what it took",
        );
    }
    if once.is_some() && adds.is_none() {
        check.problem(at, "says `once`, which is of `adds`: say what a line adds, or leave `once` out");
    }
    Some(Rule { id: id?, words, tokens, adds, once, cost_usd })
}

/// A helper as the lines read so far say it.
#[derive(Default)]
struct Kept {
    id: String,
    words: String,
    /// The whole its program said, where it said one.
    said: Option<u64>,
    /// What its lines added up to, of those that say a part.
    summed: u64,
    /// The values of `once` already counted.
    counted: Vec<String>,
    cost_usd: Option<f64>,
}

/// The helpers of one turn, as its lines say them.
#[derive(Default)]
pub(crate) struct Helpers(Vec<Kept>);

fn value(template: Option<&Template>, at: &Map<String, Value>) -> Option<Value> {
    template?.render(at).ok().filter(|value| !value.is_null())
}

fn words(template: Option<&Template>, at: &Map<String, Value>) -> Option<String> {
    let words = expr::display(&value(template, at)?).trim().to_string();
    (!words.is_empty()).then_some(words)
}

fn count(template: Option<&Template>, at: &Map<String, Value>) -> Option<u64> {
    value(template, at)?.as_f64().filter(|count| count.is_finite()).map(|count| count.max(0.0) as u64)
}

impl Helpers {
    /// Applies what this line says of a helper: whether anything changed.
    pub(crate) fn apply(&mut self, rule: &Rule, at: &Map<String, Value>) -> bool {
        let Some(id) = words(Some(&rule.id), at) else { return false };
        let (at_index, started) = match self.0.iter().position(|kept| kept.id == id) {
            Some(index) => (index, false),
            None => {
                let Some(words) = words(rule.words.as_ref(), at) else { return false };
                self.0.push(Kept { id, words, ..Kept::default() });
                (self.0.len() - 1, true)
            }
        };
        let kept = &mut self.0[at_index];
        let was = (kept.said, kept.summed, kept.cost_usd);
        if let Some(tokens) = count(rule.tokens.as_ref(), at) {
            kept.said = Some(tokens);
        }
        if let Some(adds) = count(rule.adds.as_ref(), at) {
            match words(rule.once.as_ref(), at) {
                Some(once) if kept.counted.contains(&once) => {}
                once => {
                    kept.counted.extend(once);
                    kept.summed += adds;
                }
            }
        }
        if let Some(cost) = value(rule.cost_usd.as_ref(), at).and_then(|cost| cost.as_f64()) {
            kept.cost_usd = Some(cost.max(0.0));
        }
        started || was != (kept.said, kept.summed, kept.cost_usd)
    }

    /// What is kept with the turn: each helper, in the order started.
    pub(crate) fn out(&self) -> Vec<Helper> {
        self.0
            .iter()
            .map(|kept| Helper {
                words: kept.words.clone(),
                tokens: kept.said.or((kept.summed > 0).then_some(kept.summed)),
                cost_usd: kept.cost_usd,
            })
            .collect()
    }
}
