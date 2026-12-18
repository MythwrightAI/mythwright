//! What is done with every card a line's parts list in one act: each still
//! to be decided passed, or failed with the one reason, or the same words
//! said on each. Each card is pressed as one is ([`crate::press`]) and said
//! on as anything said on a card is, so nothing of it is a second way; what
//! is one is the asking, so that whoever asks of twelve cards asks once and
//! is told what came of each. A card that refuses keeps none of the others
//! back, and is said with why.

use kernel::parts::{Part, Told, Verdict};
use kernel::{Error, Principal, Result};
use serde_json::{Value, json};
use studio::Studio;

/// What is asked of every card a line lists.
enum Asked<'a> {
    /// Each that waits, with why, which a fail says on each.
    Decide(Verdict, &'a str),
    /// Each that is on its board, whatever was decided.
    Say(&'a str),
}

impl<'a> Asked<'a> {
    fn read(body: &'a Value) -> Result<Asked<'a>> {
        let words = |key: &str| body.get(key).and_then(Value::as_str).unwrap_or_default().trim();
        match words("do") {
            "comment" if words("body").is_empty() => {
                Err(Error::invalid("say what is said on every card: `body`, the words"))
            }
            "comment" => Ok(Asked::Say(words("body"))),
            verdict => {
                Verdict::read(verdict).map(|verdict| Asked::Decide(verdict, words("reason"))).map_err(|_| {
                    Error::invalid("say what is done with every card: `do` is `pass`, `fail` or `comment`")
                })
            }
        }
    }
}

/// Does what `body` asks (`do`: `pass`, `fail` with `reason`, or `comment` with `body`) with every card the line `id`
/// lists, as `who`, said as `actor`: which cards it was done with, and which refused, each with why.
pub async fn all(studio: &Studio, (who, actor): (&Principal, &str), id: &str, body: &Value) -> Result<Value> {
    let asked = Asked::read(body)?;
    let line = studio.channels.inbox.one(who, id).await?;
    who.require("board:write")?;
    let told = Told { first: line.created, last: line.raised };
    let parts = kernel::parts::of(line.parts.as_ref().unwrap_or(&Value::Null));
    let lists: Vec<_> = parts
        .iter()
        .enumerate()
        .filter_map(|(at, part)| match part {
            Part::Cards(cards) => Some((at + 1, cards)),
            _ => None,
        })
        .collect();
    if lists.is_empty() {
        return Err(Error::invalid(format!("the line `{id}` lists no cards")));
    }
    // Said before anything is done, where it is the same for every card.
    if let Asked::Decide(Verdict::Fail, "") = asked
        && lists.iter().any(|(_, cards)| cards.reason)
    {
        return Err(Error::invalid(
            "cards are failed here only with why: say it once (`reason`), and it is said on each",
        ));
    }
    let (mut seen, mut done, mut refused) = (Vec::new(), Vec::new(), Vec::new());
    for (part, cards) in lists {
        for card in crate::listed(studio, who, cards, told).await? {
            let name = card["id"].as_str().unwrap_or_default().to_string();
            let takes = match asked {
                Asked::Decide(..) => card["waits"] == true,
                Asked::Say(_) => card["gone"] != true,
            };
            // One that two parts list is one card.
            if !takes || seen.contains(&name) {
                continue;
            }
            seen.push(name.clone());
            let came = match &asked {
                Asked::Decide(verdict, reason) => {
                    let press = json!({ "verdict": verdict.as_str(), "reason": reason });
                    crate::press(studio, (who, actor), (id, part, &name), &press).await.map(drop)
                }
                Asked::Say(words) => studio.records.comment(&name, words, false, who, None).await.map(drop),
            };
            match came {
                Ok(()) => done.push(json!(name)),
                Err(why) => refused.push(json!({ "card": name, "why": why.message })),
            }
        }
    }
    Ok(json!({ "line": line.id, "cards": done, "refused": refused }))
}
