//! Going through the things done with a card where it is looked at or
//! something is begun for it, as `std/segments` did, with what
//! `std/through` did for the rest of the list: from the first of them, or
//! from where it was told to begin, each thing is called for the card in
//! order and what comes next is asked of the list (`segments.next`), until
//! there is something for the stage to begin or the list has ended. It
//! moves nothing itself: what becomes of the card is the stage's to do.
//!
//! Here it is steps of the stage's own run, each under `<at>-…`, and
//! each thing called under `segment-<card>-<seq>-<nth>`: no instance for the
//! list and none a level per thing. A step of it that fails fails the
//! going through, not the run, as the text's call of `std/segments` let
//! it, and says why as the text's run would have said it.

use serde_json::{Value, json};

use crate::stepped::{Did, Steps, number, shown, truthy, within};

/// What a going through is begun with, as `std/segments` was called.
pub struct Going {
    /// The going through's own name in the run: `list` or `after`.
    pub at: &'static str,
    pub item: String,
    pub here: String,
    /// What made it, for what its things are called (`event.seq`).
    pub seq: String,
    pub usual: Value,
    pub begin: bool,
    pub row: Value,
    pub order: Value,
    pub says: Value,
    pub journey: Value,
}

/// What it came to, as `std/segments` gave it out; or that it failed, and
/// why, as the text's step that called it read it.
#[derive(Default)]
pub struct Gone {
    pub failed: bool,
    pub error: String,
    pub out: Value,
}

impl Gone {
    /// What it gave at `path`, or nothing, as a step that failed gives.
    pub fn at(&self, path: &str) -> &Value {
        self.out.pointer(path).unwrap_or(&Value::Null)
    }

    pub fn holds(&self, path: &str) -> bool {
        truthy(self.at(path))
    }

    pub fn text(&self, path: &str) -> Option<String> {
        match self.at(path) {
            Value::Null => None,
            said => Some(shown(said)),
        }
    }
}

/// Goes through the list for `going`'s card: what it came to once it has.
pub fn through(steps: &mut Steps, going: &Going) -> Option<Gone> {
    let at = going.at;
    let key = |name: &str| format!("{at}-{name}");
    let item = going.item.clone();
    let card = steps.step(&key("card"), "board.get", json!({ "id": item }))?;
    let own = steps.about("row");
    let asked = json!({
        "rows": steps.about("segments"),
        "usual": going.usual,
        "of": { "stage": own["title"].as_str().map(str::to_string).unwrap_or_else(|| shown(&own["title"])) },
        "item": item,
        "labels": card.or("/labels", json!([])),
        "part_of": card.text_or("/more/part_of", ""),
        "found": card.ok,
        "status": card.text_or("/status", ""),
        "here": going.here,
        "moved": card.or("/moved", json!([])),
        "begin": going.begin,
        "row": going.row,
        "order": going.order,
        "says": going.says,
        "through": true,
        "most_done": if own["most"].is_null() { json!(5) } else { own["most"].clone() },
        "most_of": if own["id"].is_null() { json!("") } else { own["id"].clone() },
        "own": own,
        "journey": going.journey,
    });
    let first = steps.step(&key("first"), "segments.next", asked)?;
    if first.failed {
        return Some(failed("first", &first));
    }
    let mut gave = Value::Null;
    if first.holds("/calls") {
        let one = called(steps, going, &key("one"), &first.out)?;
        if one.failed {
            return Some(failed("one", &one));
        }
        gave = one.out;
    }
    let after = |was: &Value, gave: &Value| json!({ "item": item, "found": true, "here": going.here, "was": was, "gave": gave });
    let second = steps.step(&key("second"), "segments.next", after(&first.out, &gave))?;
    if second.failed {
        return Some(failed("second", &second));
    }
    let mut answer = second.out;
    // The rest of the list, a thing at a time, as `std/through` went
    // through it a level a thing: what fails says so as from that deep.
    let mut deep = 0;
    while truthy(&answer["calls"]) {
        deep += 1;
        let nth = number(&answer["nth"]);
        let thing = called(steps, going, &key(&nth.to_string()), &answer)?;
        if thing.failed {
            return Some(failed_deep(deep, "segment", &thing));
        }
        let next = steps.step(&key(&format!("after-{nth}")), "segments.next", after(&answer, &thing.out))?;
        if next.failed {
            return Some(failed_deep(deep, "after", &next));
        }
        answer = next.out;
    }
    let now = steps.step(&key("now"), "board.get", json!({ "id": item }))?;
    let asked = json!({
        "item": item,
        "found": now.ok,
        "status": now.text_or("/status", ""),
        "moved": now.or("/moved", json!([])),
        "here": going.here,
        "was": answer,
        "last": true,
    });
    let last = steps.step(&key("last"), "segments.next", asked)?;
    if last.failed {
        return Some(failed("last", &last));
    }
    let at = |n: usize| last.at("/at").get(n).cloned().unwrap_or(Value::Null);
    let out = json!({
        "came": last.at("/word"),
        "says": last.at("/says"),
        "begins": last.at("/spawns"),
        "ends": last.at("/tells"),
        "behind": last.or("/behind", json!(false)),
        "row": shown(&at(0)),
        "order": at(1),
        "title": last.at("/title"),
        "with": last.at("/with"),
        "usual": last.at("/usual"),
    });
    Some(Gone { failed: false, error: String::new(), out })
}

/// Calls the thing `answer` says is next for the card, as the text called
/// it, under a name of its going through's own.
fn called(steps: &mut Steps, going: &Going, key: &str, answer: &Value) -> Option<Did> {
    let mut with = serde_json::Map::new();
    with.insert("project".into(), steps.about("project"));
    with.insert("item".into(), Value::from(going.item.clone()));
    if let Some(given) = answer["with"].as_object() {
        with.extend(given.clone());
    }
    let nth = number(&answer["nth"]);
    let named = format!("segment-{}-{}-{nth}", going.item, going.seq);
    steps.step(key, "call", json!({ "blueprint": shown(&answer["name"]), "as": named, "with": with }))
}

fn failed(step: &str, did: &Did) -> Gone {
    Gone { failed: true, error: within(step, &did.error_or("")), out: Value::Null }
}

/// What a step `deep` levels of `std/through` down said as it failed, as
/// the text's run said it, every level naming the step it came up through.
fn failed_deep(deep: usize, step: &str, did: &Did) -> Gone {
    let mut error = within(step, &did.error_or(""));
    for _ in 0..deep {
        error = within("rest", &error);
    }
    Gone { failed: true, error, out: Value::Null }
}
