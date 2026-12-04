//! Every bot there is, for whoever reads about them (the Members page's
//! Bots, `mw bots`): of each channel somebody reads, each bot in it other
//! than the factory's own, with what runs it where that is read. A bot is
//! something a blueprint takes part in a channel as (`std/bot`, or one of
//! somebody's own that joins as its name): it is found as a member of the
//! channel, and what runs it as the instance that posts there under that
//! name ([`posts_in`]). One applied that is not in its channel yet, or
//! that failed before it came in, is found by its blueprint's name.
//!
//! A council (`std/council`) is listed here too, as what it is: a
//! member of its own kind (`council:<name>`), with its settings, which
//! are the params of the instance that runs it.
//!
//! Nothing is kept for it: it is worked out from the channels and the
//! instances as they are, so that it says nothing a reader could not
//! read of either.

use conductor::{Engine, InstanceFilter, InstanceInfo};
use kernel::Result;
use serde_json::{Value, json};

use crate::channels::{Channel, bot_actor, kind_of, taking_part};

/// What ships as a bot: its instances are bots even before they come in.
pub const SHIPPED: &str = "std/bot";

/// What ships as a council, which is listed as a bot is.
pub const COUNCIL: &str = "std/council";

/// What a bot that is given no name is called (`std/bot`'s `name`).
const UNNAMED: &str = "bot";

/// What kind of member what `instance` runs takes part as: a council for
/// what ships as one, else a bot.
fn kind_run(instance: &InstanceInfo) -> &'static str {
    if kernel::worded::bare(&instance.behaviour) == COUNCIL { "council" } else { "bot" }
}

/// The actor `instance` takes part as, called `name`.
fn actor_of(instance: &InstanceInfo, name: &str) -> String {
    taking_part(kind_run(instance), name).unwrap_or_else(|_| bot_actor(name))
}

/// A bot of a channel, with what runs it where that was asked and found.
#[derive(Clone, Debug)]
pub struct Bot {
    pub actor: String,
    /// `bot`, or `council` for one that asks several and counts what they said.
    pub kind: String,
    pub name: String,
    pub channel: String,
    /// What the channel is called: an open one its name, a kept one its title.
    pub called: String,
    /// Whether the channel is kept to its members, which says how it is named (`#general`, or a title).
    pub kept: bool,
    pub project: Option<String>,
    /// What brings it in: what it is named by in what is said (`@uptime`).
    pub answers: String,
    /// Whether it is in the channel yet.
    pub member: bool,
    pub instance: Option<InstanceInfo>,
}

/// The instances that say they post in `channel`: each has a param or a
/// word of state called `channel` that names it, by id or by name. Of an
/// instance and what it started, the one at the top: stopping that stops
/// the rest.
pub fn posts_in<'a>(channel: &Channel, live: &'a [InstanceInfo]) -> Vec<&'a InstanceInfo> {
    let found: Vec<&InstanceInfo> = live.iter().filter(|one| names(channel, one)).collect();
    let under = |one: &InstanceInfo| {
        one.parent.as_ref().is_some_and(|parent| found.iter().any(|other| &other.id == parent))
    };
    found.iter().copied().filter(|one| !under(one)).collect()
}

/// Whether `instance` says it posts in `channel`.
fn names(channel: &Channel, instance: &InstanceInfo) -> bool {
    let said = |value: Option<&Value>| {
        value.and_then(Value::as_str).is_some_and(|said| {
            let said = said.trim_start_matches('#');
            said == channel.id || said == channel.name
        })
    };
    said(instance.params.get("channel")) || said(instance.state.get("channel"))
}

/// The bot `instance` takes part as, where it says one: its `name`, or the
/// name a shipped bot is given unnamed.
fn called(instance: &InstanceInfo) -> Option<String> {
    match instance.params.get("name").and_then(Value::as_str) {
        Some(name) if !name.trim().is_empty() => Some(name.trim().to_string()),
        _ => match kernel::worded::bare(&instance.behaviour) {
            SHIPPED => Some(UNNAMED.to_string()),
            COUNCIL => Some("council".to_string()),
            _ => None,
        },
    }
}

/// Every bot of `channels` (those somebody reads), the factory's own
/// (`speaker`, what it is called now) left out; with what runs each from
/// `instances` (newest first), or nothing where those were not read.
/// Of several that run one bot, a live one before one that ended. In the
/// order of the channels, and within one as it has them; one applied
/// that is not in its channel yet after those that are.
pub fn listed(channels: &[Channel], instances: Option<&[InstanceInfo]>, speaker: &str) -> Vec<Bot> {
    let own = bot_actor(speaker);
    let all = instances.unwrap_or_default();
    let mut bots = Vec::new();
    for channel in channels {
        let here: Vec<&InstanceInfo> = all.iter().filter(|one| names(channel, one)).collect();
        let runs = |actor: &str| {
            let of = |one: &&&InstanceInfo| called(one).is_some_and(|name| actor_of(one, &name) == actor);
            here.iter().filter(of).find(|one| one.status.is_live()).or_else(|| here.iter().find(of)).copied()
        };
        let taking = |actor: &str| matches!(kind_of(actor), "bot" | "council" | "conductor") && actor != own;
        // A conductor is run by the live one of its channel's project, at the top under its key.
        let conducts = |one: &&InstanceInfo| {
            one.key == "conductor"
                && one.parent.is_none()
                && one.project == channel.project
                && one.status.is_live()
        };
        for member in channel.members.iter().filter(|one| taking(&one.actor)) {
            let run = match kind_of(&member.actor) {
                "conductor" => all.iter().find(conducts),
                _ => runs(&member.actor),
            };
            bots.push(bot(channel, &member.actor, &member.name, true, run.cloned()));
        }
    }
    // Applied, live and in no channel yet: a bot all the same, of the
    // channel it names.
    let taken: Vec<String> =
        bots.iter().filter_map(|one| one.instance.as_ref().map(|one| one.id.clone())).collect();
    for instance in all.iter().filter(|one| one.status.is_live() && !taken.contains(&one.id)) {
        let shipped = matches!(kernel::worded::bare(&instance.behaviour), SHIPPED | COUNCIL);
        let (Some(name), Some(channel)) =
            (called(instance), channels.iter().find(|one| names(one, instance)))
        else {
            continue;
        };
        let actor = actor_of(instance, &name);
        if shipped && actor != own && !bots.iter().any(|one| one.actor == actor && one.channel == channel.id)
        {
            bots.push(bot(channel, &actor, &name, false, Some(instance.clone())));
        }
    }
    // Each project's conductor first, as the factory's own is before them all.
    bots.sort_by_key(|one| one.kind != "conductor");
    bots
}

impl Bot {
    /// What is said of it, but the instance that runs it, which is shown
    /// as instances are shown where it is handed out: which blueprint and
    /// whether that runs, nothing for either where instances were not read.
    /// A council's settings, the params it runs with, are said where
    /// instances were read.
    pub fn said(&self, read: bool) -> Value {
        let instance = self.instance.as_ref();
        let settings = instance.filter(|_| read && self.kind == "council").map(|one| one.params.clone());
        json!({
            "actor": self.actor, "kind": self.kind, "name": self.name, "channel": self.channel,
            "called": self.called, "kept": self.kept, "project": self.project, "answers": self.answers,
            "member": self.member, "blueprint": instance.map(|one| one.behaviour.clone()),
            "status": instance.map(|one| one.status.as_str()),
            "running": read.then(|| instance.is_some_and(|one| one.status.is_live())),
            "settings": settings,
        })
    }
}

/// The instances a bot may be run by, newest first: every live one, and
/// every one of the shipped bot whatever became of it, so that one that
/// failed is said not to run.
pub async fn instances(engine: &Engine) -> Result<Vec<InstanceInfo>> {
    let live = InstanceFilter { live_only: true, limit: 10_000, ..InstanceFilter::default() };
    let mut all = engine.instances(live).await?;
    for shipped in [SHIPPED, COUNCIL] {
        let shipped =
            InstanceFilter { behaviour: Some(shipped.into()), limit: 1_000, ..InstanceFilter::default() };
        for one in engine.instances(shipped).await? {
            if !all.iter().any(|other| other.id == one.id) {
                all.push(one);
            }
        }
    }
    all.sort_by_key(|one| std::cmp::Reverse(one.created));
    Ok(all)
}

fn bot(channel: &Channel, actor: &str, name: &str, member: bool, instance: Option<InstanceInfo>) -> Bot {
    let (kind, handle) = actor.split_once(':').unwrap_or(("bot", actor));
    // A conductor is named after its project and the bot, not by its actor's project id.
    let handle = match kind {
        "conductor" => kernel::text::slug(name),
        _ => handle.to_string(),
    };
    Bot {
        actor: actor.to_string(),
        kind: kind.to_string(),
        name: name.to_string(),
        channel: channel.id.clone(),
        called: channel.title.clone().unwrap_or_else(|| channel.name.clone()),
        kept: channel.kept,
        project: channel.project.clone(),
        answers: format!("@{handle}"),
        member,
        instance,
    }
}
