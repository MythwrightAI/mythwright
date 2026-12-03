//! Who looks after an instance and what was decided of its failure, kept on
//! its row (`conductor 26`): each written once in one write with what is
//! said of it, and each read a supervisor makes by its own index (each
//! read names its index, so that one that could not be read by it is an
//! error, not a slower read).

use runs::{InstanceStatus, RunStatus};

use crate::{instance, kept, of_project, run, said, says};

/// Writes `id` as failed, its taking down over.
async fn failed(store: &runs::Store, id: &str, at: i64) {
    assert!(store.fail_instance(id, "it broke".into(), false, at, Vec::new()).await.unwrap());
}

fn ids(all: &[runs::InstanceInfo]) -> Vec<&str> {
    all.iter().map(|one| one.id.as_str()).collect()
}

#[tokio::test]
async fn an_instance_is_made_with_who_looks_after_it_and_read_back_so() {
    let (_, store) = kept().await;
    let mut made = instance("none-top");
    made.supervisor = Some("none-sup".into());
    store.insert_instance(made, None, Vec::new()).await.unwrap();
    let read = store.instance("none-top").await.unwrap().unwrap();
    assert_eq!((read.supervisor.as_deref(), read.decided.as_deref()), (Some("none-sup"), None));
    let filter = runs::InstanceFilter { supervisor: Some("none-sup".into()), ..Default::default() };
    assert_eq!(ids(&store.instances(filter).await.unwrap()), ["none-top"]);
}

#[tokio::test]
async fn a_supervisor_is_written_once_and_only_over_nobody_or_the_one_it_was_found_to_be() {
    let (journal, store) = kept().await;
    store.insert_instance(instance("none-a"), None, Vec::new()).await.unwrap();
    assert!(store.supervise("none-a", "none-sup", None, says("process.adopted", "none-a")).await.unwrap());
    // The same again, and over another that it was not found to be: nothing written, nothing said.
    assert!(!store.supervise("none-a", "none-sup", None, says("process.adopted", "none-a")).await.unwrap());
    assert!(!store.supervise("none-a", "none-new", None, says("process.adopted", "none-a")).await.unwrap());
    assert!(
        !store.supervise("none-a", "none-new", Some("none-other".into()), Vec::new()).await.unwrap(),
        "taken over only from the one it was found to be"
    );
    assert!(store.supervise("none-a", "none-new", Some("none-sup".into()), Vec::new()).await.unwrap());
    assert_eq!(store.instance("none-a").await.unwrap().unwrap().supervisor.as_deref(), Some("none-new"));
    assert_eq!(said(&journal).await.iter().filter(|topic| *topic == "process.adopted").count(), 1);
}

#[tokio::test]
async fn what_to_adopt_is_the_live_top_of_a_project_nobody_or_something_gone_looks_after() {
    let (_, store) = kept().await;
    for (id, supervisor) in [("shop-p", None), ("shop-q", Some("shop-old")), ("shop-r", Some("shop-live"))] {
        let mut made = of_project(id, Some("shop"), None);
        made.supervisor = supervisor.map(str::to_string);
        store.insert_instance(made, None, Vec::new()).await.unwrap();
    }
    store
        .insert_instance(of_project("shop-k", Some("shop"), Some("shop-p")), None, Vec::new())
        .await
        .unwrap();
    store.insert_instance(of_project("none-x", None, None), None, Vec::new()).await.unwrap();
    store.insert_instance(of_project("shop-done", Some("shop"), None), None, Vec::new()).await.unwrap();
    failed(&store, "shop-done", 5).await;

    let mut named = store.supervisors_alive(Some("shop")).await.unwrap();
    named.sort();
    assert_eq!(named, ["shop-live", "shop-old"]);
    assert_eq!(ids(&store.to_adopt(Some("shop"), Vec::new()).await.unwrap()), ["shop-p"]);
    assert_eq!(
        ids(&store.to_adopt(Some("shop"), vec!["shop-old".into()]).await.unwrap()),
        ["shop-p", "shop-q"]
    );
    assert_eq!(ids(&store.to_adopt(None, Vec::new()).await.unwrap()), ["none-x"]);
}

#[tokio::test]
async fn a_failure_looked_after_is_read_until_it_is_decided_and_a_child_with_nobody_never_is() {
    let (journal, store) = kept().await;
    let mut top = of_project("shop-top", Some("shop"), None);
    top.supervisor = Some("shop-sup".into());
    store.insert_instance(top, None, Vec::new()).await.unwrap();
    store
        .insert_instance(of_project("shop-child", Some("shop"), Some("shop-top")), None, Vec::new())
        .await
        .unwrap();
    failed(&store, "shop-child", 4).await;
    failed(&store, "shop-top", 5).await;
    // Its taking down not over, it is not read yet.
    let mut owing = of_project("shop-owing", Some("shop"), None);
    owing.supervisor = Some("shop-sup".into());
    store.insert_instance(owing, None, Vec::new()).await.unwrap();
    assert!(store.fail_instance("shop-owing", "it broke".into(), true, 6, Vec::new()).await.unwrap());

    assert_eq!(ids(&store.undecided_of("shop-sup").await.unwrap()), ["shop-top"]);
    assert_eq!(ids(&store.undecided_in(Some("shop")).await.unwrap()), ["shop-top"]);
    assert!(store.undecided_in(None).await.unwrap().is_empty());

    assert!(store.decide("shop-top", "told", None, says("process.decided", "shop-top")).await.unwrap());
    assert!(!store.decide("shop-top", "nothing", None, says("process.decided", "shop-top")).await.unwrap());
    let decided = store.instance("shop-top").await.unwrap().unwrap();
    assert_eq!((decided.decided.as_deref(), decided.supervisor.as_deref()), (Some("told"), Some("shop-sup")));
    assert!(store.undecided_of("shop-sup").await.unwrap().is_empty());
    assert_eq!(said(&journal).await.iter().filter(|topic| *topic == "process.decided").count(), 1);
    // Only a failure is decided.
    store.insert_instance(of_project("shop-live", Some("shop"), None), None, Vec::new()).await.unwrap();
    assert!(!store.decide("shop-live", "told", None, Vec::new()).await.unwrap());
    assert_eq!(store.instance("shop-live").await.unwrap().unwrap().status, InstanceStatus::Starting);
}

#[tokio::test]
async fn a_failure_at_the_top_nobody_looked_after_is_read_from_when_it_was_written_until_one_takes_it() {
    let (_, store) = kept().await;
    store.insert_instance(of_project("shop-early", Some("shop"), None), None, Vec::new()).await.unwrap();
    failed(&store, "shop-early", 5).await;
    store.insert_instance(of_project("shop-late", Some("shop"), None), None, Vec::new()).await.unwrap();
    failed(&store, "shop-late", 9).await;
    store
        .insert_instance(of_project("shop-child", Some("shop"), Some("shop-late")), None, Vec::new())
        .await
        .unwrap();
    store.insert_instance(of_project("none-x", None, None), None, Vec::new()).await.unwrap();
    failed(&store, "none-x", 9).await;

    assert_eq!(ids(&store.unlooked(Some("shop"), 0).await.unwrap()), ["shop-early", "shop-late"]);
    assert_eq!(ids(&store.unlooked(Some("shop"), 6).await.unwrap()), ["shop-late"]);
    assert_eq!(ids(&store.unlooked(None, 0).await.unwrap()), ["none-x"]);
    // Decided by one that takes it in the same write: it is looked after, and read no more.
    assert!(store.decide("shop-late", "told", Some("shop-sup".into()), Vec::new()).await.unwrap());
    assert_eq!(ids(&store.unlooked(Some("shop"), 6).await.unwrap()), Vec::<&str>::new());
    assert_eq!(store.instance("shop-late").await.unwrap().unwrap().supervisor.as_deref(), Some("shop-sup"));
}

#[tokio::test]
async fn an_instance_stood_where_a_run_of_its_main_flow_ended_well() {
    let (_, store) = kept().await;
    store.insert_instance(instance("none-a"), None, Vec::new()).await.unwrap();
    assert!(!store.ever_stood("none-a").await.unwrap());
    store.insert_run(run("none-a-r1", "none-a")).await.unwrap();
    assert!(!store.ever_stood("none-a").await.unwrap(), "under way is not stood");
    let ended = runs::RunInfo {
        id: "none-a-r2".into(),
        status: RunStatus::Ok,
        finished: Some(3),
        ..run("x", "none-a")
    };
    store.insert_run(ended).await.unwrap();
    assert!(store.ever_stood("none-a").await.unwrap());
}
