//! What a page measured of its own frames (card 960), said to the daemon a minute at a time while the person has the
//! client's frame meter on: in which engine and window it ran, how far apart its frames came while the pointer moved
//! over a table and while nothing happened, and its longest drawing with what set it off. It is said as an event
//! (`frames.measured`) and kept nowhere else: a pipeline of the application project fills the table Client frames from
//! it where the person keeps it so ([`Handles::frames_kept`]), so the desktop window and a browser are compared over
//! days. Nothing of it leaves the machine.
//!
//! What a page says is checked here, field by field, before it is said: numbers within what a minute can hold, words
//! held to a length, nothing else carried.

use kernel::{Error, Principal, Result, Source};
use serde_json::{Map, Value, json};
use settings::Fills;

use crate::events::FRAMES;
use crate::http::Handles;

/// The contract of the pipeline that keeps what pages measured as rows, as it ships.
pub const CONTRACT: &str = include_str!("clientframes.toml");

/// What a page says it measured, each a field of the event: the words, at most so long, and the numbers, at most so
/// much (a minute of frames, or of milliseconds).
const WORDS: &[(&str, usize)] = &[("engine", 60), ("window", 10), ("cause", 120)];
const NUMBERS: &[&str] = &[
    "pointer_frames",
    "pointer_middle",
    "pointer_p95",
    "pointer_slowest",
    "rest_frames",
    "rest_middle",
    "rest_p95",
    "rest_slowest",
    "other_frames",
    "renders",
    "render_longest",
    "renders_over_16",
];
/// No figure of a minute is more: a frame a millisecond, or a minute of milliseconds.
const MOST: f64 = 60_000.0;

/// What `said` comes to as the data of a `frames.measured`, or what is wrong with it, in a sentence.
pub fn checked(said: &Value) -> Result<Map<String, Value>> {
    let Some(said) = said.as_object() else {
        return Err(Error::invalid("what a page measured is said as an object of its figures"));
    };
    if let Some(other) =
        said.keys().find(|key| !WORDS.iter().any(|(word, _)| word == key) && !NUMBERS.contains(&key.as_str()))
    {
        return Err(Error::invalid(format!(
            "`{other}` is not something a page measures of its frames: say {} and {}",
            WORDS.iter().map(|(word, _)| *word).collect::<Vec<_>>().join(", "),
            NUMBERS.join(", ")
        )));
    }
    let mut data = Map::new();
    for (word, most) in WORDS {
        match said.get(*word) {
            None | Some(Value::Null) => {}
            Some(Value::String(text)) if text.chars().count() <= *most => {
                data.insert(word.to_string(), json!(text));
            }
            Some(_) => {
                return Err(Error::invalid(format!("`{word}` is words, at most {most} of them")));
            }
        }
    }
    if !matches!(data.get("window").and_then(Value::as_str), Some("desktop" | "tab")) {
        return Err(Error::invalid("`window` says where the page ran: `desktop` or `tab`"));
    }
    for number in NUMBERS {
        match said.get(*number) {
            None | Some(Value::Null) => {}
            Some(value) => match value.as_f64().filter(|value| (0.0..=MOST).contains(value)) {
                Some(value) => {
                    data.insert(number.to_string(), json!((value * 10.0).round() / 10.0));
                }
                None => {
                    return Err(Error::invalid(format!("`{number}` is a number from 0 to {MOST}")));
                }
            },
        }
    }
    Ok(data)
}

impl Handles {
    /// Says what a page measured of its frames for the minute just gone, as `who` (`actor`).
    pub async fn frames_said(&self, said: &Value, who: &Principal, actor: &str) -> Result<()> {
        who.require(&format!("emit:{FRAMES}"))?;
        let mut data = checked(said)?;
        let now = self.journal.now_ms();
        data.insert("date".into(), json!(kernel::flags::day_of(now)));
        data.insert("at".into(), json!(kernel::clock::rfc3339(now)));
        data.insert("by".into(), json!(actor));
        self.journal.emit(FRAMES, Source::actor(actor), Value::Object(data)).await?;
        Ok(())
    }

    /// Whether what pages measure is kept as rows of the application project's table Client frames, and that
    /// project; switched on, the pipeline is set from the contract that ships, or switched on as it was.
    pub async fn frames_kept(&self, on: Option<bool>, who: &Principal) -> Result<Value> {
        let Some(project) = self.shaped.application() else {
            return Err(Error::invalid(
                "this factory has no application project to keep its pages' frames in: what is measured is shown on \
                 the page alone",
            ));
        };
        let fills = Fills::new(&self.studio, &self.engine);
        let name = typed::contract::read(CONTRACT).map(|contract| contract.name).map_err(|wrong| {
            Error::internal(format!(
                "the contract of Client frames that ships does not read: {}",
                wrong.join("; ")
            ))
        })?;
        match (on, fills.is_on(&project, &name, who).await?) {
            (Some(true), None) => {
                fills.set(&project, CONTRACT, who).await?;
            }
            (Some(now), Some(was)) if now != was => {
                fills.switch(&project, &name, now, who).await?;
            }
            _ => {}
        }
        let kept = fills.is_on(&project, &name, who).await? == Some(true);
        Ok(json!({ "project": project, "kept": kept, "table": "client-frames" }))
    }
}
