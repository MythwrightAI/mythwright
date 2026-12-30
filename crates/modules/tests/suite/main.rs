//! The WebAssembly host: a behaviour written as JavaScript and one that is
//! a module of its own, each a `behaviour::Behaviour` like one written in
//! Rust; what each is held to and kept from; and the factory's keeper of
//! the versions loaded, on a journal in memory.

mod begins;
mod brought;
mod carried;
mod costs;
mod councils;
mod handbacks;
mod keepmoving;
mod kept;
mod known;
mod modules_own;
mod said;
mod sandboxed;
mod scripts;
mod simmed;
mod warm;

use behaviour::Behaviour;
use serde_json::{Value, json};

/// A small review as JavaScript: it asks for the card, then ends passed
/// where the card's title says so and failed where it does not.
pub const REVIEW_JS: &str = r#"
var meta = {
  name: "review",
  does: ["board.get"],
  ends: ["passed", "failed"],
  cases: [{ name: "the first asking", view: {}, answer: { do: [{ key: "card", do: "board.get", with: {} }] } }],
};
function next(view) {
  const card = (view.done || []).find(function (one) { return one.key === "card"; });
  if (!card) return { do: [{ key: "card", do: "board.get", with: {} }] };
  if (card.status !== "ended") return { wait: true };
  return { end: card.output.title === "good" ? "passed" : "failed", said: { title: card.output.title } };
}
"#;

/// The view after the card was got, with `title`.
pub fn got(title: &str) -> Value {
    json!({ "about": {}, "kept": {}, "done": [
        { "key": "card", "do": "board.get", "status": "ended", "output": { "title": title } }
    ] })
}

/// Asks `behaviour` with `view`, and reads its answer as the runner would.
pub fn asked(behaviour: &dyn Behaviour, view: &Value) -> behaviour::Answer {
    let answer = behaviour.next(view).unwrap();
    behaviour::read(behaviour.meta(), &serde_json::from_value(view.clone()).unwrap(), &answer).unwrap()
}

/// A JavaScript behaviour whose `next` is `body`, and which may end `passed`.
pub fn js(body: &str) -> String {
    format!("var meta = {{ name: \"probe\", ends: [\"passed\"] }};\nfunction next(view) {{ {body} }}")
}
