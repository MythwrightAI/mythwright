//! `insights` and the project's measuring key (cards 949 and 950): switched on from a terminal, the project's
//! measuring key is kept in the factory's data folder, `measure` says with it on the factory's own machine, and an
//! agent handed it says its build under its own name.

use crate::{Rig, STANDIN, soon};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn switched_on_measure_says_with_the_projects_key_and_an_agent_its_build_under_its_own_name() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let on = rig.run(&["insights", "on", "shop"]).await.ok();
    for line in ["Builds", "Test runs", "Deploys", "build.ran.shop  on", "its measuring key is kept here"] {
        assert!(on.contains(line), "{line}\n{on}");
    }
    let data = rig.dir.join("data");
    let key = data.join("slots").join(".measure").join("shop.key");
    assert!(key.is_file(), "the key kept where the project's agents and `measure` find it");
    let mut heard = rig.node.as_ref().unwrap().app.journal.follow_every(Default::default(), "build.ran.shop");

    // On the factory's own machine, `measure` finds it in the data folder.
    let (data_dir, key_file, slot, project) = (
        brand::env_var("DATA_DIR"),
        brand::env_var("MEASURE_KEY_FILE"),
        brand::env_var("SLOT"),
        brand::env_var("PROJECT"),
    );
    let here = [(data_dir.as_str(), data.to_string_lossy().into_owned())];
    let asked = ["measure", "client", "--project", "shop", "--", STANDIN, "say", "built"];
    assert_eq!(rig.run_with(&here, &asked).await.code, 0);
    let event = soon("the build said", heard.next()).await.unwrap();
    assert!(
        event.source.actor.as_deref().is_some_and(|actor| actor.starts_with("key:")),
        "{:?}",
        event.source
    );

    // An agent handed the key as a file says its own build under its own name.
    let agent = [
        (key_file.as_str(), key.to_string_lossy().into_owned()),
        (slot.as_str(), "helper".to_string()),
        (project.as_str(), "shop".to_string()),
    ];
    let asked = ["measure", "client", "--", STANDIN, "say", "built by an agent"];
    assert_eq!(rig.run_with(&agent, &asked).await.code, 0);
    let event = soon("the agent's build said", heard.next()).await.unwrap();
    assert_eq!(
        (event.data["whose"].as_str(), event.data["project"].as_str()),
        (Some("helper"), Some("shop")),
        "{}",
        event.data
    );

    let off = rig.run(&["insights", "off", "shop"]).await.ok();
    assert!(off.contains("build.ran.shop  off, its rows kept") && !off.contains("measuring key"), "{off}");
    assert!(!key.exists(), "taken away with the last insight switched off");
}
