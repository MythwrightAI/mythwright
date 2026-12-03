//! `std/later`: a while waited out, then said to be over with what it was
//! handed, as the shipped blueprint of the same name does it
//! (`blueprints/std/later.bp`, version 1), decided in Rust.
//!
//! What a chain's rung waits for and what a pipeline's `every` row waits
//! between its runs (`std/chain`, `std/pipeline`): each begins one, keyed
//! by what it is for, and hears it end. It keeps what it does, so a while
//! the daemon was stopped in is waited out from where it was.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{Stands, Steps, ended, meta, takes};

pub const NAME: &str = "std/later";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "Waits out a while, then says it is over with what it was handed.";
pub const VERSION: &str = "2";

pub fn behaviour() -> Stands {
    let takes = takes(&[
        ("after", "text", None, "How long, as `4h`."),
        ("about", "text", Some(json!("")), "What the while is about: an id, said again with it."),
        ("says", "table", Some(json!({})), "What else it says with it."),
    ]);
    let mut meta = meta(NAME, VERSION, DESCRIPTION, takes, &[], &[]);
    // Kept as it goes, as the text: a while is not begun again by a stop.
    meta.keeps_nothing = false;
    Stands { meta, next }
}

/// What is next for `view`: the text's two steps, one after the other.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    let after = steps.about("after");
    if steps.must("waited", "wait", json!({ "for": after })).is_none() {
        return steps.answer();
    }
    let said = json!({ "topic": "later.over", "about": steps.about("about"), "says": steps.about("says") });
    match steps.must("said", "emit", said) {
        Some(_) => ended(json!({})),
        None => steps.answer(),
    }
}
