//! A factory that runs no programs itself: one somebody hosts for another,
//! whose programs run on the machines its owner links to it.
//!
//! Told so by whoever starts it (`--runs nothing`), a factory starts no
//! program on its own machine: not a step's command, a service, a page's
//! block of code, a package's program or an agent's. Each is refused where
//! it would be started, in a sentence saying where it should go instead. A
//! step whose action could as well be done on a linked device is sent to the
//! device its owner named for them where its step names none (the gateway's
//! `placed`); nothing else is sent anywhere.
//!
//! It is the same program as every other factory, told apart only by how it
//! is started, as a factory with no walls is. What it was told is kept in
//! its journal, so a later start that says nothing keeps it: a host that
//! once forgot the word on a restart would otherwise run its customers'
//! programs on its own machine. It is told `--runs here` to run them again.
//! A copy of it does not carry it (the copy keeps only the state it is known
//! to want, `folders::studio_copy::KEPT`): a factory started from one runs
//! its own programs, as whoever took the copy would expect.

use journal::Journal;
use kernel::{Error, Result, Source};
use serde_json::{Value, json};

/// Where what whoever started the factory last said is kept.
const KEPT_AS: (&str, &str) = ("factory", "runs");

/// Whether a factory runs programs on its own machine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Runs {
    /// It does, as every factory somebody runs for themselves does.
    #[default]
    Here,
    /// It runs none, and refuses or sends elsewhere every one it is asked to.
    Nothing,
}

impl Runs {
    /// What it is called where it is said: `here` or `nothing`.
    pub fn word(self) -> &'static str {
        match self {
            Runs::Here => "here",
            Runs::Nothing => "nothing",
        }
    }

    /// Reads what whoever starts a factory says (`--runs`).
    pub fn read(word: &str) -> std::result::Result<Runs, String> {
        match word {
            "here" => Ok(Runs::Here),
            "nothing" => Ok(Runs::Nothing),
            other => Err(format!(
                "`--runs` is `here` (programs run on this machine, the usual) or `nothing` (none does: each is \
                 refused, or sent to a linked device), and not `{other}`"
            )),
        }
    }
}

/// What a factory runs as it starts: what it was told, kept for the next
/// start that says nothing, and said where it is not what was kept; else what
/// was kept; else here.
pub async fn settle(journal: &Journal, told: Option<Runs>) -> Result<Runs> {
    let kept = match journal.kv_get(KEPT_AS.0, KEPT_AS.1).await? {
        Some(Value::String(word)) => Runs::read(&word).unwrap_or_default(),
        _ => Runs::Here,
    };
    let Some(told) = told.filter(|told| *told != kept) else { return Ok(kept) };
    let word = json!(told.word());
    let said = json!({ "runs": told.word() });
    let write = journal.write(move |writing| {
        writing.keep(KEPT_AS.0, KEPT_AS.1, &word)?;
        writing.say("system.runs", Source::actor("system"), said)
    });
    write.await.map_err(|err| Error::internal(format!("what the factory runs could not be kept: {err}")))?;
    Ok(told)
}

/// The sentence a program is refused with in a factory that runs none:
/// `what` is what was not started, and `instead` where it should go.
pub fn refused(what: &str, instead: &str) -> String {
    format!(
        "this factory runs no programs on its own machine (it was started with `--runs nothing`), so {what} is \
         not started here: {instead}"
    )
}

/// Where a step that starts a program should go instead.
pub fn sent() -> String {
    format!(
        "send its step to a linked device with `device:` on it, or name the device every such step goes to \
         (`{} device programs <name>`)",
        brand::CLI
    )
}

/// Where a service should go instead: it is kept running by an instance
/// where it runs, which a step sent to a device on its own has none of.
pub const KEPT: &str = "a service is kept running by an instance where it runs, so start the blueprint that keeps it \
                        on a linked device (a decision `instance.start` with `device`)";

/// The refusal of a step's command where it names no device and none is
/// named for programs, or names this one.
pub fn step() -> String {
    refused("this step's program", &sent())
}

impl crate::Hosting {
    /// Says whether this factory runs programs on its own machine. Said once,
    /// as the factory starts.
    pub fn runs_on(&self, runs: Runs) {
        let _ = self.inner.runs.set(runs);
    }

    /// Whether this factory runs programs on its own machine.
    pub fn runs(&self) -> Runs {
        self.inner.runs.get().copied().unwrap_or_default()
    }

    /// Refuses where this factory runs no programs: `what` is what would be
    /// started, `instead` where it should go.
    pub fn may_start(&self, what: &str, instead: &str) -> std::result::Result<(), String> {
        match self.runs() {
            Runs::Here => Ok(()),
            Runs::Nothing => Err(refused(what, instead)),
        }
    }
}
