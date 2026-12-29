//! Where the steps of runs acted, for who may read each whole (card 1076, `api::handed`): a run listed comes without
//! its steps, so they are read here, as little of each as says where it acted, a read for each instance's runs.
//!
//! The list was read before this is asked, and a run of it may be packed or deleted between the two, its steps gone
//! from where they were. That is never taken for a run that acted nowhere (card 1869): `Store::acted_in` says of
//! which runs it has the steps, in the read that reads them, and every other is read whole.

use std::collections::{BTreeMap, HashMap};

use runs::handed::{Places, places, places_of, unread};

use crate::{Engine, RunInfo, StepInfo};

impl Engine {
    /// Where the steps of each of `runs` acted, by run: of those handed with their steps, from them; of a packed run,
    /// from it read whole, with the event that set it off as it was (`Places::event`), which its row no longer says;
    /// of the rest, from what the conductor that keeps each instance has written of them (one read an instance) and
    /// holds not yet written. A run packed since it was listed is read as a packed one. One that cannot be read, or
    /// has gone, says why (`Places::why`), and the others are answered as they are.
    ///
    /// Packed runs that are together in the archive are read together (`Store::acted_in_packed`, card 1909).
    pub async fn places<'a>(
        &self,
        runs: impl IntoIterator<Item = &'a RunInfo>,
    ) -> kernel::Result<HashMap<String, Places>> {
        let mut found = HashMap::new();
        let mut asked: BTreeMap<&str, Vec<&RunInfo>> = BTreeMap::new();
        // Those whose steps are not in the journal: packed as they were listed, or packed or deleted since.
        let mut elsewhere: Vec<&RunInfo> = Vec::new();
        for run in runs {
            // One read already that could not be read back is judged by that, and not read again.
            if !run.steps.is_empty() || unread(run).is_some() {
                found.insert(run.id.clone(), places(run));
            } else if run.archived.is_some() {
                elsewhere.push(run);
            } else {
                asked.entry(run.instance.as_str()).or_default().push(run);
            }
        }
        for (instance, listed) in asked {
            let keeper = self.keeper(instance).await;
            // What is held is read before what is written, as of a run read alone (`Engine::run_here`): a step
            // written in between is then in both. The other way round it would be in neither.
            let mut held: HashMap<&str, Vec<StepInfo>> = {
                let live = keeper.inner.live.lock().expect("engine lock");
                let of = |run: &str| live.values().flat_map(|live| live.held.of(run)).collect();
                listed.iter().map(|run| (run.id.as_str(), of(&run.id))).collect()
            };
            let ids = listed.iter().map(|run| run.id.clone()).collect();
            let written = keeper.inner.store.acted_in(ids).await?;
            for run in listed {
                let Some(steps) = written.get(&run.id) else {
                    elsewhere.push(run);
                    continue;
                };
                let mut unwritten = held.remove(run.id.as_str()).unwrap_or_default();
                unwritten.retain(|one| !steps.iter().any(|step| step.step == one.step));
                found.insert(run.id.clone(), places_of(steps.iter().chain(&unwritten)));
            }
        }
        // By the conductor that keeps them, whichever instances they are of: a part holds a project's runs together.
        let mut packed: BTreeMap<String, (Engine, Vec<String>)> = BTreeMap::new();
        for run in &elsewhere {
            let keeper = self.keeper(&run.instance).await;
            let journal = keeper.own().name().to_string();
            packed.entry(journal).or_insert_with(|| (keeper, Vec::new())).1.push(run.id.clone());
        }
        for (keeper, ids) in packed.into_values() {
            found.extend(keeper.inner.store.acted_in_packed(ids).await.unwrap_or_default());
        }
        // What was not found so is read alone, which looks for it again and says why where it cannot be read.
        for run in elsewhere {
            if found.contains_key(&run.id) {
                continue;
            }
            let acted = match self.run(&run.id).await {
                Ok(whole) => places(&whole),
                Err(err) => Places { why: Some(err.message), ..Places::default() },
            };
            found.insert(run.id.clone(), acted);
        }
        Ok(found)
    }
}
