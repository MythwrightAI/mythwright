//! What a decision starts where a comparison says how its name is
//! started, stopped anywhere and started again: one of the comparison's
//! ways, under the labels of that way, and the name as it is written
//! where the comparison leaves it so, saying why.
//!
//! The runner knows only that something may answer for comparisons
//! (`runner::Compared`); what does in a factory is the `comparisons`
//! crate, which this suite may not use. So it installs a stand-in that
//! answers by the name alone.

use behaviour::{Shipped, View};
use runner::{Chosen, Compared, Starts};
use serde_json::{Value, json};

use super::said;
use crate::anywhere::{Scenario, anywhere};
use crate::behaved::{add, gave, meta, staged};

/// The name a comparison starts one of its ways in place of.
const COMPARED: &str = "test/compared";
/// The name a comparison leaves as it is written, saying why.
const LEFT: &str = "test/left-as-written";

/// What answers for comparisons in this suite.
pub fn stand_in() -> Compared {
    Compared {
        starts: Box::new(|_, start, labels| {
            let answer = match start.name {
                COMPARED => {
                    labels.insert("way".into(), "b".into());
                    let args = start.args.clone();
                    Starts::Way(Chosen { behaviour: "test/quick".into(), source: None, args })
                }
                name if crate::says::WAYS.contains(&name) => {
                    let (behaviour, args) = crate::says::way(name, start.args);
                    Starts::Way(Chosen { behaviour, source: None, args })
                }
                LEFT => Starts::Left("its instance keeps the way it was called".into()),
                _ => Starts::Written,
            };
            Box::pin(async move { answer })
        }),
        reads: Box::new(|_, _, _| Box::pin(async { None })),
        resumed: Box::new(|_| Box::pin(async {})),
        kept: std::sync::Arc::new(()),
    }
}

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

/// Calls what a comparison starts a way of, and what it leaves as it is
/// written, and says what each gave.
fn compares(view: &View) -> Value {
    let stages = [
        vec![one("way", "call", json!({ "blueprint": COMPARED, "as": "way", "with": { "n": 3 } }))],
        vec![one("left", "call", json!({ "blueprint": LEFT, "as": "left" }))],
    ];
    let way = gave(view, "way").map_or(Value::Null, |way| way["doubled"].clone());
    let left = gave(view, "left").map_or(Value::Null, |left| left["v"].clone());
    staged(view, &stages, json!({ "end": "done", "said": { "way": way, "left": left } }))
}

/// Gives one.
fn left_as_written(view: &View) -> Value {
    let v = gave(view, "one").map_or(Value::Null, |one| one["v"].clone());
    staged(
        view,
        &[vec![one("one", "test.echo", json!({ "v": 1 }))]],
        json!({ "end": "done", "said": { "v": v } }),
    )
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    add(shipped, meta("test/compares", &[], &["done"]), compares);
    add(shipped, meta(LEFT, &["test.echo"], &["done"]), left_as_written);
}

#[tokio::test]
async fn what_a_comparison_starts_in_place_of_a_name_is_started_once_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("compares", "behaviour:test/compares@1")).await;
    let run = &found.usual["runs"]["test/compares@1[test/compares]"]["main"][0];
    assert_eq!(run["outputs"], json!({ "way": 6, "left": 1 }), "{}", found.usual);
    let way = "test/compares@1[test/compares] > test/quick@1[way]";
    assert_eq!(found.usual["instances"][way]["status"], "done", "the way was started: {}", found.usual);
    assert_eq!(said(&found, "instance.call_kept"), 1, "{}", found.usual);
    found.held();
}
