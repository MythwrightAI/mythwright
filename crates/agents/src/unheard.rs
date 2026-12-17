//! A council named in a channel whose process does not run: nothing hears
//! its name, so nobody it seats is asked, and nobody would be told. The
//! factory says so under the message instead, with why and its seats to
//! name, so that whoever named it is not left waiting on a session that is
//! never held. A council that runs answers its own name, and says itself
//! where it will not hold a session (`std/council` 15).

use serde_json::Value;

use crate::Agents;

impl Agents {
    /// Says under `event`'s message, for each council of `channel` it names
    /// whose process does not run, that nobody was asked and why.
    pub(crate) async fn council_unheard(
        &self,
        channel: &studio::Channel,
        event: &kernel::Event,
        mentioned: &[String],
    ) {
        let named: Vec<&studio::Member> = channel
            .members
            .iter()
            .filter(|one| {
                one.actor.strip_prefix("council:").is_some_and(|called| mentioned.iter().any(|m| m == called))
            })
            .collect();
        if named.is_empty() {
            return;
        }
        let Some(engine) = self.inner.engine.get().and_then(runner::Downgraded::upgrade) else { return };
        let Ok(processes) = studio::bots::processes(&engine).await else { return };
        let studio = &self.inner.studio;
        let speaker = studio.channels.speaker.name();
        let bots = studio::bots::listed(std::slice::from_ref(channel), Some(&processes), &speaker);
        let own = studio::Channels::daemon(
            "the factory says under a message that a council it names heard nothing",
        );
        let text = |key: &str| event.data[key].as_str().unwrap_or_default().to_string();
        let root = event.data["thread"].as_str().map(str::to_string).unwrap_or_else(|| text("id"));
        for member in named {
            let Some(bot) = bots.iter().find(|one| one.actor == member.actor) else { continue };
            let process = bot.process.as_ref();
            if process.is_some_and(|one| one.status.is_live()) {
                continue;
            }
            let note = unheard(&member.name, process);
            let place = studio::Place { thread: Some(&root), ..studio::Place::default() };
            let _ = studio.channels.post_speaker(&own, &channel.id, &note, place).await;
        }
    }
}

/// What is said of the council `called`, run by `process` where one was found, which does not run.
pub fn unheard(called: &str, process: Option<&runner::ProcessInfo>) -> String {
    let why = match process {
        Some(one) if one.status.as_str() == "failed" => {
            let error = one.error.as_deref().unwrap_or("it said nothing of why");
            format!("its process failed: {}", error.trim_end_matches('.'))
        }
        Some(one) => format!("its process is {}", one.status.as_str()),
        None => "nothing runs it".to_string(),
    };
    let seats: Vec<String> = process
        .and_then(|one| one.params.get("seats"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(|seat| seat.strip_prefix("agent:").or_else(|| seat.strip_prefix("person:")))
        .map(str::to_string)
        .collect();
    let name = if seats.is_empty() {
        String::new()
    } else {
        format!(" To ask its seats, name them: {}.", seats.join(", "))
    };
    // Nobody is named with an `@` here: a name said so would ask them, and the council's own would be heard again.
    format!(
        "The council {called} was not asked, and nobody it seats was told: {why}. Apply it again (its Settings, or \
         `{cli} apply` under its key) to have it heard.{name}",
        cli = brand::CLI
    )
}
