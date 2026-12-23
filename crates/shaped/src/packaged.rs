//! The behaviours packages bring: found under each package's name while it
//! is installed, and each version kept as it is installed, so that what
//! was started on one goes on with it (`modules::brought`).

use std::collections::BTreeMap;
use std::sync::Arc;

use agents::{Agents, Extension};
use journal::Journal;
use kernel::{Principal, Result};

/// What the runner of `engine` finds a behaviour among: what the factory
/// keeps (a project's own first, for what begins in that project, then
/// the factory's), then what ships in Rust, then in JavaScript, then what
/// the packages installed bring. So a project's own, or the factory's,
/// under the name of one that ships is what begins under that name; the
/// keeper is told what ships, so that one is never kept at a version of
/// it. What the packages bring is given back.
pub async fn found_by(
    engine: &runner::Engine,
    journal: &Journal,
    loads: Arc<dyn behaviour::Loads>,
    agents: &Agents,
    kept: &Arc<modules::Kept>,
) -> Result<Arc<modules::Brought>> {
    let shipped: Arc<dyn behaviour::Behaviours> = Arc::new(behaviours::shipped());
    let scripts = Arc::new(modules::Scripts::new(behaviours::SCRIPTS, loads.clone()).was(behaviours::WAS));
    let brought = brought(journal, loads, agents).await?;
    // What ships no more is found only by a name and version an instance from before names (`behaviours::retired`).
    let retired: Arc<dyn behaviour::Behaviours> = Arc::new(behaviours::retired::Retired);
    let ships = Arc::new(behaviour::Among(vec![
        shipped,
        scripts,
        retired,
        Arc::new(Enabled(agents.clone(), brought.clone())),
    ]));
    kept.ships(ships.clone());
    engine.set_behaviours(Arc::new(behaviour::Among(vec![kept.clone(), ships])));
    Ok(brought)
}

/// The behaviours of the packages `agents` has installed, found by name,
/// with what they bring now kept, for a package installed before.
async fn brought(
    journal: &Journal,
    loads: Arc<dyn behaviour::Loads>,
    agents: &Agents,
) -> Result<Arc<modules::Brought>> {
    let installed = agents.clone();
    let texts: modules::brought::Texts = Arc::new(move |name: &str| {
        let (package, _) = name.split_once('/')?;
        installed.extension(package)?.behaviours.get(name).cloned()
    });
    let brought = Arc::new(modules::Brought::open(journal.clone(), loads, texts).await?);
    for extension in agents.extensions() {
        // One that does not load says so where it is asked for.
        let _ = brought.keep(&behaviours_of(&extension), &words_of(&extension), None).await;
    }
    Ok(brought)
}

fn behaviours_of(extension: &Extension) -> Vec<(String, String)> {
    extension.behaviours.iter().map(|(name, text)| (name.clone(), text.clone())).collect()
}

/// The words files a package's behaviours read, by their names.
fn words_of(extension: &Extension) -> BTreeMap<String, String> {
    agents::brought::words_of(&extension.files)
}

/// Installs a package from its manifest and the files beside it, keeping
/// where it came from (`given`): its behaviours are loaded and kept first,
/// so that one that does not load refuses the package before anything is
/// installed.
pub async fn install(
    agents: &Agents,
    brought: &modules::Brought,
    source: &str,
    beside: &BTreeMap<String, String>,
    given: &agents::origin::Given,
    by: &Principal,
) -> Result<Arc<Extension>> {
    by.require("admin")?;
    let read = Agents::read_package(source, beside)?;
    brought.keep(&behaviours_of(&read), &words_of(&read), Some(by)).await?;
    agents.add_package_from(source, beside, given, by).await
}

/// Installs several packages as one step (`Agents::add_packages_from`):
/// the behaviours of each are loaded and kept first, so that one that does
/// not load refuses them all before anything is installed.
pub async fn install_all(
    agents: &Agents,
    brought: &modules::Brought,
    asked: &[agents::Asked],
    by: &Principal,
) -> Result<Vec<Arc<Extension>>> {
    by.require("admin")?;
    for one in asked {
        let read = Agents::read_package(&one.source, &one.beside)?;
        brought.keep(&behaviours_of(&read), &words_of(&read), Some(by)).await?;
    }
    agents.add_packages_from(asked, by, None).await
}

/// Keeps what a package installed some other way brings (one that came
/// with the product, taken by its name).
pub async fn kept(
    brought: &modules::Brought,
    extension: Arc<Extension>,
    by: &Principal,
) -> Result<Arc<Extension>> {
    brought.keep(&behaviours_of(&extension), &words_of(&extension), Some(by)).await?;
    Ok(extension)
}

/// Keep pinned versions available to running instances. New applications
/// resolve the installed package in the project where they begin.
struct Enabled(Agents, Arc<modules::Brought>);

impl behaviour::Behaviours for Enabled {
    fn find(
        &self,
        name: &str,
        version: Option<&str>,
    ) -> std::result::Result<Arc<dyn behaviour::Behaviour>, String> {
        if version.is_some() {
            return self.1.find(name, version);
        }
        self.find_for(None, name, version)
    }
    fn find_for(
        &self,
        project: Option<&str>,
        name: &str,
        version: Option<&str>,
    ) -> std::result::Result<Arc<dyn behaviour::Behaviour>, String> {
        if let Some((package, _)) = name.split_once('/') {
            self.0.check_extension(package, "blueprints", project).map_err(|err| err.message)?;
        }
        self.1.find(name, version)
    }
}
