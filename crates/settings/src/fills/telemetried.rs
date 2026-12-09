//! A project's pipelines that fill a table from its telemetry (card 1206; `docs/design/telemetry-tables.md` §2.6 and
//! §5): any contract that hears one of its signals (`otel.<signal>.<project>`, `received::way::topic`), the three made
//! at switch-on among them. Each is a pipeline of its own and a round of every event its signal says, so a project
//! fills at most so many tables from one signal (its telemetry's `tables_per_signal`, 5 unless said), refused in a
//! sentence past it. A table people write by hand is not filled from telemetry in this round: rows an application
//! sends beside rows people write need a design of their own (§9).

use kernel::{Error, Principal, Result};
use received::setting::{KEPT_AS, Setting};
use received::way::{self, Signal};
use serde_json::Value;
use studio::Studio;
use typed::contract::Contract;

use super::{Fills, contract_of, rows};

/// The signal of `project` that `contract` hears, where it hears one.
pub fn signal_of(contract: &Contract, project: &str) -> Option<Signal> {
    Signal::ALL.into_iter().find(|signal| {
        contract.source.kind == "event" && contract.source.topic == way::topic(*signal, project)
    })
}

/// What a project's telemetry is held to, as kept beside its rates.
pub async fn setting_of(engine: &runner::Engine, project: &str) -> Result<Setting> {
    let kept = engine.journal().records_of(Some(project)).kv_get(KEPT_AS, project).await?;
    Ok(Setting::read(&kept.unwrap_or(Value::Null)))
}

/// One table that fills from a signal of the project: its pipeline's contract, and whether it is on.
pub struct Tabled {
    pub signal: Signal,
    pub contract: Contract,
    pub on: bool,
}

impl Fills {
    /// Every pipeline of `project` that fills a table from its telemetry, as `by` may read them, in the order they
    /// were set.
    pub async fn telemetry_tables(&self, project: &str, by: &Principal) -> Result<Vec<Tabled>> {
        let mut tabled = Vec::new();
        for row in rows(&self.studio, project, by).await? {
            let Ok(contract) = contract_of(&row) else { continue };
            if let Some(signal) = signal_of(&contract, project) {
                tabled.push(Tabled { signal, contract, on: super::on(&row) });
            }
        }
        Ok(tabled)
    }
}

/// Refuses `contract` where it would fill from telemetry what it may not: a table people write by hand, or one
/// table more than the project lets fill from that signal. `was` is what its pipeline said before, where it is set.
pub(super) async fn held(
    fills: &Fills,
    project: &str,
    contract: &Contract,
    was: Option<&Contract>,
    by: &Principal,
) -> Result<()> {
    let Some(signal) = signal_of(contract, project) else { return Ok(()) };
    let studio: &Studio = &fills.studio;
    let name = kernel::text::slug(&contract.fills);
    if let Some(table) = studio.collections.find(project, &name).await?
        && table.shown.written_by_hand()
    {
        return Err(Error::invalid(format!(
            "`{name}` is written by hand, and a table people write is not filled from telemetry: fill a new table \
             (`fills = \"{name}-{}\"`), which is made as its pipeline is set",
            signal.word()
        )));
    }
    // A pipeline set again on the signal it heard is no table more.
    if was.is_some_and(|was| signal_of(was, project) == Some(signal)) {
        return Ok(());
    }
    let most = setting_of(&fills.engine, project).await?.tables;
    let filling: Vec<String> = fills
        .telemetry_tables(project, by)
        .await?
        .into_iter()
        .filter(|one| one.signal == signal && one.contract.name != contract.name)
        .map(|one| one.contract.name)
        .collect();
    if filling.len() >= most as usize {
        return Err(Error::invalid(format!(
            "{} tables fill from `{project}`'s {} already ({}), the most its telemetry lets fill from one signal, each \
             a round of every event it says: take one away, or raise the most in its Telemetry settings \
             (`tables_per_signal`)",
            filling.len(),
            signal.word(),
            filling.join(", ")
        )));
    }
    Ok(())
}
