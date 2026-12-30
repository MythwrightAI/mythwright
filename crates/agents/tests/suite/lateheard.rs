//! An agent named on a card while something the factory does beside it is late, or fails (card 1948): the listener that
//! asks agents has not begun, the card's history is not written yet, or the note of why the agent is not asked cannot
//! be written. What is late is held here until the test lets it go, so that nothing rests on which is quicker.
//!
//! As in `cardasked`: `helper` works a card of the yard that Ada gave it, and Hazel, who opens less than it, names it
//! there. She is told once that it was not asked.

use std::sync::Arc;

use journal::Db;
use kernel::Principal;
use serde_json::Value;
use studio::Studio;
use tokio::runtime::Runtime;

use crate::cardasked::{Shipped, yard};
use crate::namedinwords::{Place, REFUSED, answers, given, heard, said, say};
use crate::{Rig, ada};

/// What is begun on a runtime that nobody drives: it is there, and does nothing until it is let go.
struct Held(Option<Runtime>);

impl Held {
    fn new() -> Held {
        Held(Some(tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap()))
    }

    /// Does `begin`; the tasks it starts are held.
    fn begin<T>(&self, begin: impl FnOnce() -> T) -> T {
        let _on = self.0.as_ref().unwrap().enter();
        begin()
    }

    /// Lets go what is held, until what this answers is dropped.
    fn let_go(mut self) -> tokio::sync::oneshot::Sender<()> {
        let (until, over) = tokio::sync::oneshot::channel::<()>();
        let runtime = self.0.take().unwrap();
        std::thread::spawn(move || {
            let _ = runtime.block_on(over);
        });
        until
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        // One put away where something is awaited may not wait for what it holds.
        if let Some(runtime) = self.0.take() {
            runtime.shutdown_background();
        }
    }
}

async fn names_helper(rig: &Rig, card: &str, by: &Principal) {
    say(rig, (Place::Card, card), by, "@helper what does the plan of the other one say?", None).await;
}

/// What came of `helper` being named on `card`: the notes of it there, and why it was not asked, each time that was said.
async fn came(rig: &Rig, card: &str) -> (Vec<String>, Vec<String>) {
    let named = rig.events("agent.named").await.into_iter();
    let refused = named.filter(|event| event.data["slot"] == "helper" && event.data["asked"] == false);
    let whys = refused.map(|event| event.data["why"].as_str().unwrap().to_string()).collect();
    (answers(rig, (Place::Card, card), "helper").await, whys)
}

#[tokio::test]
async fn what_is_said_once_the_agents_were_started_is_heard_however_late_their_listener_begins() {
    let (mut rig, hazel) = yard().await;
    rig.stop();
    // As a factory started for the first time: no place is kept.
    rig.journal.kv_set("agents", "cursor", &Value::Null).await.unwrap();
    rig.open_again().await;
    rig.engine.set_words(Arc::new(Shipped));
    let card = given(&rig, "helper", &ada()).await;
    // Said before they are started, it is nobody's to hear.
    names_helper(&rig, &card, &hazel).await;
    let held = Held::new();
    held.begin(|| rig.agents.start());
    names_helper(&rig, &card, &hazel).await;
    let _going = held.let_go();
    // What is said from here on is heard in any case: it has a place.
    crate::soon("the listener to begin", async {
        while rig.journal.kv_get("agents", "cursor").await.unwrap().is_none() {}
    })
    .await;
    heard(&rig, (Place::Card, &card)).await;
    let (notes, whys) = came(&rig, &card).await;
    assert!(notes.len() == 1 && notes[0].starts_with(REFUSED) && whys.len() == 1, "{notes:?}, {whys:?}");
}

#[tokio::test]
async fn an_agent_given_a_card_a_moment_ago_is_on_it_though_the_cards_history_is_not_written_yet() {
    let (mut rig, hazel) = yard().await;
    rig.stop();
    rig.studio.halt();
    // The studio opened again, its keeper of histories where nothing drives it.
    let held = Held::new();
    let (journal, dir) = (rig.journal.clone(), rig.dir.clone());
    let opened = Studio::open(journal, Db::memory().unwrap(), dir.join("projects"), dir.join("attachments"));
    let mut opened = Box::pin(opened);
    rig.studio = std::future::poll_fn(|cx| held.begin(|| opened.as_mut().poll(cx))).await.unwrap();
    rig.start().await;
    rig.engine.set_words(Arc::new(Shipped));
    let card = given(&rig, "helper", &ada()).await;
    names_helper(&rig, &card, &hazel).await;
    {
        let hearing = heard(&rig, (Place::Card, &card));
        tokio::pin!(hearing);
        // Time enough, counted in what the database answers, for her words to be heard with no history. A listener that
        // waits for the history is still waiting then.
        let mut over = false;
        for _ in 0..500 {
            tokio::select! {
                biased;
                () = &mut hearing => { over = true; break; }
                _ = rig.journal.db().call(|connection| connection.execute_batch("SELECT 1")) => {}
            }
        }
        let _going = held.let_go();
        if !over {
            hearing.await;
        }
        let (notes, whys) = came(&rig, &card).await;
        assert!(notes.len() == 1 && notes[0].starts_with(REFUSED) && whys.len() == 1, "{notes:?}, {whys:?}");
    }
}

#[tokio::test]
async fn a_note_that_could_not_be_written_on_the_card_is_said_where_the_name_is_said() {
    let (rig, hazel) = yard().await;
    let card = given(&rig, "helper", &ada()).await;
    let refuses = "CREATE TRIGGER no_note BEFORE INSERT ON events \
                   WHEN NEW.topic = 'record.commented' AND NEW.data LIKE '%was not asked%' \
                   BEGIN SELECT RAISE(ABORT, 'the disk is full'); END";
    let yards = rig.journal.of(Some("yard"));
    yards.db().call(move |connection| connection.execute_batch(refuses)).await.unwrap();
    names_helper(&rig, &card, &hazel).await;
    heard(&rig, (Place::Card, &card)).await;
    let (notes, whys) = came(&rig, &card).await;
    assert_eq!((notes.len(), whys.len()), (0, 1), "{notes:?}, {whys:?}");
    assert!(whys[0].contains("opens projects you do not open"), "{whys:?}");
    let unsaid = "The card does not say so, since that could not be written on it: ";
    assert!(whys[0].contains(unsaid) && whys[0].contains("the disk is full"), "{whys:?}");

    // Once it can be, the next time she names it the card says so, and nothing is added to why.
    yards.db().call(|connection| connection.execute_batch("DROP TRIGGER no_note")).await.unwrap();
    names_helper(&rig, &card, &hazel).await;
    heard(&rig, (Place::Card, &card)).await;
    let (notes, whys) = came(&rig, &card).await;
    assert!(notes.len() == 1 && whys.len() == 2 && !whys[1].contains(unsaid), "{notes:?}, {whys:?}");
}

#[tokio::test]
async fn what_was_said_while_the_factory_was_down_is_heard_once_as_it_is_back_and_what_was_heard_is_not_again()
 {
    let (mut rig, hazel) = yard().await;
    let card = given(&rig, "helper", &ada()).await;
    names_helper(&rig, &card, &hazel).await;
    heard(&rig, (Place::Card, &card)).await;
    assert_eq!(came(&rig, &card).await.1.len(), 1);
    // Its place is kept a moment after what it heard: stopped before that, it rightly hears the last again.
    let said = said(&rig, (Place::Card, &card)).await;
    let hers = said.iter().find(|(_, by, _)| by == "user:hazel").unwrap().0;
    let yards = rig.journal.of(Some("yard"));
    crate::soon("the place after her words to be kept", async {
        loop {
            let kept = rig.journal.kv_get("agents", "cursor").await.unwrap().unwrap();
            if journal::Places::from_kept(&kept).unwrap().of(yards.name()) >= hers {
                break;
            }
        }
    })
    .await;
    rig.stop();
    names_helper(&rig, &card, &hazel).await;
    rig.start().await;
    rig.engine.set_words(Arc::new(Shipped));
    heard(&rig, (Place::Card, &card)).await;
    assert_eq!(came(&rig, &card).await.1.len(), 2);
}
