//! What a project's channel is told when its root agent has gone.
//!
//! A root agent (`crate::paired`) hears what a person says in its
//! project's own channel naming nobody, in the place of the agent that
//! listens there. When its place ends, that agent hears again
//! (`crate::heard`), and nobody is made root: who is next is a person's to
//! choose. So whoever talks there is told who has gone, who answers now,
//! and where the next is chosen.
//!
//! It is said from `agent.root.ended`, which is kept in the write that
//! ended the place, by the one reader that hears what is said in channels:
//! a daemon stopped between the two says it as it starts. And once for
//! each root that goes, by a mark kept with the message
//! (`talk::Place::once`), however often the event is read again.

use kernel::Event;
use studio::Place;

use crate::{Agents, Slot};

/// Where the marks of what was said are kept, a key an event.
const SAID: &str = "agent.root.said";

impl Agents {
    /// Says in the channel the root agent of `ended` answered in that it has gone. Nothing where that channel has
    /// gone too, or is archived.
    pub(crate) async fn root_ended(&self, ended: &Event) {
        let text = |key: &str| ended.data[key].as_str().unwrap_or_default();
        let (gone, project) = (text("slot"), text("project"));
        let channels = &self.inner.studio.channels;
        let own = studio::Channels::daemon("that a project's root agent has gone, said where it answered");
        let Ok(channel) = channels.get(&own, text("channel")).await else { return };
        let (Ok(team), Ok(slots)) = (self.team(project).await, self.slots().await) else { return };
        // As `heard` finds them: an agent from outside is listened through only where none started here listens.
        let listens = |slot: &&Slot| {
            let actor = format!("agent:{}", slot.name);
            channel.members.iter().any(|member| member.listens && member.actor == actor)
        };
        let (outside, started): (Vec<&Slot>, Vec<&Slot>) =
            slots.iter().filter(listens).partition(|slot| slot.external());
        let listening = if started.is_empty() { outside } else { started };
        let said = note(gone, project, team["root"].as_str(), &listening);
        let key = ended.seq.to_string();
        let place = Place { once: Some((SAID, &key)), ..Place::default() };
        let _ = channels.post_speaker(&own, &channel.id, &said, place).await;
    }
}

/// What is said of `gone`, the root agent of `project` that has gone, where `root` is the one chosen since, if one is,
/// and `listening` are those that hear what names nobody. It names each without an `@`, so it asks nobody anything,
/// and a command first: not every client has the button.
fn note(gone: &str, project: &str, root: Option<&str>, listening: &[&Slot]) -> String {
    let gone = format!("{gone} is no longer this project's root agent.");
    if let Some(root) = root {
        return format!("{gone} {root} is now, and hears what names nobody here.");
    }
    let up = |slot: &Slot| slot.active && !slot.leaving;
    let answers = match listening {
        [one] if up(one) && one.role == "architect" => {
            format!("The architect, {}, answers what names nobody here", one.name)
        }
        [one] if up(one) => format!("{} answers what names nobody here", one.name),
        // Of several, none is chosen for whoever asks (`kernel::shared`).
        several if several.iter().any(|slot| up(slot)) => {
            "Several agents listen here, so name the one you ask".to_string()
        }
        _ => "No agent answers what names nobody here".to_string(),
    };
    format!(
        "{gone} {answers} until you choose another root agent. To choose one, run `{} agent root {project} <name>`, \
         or, where your client has it, press **Make root agent** in the agent's details, under Members, Agents.",
        brand::CLI
    )
}
