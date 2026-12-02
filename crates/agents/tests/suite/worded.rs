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
