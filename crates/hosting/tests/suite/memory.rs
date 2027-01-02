//! Real launches against ordinary directories in place of delegated groups.
use std::fs;
use std::path::Path;

use hosting::{kept, memory::Memory};
use kernel::Source;
use serde_json::json;

use crate::{Rig, STANDIN, soon};

fn controls(at: &Path) -> std::io::Result<()> {
    fs::create_dir(at)?;
    fs::write(at.join("memory.max"), "max")
}

async fn limits(rig: &Rig, make: fn(&Path) -> std::io::Result<()>) -> Memory {
    controls(&rig.path("work")).unwrap();
    let memory = Memory::delegated(&rig.journal, rig.dir.clone(), make);
    memory.change(&json!({"all":"1 GB","each":"512 MB"}), Source::actor("owner")).await.unwrap();
    memory
}

async fn launch(rig: &Rig, memory: &Memory) -> std::io::Result<()> {
    let files = rig.hosting.kept("check").within(memory);
    let program = [STANDIN.into(), "write".into(), rig.path("started").into(), "yes".into()];
    let mut command = kept::wrapper(&files, &[], &program)?;
    let mut child = kept::begin(&mut command, &files, &[])?;
    assert_eq!(soon("the program to finish", child.wait()).await, Some(0));
    assert!(rig.path("started").exists());
    Ok(())
}

#[tokio::test]
async fn a_refused_write_prevents_work_and_says_why_in_the_event_and_standing() {
    let rig = Rig::new().await;
    let memory = limits(&rig, |at| {
        fs::create_dir(at)?;
        fs::create_dir(at.join("memory.max"))
    })
    .await;
    let why = launch(&rig, &memory).await.unwrap_err().to_string();
    assert!(why.contains("memory.max") && why.contains("refused"), "{why}");
    assert!(!rig.path("started").exists());
    assert_eq!(memory.standing().why, Some(why));
    assert_eq!(memory.standing().held.each, None);
    let event = rig.event("memory.unheld", |_| true).await;
    assert_eq!(event.data["on_failure"], "refuse");
    assert!(event.data["reason"].as_str().unwrap().contains("memory.max"));

    let query =
        journal::MetricQuery { name: "memory.unheld".into(), until_ms: i64::MAX, ..Default::default() };
    let measured = rig.journal.query_metrics(query).await.unwrap();
    assert_eq!(measured[0].total.errors, 1);

    memory.change(&json!({"on_failure":"warn"}), Source::actor("owner")).await.unwrap();
    launch(&rig, &memory).await.unwrap();
    assert!(memory.standing().why.unwrap().contains("may run"));
    assert_eq!(memory.standing().held.each, None);
}

fn child_group(rig: &Rig) -> std::path::PathBuf {
    fs::read_dir(rig.path("work"))
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .find(|at| at.is_dir())
        .unwrap()
}

async fn verified(swap: bool, make: fn(&Path) -> std::io::Result<()>) {
    let rig = Rig::new().await;
    let memory = limits(&rig, make).await;
    launch(&rig, &memory).await.unwrap();
    let standing = memory.standing();
    assert_eq!(standing.why, None);
    assert_eq!(standing.held.each, Some(512 * 1024 * 1024));
    assert_eq!(fs::read_to_string(rig.path("work/memory.max")).unwrap(), "1073741824");
    let group = child_group(&rig);
    assert_eq!(fs::read_to_string(group.join("memory.max")).unwrap(), "536870912");
    let file = group.join("memory.swap.max");
    if swap {
        assert_eq!(fs::read_to_string(file).unwrap(), "0");
    } else {
        assert!(!file.exists());
    }
}

#[tokio::test]
async fn the_limits_read_back_are_the_ones_asked_for_and_work_begins() {
    verified(true, |at| {
        controls(at)?;
        fs::write(at.join("memory.swap.max"), "max")
    })
    .await;
}

#[tokio::test]
async fn without_a_swap_file_the_memory_limit_is_still_held() {
    verified(false, controls).await;
}

#[tokio::test]
async fn an_existing_swap_control_that_refuses_a_write_blocks_work() {
    let rig = Rig::new().await;
    let memory = limits(&rig, |at| {
        controls(at)?;
        fs::create_dir(at.join("memory.swap.max"))
    })
    .await;
    assert!(launch(&rig, &memory).await.unwrap_err().to_string().contains("memory.swap.max"));
    assert!(!rig.path("started").exists());
}

#[cfg(unix)]
#[tokio::test]
async fn a_write_that_succeeds_but_reads_back_empty_refuses_work() {
    let rig = Rig::new().await;
    let memory = limits(&rig, |at| {
        fs::create_dir(at)?;
        std::os::unix::fs::symlink("/dev/null", at.join("memory.max"))
    })
    .await;
    assert!(launch(&rig, &memory).await.unwrap_err().to_string().contains("read back"));
    assert!(!rig.path("started").exists());
}

#[tokio::test]
async fn a_failed_change_to_the_shared_limit_blocks_launch_until_it_can_be_verified() {
    let rig = Rig::new().await;
    let memory = limits(&rig, controls).await;
    let control = rig.path("work/memory.max");
    fs::remove_file(&control).unwrap();
    let changed = memory.change(&json!({"all":"2 GB"}), Source::actor("owner")).await.unwrap();
    assert!(changed.why.unwrap().contains("memory.max"));
    assert_eq!(changed.held.all, None);
    assert!(launch(&rig, &memory).await.is_err());
    assert!(!rig.path("started").exists());
    fs::write(&control, "max").unwrap();
    launch(&rig, &memory).await.unwrap();
    assert_eq!(fs::read_to_string(control).unwrap(), "2147483648");
    assert_eq!(memory.standing().why, None);
}

#[tokio::test]
async fn a_change_reaches_a_group_while_its_program_is_starting() {
    let rig = Rig::new().await;
    let memory = limits(&rig, controls).await;
    let prepared = memory.prepare().unwrap();
    memory.change(&json!({"each":"256 MB"}), Source::actor("owner")).await.unwrap();
    let group = child_group(&rig);
    assert_eq!(fs::read_to_string(group.join("memory.max")).unwrap(), "268435456");
    drop(prepared);
}

#[tokio::test]
async fn warnings_repeat_only_after_a_change_of_reason_or_recovery() {
    let rig = Rig::new().await;
    let memory = limits(&rig, controls).await;
    memory.change(&json!({"on_failure":"warn"}), Source::actor("owner")).await.unwrap();
    let control = rig.path("work/memory.max");
    fs::remove_file(&control).unwrap();
    launch(&rig, &memory).await.unwrap();
    let first = rig.event("memory.unheld", |_| true).await;
    launch(&rig, &memory).await.unwrap();
    assert!(memory.standing().why.unwrap().contains("may run"));
    fs::create_dir(&control).unwrap();
    launch(&rig, &memory).await.unwrap();
    let changed = rig.event("memory.unheld", |event| event.data["reason"] != first.data["reason"]).await;
    assert_eq!(rig.events("memory.unheld").await.len(), 2);

    fs::remove_dir(&control).unwrap();
    fs::write(&control, "max").unwrap();
    launch(&rig, &memory).await.unwrap();
    assert_eq!(memory.standing().why, None);
    assert_eq!(memory.standing().held.all, Some(1024 * 1024 * 1024));

    fs::remove_file(&control).unwrap();
    fs::create_dir(&control).unwrap();
    launch(&rig, &memory).await.unwrap();
    rig.event("memory.unheld", |event| event.seq > changed.seq).await;
    assert_eq!(rig.events("memory.unheld").await.len(), 3);
}

#[tokio::test]
async fn a_later_start_clears_a_failed_program_limit_only_when_the_program_limit_takes() {
    let rig = Rig::new().await;
    let memory = limits(&rig, |at| {
        if at.parent().unwrap().join("ready").exists() { controls(at) } else { fs::create_dir(at) }
    })
    .await;
    assert!(launch(&rig, &memory).await.is_err());
    assert!(launch(&rig, &memory).await.is_err());
    assert!(!rig.path("started").exists());
    assert!(memory.standing().why.unwrap().contains("memory.max"));
    fs::write(rig.path("work/ready"), "").unwrap();
    launch(&rig, &memory).await.unwrap();
    assert_eq!(memory.standing().why, None);
    assert_eq!(memory.standing().held.each, Some(512 * 1024 * 1024));
    rig.event("memory.unheld", |_| true).await;
    assert_eq!(rig.events("memory.unheld").await.len(), 1);
}
