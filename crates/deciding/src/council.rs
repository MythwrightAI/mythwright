//! What a council's seats come to, as a block a council asks
//! (`council.tally`, `std/council-session`): the counting is a function of
//! plain values (`blocks::council`), offered here with its cases.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use runner::{ActionError, Registry};
use serde_json::{Value, json};

pub use blocks::council::{
    Bar, Came, MODES, OUTCOMES, SEAT_KINDS, Seat, asking, counted, counted_by, listed, read, seated,
};

use crate::add;
use crate::tally::{NO, YES};

/// Adds what is asked here to what a behaviour can do.
pub fn register(registry: &mut Registry) {
    add(
        registry,
        ActionSpec::new("council.tally", "Count what a council's seats said, by what the council is for.")
            .deciding()
            .required("outcome", T::String, "`verdict`, `score` or `summary`")
            .required(
                "seats",
                T::List,
                "what each seat said, in the order of the seats: `by`, `decision`, `words`; with `reads`, a \
                 person or a command whose word is read from its words (`blocks::council::read`)",
            )
            .arg("needed", T::Int, "of a verdict: how many have to approve; more than half, if 0 or not said")
            .arg("yes", T::String, "of a verdict: the word counted for it; `approve`, if not said")
            .arg("no", T::String, "of a verdict: the word counted against it; `send_back`, if not said")
            .arg("scale", T::Int, "of a score: the highest there is (default 10)")
            .arg("pass", T::Number, "of a score: the least mean that passes it; none, if 0 or not said")
            .arg(
                "least",
                T::Int,
                "of a score: how many scores it takes to be counted; more than half of the seats where `pass` is said, if 0",
            )
            .output(
                "came",
                "`passed`, `failed`, `undecided`; `scored`, `unscored`, or `passed` and `failed` of a score with `pass`; \
                 `answered`, `unanswered`",
            )
            .output("says", "a sentence that says what it came to")
            .output("figures", "what was counted: how many seats, and of a verdict or a score its figures")
            .output("decisions", "the word each seat was counted by, in the order of the seats")
            .idempotent(),
        |_, args| async move {
            let word = |key: &str, otherwise: &str| {
                args.get(key)
                    .and_then(Value::as_str)
                    .filter(|said| !said.is_empty())
                    .unwrap_or(otherwise)
                    .to_string()
            };
            let of = |seat: &Value, key: &str| seat[key].as_str().unwrap_or_default().to_string();
            let seats: Vec<Seat> = args
                .get("seats")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|seat| Seat {
                    by: of(seat, "by"),
                    decision: of(seat, "decision"),
                    words: of(seat, "words"),
                })
                .collect();
            let count =
                |key: &str, otherwise: i64| args.get(key).and_then(Value::as_i64).unwrap_or(otherwise);
            let (yes, no) = (word("yes", YES), word("no", NO));
            let reads = |at: usize| args["seats"][at]["reads"] == true;
            let seats: Vec<Seat> = (seats.into_iter().enumerate())
                .map(|(at, seat)| match reads(at) && seat.decision.is_empty() {
                    true => Seat {
                        decision: read(&seat.words, &word("outcome", ""), (&yes, &no), count("scale", 10)),
                        ..seat
                    },
                    false => seat,
                })
                .collect();
            let bar = Bar { pass: args.get("pass").and_then(Value::as_f64), least: count("least", 0) };
            let came =
                counted_by(&word("outcome", ""), &seats, count("needed", 0), (&yes, &no), count("scale", 10), bar)
                    .map_err(ActionError::new)?;
            let decisions: Vec<&str> = seats.iter().map(|seat| seat.decision.as_str()).collect();
            Ok(
                json!({ "came": came.came, "says": came.says, "figures": came.figures, "decisions": decisions }),
            )
        },
    );
    add(
        registry,
        ActionSpec::new(
            "council.seated",
            "Read a council's settings: its seats, each its kind and who, or why not.",
        )
        .deciding()
        .required("seats", T::List, "each `agent:<name>`, `person:<handle>` or `bot:<command>`")
        .arg("mode", T::String, "`independent` (the usual) or `discuss`")
        .arg("outcome", T::String, "`verdict` (the usual), `score` or `summary`")
        .arg("needed", T::Int, "of a verdict: how many have to approve")
        .arg("askers", T::List, "who may ask it beside people, each `agent:<name>` with no seat on it")
        .output("seats", "each seat as `kind` and `who`, in the order said")
        .output("askers", "each agent that may ask it beside people, as `agent:<name>`")
        .idempotent(),
        |_, args| async move {
            let word = |key: &str, otherwise: &str| {
                args.get(key)
                    .and_then(Value::as_str)
                    .filter(|said| !said.is_empty())
                    .unwrap_or(otherwise)
                    .to_string()
            };
            let said = listed(args.get("seats"));
            let needed = args.get("needed").and_then(Value::as_i64).unwrap_or(0);
            let seats = seated(&said, (&word("mode", "independent"), &word("outcome", "verdict")), needed)
                .map_err(ActionError::new)?;
            let askers = asking(&listed(args.get("askers")), &seats).map_err(ActionError::new)?;
            let seats: Vec<Value> =
                seats.iter().map(|(kind, who)| json!({ "kind": kind, "who": who })).collect();
            Ok(json!({ "seats": seats, "askers": askers }))
        },
    );
}
