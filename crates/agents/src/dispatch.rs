//! The rule for who work goes to, of those that could take it: what it is
//! shown and what its answer comes to are `deciding`'s
//! (`deciding::dispatch`, offered here under the name it always had), and
//! who is offered to it is made here from those who could take the work.

pub use deciding::dispatch::{Asked, KEPT, Offered, RULE};

use conductor::ActionCx;

use crate::picking::Candidate;

/// Who the rule that holds says the work goes to, by name, or nobody
/// (`None`: the first, then), or why it could not say: the behaviour the
/// factory keeps as its rule (`dispatch`), asked once; else the program's
/// own, the first of them. And what the rule is called, for the sentence
/// that says it could not.
pub async fn chosen(cx: &ActionCx, asked: &Asked) -> (Result<Option<String>, String>, String) {
    let engine = cx.engine();
    let about =
        serde_json::to_value(asked).ok().and_then(|about| about.as_object().cloned()).unwrap_or_default();
    match engine.ask_once(KEPT, about) {
        Some(said) => {
            let said = said.and_then(|said| deciding::dispatch::taken(&said, asked));
            (said, format!("`{KEPT}`, as the factory keeps it"))
        }
        None => (Ok(deciding::dispatch::first(asked)), "the program's own".to_string()),
    }
}

/// One who could take the work, as the rule is shown them.
pub fn offered(one: &Candidate) -> Offered {
    Offered {
        name: one.slot.name.clone(),
        role: one.slot.role.clone(),
        rank: one.slot.rank,
        model: one.slot.model.clone().unwrap_or_default(),
        adapter: one.slot.adapter.clone(),
        in_hand: one.in_hand,
        given: one.given,
        last: one.last,
        apart: one.apart,
    }
}
