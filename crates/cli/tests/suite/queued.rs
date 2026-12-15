//! What waits for an agent, said from the terminal (card 721): its slot's
//! `--on-stop` and `--order`, and `agent stop --queue` for one stop.

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_stopping_an_agent_does_and_the_order_it_takes_its_work_in_are_said_when_it_is_added_and_when_it_is_stopped()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["agent", "add", "helper", "--project", "shop", "--on-stop", "keep", "--order", "people_first"])
        .await
        .ok();
    let listed = rig.run(&["agent", "list", "--json"]).await.ok();
    assert!(
        listed.contains("\"on_stop\": \"keep\"") && listed.contains("\"order\": \"people_first\""),
        "{listed}"
    );
    // A word that is none is refused, saying which there are.
    let refused = rig.run(&["agent", "add", "helper", "--order", "newest"]).await;
    assert!(refused.code != 0 && refused.err.contains("`people_first`"), "{}", refused.err);
    let refused = rig.run(&["agent", "stop", "helper", "--idle", "--queue", "keep"]).await;
    assert!(refused.code != 0 && refused.err.contains("`--queue` says nothing with it"), "{}", refused.err);
    let refused = rig.run(&["agent", "stop", "helper", "--queue", "drop"]).await;
    assert!(refused.code != 0 && refused.err.contains("`hand_on`"), "{}", refused.err);
    // Stopped with nothing waiting, it says so and nothing more.
    let stopped = rig.run(&["agent", "stop", "helper", "--queue", "hand_on"]).await.ok();
    assert_eq!(stopped.trim(), "helper has stopped");
}
