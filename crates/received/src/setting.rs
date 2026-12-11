//! What a project's telemetry is held to, as it is kept in the kv of the journal that keeps the project's records and
//! read and changed by `/api/otlp/{project}` (O2, O8, O6): each signal's rates, the level a log is kept at, what is
//! redacted, and whether what is received is captured, for how many days and how much a day. Pure: whoever keeps it
//! reads it here, so the route that receives, the routes of captured exports and the night that trims them read one
//! setting the one way.

use serde_json::{Value, json};

use crate::redact::Rules;
use crate::way::Rates;

/// Where a project's setting is kept, in the kv of the journal that keeps its records, by the project's id.
pub const KEPT_AS: &str = "otlp.setting";

/// Whether what a project's telemetry receives is captured (O6), and for how long and how much.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capture {
    pub on: bool,
    /// For how many days a request captured is kept: whole days of UTC, the day it came in and so many more.
    pub days: u32,
    /// How many bytes, compressed as kept, the project's captures may take a day, its three signals together; past
    /// them what comes that day is received as ever and not captured.
    pub per_day: u64,
}

/// A capture's days unless said: short, since what an application sends may carry what it should not have.
pub const CAPTURE_DAYS: u32 = 7;
/// The most days a capture may be kept.
pub const MOST_CAPTURE_DAYS: u32 = 30;
/// A capture's bytes a day unless said: 64 MiB, compressed.
pub const CAPTURE_PER_DAY: u64 = 64 * 1024 * 1024;

impl Default for Capture {
    /// Off.
    fn default() -> Capture {
        Capture { on: false, days: CAPTURE_DAYS, per_day: CAPTURE_PER_DAY }
    }
}

/// How many tables may fill from one signal of a project unless its setting says (card 1206): each is a pipeline of
/// its own, a round of each event the signal says (`docs/design/telemetry-tables.md` §5).
pub const TABLES_PER_SIGNAL: u32 = 5;
/// The most it may say.
pub const MOST_TABLES_PER_SIGNAL: u32 = 50;

/// What a project's signals are held to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub rates: Rates,
    /// The least severe log the project itself keeps, where it says one (card 1206, T5): a floor no table goes under.
    /// Where it says none, its logs tables say it, each its own ([`floor`]).
    pub level: Option<i64>,
    pub redaction: Rules,
    pub capture: Capture,
    /// How many tables may fill from each of its signals.
    pub tables: u32,
}

impl Default for Setting {
    fn default() -> Setting {
        Setting {
            rates: Rates::default(),
            level: None,
            redaction: Rules::default(),
            capture: Capture::default(),
            tables: TABLES_PER_SIGNAL,
        }
    }
}

impl Setting {
    /// As it is kept and said.
    pub fn said(&self) -> Value {
        json!({
            "written_per_minute": self.rates.written.0, "received_per_minute": self.rates.received.0,
            "events_per_minute": self.rates.events.0, "level": self.level.map(crate::severity_name),
            "redaction": self.redaction.said(),
            "capture": { "on": self.capture.on, "days": self.capture.days, "bytes_per_day": self.capture.per_day },
            "tables_per_signal": self.tables,
        })
    }

    /// What was kept, read as it was said; what it does not say, as it is unless said.
    pub fn read(kept: &Value) -> Setting {
        let mut setting = Setting::default();
        if let Some(rate) = kept["written_per_minute"].as_u64() {
            setting.rates.written.0 = rate;
        }
        if let Some(rate) = kept["received_per_minute"].as_u64() {
            setting.rates.received.0 = rate;
        }
        if let Some(rate) = kept["events_per_minute"].as_u64() {
            setting.rates.events = Rates::events(rate);
        }
        setting.level = kept["level"].as_str().and_then(crate::severity_of_text);
        setting.redaction = Rules::read(&kept["redaction"]);
        setting.capture = setting.capture.changed(&kept["capture"]).unwrap_or_default();
        if let Some(tables) = kept["tables_per_signal"].as_u64() {
            setting.tables =
                u32::try_from(tables).unwrap_or(MOST_TABLES_PER_SIGNAL).clamp(1, MOST_TABLES_PER_SIGNAL);
        }
        setting
    }

    /// This setting with what `asked` says in place of what it says; refused, in a sentence, where anything of it
    /// cannot be.
    pub fn changed(&self, asked: &Value) -> Result<Setting, String> {
        let mut now = self.clone();
        let rate = |name: &str| -> Result<Option<u64>, String> {
            match asked.get(name) {
                None => Ok(None),
                Some(value) => value
                    .as_u64()
                    .filter(|rate| *rate >= 1024)
                    .map(Some)
                    .ok_or_else(|| format!("`{name}` is a number of bytes a minute, at least 1024")),
            }
        };
        if let Some(rate) = rate("written_per_minute")? {
            now.rates.written.0 = rate;
        }
        if let Some(rate) = rate("received_per_minute")? {
            now.rates.received.0 = rate;
        }
        if let Some(value) = asked.get("events_per_minute") {
            let rate = value
                .as_u64()
                .filter(|rate| *rate >= 1)
                .ok_or("`events_per_minute` is a number of events a minute, at least 1")?;
            now.rates.events = Rates::events(rate);
        }
        match asked.get("level") {
            None => {}
            // Let go of: each logs table says its own.
            Some(Value::Null) => now.level = None,
            Some(Value::String(text)) if text.trim().is_empty() => now.level = None,
            Some(level) => {
                now.level = Some(level.as_str().and_then(crate::severity_of_text).ok_or(
                    "`level` is the least severity a log is kept at: trace, debug, info, warn, error or fatal, or                      null for each logs table to say its own",
                )?);
            }
        }
        if let Some(asked) = asked.get("redaction") {
            now.redaction = self.redaction.changed(asked)?;
        }
        if let Some(asked) = asked.get("capture") {
            now.capture = self.capture.changed(asked)?;
        }
        if let Some(tables) = asked.get("tables_per_signal") {
            now.tables = tables
                .as_u64()
                .filter(|tables| (1..=u64::from(MOST_TABLES_PER_SIGNAL)).contains(tables))
                .map(|tables| tables as u32)
                .ok_or(format!(
                    "`tables_per_signal` is how many tables may fill from each signal, 1 to {MOST_TABLES_PER_SIGNAL}"
                ))?;
        }
        Ok(now)
    }
}

/// The least severe log a project's route keeps as it receives (card 1206, T5; `docs/design/telemetry-tables.md`
/// §2.4): the lowest any of its logs tables asks, each asking its `where severity at_least`, or where it says none what
/// the project keeps (its own `said` level, else `WARN`); and never under the project's own where it says one. With no
/// logs table, what the project keeps. So a table at INFO lowers it, and the others still keep only what they ask.
pub fn floor(said: Option<i64>, asked: &[Option<i64>]) -> i64 {
    let kept = said.unwrap_or(crate::WARN);
    let lowest = asked.iter().map(|asks| asks.unwrap_or(kept)).min().unwrap_or(kept);
    match said {
        Some(said) => lowest.max(said),
        None => lowest,
    }
}

impl Capture {
    /// This capture with what `asked` says in place of what it says, each part it names.
    pub fn changed(&self, asked: &Value) -> Result<Capture, String> {
        let asked = match asked {
            Value::Null => return Ok(*self),
            Value::Object(asked) => asked,
            _ => return Err("`capture` is an object of `on`, `days` and `bytes_per_day`".into()),
        };
        let mut now = *self;
        for (name, value) in asked {
            match name.as_str() {
                "on" => now.on = value.as_bool().ok_or("`capture.on` is true or false")?,
                "days" => {
                    now.days = value
                        .as_u64()
                        .filter(|days| (1..=u64::from(MOST_CAPTURE_DAYS)).contains(days))
                        .map(|days| days as u32)
                        .ok_or(format!("`capture.days` is a number of days, 1 to {MOST_CAPTURE_DAYS}"))?;
                }
                "bytes_per_day" => {
                    now.per_day = value
                        .as_u64()
                        .filter(|bytes| *bytes >= 1024)
                        .ok_or("`capture.bytes_per_day` is a number of bytes a day, at least 1024")?;
                }
                other => {
                    return Err(format!(
                        "`capture` says `on`, `days` and `bytes_per_day`, and nothing called `{other}`"
                    ));
                }
            }
        }
        Ok(now)
    }
}
