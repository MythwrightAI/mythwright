//! `std/merge-train-gates`: a train's gates, run once on what it gathered,
//! as a child of the train (`std/merge-train-keeper`) for each gathering it
//! gates, so that a train can be cancelled while its gates run.
//!
//! It runs the row's `gates` in the gathered place and ends with what they
//! came to, and beside them waits for the train to be cancelled
//! (`train.cancel`, which `mw board train cancel` says): heard first, it
//! ends saying so, and the gates, still running, are cut off with it. A
//! stop takes both up where they were (the wait keeps its place in the
//! journal, and a command cut off is begun again, as `merging::ran` does),
//! so a cancel said while the daemon was down is heard once it is back.

use behaviour::{Behaviour, Failed, Meta, View};
use serde_json::{Value, json};

use crate::merging;
use crate::plan::{Plan, end, setting, text_at, view_of};

pub const NAME: &str = "std/merge-train-gates";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "Runs a merge train's gates once on the cards it gathered.";
pub const VERSION: &str = "1";

pub struct Gates {
    meta: Meta,
}

impl Default for Gates {
    fn default() -> Gates {
        let text = |name, sentence| setting(name, "text", Some(json!("")), sentence);
        let meta = Meta {
            name: NAME.into(),
            version: VERSION.into(),
            description: DESCRIPTION.into(),
            takes: vec![
                setting("project", "text", None, "The project it works in."),
                text("train", "The train whose gates they are, which a cancel names."),
                text("run", "The command, the row's `gates`."),
                text("cwd", "Where the cards were gathered."),
                text(
                    "cards",
                    "The cards gathered, with a space between, as `CARDS` hands them to the command.",
                ),
                setting(
                    "runs",
                    "int",
                    Some(json!(merging::RAN)),
                    "How many times at most the command is begun where it never exits, the row's `rerun_most`.",
                ),
            ],
            does: vec!["shell".into()],
            ends: vec!["on".into()],
            ..Meta::default()
        };
        Gates { meta }
    }
}

impl Behaviour for Gates {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        Ok(next(&view_of(view)?))
    }
}

/// What is next for the gates of one gathering.
pub fn next(view: &View) -> Value {
    let mut plan = Plan::new(view);
    let train = plan.text("train").to_string();
    let cancel = json!({ "event": "train.cancel", "where": format!("event.data.train == '{train}'") });
    if let Some(heard) = plan.tried("cancel", "wait", cancel) {
        let data = heard.ok().and_then(|heard| heard.pointer("/event/data")).cloned().unwrap_or(Value::Null);
        if !data.is_null() {
            let said =
                json!({ "cancelled": true, "by": text_at(&data, "/by"), "why": text_at(&data, "/why") });
            return end("on", said);
        }
    }
    let gates = json!({
        "run": plan.text("run"), "cwd": plan.text("cwd"), "ok_codes": merging::every_code(),
        "env": { "CARDS": plan.text("cards") },
    });
    let most =
        plan.about("runs").as_u64().filter(|most| *most > 0).map_or(merging::RAN, |most| most as usize);
    match merging::ran(&mut plan, "gates", gates, most) {
        None => plan.answer(),
        Some(Ok(ran)) => end(
            "on",
            json!({ "code": ran.get("code"), "stdout": ran.get("stdout"), "stderr": ran.get("stderr") }),
        ),
        Some(Err(why)) => end("on", json!({ "error": why })),
    }
}
