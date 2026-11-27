//! The rule for who work goes to, of those that could take it: a
//! function of the rule's text and plain values, which is `deciding`'s
//! (`deciding::dispatch`, offered here under the name it always had), and
//! who is offered to it, made here from those who could take the work.

pub use deciding::dispatch::{Asked, KEPT, Offered, RULE, ask};

use conductor::ActionCx;

use crate::picking::Candidate;

/// Who the rule that holds says the work goes to, by name, or nobody
/// (`None`: the first, then), or why it could not say: a text of the rule
/// of somebody's own (the project's, as the asker's instance may run it,
/// or one put in place of the one that ships); else the
/// behaviour the factory keeps as its rule (`dispatch`), asked once; else
/// the program's own, the first of them. And what the rule is called, for
/// the sentence that says it could not.
pub async fn chosen(cx: &ActionCx, asked: &Asked) -> (Result<Option<String>, String>, String) {
    let engine = cx.engine();
    let text = engine.text_within(cx.instance(), cx.principal(), RULE, cx.project()).await;
    if let Some(rule) = text.filter(|text| !deciding::dispatch::is_shipped(text)) {
        return (ask(&rule, asked), format!("`{RULE}`"));
    }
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
