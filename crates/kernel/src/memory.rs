//! How much of the machine's memory what a factory starts may use, as plain
//! values (card 1519): what somebody says ([`Limit`]: the usual, none, or an
//! amount), what the usual comes to on a machine ([`usual`]), and what is held
//! ([`Held`]), each with its table of cases in the suite's `memory.rs`.
//!
//! There are two: one for everything the factory starts together (`all`), and
//! one for each thing it starts (`each`: an agent's turn, a step, a service, a
//! page's block of code), with all that thing starts in turn. Who holds them is
//! `hosting::memory`.

use serde_json::{Value, json};

const MB: u64 = 1024 * 1024;
const GB: u64 = 1024 * MB;

/// What is always left to the system beside the factory, where the machine has it.
pub const LEFT: u64 = 4 * GB;

/// The least a limit may be: under it no program of any size starts.
pub const LEAST: u64 = 256 * MB;

/// What somebody said a limit is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Limit {
    /// What is worked out from the machine ([`usual`]).
    #[default]
    Usual,
    /// None is held.
    None,
    /// This many bytes.
    Bytes(u64),
}

impl Limit {
    /// What a person says: `usual`, `none`, or an amount (`12 GB`, `800 MB`).
    pub fn read(said: &str) -> Result<Limit, String> {
        match said.trim().to_lowercase().as_str() {
            "usual" | "" => Ok(Limit::Usual),
            "none" => Ok(Limit::None),
            other => amount(other).map(Limit::Bytes),
        }
    }

    /// As it is said back, and kept: what [`Limit::read`] reads.
    pub fn said(self) -> String {
        match self {
            Limit::Usual => "usual".into(),
            Limit::None => "none".into(),
            Limit::Bytes(bytes) => size(bytes),
        }
    }
}

/// An amount of memory as a person writes it, in bytes: a number and `GB` or `MB` (`G`, `M`, `GiB` and `MiB` too), by
/// 1,024s as the system counts it.
pub fn amount(said: &str) -> Result<u64, String> {
    let wrong = || {
        format!(
            "`{said}` is no amount of memory: say one as `12 GB` or `800 MB`, `usual`, or `none` for no limit"
        )
    };
    let said_lower = said.trim().to_lowercase();
    let at = said_lower.find(|letter: char| !letter.is_ascii_digit() && letter != '.').ok_or_else(wrong)?;
    let (number, unit) = said_lower.split_at(at);
    let number: f64 = number.parse().map_err(|_| wrong())?;
    let unit = match unit.trim() {
        "gb" | "g" | "gib" => GB,
        "mb" | "m" | "mib" => MB,
        _ => return Err(wrong()),
    };
    let bytes = number * unit as f64;
    if bytes < LEAST as f64 {
        return Err(format!("a limit is {} at least, and `{}` is under it", size(LEAST), said.trim()));
    }
    Ok((bytes / MB as f64).round() as u64 * MB)
}

/// Bytes as a person reads them: `12 GB`, `1.5 GB`, `800 MB`.
pub fn size(bytes: u64) -> String {
    let mb = bytes as f64 / MB as f64;
    if mb < 1024.0 || (bytes.is_multiple_of(MB) && !(bytes * 10).is_multiple_of(GB) && mb < 10_240.0) {
        return format!("{mb:.0} MB");
    }
    let gb = format!("{:.1}", bytes as f64 / GB as f64);
    format!("{} GB", gb.strip_suffix(".0").unwrap_or(&gb))
}

/// What somebody said of both, as it is kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub all: Limit,
    pub each: Limit,
    pub on_failure: OnFailure,
}

/// What to do when a control group does not take a limit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OnFailure {
    #[default]
    Refuse,
    Warn,
}

impl OnFailure {
    pub fn said(self) -> &'static str {
        match self {
            Self::Refuse => "refuse",
            Self::Warn => "warn",
        }
    }

    fn read(value: &Value) -> Result<Self, String> {
        match value.as_str() {
            Some("refuse") => Ok(Self::Refuse),
            Some("warn") => Ok(Self::Warn),
            _ => Err("say `refuse` or `warn` for `on_failure`".into()),
        }
    }
}

impl Said {
    pub fn kept(self) -> Value {
        json!({ "all": self.all.said(), "each": self.each.said(), "on_failure": self.on_failure.said() })
    }

    /// What was kept; the usual for what was not, or cannot be read.
    pub fn read(kept: &Value) -> Said {
        let of = |name: &str| kept[name].as_str().and_then(|said| Limit::read(said).ok()).unwrap_or_default();
        Said {
            all: of("all"),
            each: of("each"),
            on_failure: OnFailure::read(&kept["on_failure"]).unwrap_or_default(),
        }
    }

    /// This with what `asked` says in its place; refused in a sentence where it cannot be.
    pub fn changed(self, asked: &Value) -> Result<Said, String> {
        let mut now = self;
        for (name, value) in asked.as_object().ok_or("say `all`, `each` or both")? {
            if name == "on_failure" {
                now.on_failure = OnFailure::read(value)?;
                continue;
            }
            let limit = match value {
                Value::Null => Limit::Usual,
                Value::String(said) => Limit::read(said)?,
                _ => return Err(format!("`{name}` is an amount as text (`12 GB`), `usual` or `none`")),
            };
            match name.as_str() {
                "all" => now.all = limit,
                "each" => now.each = limit,
                other => {
                    return Err(format!(
                        "memory has `all`, `each` and `on_failure`, and nothing called `{other}`"
                    ));
                }
            }
        }
        if let (Limit::Bytes(all), Limit::Bytes(each)) = (now.all, now.each)
            && each > all
        {
            return Err(format!(
                "each thing the factory starts cannot have more ({}) than all of them together ({})",
                size(each),
                size(all)
            ));
        }
        Ok(now)
    }
}

/// The limits held, in bytes; nothing where none is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub all: Option<u64>,
    pub each: Option<u64>,
}

/// What is usual on a machine of `total` bytes: half of it for everything, and never so much that the system has under
/// [`LEFT`], but a quarter at least on a machine too small for that; and half of that for each thing.
pub fn usual(total: u64) -> Held {
    let all = (total / 2).min(total.saturating_sub(LEFT)).max(total / 4).max(LEAST);
    let all = all / MB * MB;
    Held { all: Some(all), each: Some((all / 2 / MB * MB).max(LEAST)) }
}

/// What is held on a machine of `total` bytes where somebody said `said`. `outer` is what whoever started the daemon
/// holds it to, where they do: no limit here is above it. And none for each thing is above the one for all.
pub fn held(said: Said, total: u64, outer: Option<u64>) -> Held {
    let usual = usual(outer.map_or(total, |outer| outer.min(total)));
    let of = |limit: Limit, usual: Option<u64>| match limit {
        Limit::Usual => usual,
        Limit::None => None,
        Limit::Bytes(bytes) => Some(bytes),
    };
    let under = |limit: Option<u64>, above: Option<u64>| match (limit, above) {
        (Some(limit), Some(above)) => Some(limit.min(above)),
        (limit, above) => limit.or(above),
    };
    let all = under(of(said.all, usual.all), outer);
    let each = match (of(said.each, usual.each), all) {
        // Said to have none of its own, it is held by the one for all.
        (None, _) => None,
        (each, all) => under(each, all),
    };
    Held { all, each }
}

/// Which limit a program was ended for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Past {
    /// The one thing it was started for went past its own.
    Each,
    /// Everything the factory started went past the one for all.
    All,
}

/// Why a program of `whose` (`the turn of ada`, `the step build`) was ended, and what to do about it.
pub fn sentence(whose: &str, past: Past, limit: Option<u64>) -> String {
    let limit = limit.map(|limit| format!(" ({})", size(limit))).unwrap_or_default();
    match past {
        Past::Each => format!(
            "A program of {whose} was ended for lack of memory: what it started went past what each thing the factory \
             starts may use{limit}. Do less at once, or have the limit raised in System, under Memory"
        ),
        Past::All => format!(
            "A program of {whose} was ended for lack of memory: everything the factory has started went past what it \
             may use together{limit}, and this used the most. Run less at once, or have the limit raised in System, \
             under Memory"
        ),
    }
}

/// Linux accounts for a numeric control in whole pages. Only `max` means unlimited.
pub fn verified_limit(wanted: Option<u64>, read: &str, page: u64) -> bool {
    match wanted {
        None => read.trim() == "max",
        Some(bytes) => page != 0 && read.trim().parse::<u64>().is_ok_and(|got| got / page == bytes / page),
    }
}
