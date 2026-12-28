//! Everything's history narrowed to a workspace whoever asks is not shown (card 1872; decision 0012, D8): refused as for
//! one nobody has, in the word it was asked by. What a window of one they are shown holds is the API suite's
//! (`leaks.rs`, `histories.rs`), whose factory keeps histories.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

use analytics::Analytics;
use journal::{Db, Journal};
use kernel::{ErrorKind, ManualClock, Opens, Principal, PrincipalKind};
use studio::Studio;

/// A factory of its own, whose folder goes with it.
struct Rig {
    studio: Studio,
    analytics: Analytics,
    dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.studio.halt();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn who(name: &str, opens: Opens) -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: name.to_lowercase(),
        name: name.into(),
        scopes: vec!["*".into()],
        key: None,
        held_back: Vec::new(),
        opens,
    }
}

/// `Back Office` with `yard` in it, and `The Vault` with `shop`.
async fn laid_out() -> Rig {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("analytics-{}", &kernel::id::secret()[..12]));
    std::fs::create_dir_all(&dir).unwrap();
    let studio =
        Studio::open(journal.clone(), Db::memory().unwrap(), dir.join("projects"), dir.join("attached"))
            .await
            .unwrap();
    let ada = who("Ada", Opens::Every);
    for (workspace, project) in [("Back Office", "Yard"), ("The Vault", "Shop")] {
        let made = studio.workspaces.create(workspace, &ada).await.unwrap();
        studio.projects.create_in(project, None, &ada, true, Some(&made.id)).await.unwrap();
    }
    Rig { analytics: Analytics::new(journal, studio.clone()), studio, dir }
}

#[tokio::test]
async fn the_history_of_a_workspace_somebody_is_not_shown_is_refused_as_of_one_nobody_has() {
    let rig = laid_out().await;
    let grace = who(
        "Grace",
        Opens::Only { projects: BTreeSet::from(["yard".to_string()]), workspaces: BTreeSet::new() },
    );
    let asked = |said: &str| HashMap::from([("workspace".to_string(), said.to_string())]);
    for said in ["the-vault", "The Vault", "the-attic", "The Attic"] {
        let refused = rig.analytics.history(&asked(said), &[], &grace).await.unwrap_err();
        assert_eq!(
            (refused.kind, refused.message),
            (ErrorKind::NotFound, format!("there is no workspace `{said}`"))
        );
    }
    for (said, by) in
        [("back-office", &grace), ("Back Office", &grace), ("The Vault", &who("Ada", Opens::Every))]
    {
        let window = rig.analytics.history(&asked(said), &[], by).await.unwrap();
        assert!(window["lines"].is_array(), "{said}: {window}");
    }
}
