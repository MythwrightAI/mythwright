//! A card a stage is not for passes through its column untouched (card
//! 1145): what the three stages share of it.
//!
//! A stage asks `item.passes` (`agents::passing`, over
//! `deciding::passing`) of a card that has come to its column only where
//! its row says which cards it is for (`only`, `skip`) or the card says
//! which stages it skips or goes through (`skips`, `through`), so that a
//! stage that says nothing, with a card that says nothing, decides what it
//! always did with no step more. One it is not for is said to have passed
//! through (`stage.passed`) and is moved on, with why as the note of
//! its move, which its history says. Where the stage merges what it passes
//! (a review whose row says `merge`), the card's work is merged first, as a
//! passed card's is: passing it through skips the looking, not the merge.
//! A card whose stage has begun with it goes on as it began; a change of
//! the row reaches the cards that come, and those waiting in the column,
//! which the stage looks at again.

use serde_json::{Value, json};

use crate::stage::{row, row_or, row_text};
use crate::stepped::{Did, Steps, shown};

/// Whether a list a row or a card holds says something.
fn says(value: &Value) -> bool {
    match value {
        Value::Array(all) => all.iter().any(|one| !shown(one).trim().is_empty()),
        Value::String(words) => !words.trim().is_empty(),
        _ => false,
    }
}

/// Whether the stage's row or the card (`board.get` as it came) says which
/// stages it goes through: only then is it asked.
pub(crate) fn asks(steps: &Steps, card: &Did) -> bool {
    says(&row(steps, "only"))
        || says(&row(steps, "skip"))
        || says(card.at("/more/skips"))
        || says(card.at("/more/through"))
}

/// Whether the card `id`, in the stage's column, passes through it, to be
/// handed on to where `pass` says: what `item.passes` answered where it
/// does; nothing where it is the stage's (or what was asked could not
/// say, which the stage says where it reports, as what is wrong with its
/// row is). `None` while the run waits for the step.
pub(crate) fn passes(steps: &mut Steps, id: &str, card: &Did, pass: &str) -> Option<Option<Did>> {
    if !card.ok || !asks(steps, card) {
        return Some(None);
    }
    let asked = json!({
        "id": id, "column": row_text(steps, "column"), "title": row_text(steps, "title"),
        "only": row_or(steps, "only", json!([])), "skip": row_or(steps, "skip", json!([])), "pass": pass,
    });
    let came = steps.step("passes", "item.passes", asked)?;
    let channel = steps.text("channel");
    let said = came.text_or("/said", "");
    // A look only for what was missed finds the card as it was: what is wrong was said as it came.
    if !said.is_empty() && !channel.is_empty() && !crate::stage::missed(steps) {
        steps.step(
            "passes-said",
            "channel.post",
            json!({ "channel": channel, "body": format!("{id}: {said}") }),
        )?;
    }
    Some(came.holds("/passes").then_some(came))
}

/// The note of the move that passes a card through: what its history says.
fn note(steps: &Steps, passed: &Did) -> String {
    let title = match row_text(steps, "title") {
        none if none.is_empty() => row_text(steps, "column"),
        title => title,
    };
    let stage = deciding::rules::called(&title);
    format!("{}{stage}: {}", deciding::passing::PASSED, passed.text_or("/why", ""))
}

/// Says the card passed through, and moves it on to `to`, with why. One that
/// was `tried` before could not be moved on, which was said then: it is tried
/// again, and that it passed is said only once it did.
fn said_and_moved(steps: &mut Steps, id: &str, passed: &Did, to: &Value, tried: bool) -> Option<()> {
    let said = json!({
        "topic": "stage.passed", "card": id, "project": steps.text("project"),
        "stage": row(steps, "column"), "to": to, "why": passed.at("/why"), "by": passed.at("/by"),
    });
    let moved = json!({ "id": id, "to": to, "note": note(steps, passed) });
    if tried {
        if steps.step("passed-on", "board.move", moved)?.ok {
            steps.must("passed", "emit", said)?;
        }
        return Some(());
    }
    steps.must("passed", "emit", said)?;
    let on = steps.step("passed-on", "board.move", moved)?;
    let channel = steps.text("channel");
    if on.failed && !channel.is_empty() {
        let body = format!(
            "{id} could not pass through {} to {}: {}",
            row_text(steps, "column"),
            shown(to),
            on.error_or("the move was refused")
        );
        steps.step("passed-refused", "channel.post", json!({ "channel": channel, "body": body }))?;
    }
    Some(())
}

/// Hands on a card the stage passes through, where it does not merge. Where
/// it was `tried` before, as any card is that a look only for what was missed
/// finds where cards are worked or planned, it is not said again that it
/// cannot be.
pub(crate) fn on(steps: &mut Steps, id: &str, passed: &Did, tried: bool) -> Option<()> {
    let to = passed.at("/to").clone();
    said_and_moved(steps, id, passed, &to, tried)
}

/// Hands on a card a stage that merges passes through: its work merged
/// first by what merges a passed card here (`merges`, called as the review
/// stage calls it once a card is approved), then on to where that says, or
/// back where the merge sends it, or left for a person where it says so.
pub(crate) fn merged(steps: &mut Steps, id: &str, passed: &Did, card: &Did, merges: &Value) -> Option<()> {
    let with = json!({
        "project": steps.text("project"), "item": id, "title": card.text_or("/title", ""),
        "here": row(steps, "column"), "pass": passed.at("/to"), "fail": row(steps, "fail"),
        "by": "", "words": passed.at("/why"), "approved": 0, "against": 0, "looked": 0,
    });
    let called = json!({ "blueprint": merges, "as": format!("merge-{id}-{}", crate::stage::seq(steps)), "with": with });
    let merge = steps.must("passed-merge", "call", called)?;
    let (came, says) = (merge.text_or("/came", ""), merge.text_or("/says", ""));
    match came.as_str() {
        "on" => {
            let to = match merge.at("/to") {
                Value::Null => passed.at("/to").clone(),
                to => to.clone(),
            };
            said_and_moved(steps, id, passed, &to, false)
        }
        "back" => {
            let moved = json!({ "id": id, "to": row(steps, "fail"), "note": says, "uncounted": merge.or("/behind", json!(false)) });
            steps.must("passed-back", "board.move", moved)?;
            Some(())
        }
        "left" => {
            let channel = steps.text("channel");
            if !channel.is_empty() {
                steps.step("passed-left", "channel.post", json!({ "channel": channel, "body": says }))?;
            }
            let said =
                json!({ "topic": "card.left", "card": id, "project": steps.text("project"), "why": says });
            steps.must("passed-gone", "emit", said)?;
            Some(())
        }
        _ => Some(()),
    }
}
