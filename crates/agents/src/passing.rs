//! Whether a card passes through a stage's column untouched (card 1145):
//! what `deciding::passing` says of the stage's row and the card, with the
//! words its kind is known by and the board's columns read here, which a
//! stage cannot read itself in one step.
//!
//! Asked by a stage only where its row says which cards it is for (`only`,
//! `skip`) or the card says which stages it skips or goes through
//! (`skips`, `through`): a stage that says nothing of it, with a card that
//! says nothing, asks nothing, and does what it always did.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use deciding::passing::{PASSED, Passing, passes, said};
use kernel::Fields;
use runner::{ActionCx, ActionError, ActionResult, Registry};
use serde_json::Value;
use studio::models::Moved;

use crate::Agents;
use crate::actions::{add, listed, text};

pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    add(
        registry,
        agents,
        ActionSpec::new(
            "item.passes",
            "Say whether a card passes through a stage's column untouched, as the stage's row says which cards it \
             is for (`only`, `skip`) and the card says which stages it skips or goes through (`skips`, \
             `through`); where to, and why.",
        )
        .required("id", T::String, "the card")
        .required("column", T::String, "the stage's column")
        .arg("title", T::String, "the stage, as its row is called: what a card names it by, beside its column")
        .arg("only", T::List, "the lines of the row's `only`: the stage is for cards that fit one (`kind:bug`, `label:docs`)")
        .arg("skip", T::List, "the lines of the row's `skip`: the stage passes through cards that fit one")
        .arg("pass", T::String, "where the stage hands on what it is done with; the board's next column, where nothing is said")
        .capability("board:read")
        .output("passes", "whether it passes through")
        .output("to", "where it goes, where it passes")
        .output("why", "why, as a sentence ends: `the stage skips cards of kind Bug`")
        .output("by", "whose say it was: `row` or `card`")
        .output("said", "where it would have passed and does not (nowhere to go, or back where it came from), why")
        .idempotent(),
        stage_passes,
    );
}

async fn stage_passes(agents: Agents, _cx: ActionCx, args: Fields) -> ActionResult {
    let id = text(&args, "id").unwrap_or_default();
    let card = agents.inner.studio.board.get(&id).await?;
    let columns = agents.inner.studio.board.columns(&card.project).await?;
    let words = |name: &str| -> Vec<String> {
        match card.more.get(name) {
            Some(Value::Array(all)) => all.iter().map(kernel::text::display).collect(),
            Some(Value::String(one)) if !one.trim().is_empty() => vec![one.clone()],
            _ => Vec::new(),
        }
    };
    // Where it came here passing through a column, that column: it is not sent back there.
    let came = Moved::read(&card.moved)
        .filter(|moved| moved.by == "behaviour" && moved.said.starts_with(PASSED))
        .map(|moved| moved.from)
        .unwrap_or_default();
    let asked = Passing {
        title: text(&args, "title").unwrap_or_default(),
        column: text(&args, "column").unwrap_or_default(),
        only: listed(&args, "only").unwrap_or_default(),
        skip: listed(&args, "skip").unwrap_or_default(),
        labels: card.labels.clone(),
        kinds: crate::assign::kinds_of(&agents, &card.more).await,
        skips: words("skips"),
        through: words("through"),
        pass: text(&args, "pass").unwrap_or_default(),
        columns,
        came,
    };
    Ok(said(&passes(&asked).map_err(ActionError::new)?))
}
