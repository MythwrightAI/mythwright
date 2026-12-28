//! A line of a record's history in words: which events a table counts
//! as the history of its records, how each is worded, and who it says did
//! what a behaviour's step did. Functions of plain values; what keeps the
//! lines and reads them is `studio::history`, which offers these under the
//! names it always had.
//!
//! What a behaviour's step does to a record is the factory's doing, and is
//! said as the factory's bot, by the name it has where the line is read
//! ([`as_called`]): the behaviour that did it is kept with the line
//! (`through`), as detail and never as who did it, and so is whose work
//! the step was told it did it from (`wrote`), said after the sentence.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::event::topic_matches;
use crate::{Error, Event, Result};

/// The names an event may give the record it is about, in the order they
/// are looked for.
pub const NAMES: &[&str] = &["record", "card", "item", "id"];

/// Events that are part of a record's history, and how they are worded.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// A topic, or a group of them: `board.item.moved`, `board.item.*`.
    pub topic: String,
    /// The sentence, with what the event says of itself in braces:
    /// `{actor} moved it from {from} to {to}`, and in square brackets a
    /// part said only when the event has what it names. None for the
    /// usual words.
    #[serde(default)]
    pub says: Option<String>,
}

/// Reads `history` as a behaviour writes it: a group by itself, a list of
/// groups, a map from an event to its sentence, or a list of either.
pub fn rules(written: &Value) -> Result<Vec<Rule>> {
    let mut read = Vec::new();
    let mut one = |topic: &str, says: &Value| -> Result<()> {
        let topic = topic.trim();
        if topic.is_empty() || topic.split('.').any(str::is_empty) {
            return Err(Error::invalid(format!(
                "`{topic}` is not an event; history is kept of topics such as `board.item.moved`, or groups of them such as `board.item.*`"
            )));
        }
        let says = match says {
            Value::Null => None,
            Value::String(sentence) if sentence.trim().is_empty() => None,
            Value::String(sentence) => Some(sentence.clone()),
            _ => {
                return Err(Error::invalid(format!(
                    "what is said of `{topic}` must be a sentence, such as \"{{actor}} moved it from {{from}} to {{to}}\", or left empty for the usual words"
                )));
            }
        };
        read.push(Rule { topic: topic.to_string(), says });
        Ok(())
    };
    let mut entry = |written: &Value| -> Result<()> {
        match written {
            Value::String(topic) => one(topic, &Value::Null),
            Value::Object(map) => map.iter().try_for_each(|(topic, says)| one(topic, says)),
            _ => Err(Error::invalid(
                "`history` is the events kept of a record: a list of topics, or a map from each to what is said of it",
            )),
        }
    };
    match written {
        Value::Null => {}
        Value::Array(entries) => entries.iter().try_for_each(&mut entry)?,
        other => entry(other)?,
    }
    Ok(read)
}

/// The rule that speaks for an event: the most exact of those that fit it.
pub fn rule_for<'a>(rules: &'a [Rule], topic: &str) -> Option<&'a Rule> {
    rules
        .iter()
        .filter(|rule| topic_matches(&rule.topic, topic))
        .max_by_key(|rule| (!rule.topic.contains('*'), rule.topic.len()))
}

/// Something an event says of itself, as it is read in a sentence.
fn shown(value: &Value) -> String {
    match value {
        Value::Null => "nothing".to_string(),
        Value::String(text) => text.clone(),
        Value::Array(items) => items.iter().map(shown).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    }
}

/// What is said of an event in a record's history.
pub fn said(rule: &Rule, event: &Event, who: &str) -> String {
    let Some(sentence) = rule.says.as_deref().or_else(|| usual(&event.topic)) else {
        // A change that says what its fields were and came to says that,
        // after who did it (`crate::became`).
        if let Some(changes) = event.data.get(crate::became::CHANGES).and_then(Value::as_str) {
            return format!("{who} {changes}");
        }
        // The usual words: who, what happened, and what the event says of it;
        // which behaviour did it, and from whose work, are said after the line.
        let what = event.topic.rsplit('.').next().unwrap_or(&event.topic).replace('_', " ");
        let more: Vec<String> = event
            .data
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(name, value)| {
                !NAMES.contains(&name.as_str())
                    && !["project", "title", "by", "through", "wrote", "once", "doing", "asker", CREDIT, DID]
                        .contains(&name.as_str())
                    && !name.contains('.')
                    && !value.is_null()
                    && !value.is_object()
            })
            .take(4)
            .map(|(name, value)| format!("{name} {}", shown(value)))
            .collect();
        return if more.is_empty() {
            format!("{who}: {what}")
        } else {
            format!("{who}: {what} ({})", more.join(", "))
        };
    };
    sentence_of(&with_rounds(&as_done(sentence, &event.data), &event.data), &event.data, who)
}

/// What is said of an event by its group's rule where that says no words of its own, whatever a board was declared with.
fn usual(topic: &str) -> Option<&'static str> {
    (topic == crate::parts::FAILED).then_some("{by} failed it, and it stays in {stays}[, saying: {words}]")
}

/// What a move says it was, where it was more than a move ([`SENT_BACK`], [`PASSED`]): the act of a person that the card
/// went somewhere by.
pub const DID: &str = "did";
/// A card sent back to whoever worked it, by Send back or Fail.
pub const SENT_BACK: &str = "sent_back";
/// A card approved, which went where its stage, or the message that asked, hands what passes.
pub const PASSED: &str = "approved";

/// A card's move as its board's sentence words one: what is said otherwise where the move was more than that. Kept in the
/// board's row, the sentence is whatever the board was declared with, by this program or one before it.
const A_MOVE: &str = "moved it from {from} to {to}";

/// What a turn begun again says where `file` was not being written but was taken away, so that its program never began.
pub const GONE: &str = "gone";
/// A turn begun again, as its board's sentence words it, and what is said of one that lost something as it started.
const MET: &str = "met {file} as it was being written, and was tried again a moment later";
const WENT: &str = "was not started, since {file} was taken away just then, and was started again at once";

/// The sentence of a move with what was done said in place of the move: "Ada sent it back to doing", and "Ada approved
/// it, and it went to done". They approved it, or sent it back; that it moved is what followed.
fn as_done(sentence: &str, data: &Value) -> String {
    match data.get(DID).and_then(Value::as_str) {
        Some(SENT_BACK) => sentence.replace(A_MOVE, "sent it back to {to}"),
        Some(PASSED) => sentence.replace(A_MOVE, "approved it, and it went to {to}"),
        _ if data[GONE] == true => sentence.replace(MET, WENT),
        _ if !data[STAYS].is_null() => {
            sentence.replace("approved it", "approved it, and it stays in {stays}")
        }
        _ => sentence.to_string(),
    }
}

/// What an approval with nothing to follow says of where the card is left: the column it stood in as it was approved.
pub const STAYS: &str = "stays";

/// How a board's sentence says that a move gave a card more rounds: after the words said with it, which end as whoever
/// said them ended them.
const ROUNDS: &str = "[, giving it more rounds: {given}]";

/// The sentence of a move that gave a card more rounds with that said where the card went, as it is spoken: "Ada sent it
/// back to doing with 1 more round, saying: Weigh it in kilos."
fn with_rounds(sentence: &str, data: &Value) -> String {
    let Some(given) = data["given"].as_i64().filter(|_| sentence.contains(ROUNDS)) else {
        return sentence.to_string();
    };
    let rounds = if given == 1 { "round" } else { "rounds" };
    sentence.replace(ROUNDS, "").replacen("{to}", &format!("{{to}} with {given} more {rounds}"), 1)
}

/// Whether the line at `at` of a record's history, oldest first, says nothing a line beside it does not: an approval said
/// in the line of the move it was written with, and that a card came to the column the move before it says it went to.
/// Each line as its topic and what its event said. What lists a history for somebody to read leaves such a line out; the
/// line, and its event, are kept.
pub fn said_beside(lines: &[(&str, &Value)], at: usize) -> bool {
    let Some((topic, data)) = lines.get(at) else { return false };
    let moved = |line: &&(&str, &Value)| line.0 == "board.item.moved";
    match *topic {
        "card.approved" => lines.get(at + 1).filter(moved).is_some_and(|(_, then)| then[DID] == PASSED),
        "card.finished" => {
            let came = lines[..at].iter().rev().find(moved);
            came.is_some_and(|(_, before)| !before["to"].is_null() && before["to"] == data["stage"])
        }
        _ => false,
    }
}

/// A sentence with what `data` says in braces filled in, and a part in
/// square brackets said only when `data` has everything it names.
pub fn sentence_of(sentence: &str, data: &Value, who: &str) -> String {
    let mut out = String::new();
    let mut rest = sentence;
    // A part in square brackets is said only when what it names is there.
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']') else { break };
        out.push_str(&filled(&rest[..open], data, who).0);
        let (part, all_there) = filled(&rest[open + 1..open + close], data, who);
        if all_there {
            out.push_str(&part);
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(&filled(rest, data, who).0);
    out
}

/// A piece of a sentence with what it names in braces filled in, and
/// whether the event had something to say for every name in it.
fn filled(piece: &str, data: &Value, who: &str) -> (String, bool) {
    let (mut out, mut all_there) = (String::new(), true);
    let mut rest = piece;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        let name = rest[open + 1..open + close].trim();
        match (name, data.get(name)) {
            ("actor", _) => out.push_str(who),
            (_, said) => {
                // An empty list says nothing, as an empty text does.
                all_there &= said.is_some_and(|value| {
                    !value.is_null()
                        && value.as_str() != Some("")
                        && value.as_array().is_none_or(|all| !all.is_empty())
                });
                out.push_str(&said.map(shown).unwrap_or_default());
            }
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    (out, all_there)
}

/// What an event of a row says the row was written for, where it is the
/// factory's own doing (`typed::through::credit`): a pipeline's name, or
/// the behaviour's that keeps its table.
pub const CREDIT: &str = "credit";

/// What a line or a write says it was done for ([`CREDIT`]), where it does.
pub fn credit(data: &Value) -> Option<&str> {
    data.get(CREDIT).and_then(Value::as_str).filter(|credit| !credit.is_empty())
}

/// The actor a row is stamped as made or last edited by where what wrote
/// it was the factory's own doing for something ([`credit`]):
/// `system:Build times`, said as the factory's bot with that after it.
pub fn credited(data: &Value) -> Option<String> {
    credit(data).map(|credit| format!("system:{credit}"))
}

/// The behaviour a line says did what it is about, where a step of one
/// did: nothing for anybody else's doing.
pub fn through(data: &Value) -> Option<&str> {
    data.get("through").and_then(Value::as_str).filter(|behaviour| !behaviour.is_empty())
}

/// What a line says did it, by the name it is known by: a behaviour that
/// stands in for a text runs under its name and version (`std/feature@6`),
/// and is said by its name alone, as the text was (`std/feature`).
pub fn bare(behaviour: &str) -> &str {
    match behaviour.rsplit_once('@') {
        Some((name, version)) if !name.is_empty() && !version.is_empty() => name,
        _ => behaviour,
    }
}

/// The agent whose decision what a behaviour's step did was (a rung of a
/// project's chain that looked at a card), by its name: such a line is
/// the agent's, with the behaviour said after it as detail. Nothing where
/// the step was told nobody's, or somebody's who is no agent.
pub fn decided(data: &Value) -> Option<&str> {
    let agent =
        data.get("decided").and_then(Value::as_str).and_then(|decided| decided.strip_prefix("agent:"));
    agent.filter(|name| !name.is_empty())
}

/// What is said after a line's sentence of whose work a behaviour's step
/// was told it did it from: ` from what shop-architect-1 wrote`, and
/// nothing where it was told nobody's, or somebody's who is no agent.
pub fn from_what(data: &Value) -> String {
    let agent = data.get("wrote").and_then(Value::as_str).and_then(|wrote| wrote.strip_prefix("agent:"));
    match agent.filter(|name| !name.is_empty()) {
        Some(name) => format!(" from what {name} wrote"),
        None => String::new(),
    }
}

/// Who a line says did what it is about, and what it says, as they are
/// read now: of what a behaviour's step did, the factory's bot by the name
/// `bot` it has now, in place of the name the line was written with (the
/// bot as it was called then, or the behaviour, as a line from before this
/// said), with what it was done for after the bot's name where the line
/// says ([`credit`]) and whose work it was done from after the sentence;
/// and where the step did what an agent decided, that agent. Anybody
/// else's line is as it was written.
pub fn as_called(who: &str, said: &str, data: &Value, bot: &str) -> (String, String) {
    if through(data).is_none() {
        return (who.to_string(), said.to_string());
    }
    if let Some(agent) = decided(data) {
        let said = match who {
            "" => said.to_string(),
            written => said.replacen(written, agent, 1),
        };
        return (agent.to_string(), said);
    }
    // What it was done for, after the bot: `conductor (Build times)`.
    let bot = credit(data).map_or_else(|| bot.to_string(), |credit| format!("{bot} ({credit})"));
    let mut said = match who {
        "" => said.to_string(),
        written => said.replacen(written, &bot, 1),
    };
    let after = from_what(data);
    if !after.is_empty() && !said.contains(after.trim_start()) {
        said.push_str(&after);
    }
    (bot, said)
}

/// A line of something said on a record that is a reply, in words: the
/// usual `<who> said: <words>` said as `<who> replied to <them>: <words>`,
/// whoever said what it answers (`to`), and a table's own words for it
/// with who it answers after them. Where who that was is not known, it
/// says that it replied.
pub fn replied(line: &str, who: &str, to: Option<&str>) -> String {
    let usual = format!("{who} said: ");
    match (line.strip_prefix(&usual), to) {
        (Some(words), Some(to)) => format!("{who} replied to {to}: {words}"),
        (Some(words), None) => format!("{who} replied: {words}"),
        (None, Some(to)) => format!("{line} (replying to {to})"),
        (None, None) => format!("{line} (a reply)"),
    }
}
