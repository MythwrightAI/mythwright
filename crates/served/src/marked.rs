//! Messages somebody marked to come back to, as they are handed out
//! (card 707): what a person saved for themselves (`talk::saved`), and
//! what a channel pins for everybody in it among its tabs (`talk::pins`,
//! the kind `message` of `kernel::pinned`), each pinned message handed
//! with what it says so that whoever lists them reads none of them again.
//!
//! Each message is read as the one asking may read it (`talk` holds them
//! to that), and what is attached to it as they may read that
//! ([`crate::attachments::seen_all`]), as every message handed out is.

use kernel::{Principal, Result};
use serde_json::{Value, json};
use studio::Studio;

use talk::saved::Listed;

use crate::attachments::seen_all;

/// `who`'s own saved messages and inbox lines, a window at a time: the latest saved
/// first, after `before` where that names one of them; every one's id;
/// and whether there are more.
pub async fn saved(
    studio: &Studio,
    who: &Principal,
    before: Option<&str>,
    limit: Option<usize>,
) -> Result<Value> {
    let limit = limit.unwrap_or(talk::saved::WINDOW);
    let (mut lines, ids, more) = studio.channels.saved(who, before, limit).await?;
    // Of the messages alone: a line of the inbox saved as itself has nothing attached.
    let mut messages: Vec<_> =
        lines.iter_mut().filter_map(saved_message).map(|message| message.clone()).collect();
    seen_all(studio, who, &mut messages).await;
    for (kept, message) in lines.iter_mut().filter_map(saved_message).zip(messages) {
        *kept = message;
    }
    Ok(json!({ "saved": lines, "ids": ids, "more": more }))
}

/// Saves the message or inbox line `id` to `who`'s own list, or takes it off, and says
/// whether it is saved now and whether that changed anything.
pub async fn save(studio: &Studio, who: &Principal, id: &str, saving: bool) -> Result<Value> {
    let changed = match saving {
        true => studio.channels.save(id, who).await?,
        false => studio.channels.unsave(id, who).await?,
    };
    Ok(json!({ "message": id, "saved": saving, "changed": changed }))
}

/// The pins of `channel` for everybody in it that `who` may read (`pins`
/// as `agents::Agents::pins_seen` lists them), each pinned message with the
/// message as it reads now.
pub async fn pins(agents: &agents::Agents, studio: &Studio, channel: &str, who: &Principal) -> Result<Value> {
    let seen = agents.pins_seen(channel, who).await?;
    let reader = studio.channels.may_read(channel, who).await?;
    let mut pins = Vec::with_capacity(seen.len());
    for pin in seen {
        let mut said = json!(pin);
        if pin.tab.kind == "message"
            && let Ok(message) =
                studio.channels.message(&reader, pin.tab.id.as_deref().unwrap_or_default()).await
        {
            let mut one = vec![message];
            seen_all(studio, who, &mut one).await;
            said["message"] = json!(one.remove(0));
        }
        pins.push(said);
    }
    Ok(json!({ "pins": pins }))
}

/// The message of one of the list, where it is one.
fn saved_message(one: &mut Listed) -> Option<&mut talk::Message> {
    match one {
        Listed::Message(saved) => Some(&mut saved.message),
        Listed::Line(_) => None,
    }
}
