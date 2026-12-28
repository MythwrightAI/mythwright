//! A package's output rules and what they read from one turn.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::{Check, Cond, Extension, Reply, Template, expr, holds, scope, value};

/// What to take from a line of output when its condition holds.
#[derive(Default)]
pub(super) struct Rule {
    when: Option<Cond>,
    /// A list in the line to go through; each element is `item` in the rest.
    each: Option<Template>,
    session: Option<Template>,
    model: Option<Template>,
    show: Option<Template>,
    reply: Option<Template>,
    answer: Option<Template>,
    cost_usd: Option<Template>,
    cost_total_usd: Option<Template>,
    input_tokens: Option<Template>,
    output_tokens: Option<Template>,
    /// Something its program was refused, each time it says one.
    refused: Option<Template>,
    failed: Option<Cond>,
    error: Option<Template>,
    /// The turn's whole list of tasks, as its program says it
    /// ([`crate::planned`]).
    plan: Option<crate::planned::Whole>,
    /// One task of it, made or changed by its id.
    task: Option<crate::planned::One>,
    /// A helper the turn started, or what one took ([`crate::helped`]).
    helper: Option<crate::helped::Rule>,
}

const RULE_FIELDS: &[&str] = &[
    "when",
    "each",
    "session",
    "model",
    "show",
    "reply",
    "answer",
    "cost_usd",
    "cost_total_usd",
    "input_tokens",
    "output_tokens",
    "refused",
    "failed",
    "error",
    "plan",
    "task",
    "helper",
];

pub(super) fn rules(check: &mut Check, rules: Option<&Value>) -> Vec<Rule> {
    let mut output = Vec::new();
    for (index, entry) in rules.and_then(Value::as_array).into_iter().flatten().enumerate() {
        let at = format!("agent.output[{index}]");
        let Some(map) = check.fields(&at, entry, RULE_FIELDS) else { continue };
        let field = |check: &mut Check, name: &str| check.template(&format!("{at}.{name}"), map.get(name));
        output.push(Rule {
            when: check.cond(&format!("{at}.when"), map.get("when")),
            each: field(check, "each"),
            session: field(check, "session"),
            model: field(check, "model"),
            show: field(check, "show"),
            reply: field(check, "reply"),
            answer: field(check, "answer"),
            cost_usd: field(check, "cost_usd"),
            cost_total_usd: field(check, "cost_total_usd"),
            input_tokens: field(check, "input_tokens"),
            output_tokens: field(check, "output_tokens"),
            refused: field(check, "refused"),
            failed: check.cond(&format!("{at}.failed"), map.get("failed")),
            error: field(check, "error"),
            plan: crate::planned::whole(check, &format!("{at}.plan"), map.get("plan")),
            task: crate::planned::one(check, &format!("{at}.task"), map.get("task")),
            helper: crate::helped::read(check, &format!("{at}.helper"), map.get("helper")),
        });
    }
    if output.iter().any(|rule| rule.cost_usd.is_some())
        && output.iter().any(|rule| rule.cost_total_usd.is_some())
    {
        check.problem(
            "agent.output",
            "must choose either `cost_usd` for each turn or `cost_total_usd` for the conversation",
        );
    }
    let replies = output.iter().any(|rule| rule.reply.is_some());
    let answers = output.iter().any(|rule| rule.answer.is_some());
    if replies && answers {
        check.problem("agent.output", "must choose either `reply` or `answer`");
    } else if !replies && !answers {
        check.problem(
            "agent.output",
            "needs at least one rule with `reply` or `answer`, or no turn could ever finish",
        );
    }
    output
}

/// What a program has printed so far in one turn, read by a package's rules.
pub struct Reading<'a> {
    extension: &'a Extension,
    pub reply: Reply,
    /// The reply has been seen; the turn has an answer.
    pub finished: bool,
    pub failure: Option<String>,
    /// Its list of tasks as its program last said it; nothing where it has
    /// said none ([`crate::planned`]).
    pub plan: Option<Vec<crate::planned::Task>>,
    /// The plan has changed since it was last taken ([`Self::replanned`]).
    replanned: bool,
    helpers: crate::helped::Helpers,
    answers: BTreeSet<String>,
    /// End of the answers before the first error. The error line can
    /// itself match the same answer rule, and still counts towards usage.
    answered: usize,
}

impl<'a> Reading<'a> {
    pub fn new(extension: &'a Extension) -> Self {
        Self {
            extension,
            reply: Reply::default(),
            finished: false,
            failure: None,
            plan: None,
            replanned: false,
            helpers: Default::default(),
            answers: BTreeSet::new(),
            answered: 0,
        }
    }

    /// Keep the output used by the sign-in rules beside the answer.
    pub fn failed(&mut self, message: String) -> super::Failure {
        let answer = self.reply.text[..self.answered].to_string();
        super::Failure { answer, ..super::Failure::with_reply(message, std::mem::take(&mut self.reply)) }
    }

    /// The plan, where it has changed since this was last asked.
    pub fn replanned(&mut self) -> Option<&[crate::planned::Task]> {
        if !std::mem::take(&mut self.replanned) {
            return None;
        }
        self.plan.as_deref()
    }

    /// Takes one line of output. Lines that are not JSON say nothing.
    pub fn line(&mut self, line: &str, show: &mut dyn FnMut(&str)) {
        let Ok(event) = serde_json::from_str::<Value>(line) else { return };
        let mut at = scope("event", event);
        for rule in &self.extension.output {
            if !holds(&rule.when, &at) {
                continue;
            }
            match value(&rule.each, &at) {
                Some(Value::Array(items)) => {
                    for item in items {
                        at.insert("item".to_string(), item);
                        self.apply(rule, &at, show);
                    }
                    at.remove("item");
                }
                _ if rule.each.is_some() => {}
                _ => self.apply(rule, &at, show),
            }
        }
        if self.failure.is_none() && !self.answers.is_empty() {
            self.answered = self.reply.text.len();
        }
    }

    fn apply(&mut self, rule: &Rule, at: &Map<String, Value>, show: &mut dyn FnMut(&str)) {
        if let Some(Value::String(session)) = value(&rule.session, at) {
            self.reply.session = Some(session);
        }
        if let Some(Value::String(model)) = value(&rule.model, at) {
            self.reply.model = Some(model);
        }
        if let Some(text) =
            value(&rule.show, at).map(|value| expr::display(&value)).filter(|text| !text.is_empty())
        {
            show(&text);
        }
        if let Some(text) = value(&rule.reply, at) {
            self.reply.text = expr::display(&text);
            self.finished = true;
        }
        if let Some(text) = value(&rule.answer, at) {
            self.finished = true;
            let text = expr::display(&text);
            if !text.trim().is_empty() && self.answers.insert(text.clone()) {
                if !self.reply.text.is_empty() {
                    self.reply.text.push_str("\n\n");
                }
                self.reply.text.push_str(&text);
            }
        }
        let count = |template: &Option<Template>| value(template, at).and_then(|value| value.as_f64());
        if let Some(cost) = count(&rule.cost_usd) {
            self.reply.cost_usd = Some(cost);
        }
        if let Some(total) = count(&rule.cost_total_usd) {
            self.reply.cost_total_usd = Some(total);
        }
        // Even a repeated or empty answer used tokens. Other rules report totals.
        let tokens = |field: &Option<Template>, total: &mut u64| {
            if let Some(n) = count(field) {
                let n = n.max(0.0) as u64;
                *total = if rule.answer.is_some() { total.saturating_add(n) } else { n };
            }
        };
        tokens(&rule.input_tokens, &mut self.reply.input_tokens);
        tokens(&rule.output_tokens, &mut self.reply.output_tokens);
        if let Some(word) =
            value(&rule.refused, at).map(|value| expr::display(&value)).filter(|word| !word.is_empty())
        {
            self.reply.refused.push(word);
        }
        if let Some(plan) = rule.plan.as_ref().and_then(|whole| whole.read(at))
            && self.plan.as_ref() != Some(&plan)
        {
            self.plan = Some(plan);
            self.replanned = true;
        }
        if let Some(one) = &rule.task {
            let had = self.plan.is_some();
            let changed = one.apply(at, self.plan.get_or_insert_with(Vec::new));
            if !changed && !had {
                self.plan = None;
            }
            self.replanned |= changed;
        }
        if let Some(helper) = &rule.helper
            && self.helpers.apply(helper, at)
        {
            self.reply.helpers = self.helpers.out();
        }
        if rule.failed.as_ref().is_some_and(|cond| cond.test(at).unwrap_or(false)) {
            let said =
                value(&rule.error, at).map(|value| expr::display(&value)).filter(|text| !text.is_empty());
            self.failure = Some(said.unwrap_or_else(|| "it reported an error".to_string()));
        }
    }
}
