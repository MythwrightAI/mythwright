//! A project's folder moved to another place on the disk, as somebody
//! asks (`POST /api/projects/{id}/move`, `mw project move`), and said
//! where the project talks.
//!
//! What a move does to the folder and to the row is `projects::moving`.
//! What is here is what that cannot see from where it is: the services
//! running in the folder, which a move is refused for, each named, as
//! it is for whatever holds a use of the folder (an agent's turn, a
//! step's program, git at work for a card: `projects::using`); and the
//! project's channel, where it is said, once, that the folder is
//! somewhere else. That is owed from the write that moves the folder
//! (`projects::moving::OWED`), so a daemon stopped before saying it says
//! it as it starts, after finishing any move a stop cut off
//! ([`take_up`]).

use std::path::Path;

use agents::Agents;
use hosting::Hosting;
use kernel::{Principal, Result};
use projects::{Moved, Stop};
use studio::Studio;

/// What a move of a project's folder is handed.
pub struct Movers<'a> {
    pub studio: &'a Studio,
    pub agents: &'a Agents,
    pub hosting: &'a Hosting,
}

/// Moves `id`'s folder to `to` as `by`, and says so in its channel:
/// refused while anything works in the folder, saying what
/// (`Projects::move_to`). `stop` is a test's, where the move is cut off.
pub async fn move_folder(
    movers: &Movers<'_>,
    id: &str,
    to: &Path,
    by: &Principal,
    stop: Option<Stop>,
) -> Result<Moved> {
    let running = || at_work(movers, id);
    let moved = movers.studio.projects.move_to(id, to, by, running, stop).await?;
    say_owed(movers.studio).await;
    Ok(moved)
}

/// What a start does: every move a stop cut off finished, and what is
/// owed said in each project's channel.
pub async fn take_up(studio: &Studio) -> Vec<Moved> {
    let finished = studio.projects.finish_moves().await;
    say_owed(studio).await;
    finished
}

/// What works in `id`'s folder that holds no use of it: the services
/// running there, and any turn in hand of its agents that is not yet at
/// work (a start that has not yet given it to its agent).
pub(crate) async fn at_work(movers: &Movers<'_>, id: &str) -> Vec<String> {
    let mut at_work: Vec<String> = movers
        .hosting
        .services()
        .into_iter()
        .filter(|service| service.project.as_deref() == Some(id))
        .map(|service| format!("the service `{}`, of {}", service.name, service.instance))
        .collect();
    let slots = movers.agents.slots().await.unwrap_or_default();
    let its: Vec<&str> = slots
        .iter()
        .filter(|slot| slot.project.as_deref() == Some(id))
        .map(|slot| slot.name.as_str())
        .collect();
    // Asked once nothing holds a use of the folder: one in hand here is not yet with its agent.
    let in_hand = movers.agents.in_hand_now().await.unwrap_or_default();
    let of_its = in_hand.iter().filter(|turn| its.contains(&turn.slot.as_str()));
    at_work.extend(of_its.map(|turn| format!("{}'s turn {}", turn.slot, turn.turn)));
    at_work
}

/// Says in each project's channel what is owed of its folder having been
/// moved, as the factory's bot, and takes it from what is owed. A project
/// with no channel of its name is told nothing.
async fn say_owed(studio: &Studio) {
    for (project, said) in studio.projects.moves_owed().await {
        let channels = &studio.channels;
        if let Ok(reader) = channels.may_find(&project, &Principal::system()).await {
            let _ = channels.post_speaker(&reader, &project, &said, studio::Place::default()).await;
        }
        studio.projects.move_said(&project).await;
    }
}
