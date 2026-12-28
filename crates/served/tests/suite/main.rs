//! Drive the two followers separately so every full project walk is accounted for.
mod hiddenrows;
mod postedfiles;

use std::sync::Arc;

use journal::{Db, Journal};
use kernel::{ManualClock, Principal};
use serde_json::json;
use studio::{Store, Studio, collections::Spec};

mod sitetitles;
mod unopened;

#[tokio::test]
async fn declarations_walk_only_the_project_whose_libraries_changed() {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    let studio =
        Studio::open(journal.clone(), Db::memory().unwrap(), dir.join("projects"), dir.join("attachments"))
            .await
            .unwrap();
    served::indexed::install(&studio);
    let by = Principal::system();
    let projects = &studio.projects;
    let spec = |store: Store, at: &str| {
        Spec::read(&json!({"title":{"type":"text"}}), &json!(null), Some(store.as_str()))
            .unwrap()
            .kept_at((!at.is_empty()).then_some(at))
    };
    for id in ["shop", "other"] {
        projects.create(id, None, &by).await.unwrap();
        studio.collections.ensure(id, "docs", spec(Store::Documents, "docs"), None, &by).await.unwrap();
    }
    let shop = projects.dir_of("shop").unwrap();
    for folder in ["guides", "manual", "demos"] {
        std::fs::create_dir_all(shop.join(folder)).unwrap();
        std::fs::write(shop.join(folder).join("page.md"), "# Page").unwrap();
    }
    let watch = hosting::Watch::new();
    let mut watches = served::library::Watches::new(&watch);
    watches.refresh(&studio, None).await;
    let files = studio.search.sources().into_iter().find(|s| s.name() == "files").unwrap();
    files.before_pass().await.unwrap();
    let mut events = journal.follow_every(journal.now(), "collection.ensured");
    let mut counts = Vec::new();
    for (name, store, at) in [
        ("bugs", Store::Local, ""),
        ("bugs", Store::Local, ""),
        ("guides", Store::Documents, "guides"),
        ("guides", Store::Documents, "guides"),
        ("guides", Store::Documents, "manual"),
        ("demos", Store::Mockups, "demos"),
        ("demos", Store::Mockups, "demos"),
    ] {
        studio.collections.ensure("shop", name, spec(store, at), None, &by).await.unwrap();
        let event = events.next().await.unwrap();
        let start = projects.walks();
        let changes = files.heard(&event).await.unwrap();
        let middle = projects.walks();
        let roots = watches.refresh(&studio, Some(&event)).await;
        let walks = (middle - start, projects.walks() - middle, roots);
        println!("shop/{name} {at}   search {}   watcher {}   roots {}", walks.0, walks.1, walks.2);
        counts.push(walks);
        if store == Store::Documents && !changes.put.is_empty() {
            for folder in ["guides", "manual"] {
                let reference = format!("file:shop/{folder}/page.md");
                let pending = changes.put.iter().find(|p| p.reference == reference).unwrap();
                let entry = files.load(pending).await.unwrap().unwrap();
                assert_eq!(entry.kind, if folder == at { "document" } else { "file" });
                if watch.problem().is_none() {
                    assert_eq!(watch.followers(&shop.join(folder)), usize::from(folder == at));
                }
            }
        }
    }
    // The new folder receives live notifications after the move, even
    // after a different table has been declared twice.
    if watch.problem().is_none() {
        std::fs::write(shop.join("manual/page.md"), "# Revised").unwrap();
        let changed =
            tokio::time::timeout(std::time::Duration::from_secs(10), watches.changed()).await.unwrap();
        assert_eq!(changed, ("shop".to_string(), shop.join("manual")));
    }
    watch.close();
    std::fs::remove_dir_all(dir).unwrap();
    assert_eq!(counts, [(0, 0, 0), (0, 0, 0), (1, 1, 1), (0, 0, 0), (1, 1, 1), (0, 1, 1), (0, 0, 0)]);
}

#[tokio::test]
async fn a_library_declared_before_its_folder_is_followed_when_declared_again() {
    late_folder(true).await;
}

#[tokio::test]
async fn a_library_declared_before_its_folder_is_followed_as_soon_as_it_appears() {
    late_folder(false).await;
}

async fn late_folder(redeclare: bool) {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    let studio =
        Studio::open(journal.clone(), Db::memory().unwrap(), dir.join("projects"), dir.join("attachments"))
            .await
            .unwrap();
    let by = Principal::system();
    studio.projects.create("shop", None, &by).await.unwrap();
    let shop = studio.projects.dir_of("shop").unwrap();
    let root = shop.join("notes/guides");
    let declare = || {
        let spec = Spec::read(&json!({"title":{"type":"text"}}), &json!(null), Some("documents"))
            .unwrap()
            .kept_at(Some("notes/guides"));
        studio.collections.ensure("shop", "guides", spec, None, &by)
    };
    let watch = hosting::Watch::new();
    let mut events = journal.follow_every(journal.now(), "collection.ensured");
    declare().await.unwrap();
    let mut watches = served::library::Watches::new(&watch);
    let event = events.next().await.unwrap();
    watches.refresh(&studio, Some(&event)).await;
    assert!(!root.exists());
    let write = || {
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("page.md"), "# Page").unwrap();
    };
    if redeclare {
        let before = studio.projects.walks();
        declare().await.unwrap();
        let event = events.next().await.unwrap();
        assert_eq!(watches.refresh(&studio, Some(&event)).await, 0);
        assert_eq!(studio.projects.walks(), before);
        write();
        declare().await.unwrap();
        let event = events.next().await.unwrap();
        assert_eq!(watches.refresh(&studio, Some(&event)).await, 1);
        std::fs::write(root.join("page.md"), "# Revised").unwrap();
        if watch.problem().is_none() {
            assert_eq!(watch.followers(&root), 1);
            let changed =
                tokio::time::timeout(std::time::Duration::from_secs(10), watches.changed()).await.unwrap();
            assert_eq!(changed, ("shop".to_string(), root));
        }
    } else {
        drop(watches);
        // A change outside the library tells us the initial scan has started.
        let mut changes = journal.follow_every(journal.now(), "project.file.changed");
        std::fs::write(shop.join("ready.txt"), "ready").unwrap();
        let observe = async {
            while changes.next().await.unwrap().data["path"] != "ready.txt" {}
            if watch.problem().is_some() {
                return;
            }
            write();
            while changes.next().await.unwrap().data["path"] != "notes/guides/page.md" {}
            std::fs::write(root.join("page.md"), "# Revised").unwrap();
            while changes.next().await.unwrap().data["path"] != "notes/guides/page.md" {}
        };
        tokio::select! {
            () = served::library::follow(&studio, &journal, &watch) => panic!("watcher stopped"),
            result = tokio::time::timeout(std::time::Duration::from_secs(10), observe) => result.unwrap(),
        }
    }
    watch.close();
    std::fs::remove_dir_all(dir).unwrap();
}
