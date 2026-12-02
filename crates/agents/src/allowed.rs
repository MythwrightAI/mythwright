//! What an agent is told of what its slot lets it do, as part of its
//! brief: what it may ask of the factory, by area, as the Tools panel
//! says it; what its program may do on the device (its wall, how it is
//! held, the web); what it signs in
//! with, by kind and never by value; and who changes any of it. The
//! brief is made again for every turn and written only where it
//! differs, so a change of any of these is in the next turn's.

use kernel::principal::areas;

use crate::signins::{KEY, SUBSCRIPTION};
use crate::{Agents, PERMISSIONS, Slot, prompts};

/// The part of `slot`'s brief that says what it may do and who says so,
/// each part words of `prompts/brief/allowed/` filled with what is so.
/// `walled`: whether its program works behind a wall this turn;
/// `grouped`, what the groups it is in hold (`people::groups`), which it
/// holds beside its slot's.
pub(crate) fn told(agents: &Agents, slot: &Slot, walled: bool, grouped: &[String]) -> String {
    let tell = |prompt: &blocks::told::Prompt, with: &[(&str, &str)]| {
        agents.told(prompt, slot.project.as_deref(), with)
    };
    let (mut held, mut not) = (Vec::new(), Vec::new());
    let mut scopes = slot.scopes.clone();
    scopes.extend(grouped.iter().filter(|scope| !kernel::principal::covers(&slot.scopes, scope)).cloned());
    for area in areas() {
        match area.held(&scopes) {
            Some(words) => held.push(format!("  {}: {words}", area.area)),
            None => not.push(format!("`{}`", area.area)),
        }
    }
    let nothing_of = match not.as_slice() {
        [] => String::new(),
        not => format!("\n{}", tell(&prompts::NOTHING, &[("areas", &not.join(", "))])),
    };
    // How many, and not which: a place that is not there is shown
    // nowhere, and what the wall shows is the wall's to say.
    let device = match (walled, slot.reads.len(), slot.changes.len()) {
        (false, ..) => tell(&prompts::UNWALLED, &[]),
        (true, 0, 0) => tell(&prompts::WALLED, &[]),
        (true, reads, changes) => {
            tell(&prompts::SHOWN, &[("reads", &reads.to_string()), ("changes", &changes.to_string())])
        }
    };
    let mode = PERMISSIONS.iter().find(|(name, _)| *name == slot.permission_mode);
    let mode =
        mode.map(|(name, means)| format!(" {}", tell(&prompts::MODE, &[("mode", name), ("means", means)])));
    let web = format!(" {}", tell(if slot.web { &prompts::WEB } else { &prompts::NO_WEB }, &[]));
    let signin = match slot.signins.as_slice() {
        [] => tell(&prompts::SIGNIN, &[]),
        draws => {
            let said: Vec<String> = draws
                .iter()
                .map(|draw| match draw.as_str() {
                    SUBSCRIPTION => tell(&prompts::SUBSCRIPTION, &[]),
                    KEY => tell(&prompts::KEY, &[]),
                    name => tell(&prompts::NAMED, &[("signin", name)]),
                })
                .collect();
            tell(&prompts::DRAWN, &[("draws", &said.join("; "))])
        }
    };
    let groups = match grouped {
        [] => String::new(),
        grouped => {
            let scopes: Vec<String> = grouped.iter().map(|scope| format!("`{scope}`")).collect();
            format!("\n{}", tell(&prompts::GROUPS, &[("scopes", &scopes.join(", "))]))
        }
    };
    let with = [
        ("held", held.join("\n")),
        ("nothing", nothing_of),
        ("groups", groups),
        ("device", device),
        ("mode", mode.unwrap_or_default()),
        ("web", web),
        ("signin", signin),
        ("cli", brand::CLI.to_string()),
    ];
    let with: Vec<(&str, &str)> = with.iter().map(|(name, value)| (*name, value.as_str())).collect();
    format!("\n\n{}", tell(&prompts::ALLOWED, &with))
}

/// What an agent's program sees of this device, as it is held while the
/// daemon runs, in the words every place that says it uses (`mw agent
/// list` and `add`, the card about an agent): what it sees, and how.
/// A slot says whether it asks for a wall; a factory started holding none
/// (`--walls off`) gives it none whatever it says, and is said so, since
/// its program then sees the device as whoever runs the daemon does.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Seen {
    /// Its work, or the whole device.
    pub what: String,
    /// How that is: behind a wall (and shown how many more places), or no
    /// wall and why.
    pub how: String,
    /// Whether its program is behind a wall now, for what is said only of
    /// one that is (what it may do with the repository).
    pub walled: bool,
}

/// What a slot that asks for a wall (`wall`) and is shown `more` places
/// besides its work sees, where the factory holds walls (`held`) or not.
pub fn seen(wall: bool, held: bool, more: usize) -> Seen {
    let device = |how: &str| Seen { what: "this device".into(), how: how.into(), walled: false };
    match (wall, held, more) {
        (false, ..) => device("no wall, as whoever runs the daemon"),
        (true, false, _) => device("no wall, since this factory holds none"),
        (true, true, 0) => Seen { what: "its work".into(), how: "behind a wall".into(), walled: true },
        (true, true, more) => Seen {
            what: "its work".into(),
            how: format!("behind a wall, and shown {more} more"),
            walled: true,
        },
    }
}

impl crate::Agents {
    /// What `slot`'s program sees of this device as the daemon holds walls now ([`seen`]).
    pub fn sees(&self, slot: &Slot) -> Seen {
        let held = self.inner.hosting.walls() != hosting::Walls::Open;
        seen(slot.wall, held, slot.reads.len() + slot.changes.len())
    }
}
