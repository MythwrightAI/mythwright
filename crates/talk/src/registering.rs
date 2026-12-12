//! Invitations to register that name a channel (card 1349): listed among
//! the channel's waiting invitations, and taken from it by Remove.
//!
//! An invitation to register keeps the channels it brings whoever
//! registers with it as words of the channels' own ([`crate::invited::brings`]),
//! which the accounts keep without reading (`people::bringing`). So the
//! channels read those words here, and say what becomes of each channel
//! named, in the write that changes the invitation: `channel.registering`,
//! `made` as the invitation is made, `taken` as one channel is taken from
//! it, `withdrawn` where that leaves it naming nothing, when it stops
//! working. Somebody registering with it is said as they are added or asked
//! (`channel.joined`, `channel.invited`).
//!
//! **Who reads one** is whoever reads the channel, as with an invitation of
//! somebody who has an account; the email it is for is shown only to
//! whoever reads people's emails (`admin`, as `GET /api/accounts` takes),
//! and its code to nobody: it is known by an id made from the code.
//!
//! **Removed**, the channel is taken from it and nothing else is: an
//! invitation that names other channels, a workspace, projects or groups
//! still lets them register, and brings them the rest. One that named this
//! channel alone was made for it, and is withdrawn whole: it stops working
//! from that write. Who removes one is who withdraws any invitation of the
//! channel: whoever manages it, or whoever made it while they may still
//! write there ([`Channels::may_withdraw`]).

use journal::Writing;
use kernel::{Error, Principal, Result, Source};
use serde::Serialize;
use serde_json::{Value, json};

use crate::channels::{Channel, Channels, read_channels};
use crate::door::called;

/// An invitation to register that names a channel, as the channel lists it.
#[derive(Clone, Debug, Serialize)]
pub struct Registering {
    /// What it is known by: never its code.
    pub id: String,
    /// The email it is for, to whoever reads people's emails; nothing for anybody else, nor where it names none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Whether it is for one email, said to whoever is not shown which.
    pub for_email: bool,
    /// Who made it, as an actor and by name.
    pub by: String,
    pub by_name: String,
    pub made: i64,
    pub expires: i64,
    /// Whether it names this channel and nothing else: removed, it is withdrawn whole.
    pub alone: bool,
}

/// What an invitation's words of the channels say: who made it, and the channels it names.
struct Brought {
    by: String,
    by_name: String,
    channels: Vec<String>,
}

fn brought(brings: &str) -> Brought {
    let said: Value = serde_json::from_str(brings).unwrap_or_default();
    let text = |key: &str| said[key].as_str().unwrap_or_default().to_string();
    let channels = said["channels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    Brought { by: text("by"), by_name: text("by_name"), channels }
}

/// Whether what an invitation brings names the channel `channel`.
pub fn names(brings: &str, channel: &str) -> bool {
    brought(brings).channels.iter().any(|one| one == channel)
}

/// An invitation (`id`, for `email`, made and running out then) that brings `brings` and `gives` anything else or
/// not, as `channel` lists it, its email shown where `shows_email`.
pub fn listed(
    channel: &str,
    (id, email, made, expires): (&str, Option<&str>, i64, i64),
    (brings, gives): (&str, bool),
    shows_email: bool,
) -> Registering {
    let said = brought(brings);
    Registering {
        id: id.to_string(),
        email: email.filter(|_| shows_email).map(str::to_string),
        for_email: email.is_some(),
        alone: !gives && said.channels.iter().all(|one| one == channel),
        by: said.by,
        by_name: said.by_name,
        made,
        expires,
    }
}

/// Says `channel.registering` of `channel` and the invitation `id`, as `status`, by `by` (called `by_name`).
fn say(
    writing: &mut Writing<'_>,
    channel: &Channel,
    id: &str,
    status: &str,
    (by, by_name): (&str, &str),
) -> rusqlite::Result<()> {
    let source = Source::actor(by).taking(channel.takes(&[]).as_deref());
    let mut data = json!({
        "channel": channel.id, "name": channel.name, "invitation": id, "status": status, "by": by, "by_name": by_name,
    });
    if let Some(project) = &channel.project {
        data["project"] = json!(project);
    }
    writing.say_here("channel.registering", source, data)?;
    Ok(())
}

/// In the write that makes the invitation `id`, which brings `brings`: each channel it names that is there, said.
pub fn made_in(writing: &mut Writing<'_>, brings: &str, id: &str) -> rusqlite::Result<()> {
    let said = brought(brings);
    for named in &said.channels {
        let Some(channel) =
            read_channels(writing.transaction(), "WHERE id = ?1", &[named.as_str()])?.into_iter().next()
        else {
            continue;
        };
        say(writing, &channel, id, "made", (&said.by, &said.by_name))?;
    }
    Ok(())
}

/// What taking a channel from an invitation came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unbrought {
    /// It brings this from now.
    Brings(String),
    /// It named nothing else, and is withdrawn whole.
    Withdrawn,
    /// It does not name the channel (any more): nothing changed, nothing said.
    NotNamed,
}

/// In the write that changes the invitation `id`, which brings `brings` and `gives` anything else or not: `channel`
/// taken from it by `by`, and said.
pub fn unbring_in(
    writing: &mut Writing<'_>,
    channel: &Channel,
    (id, brings, gives): (&str, &str, bool),
    by: &Principal,
) -> rusqlite::Result<Unbrought> {
    let said: Value = serde_json::from_str(brings).unwrap_or_default();
    if !names(brings, &channel.id) {
        return Ok(Unbrought::NotNamed);
    }
    let rest: Vec<String> = brought(brings).channels.into_iter().filter(|one| *one != channel.id).collect();
    let came = match (rest.is_empty(), gives) {
        (true, false) => Unbrought::Withdrawn,
        _ => {
            let mut now = said;
            now["channels"] = json!(rest);
            Unbrought::Brings(now.to_string())
        }
    };
    let status = if came == Unbrought::Withdrawn { "withdrawn" } else { "taken" };
    say(writing, channel, id, status, (&by.actor(), &by.name))?;
    Ok(came)
}

impl Channels {
    /// Refuses `by` where they may not take `channel` from an invitation to register that brings `brings`: it is
    /// whoever may withdraw any invitation of the channel ([`Channels::may_withdraw`]).
    pub async fn may_unbring(&self, channel: &Channel, brings: &str, by: &Principal) -> Result<()> {
        by.require(crate::kept::WRITE)?;
        let said = brought(brings);
        if self.may_withdraw(channel, &said.by, by).await {
            return Ok(());
        }
        Err(Error::denied(format!(
            "an invitation to register is taken from {} by whoever manages it, or by whoever made it, {}, while they \
             may still write there",
            called(channel),
            said.by_name
        )))
    }
}
