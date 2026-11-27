//! Handlers of one instance that take turns with each other (by one key,
//! `turn:`; or all of them, `one_at_a_time`) and hear two events of one
//! journal take them in the order they were said, whichever of them hears
//! which. Each handler is a task of its own, and left to themselves the
//! one that got to its event first went first: one that had more to read
//! before it got there came after one said later.

use kernel::Source;
use serde_json::json;

use crate::Rig;
use crate::handlers::active;

/// Two handlers that take turns with each other, each hearing an event of
/// its own and writing what it is to the end of `order`, which each reads
/// to do so. The first also hears a great deal it passes over.
fn two(word: &str, turn: &str) -> String {
    format!(
        "blueprint: two\n{word}state: {{ order: \"\" }}\non:\n  first:\n    event: asked.*\n    when: ${{ event.topic \
         == \"asked.row\" }}\n{turn}    do: set\n    with: {{ order: \"${{state.order}}1\" }}\n  second:\n    \
         event: taken.row\n{turn}    do: set\n    with: {{ order: \"${{state.order}}2\" }}\n"
    )
}

const BY_ROW: &str = "    turn: \"${event.data.row}\"\n";

/// What the first is behind by when the two are said.
const PASSED_OVER: usize = 40;

/// Says what the first passes over and then the two, in one write, `times`
/// times, each once the last two are done with; and gives what the
/// instance's `order` came to.
async fn said(rig: &Rig, instance: &str, times: usize) -> String {
    let mut finished = rig.follow("run.finished");
    for time in 0..times {
        // All kept in one write, so that they are heard together.
        let kept = rig.journal.write(move |writing| {
            for other in 0..PASSED_OVER {
                writing.say("asked.other", Source::default(), json!({ "row": "b", "n": other }))?;
            }
            writing.say("asked.row", Source::default(), json!({ "row": "a", "n": time }))?;
            writing.say("taken.row", Source::default(), json!({ "row": "a", "n": time }))
        });
        kept.await.unwrap();
        rig.soon("the two handlers to have done with them", async {
            let mut done = 0;
            while done < 2 {
                if finished.next().await.unwrap().data["flow"] != "main" {
                    done += 1;
                }
            }
        })
        .await;
    }
    rig.instance(instance).await.state["order"].as_str().unwrap_or_default().to_string()
}

// On threads of its own, which handler gets to its event first is chance.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn handlers_under_one_key_take_two_events_in_the_order_they_were_said() {
    let rig = Rig::new().await;
    let applied = rig.apply(&two("", BY_ROW), json!({})).await;
    active(&rig, &applied.instance).await;
    assert_eq!(said(&rig, &applied.instance, 20).await, "12".repeat(20));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn handlers_of_an_instance_that_takes_one_event_at_a_time_take_two_events_in_the_order_they_were_said()
{
    let rig = Rig::new().await;
    let applied = rig.apply(&two("one_at_a_time: true\n", ""), json!({})).await;
    active(&rig, &applied.instance).await;
    assert_eq!(said(&rig, &applied.instance, 20).await, "12".repeat(20));
}
