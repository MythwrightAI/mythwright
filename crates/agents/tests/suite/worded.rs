//! What an agent is told in words the daemon says itself (its brief,
//! where it is asked, how it is to choose), held word for word to what
//! was kept of them (`crate::as_kept`): the words are files of
//! `prompts/` that a person may change, and as they ship they say what
//! the code said before they were files.

use agents::TurnRequest;

use crate::{Rig, ada, as_kept, own, soon};

/// `text` with what differs from one run to the next said as the same:
/// where the rig keeps its files, and the ids `named` gives a word each;
/// and the product's name, which is written once (`brand`).
pub(crate) fn steady(rig: &Rig, text: &str, named: &[(&str, &str)]) -> String {
    let mut text =
        text.replace(&rig.dir.to_string_lossy().into_owned(), "<dir>").replace(brand::DISPLAY, "<product>");
    for (id, word) in named {
        text = text.replace(id, word);
    }
    text
}

#[tokio::test]
async fn what_an_agent_asked_in_a_channel_and_in_a_thread_is_told_as_the_words_ship_is_what_was_kept() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    let said = "The till: what is sold, and what is still to be fixed.";
    rig.studio.channels.describe(&own(), "shop", said, &ada()).await.unwrap();
    rig.fake.will_say("A table called carts.");
    let asked = rig.say("How should we build the cart?").await;
    rig.turns_finished(1).await;
    rig.say("And payments?").await;
    rig.turns_finished(2).await;
    let under = studio::Place { thread: Some(&asked.id), ..studio::Place::default() };
    rig.studio.channels.post_at("shop", &ada(), "and the checkout?", under).await.unwrap();
    rig.turns_finished(3).await;
    let seen = rig.fake.seen.lock().unwrap().clone();
    let named = [(asked.id.as_str(), "<root>")];
    as_kept("channel-brief", &steady(&rig, &seen[0].system, &named));
    as_kept("channel-asked", &steady(&rig, &seen[1].prompt, &named));
    as_kept("thread-asked", &steady(&rig, &seen[2].prompt, &named));
}

#[tokio::test]
async fn what_an_agent_is_told_to_end_on_as_it_chooses_or_says_what_its_work_came_to_is_what_was_kept() {
    let rig = Rig::new().await;
    rig.agent("builder", "fake").await;
    let mut told = Vec::new();
    for (kind, options) in [("consult", ["approve", "send_back"]), ("task", ["done", "ask"])] {
        let request = TurnRequest {
            slot: "builder".into(),
            kind: kind.into(),
            thread: format!("{kind}:shop-1"),
            prompt: "Look at the cart.".into(),
            options: options.map(str::to_string).to_vec(),
            ..TurnRequest::default()
        };
        let turn = rig.agents.enqueue(request).await.unwrap();
        soon("the turn to end", rig.agents.wait(&turn)).await.unwrap();
        told.push(rig.fake.seen.lock().unwrap().last().unwrap().clone());
    }
    as_kept("consult-asked", &steady(&rig, &told[0].prompt, &[]));
    as_kept("task-asked", &steady(&rig, &told[1].prompt, &[]));
    as_kept("task-brief", &steady(&rig, &told[1].system, &[]));
}

/// Words as a factory has them, which somebody changes while it runs:
/// the factory's own, by the name they ship under, and a project's own,
/// by where they are among its files.
#[derive(Default)]
struct Changed {
    factory: std::sync::Mutex<std::collections::BTreeMap<String, String>>,
    project: std::sync::Mutex<std::collections::BTreeMap<String, String>>,
}

impl Changed {
    fn factory(&self, name: &str, text: &str) {
        self.factory.lock().unwrap().insert(format!("std/prompts/{name}"), text.into());
    }

    fn project(&self, name: &str, text: &str) {
        self.project.lock().unwrap().insert(format!("prompts/{name}"), text.into());
    }
}

impl conductor::words::Words for Changed {
    fn shipped(&self, name: &str) -> Option<String> {
        self.factory.lock().unwrap().get(name).cloned()
    }

    fn own(&self, _project: &str, name: &str) -> Option<String> {
        self.project.lock().unwrap().get(name).cloned()
    }
}

#[tokio::test]
async fn words_changed_while_the_daemon_runs_are_told_from_the_next_turn_and_what_is_read_back_still_reads() {
    let rig = Rig::new().await;
    let changed = std::sync::Arc::new(Changed::default());
    rig.engine.set_words(changed.clone());
    rig.agent("builder", "fake").await;
    let ask = async |prompt: &str| {
        let request = TurnRequest {
            slot: "builder".into(),
            kind: "task".into(),
            thread: "lane:shop-1".into(),
            prompt: prompt.into(),
            options: vec!["done".into(), "ask".into()],
            ..TurnRequest::default()
        };
        let turn = rig.agents.enqueue(request).await.unwrap();
        let turn = soon("the turn to end", rig.agents.wait(&turn)).await.unwrap();
        (turn, rig.fake.seen.lock().unwrap().last().unwrap().clone())
    };
    rig.fake.will_say("Built.\nDECISION: ask");
    let (turn, seen) = ask("Build the cart.").await;
    assert!(seen.system.starts_with("You are `builder`, an agent in a"), "as it ships: {}", seen.system);
    assert!(seen.prompt.ends_with("came to:\nDECISION: <done | ask>"), "{}", seen.prompt);
    assert_eq!(turn.decision.as_deref(), Some("ask"));

    // The factory's own, changed while it runs: told from the next turn,
    // and the word it ends on still read back.
    changed.factory("brief.md", "You are ${name}. Say little.\n");
    changed.factory("decision/came.md", "Last, on a line of its own: `${decision}: <${options}>`.\n");
    rig.fake.will_say("Built it.\n`DECISION: done`.");
    let (turn, seen) = ask("Build the cart again.").await;
    assert_eq!(seen.system, "You are builder. Say little.");
    assert!(
        seen.prompt.ends_with("Last, on a line of its own: `DECISION: <done | ask>`."),
        "{}",
        seen.prompt
    );
    assert_eq!(turn.decision.as_deref(), Some("done"), "an edited file still reads back");

    // A project's own is told before the factory's; one that no longer
    // says the word it ends on is passed over for the next.
    changed.project("brief.md", "You are ${name}, of this project only.\n");
    changed.project("decision/came.md", "Say which of ${options} it came to.\n");
    rig.fake.will_say("Asked.\nDECISION: ask");
    let (turn, seen) = ask("And the till.").await;
    assert_eq!(seen.system, "You are builder, of this project only.");
    let factorys = "Last, on a line of its own: `DECISION: <done | ask>`.";
    assert!(seen.prompt.ends_with(factorys), "the factory's, the project's passed over: {}", seen.prompt);
    assert_eq!(turn.decision.as_deref(), Some("ask"));

    // One with a blank it is not handed is passed over for the factory's;
    // emptied, the brief tells nothing.
    changed.project("brief.md", "You are ${name} of ${team}.\n");
    let (_, seen) = ask("Something more.").await;
    assert_eq!(seen.system, "You are builder. Say little.");
    changed.project("brief.md", "");
    let (_, seen) = ask("Nothing more.").await;
    assert_eq!(seen.system, "", "emptied, nothing is told");
}
