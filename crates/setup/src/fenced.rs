//! Who a command is run with no wall for, said to hosting as the factory
//! starts (`hosting::fenced`, which knows no accounts and no projects).
//!
//! The owner in person, and nobody else: their session, and an instance
//! they applied, which holds their principal at rest. Not a key of theirs:
//! a key is a bearer token that leaves its maker's hands (a script, a log,
//! another machine), as `elevated:*` is never a key's. Nor a principal a
//! hub sent to this device, which names an account of the hub's.
//!
//! Anybody else's command is walled, and what a table of its project keeps
//! private from them is hidden from it as it is from an agent: in the
//! project and in each card's worktree of it.
//!
//! It came out of `api` when that crate was at its ceiling.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use hosting::{Apart, Hosting, Ruled};
use kernel::{Principal, PrincipalKind};
use studio::Studio;

/// Tells `hosting` what no walled command is shown (the data folder, the
/// home of whoever runs the daemon, the settings home of the command line
/// there) and who is walled.
pub fn wall_commands(hosting: &Hosting, studio: &Studio, data: &Path, user_home: Option<&Path>) {
    // Where a system has no `HOME`, it says the same another way.
    let said = || std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    let home = user_home.map(Path::to_path_buf).or_else(said).filter(|home| home.is_absolute());
    // A home that was said for a factory that is its own test has the
    // settings home in it, as the command line would find it there.
    let settings = match user_home {
        Some(home) => home.join(".config").join(brand::ID),
        None => brand::config_dir(),
    };
    hosting.keeps_apart(Apart { data: data.to_path_buf(), home, settings });
    let studio = studio.clone();
    hosting.judged_by(Arc::new(move |by: Principal, project: Option<String>| {
        let studio = studio.clone();
        Box::pin(async move { ruled(&studio, &by, project.as_deref()).await })
    }));
}

async fn ruled(studio: &Studio, by: &Principal, project: Option<&str>) -> Ruled {
    let in_person = by.kind == PrincipalKind::User && by.key.is_none();
    if in_person && studio.identity.account(&by.id).await.is_ok_and(|account| account.role == "owner") {
        return Ruled::Owner;
    }
    let hidden = match project.and_then(|id| Some((id, studio.projects.dir_of(id)?))) {
        Some((id, dir)) => {
            let lanes = std::fs::read_dir(dir.join(".lanes")).into_iter().flatten().flatten();
            let places: Vec<PathBuf> =
                std::iter::once(dir.clone()).chain(lanes.map(|lane| lane.path())).collect();
            let kept = studio.projects.kept_from(id, by);
            kept.iter()
                .flat_map(|folder| places.iter().map(move |place| place.join(folder)))
                .filter(|hidden| hidden.exists())
                .collect()
        }
        None => Vec::new(),
    };
    Ruled::Walled { hidden }
}
