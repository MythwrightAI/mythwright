//! Where a step's output goes.
//!
//! Each line is appended to the step's log file, and broadcast (but not
//! stored as an event) for anyone watching live.

use std::sync::Arc;

use journal::{Journal, Logs};
use kernel::{Fields, Source};
use serde_json::{Value, json};

/// Somewhere else a step's output is also sent: across a link, to the device
/// that asked for the work.
pub type Forward = Arc<dyn Fn(char, &str) + Send + Sync>;

pub struct Sink {
    journal: Journal,
    logs: Logs,
    log_id: String,
    source: Source,
    forward: Option<Forward>,
}

impl Sink {
    pub fn new(journal: Journal, logs: Logs, log_id: String, source: Source) -> Sink {
        Sink { journal, logs, log_id, source, forward: None }
    }

    /// Where its lines are said from.
    pub fn said_from(&self) -> &Source {
        &self.source
    }

    /// Also hands every line to `forward`.
    pub fn forwarding(mut self, forward: Forward) -> Sink {
        self.forward = Some(forward);
        self
    }

    /// Writes down what the step was handed, in a factory that was started
    /// to say so: its arguments as they came to, and for a step that
    /// starts another blueprint, which one and as what. Nothing of a
    /// secret is in it: a secret is named in `env` and is never what an
    /// argument came to.
    pub fn handed(&self, to: Option<(&str, &str)>, args: &Fields) {
        if !self.logs.says_what_is_handed() {
            return;
        }
        let args = Value::Object(args.clone());
        match to {
            Some((blueprint, key)) => self.line('s', &format!("handed to {blueprint} as {key}: {args}")),
            None => self.line('s', &format!("handed: {args}")),
        }
    }

    pub fn line(&self, stream: char, text: &str) {
        let text = text.trim_end_matches(['\n', '\r']);
        self.logs.append("runs", &self.log_id, self.journal.now_ms(), stream, text);
        self.journal.emit_ephemeral(
            "log.line",
            self.source.clone(),
            json!({ "stream": stream, "text": text }),
        );
        if let Some(forward) = &self.forward {
            forward(stream, text);
        }
    }
}

/// The log file id for a step of a run.
pub fn log_id(run: &str, step: &str) -> String {
    format!("{run}.{step}")
}
