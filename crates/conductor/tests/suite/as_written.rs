//! Handlers of one instance that hear one event and take turns with each
//! other for it (by one key, `turn:`; or all of them, `one_at_a_time`)
//! take it in the order they are written in the text. Each handler is a
//! task of its own, and left to themselves the one that got to the event
//! first went first.

use kernel::Source;
use serde_json::json;

use crate::Rig;
use crate::handlers::active;

/// Three handlers that hear the same event and come to the same key, each
/// writing what it is to the end of `order`, which each reads to do so.
/// The first hears it as `first` says: by its topic, or by a pattern,
/// which is handed what it hears after those that name the topic are.
fn three(word: &str, turn: &str, first: &str) -> String {
    let handler = |name: &str, event: &str, mark: &str| {
        format!(
            "  {name}:\n    event: {event}\n{turn}    do: set\n    with: {{ order: \"${{state.order}}{mark}\" }}\n"
        )
    };
    format!(
        "blueprint: three\n{word}state: {{ order: \"\" }}\non:\n{}{}{}",
        handler("first", first, "1"),
        handler("second", "row.moved", "2"),
        handler("third", "row.moved", "3")
    )
}

const BY_ROW: &str = "    turn: \"${event.data.row}\"\n";

/// Says a row moved, `times` times one after another, each once the last
/// is done with, and gives what the instance's `order` came to.
async fn moved(rig: &Rig, instance: &str, times: usize) -> String {
    let mut finished = rig.follow("run.finished");
    for time in 0..times {
        rig.journal.emit("row.moved", Source::default(), json!({ "row": "a", "n": time })).await.unwrap();
        rig.soon("the three handlers to have done with it", async {
            let mut done = 0;
            while done < 3 {
                if finished.next().await.unwrap().data["flow"] != "main" {
                    done += 1;
                }
            }
        })
        .await;
    }
    rig.instance(instance).await.state["order"].as_str().unwrap_or_default().to_string()
}

// On threads of its own, which handler gets to the event first is chance.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn handlers_that_hear_one_event_under_one_key_take_it_in_the_order_they_are_written() {
    let rig = Rig::new().await;
    let applied = rig.apply(&three("", BY_ROW, "row.moved"), json!({})).await;
    active(&rig, &applied.instance).await;
    assert_eq!(moved(&rig, &applied.instance, 20).await, "123".repeat(20));
}

#[tokio::test]
async fn one_written_first_takes_the_event_first_though_it_is_handed_the_event_last() {
    let rig = Rig::new().await;
    let applied = rig.apply(&three("", BY_ROW, "row.*"), json!({})).await;
    active(&rig, &applied.instance).await;
    assert_eq!(moved(&rig, &applied.instance, 20).await, "123".repeat(20));
}

#[tokio::test]
async fn handlers_of_an_instance_that_takes_one_event_at_a_time_take_one_event_in_the_order_they_are_written()
{
    let rig = Rig::new().await;
    let applied = rig.apply(&three("one_at_a_time: true\n", "", "row.*"), json!({})).await;
    active(&rig, &applied.instance).await;
    assert_eq!(moved(&rig, &applied.instance, 20).await, "123".repeat(20));
}
