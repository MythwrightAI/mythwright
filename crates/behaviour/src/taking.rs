//! A take an agent asks for (`mw blueprint take`), as plain values: what
//! it asks to move onto which version, who may approve it, how it stands,
//! and the words it is said in. It is an ask of its own kind
//! ([`kernel::approvals::Kind::Take`]) beside a change of a record's cells
//! and a run's go-ahead, kept in the same table and decided at the same
//! door; what is decided of it is decided here, with a table of cases in
//! the kernel's suite.
//!
//! An instance runs as whoever applied it, and a take gives it another
//! text to run with that authority. So an agent never takes what somebody
//! else applied on its own: it asks, and the take is approved by whoever
//! applied what it moves ([`may`]). Approved, each instance is applied
//! again as the one who applied it, holding what they hold now, and never
//! as the agent nor as whoever approved: the take is the agent's act,
//! credited to it with the approver named. What somebody other than a
//! person applied (the factory, a conductor, another agent) is approved
//! by a person who holds everything that holds, so that nobody gives by
//! approving what they could not do themselves.

use serde_json::{Value, json};

use kernel::approvals::{LASTS_MS, Status};

/// What approving takes beside being whom [`may`] lets: what applying does.
pub const TAKES: &str = "blueprints:run";

/// One instance a take moves: its id, its key, and the version it runs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moved {
    pub id: String,
    pub key: String,
    pub was: String,
}

/// What an agent asked to be taken, as an ask keeps it: the blueprint, the
/// version it is to take (and its source, which is what is applied), whom
/// its instances run as, those instances, and what the version may use.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Taking {
    pub behaviour: String,
    pub version: String,
    pub source: String,
    /// Who applied what it moves, as an actor (`user:<id>` for a person
    /// and for a key of theirs), and by name.
    pub applier: String,
    pub applier_name: String,
    /// Whether that is a person, who alone approves the take of their own.
    pub person: bool,
    pub instances: Vec<Moved>,
    /// What the version may use, as whoever it runs as must hold it.
    pub needs: Vec<String>,
}

impl Taking {
    /// As an ask keeps it (its `cells`).
    pub fn kept(&self) -> Value {
        let instances: Vec<Value> = self
            .instances
            .iter()
            .map(|one| json!({ "id": one.id, "key": one.key, "was": one.was }))
            .collect();
        json!({
            "blueprint": self.behaviour, "version": self.version, "source": self.source,
            "applier": self.applier, "applier_name": self.applier_name, "person": self.person,
            "instances": instances, "needs": self.needs,
        })
    }

    /// Read back; what is not there is nothing.
    pub fn read(kept: &Value) -> Taking {
        let text = |value: &Value, key: &str| value[key].as_str().unwrap_or_default().to_string();
        let list = |key: &str| kept[key].as_array().cloned().unwrap_or_default();
        Taking {
            behaviour: text(kept, "blueprint"),
            version: text(kept, "version"),
            source: text(kept, "source"),
            applier: text(kept, "applier"),
            applier_name: text(kept, "applier_name"),
            person: kept["person"].as_bool().unwrap_or(false),
            instances: list("instances")
                .iter()
                .map(|one| Moved { id: text(one, "id"), key: text(one, "key"), was: text(one, "was") })
                .collect(),
            needs: list("needs").iter().filter_map(Value::as_str).map(str::to_string).collect(),
        }
    }

    /// The keys of what it moves, for saying so.
    pub fn keys(&self) -> Vec<&str> {
        self.instances.iter().map(|one| one.key.as_str()).collect()
    }
}

/// Somebody deciding whether a take may be made.
#[derive(Clone, Copy, Debug)]
pub struct Deciding<'a> {
    /// Who, as an actor (`user:<id>`; a key is its maker's account).
    pub by: &'a str,
    /// Whether they are a person: an agent, a device or the system is not.
    pub person: bool,
    /// Whether they hold what applying takes ([`TAKES`]).
    pub holds: bool,
    /// Whether they hold everything whoever applied what it moves holds
    /// now: asked only where that is not a person.
    pub covers: bool,
    /// Who asked, as an actor.
    pub asker: &'a str,
    /// Who applied what it moves, as an actor, and whether a person.
    pub applier: &'a str,
    pub applier_person: bool,
    pub applier_name: &'a str,
}

/// Whether `deciding` may approve or decline: why not, in a sentence.
pub fn may(deciding: &Deciding<'_>) -> Result<(), String> {
    if !deciding.person {
        return Err("a take is approved by a person, never by an agent".into());
    }
    if deciding.by == deciding.asker {
        return Err("you asked for this take: whoever applied what it moves approves it".into());
    }
    if deciding.applier_person && deciding.by != deciding.applier {
        return Err(format!(
            "what this take moves runs as {}, who applied it, and they alone approve its taking another version",
            deciding.applier_name
        ));
    }
    if !deciding.applier_person && !deciding.covers {
        return Err(format!(
            "what this take moves runs as {}, and it is approved by somebody who holds everything that holds, \
             which you do not",
            deciding.applier_name
        ));
    }
    if !deciding.holds {
        return Err(format!(
            "taking another version is applying it, which takes `{TAKES}`, and you do not hold it"
        ));
    }
    Ok(())
}

/// How a take asked at `at` of `version` stands at `now`, the name finding
/// `finds` there now: one that waited its time is expired, and one whose
/// name finds another version since (loaded again, or taken away) is
/// stale, so that nobody approves a version that is no longer what begins.
pub fn stands(status: Status, at: i64, (version, finds): (&str, &str), now: i64) -> Status {
    match status {
        Status::Waiting if now - at >= LASTS_MS => Status::Expired,
        Status::Waiting if version != finds => Status::Stale,
        other => other,
    }
}

/// How many, in words: `tally`, or `3 instances` where more than one.
fn what(taking: &Taking) -> String {
    match taking.keys().as_slice() {
        [one] => format!("`{one}`"),
        keys => format!("{} instances ({})", keys.len(), keys.join(", ")),
    }
}

/// The words of the line whoever may decide is told by.
pub fn line(asker: &str, project: &str, taking: &Taking) -> String {
    let behaviour = kernel::text::unversioned(&taking.behaviour);
    format!(
        "{asker} asks to move {} of {behaviour} in {project} onto version {}, running as {} as it does now",
        what(taking),
        taking.version,
        taking.applier_name
    )
}

/// What whoever asked is told came of it, in a sentence: `by` is whoever
/// decided, by name, and `why` what they said.
pub fn decided(status: Status, taking: &Taking, by: &str, why: &str) -> String {
    let because = if why.trim().is_empty() { String::new() } else { format!(": {}", why.trim()) };
    let (behaviour, version) = (kernel::text::unversioned(&taking.behaviour), &taking.version);
    let moved = what(taking);
    match status {
        Status::Waiting => {
            format!("Your take of {moved} of {behaviour} onto version {version} waits to be approved.")
        }
        Status::Approved => format!(
            "{by} approved your take: {moved} of {behaviour} take version {version}, and run as {} as before.",
            taking.applier_name
        ),
        Status::Declined => {
            format!("{by} declined your take of {moved} of {behaviour} onto version {version}{because}.")
        }
        Status::Stale => format!(
            "Your take of {moved} of {behaviour} onto version {version} was not made: {behaviour} finds another \
             version there since. Ask again for what it finds now."
        ),
        Status::Expired => format!(
            "Your take of {moved} of {behaviour} onto version {version} waited its time without being decided, \
             and nothing was taken."
        ),
        Status::Withdrawn => {
            format!("Your take of {moved} of {behaviour} onto version {version} was withdrawn.")
        }
    }
}
