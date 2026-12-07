//! What is told goes by who opens what (decision 0012, D6): the journal is handed what an actor opens now and the
//! project of each process (`journal::Opened`), each answered from memory as an event is handed over: who opens what
//! from the people's memory (`people::Opener`), and a process's project from what the conductors have in hand
//! (`Engine::whose_now`). Neither holds the journal, which holds them. A process not in hand is not known, and what it
//! said is told only to whoever opens everything, never to anybody who does not open its project.

use std::sync::Arc;

use journal::Opened;

/// Hands the journal what answers who opens what, as the node starts and before anything runs.
pub fn install(journal: &journal::Journal, studio: &studio::Studio, engine: &runner::Engine) {
    let (opener, engine) = (studio.identity.opener(), engine.downgrade());
    journal.opened_with(Opened {
        actor: Arc::new(move |actor| opener.opens_of_actor(actor)),
        process: Arc::new(move |process| engine.upgrade().and_then(|engine| engine.whose_now(process))),
    });
}
