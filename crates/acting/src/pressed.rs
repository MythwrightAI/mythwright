//! `board.press` and `board.hold`: what a behaviour does with what a
//! card's column offers. Pressing is one door, `Board::press`, the
//! studio's (`studio::pressed`).

use serde_json::{Value, json};

/// Adds what a behaviour does with what is pressed on a card.
pub(crate) fn register(registry: &mut runner::Registry, studio: &studio::Studio) {
    use behaviour::ActionSpec;
    use behaviour::ValueType as T;

    use crate::actions::{add, text, through};
    add(
        registry,
        studio,
        ActionSpec::new(
            "board.press",
            "Press something a card's column offers on it, as a person would press its button, or take a press \
             back. Who may is what its row says, of whoever applied this.",
        )
        .required("id", T::String, "the card")
        .required("action", T::String, "what is pressed: its name, or what it is called, as its row says")
        .arg("back", T::Bool, "the press is taken back, while the card is where it was pressed")
        .capability("board:write")
        .output("done", "whether anything was written: pressing what stands pressed writes nothing")
        .output("released", "the card was held, and this was the last of what held it")
        .output("waits", "what still holds it, by what each is called")
        .idempotent(),
        |studio, cx, args| async move {
            let (id, action) = (text(&args, "id").unwrap_or_default(), text(&args, "action").unwrap_or_default());
            let back = args.get("back").and_then(Value::as_bool).unwrap_or(false);
            let through = through(&cx);
            let pressing = studio.board.press(&id, (&action, back), cx.principal(), (Some(&through), None, None)).await?;
            Ok(json!({ "done": pressing.done, "released": pressing.released, "waits": pressing.waits }))
        },
    );
    add(
        registry,
        studio,
        ActionSpec::new(
            "board.hold",
            "Say that a card waits where it is for something its column offers to be pressed, once for each \
             time it comes there; nothing, where nothing holds it.",
        )
        .required("id", T::String, "the card")
        .capability("board:write")
        .output("said", "whether it was said now: not where it was said already for this time it came")
        .idempotent(),
        |studio, cx, args| async move {
            let id = text(&args, "id").unwrap_or_default();
            let through = through(&cx);
            Ok(json!({ "said": studio.board.hold(&id, cx.principal(), Some(&through)).await? }))
        },
    );
}
