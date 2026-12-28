//! Where the steps of runs acted, for who may read each whole (card 1076, `api::handed`): a run listed comes without
//! its steps, so they are read here, as little of each as says where it acted, a read for each instance's runs.

use std::collections::{BTreeMap, HashMap};

use runs::handed::{Places, places, places_of, unread};

use crate::{Engine, RunInfo, StepInfo};

impl Engine {
    /// Where the steps of each of `runs` acted, by run: of those handed with their steps, from them; of a packed run,
    /// from it read whole; of the rest, from what the conductor that keeps each instance has written of them (one
    /// read an instance) and holds not yet written. A packed run that cannot be read, or has gone since it was
    /// listed, is `unread` and says why, and the others are answered as they are.
    pub async fn places(&self, runs: &[RunInfo]) -> kernel::Result<HashMap<String, Places>> {
        let mut found = HashMap::new();
        let mut asked: BTreeMap<&str, Vec<&RunInfo>> = BTreeMap::new();
        for run in runs {
            // One read already that could not be read back is judged by that, and not read again.
            if !run.steps.is_empty() || unread(run).is_some() {
                found.insert(run.id.clone(), places(run));
            } else if run.archived.is_some() {
                let acted = match self.run(&run.id).await {
                    Ok(whole) => places(&whole),
                    Err(err) => Places { unread: true, why: Some(err.message), ..Places::default() },
                };
                found.insert(run.id.clone(), acted);
            } else {
                asked.entry(run.instance.as_str()).or_default().push(run);
            }
        }
        for (instance, listed) in asked {
            let keeper = self.keeper(instance).await;
            let mut steps =
                keeper.inner.store.acted_in(listed.iter().map(|run| run.id.clone()).collect()).await?;
            {
                let live = keeper.inner.live.lock().expect("engine lock");
                for run in &listed {
                    let held: Vec<StepInfo> = live.values().flat_map(|live| live.held.of(&run.id)).collect();
                    steps.extend(held);
                }
            }
            for run in listed {
                found.insert(run.id.clone(), places_of(steps.iter().filter(|step| step.run == run.id)));
            }
        }
        Ok(found)
    }
}
