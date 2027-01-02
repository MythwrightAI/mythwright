//! A copy attached to a message made a file of a project (`served::attachments::to_project`): the project is named in
//! the body, where the daemon's layer holds nobody to it (decision 0012). One they do not open is none there, in the
//! same words, and nothing is written.

use std::collections::BTreeSet;
use std::sync::Arc;

use journal::{Db, Journal};
use kernel::{Error, ManualClock, Opens, Principal, PrincipalKind};
use served::attachments::to_project;
use studio::Studio;
use talk::Place;

/// Somebody who may write files wherever they open, opening `opens`.
fn person(id: &str, opens: Opens) -> Principal {
    let scopes = ["channels:read", "channels:write", "projects:read", "projects:write"];
    Principal {
        kind: PrincipalKind::User,
        id: id.into(),
        name: id.into(),
        scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        key: None,
        held_back: Vec::new(),
        opens,
    }
}

#[tokio::test]
async fn a_file_is_made_one_of_a_project_only_where_it_is_opened() {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    let (projects, attachments) = (dir.join("projects"), dir.join("attachments"));
    let studio = Studio::open(journal, Db::memory().unwrap(), projects, attachments).await.unwrap();
    let ada = person("ada", Opens::Every);
    let only = Opens::Only { projects: BTreeSet::from(["yard".to_string()]), workspaces: BTreeSet::new() };
    let grace = person("grace", only);
    for project in ["shop", "yard"] {
        studio.projects.create(project, None, &Principal::system()).await.unwrap();
    }
    let channels = &studio.channels;
    let place = channels.create("digging", Some("yard"), "", &ada).await.unwrap();
    let reader = channels.may_write(&place.id, &grace).await.unwrap();
    let kept = channels.attachments.add(&reader, &place.id, &grace, "plan.txt", None, b"beds".to_vec());
    let with = [kept.await.unwrap().id];
    let said = Place { attachments: &with, ..Place::default() };
    channels.post_at(&place.id, &grace, "the plan", said).await.unwrap();

    let words = |refused: Error, project: &str| (refused.kind, refused.message.replace(project, "…"));
    let hidden = to_project(&studio, &grace, &with[0], "shop", "taken.txt").await.unwrap_err();
    let missing = to_project(&studio, &grace, &with[0], "nowhere", "taken.txt").await.unwrap_err();
    assert_eq!(words(hidden, "shop"), words(missing, "nowhere"));
    assert!(!studio.projects.dir_of("shop").unwrap().join("taken.txt").exists());

    let placed = to_project(&studio, &grace, &with[0], "yard", "plan.txt").await.unwrap();
    assert_eq!(placed.file.unwrap().project, "yard");
    assert_eq!(std::fs::read(studio.projects.dir_of("yard").unwrap().join("plan.txt")).unwrap(), b"beds");
    std::fs::remove_dir_all(dir).unwrap();
}
