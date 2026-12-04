//! `std/asks`: what a fleet's worker asks or reports for a person about a
//! card, said where its stage row and the card say (`deciding::asks`).
//!
//! On the card first, the usual: it is said there as the worker's own
//! comment, naming the card's lead (`record.lead`), which asks the lead
//! there as card talk does (`kernel::talked`, a worker asking); a
//! question is said there by the fleet's telling already (`std/told`,
//! naming the lead too), and is not said twice. Then it waits, on the
//! runner's clock, for anybody but the worker to say something on the
//! card, or for the card to move on from where it was (passed, merged,
//! moved by a person or the fleet). Once either is so, nothing more goes:
//! an answer to a question is taken up by the card's round as any answer
//! is. Where nobody has within
//! the wait, it is said where the fleet reports, with a link to the card,
//! naming the lead, or nobody where there is none; or nowhere, where that
//! is said. In the channel first, the worker's turn and its round say it
//! there as they always did, and this names the lead there, where there
//! is one, and that is all.
//!
//! It keeps what it does, so a wait the daemon was stopped in is waited
//! out from where it was, an answer said while it was away is heard, and
//! what it says it says once.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{Stands, Steps, ended, meta, one_of, takes};

pub const NAME: &str = "std/asks";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "Says what a fleet's worker asks or reports for a person about a card, on the card or where its stage says.";
pub const VERSION: &str = "1";

pub fn behaviour() -> Stands {
    let text = |default: &str| Some(json!(default));
    let takes = takes(&[
        ("project", "text", None, "The project it is of."),
        ("item", "text", None, "The card."),
        ("by", "text", None, "The agent whose words it is: whoever worked the card."),
        (
            "kind",
            "text",
            text("report"),
            "What it is: `asked`, a question; `left`, the card is left for a person; `report`, what was done.",
        ),
        ("says", "text", None, "What is said, in the worker's words."),
        ("channel", "text", text(""), "Where the fleet reports; nowhere, if empty."),
        ("first", "text", text("card"), "Where it is said first: `card` or `channel`."),
        (
            "wait",
            "text",
            text("1h"),
            "How long it waits on the card for an answer, as `1h`; for good, if empty.",
        ),
        (
            "then",
            "text",
            text("channel"),
            "Where it goes where nobody answers on the card: `channel` or `nowhere`.",
        ),
        ("lead", "text", text(""), "Whom it names, by name: the card's lead; nobody, if empty."),
        (
            "posted",
            "flag",
            Some(json!(false)),
            "It is said on the card already: a question, which the fleet's telling says there.",
        ),
        (
            "after",
            "int",
            Some(json!(0)),
            "With `posted`: the number of what was said in the project just before it.",
        ),
        ("asking", "text", text(""), "Which saying of the card's this is, in a word of whatever starts it."),
        (
            "moved",
            "list",
            Some(json!([])),
            "How the card came to be where it was as this was begun (its `moved`): moved on since, it was acted \
             on, and nothing more goes.",
        ),
    ]);
    let takes = one_of(takes, "first", &["card", "channel"]);
    let takes = one_of(takes, "then", &["channel", "nowhere"]);
    let takes = one_of(takes, "kind", &["asked", "left", "report"]);
    let mut meta = meta(
        NAME,
        VERSION,
        DESCRIPTION,
        takes,
        &["record.ask", "channel.post", "board.get"],
        &["board", "records", "channels"],
    );
    // Kept as it goes: a wait is not begun again by a stop.
    meta.keeps_nothing = false;
    Stands { meta, next }
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    match said(&mut steps) {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

fn said(steps: &mut Steps) -> Option<()> {
    let (item, by, says) = (steps.text("item"), steps.text("by"), steps.text("says"));
    let (channel, lead, wait) = (steps.text("channel"), steps.text("lead"), steps.text("wait"));
    if steps.text("first") == "channel" {
        if !channel.is_empty() {
            let body = told(steps, None);
            steps.must("told", "channel.post", json!({ "channel": channel, "body": body }))?;
        }
        return Some(());
    }
    let after = match steps.flag("posted") {
        true => steps.about("after"),
        false => {
            let naming = if lead.is_empty() { json!([]) } else { json!([lead]) };
            let asked = json!({
                "id": item, "says": says, "asker": by, "naming": naming,
                "once": format!("asks {}", steps.text("asking")),
            });
            steps.must("said", "record.ask", asked)?.at("/at").clone()
        }
    };
    if wait.is_empty() {
        return Some(());
    }
    // Moved on before the wait listens (passed at once, say), it was acted
    // on: the wait hears what is said and done from the saying on.
    let now = steps.step("now", "board.get", json!({ "id": item }))?;
    if !now.ok || now.or("/moved", json!([])) != steps.about("moved") {
        return Some(());
    }
    // Anybody but the worker, a person or an agent, saying something on
    // the card of their own, not what a behaviour's step says there; or
    // the card moved on from where it was: either way it was acted on.
    let heard = format!(
        "event.data.id == {card} && ((event.topic == 'board.item.moved') || ((event.data.through ?? '') == '' && \
         string(event.data.by) != {worker} && (starts_with(string(event.data.by), 'user:') || \
         starts_with(string(event.data.by), 'key:') || starts_with(string(event.data.by), 'agent:'))))",
        card = Value::from(item.clone()),
        worker = Value::from(format!("agent:{by}")),
    );
    let waited = json!({
        "event": "record.commented,board.item.moved", "where": heard, "after": after, "timeout": wait,
    });
    let answered = steps.must("answered", "wait", waited)?;
    if answered.at("/timed_out") != &json!(true) || steps.text("then") != "channel" || channel.is_empty() {
        return Some(());
    }

    let body = told(steps, Some(&wait));
    steps.must("told", "channel.post", json!({ "channel": channel, "body": body }))?;
    Some(())
}

/// What is said where the fleet reports: whom it names, who said what on
/// which card, with a link to the card, and, after a wait, that nobody
/// answered there.
fn told(steps: &Steps, waited: Option<&str>) -> String {
    let (item, by, lead) = (steps.text("item"), steps.text("by"), steps.text("lead"));
    let link = format!("[{item}](/{}/board#{item})", steps.text("project"));
    let named = if lead.is_empty() { String::new() } else { format!("@{lead} ") };
    let did = match steps.text("kind").as_str() {
        "asked" => "asked",
        "left" => "left it for a person",
        _ => "reported",
    };
    match waited {
        Some(wait) => format!(
            "{named}{by} {did} on {link} (on the card, where nobody has answered in {wait}):\n\n{}",
            steps.text("says").trim()
        ),
        // Said in the channel first, it was said there by its agent and
        // the round, and this names the lead.
        None => format!("{named}{by} {did} on {link}, as said here."),
    }
}
