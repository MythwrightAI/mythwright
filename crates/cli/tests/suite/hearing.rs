//! Which kinds of line of its inbox an external agent is delivered, with the real program (card 1155, E3 of
//! `docs/design/external-agents.md`): set by a person with `agent hears`, it holds for the agent's own
//! `inbox --follow` from the next line told, though that follows nothing of its slot (it holds no `agents:read`), and
//! its inbox keeps every line. Written against `inbox --follow`, the follower there is until `agent connect` (E2).

use crate::external::{handed, invitation};
use crate::fleets::{event_after, now};
use crate::followed::Following;
use crate::{Rig, run_in, scratch, soon};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_connected_stops_printing_a_kind_it_no_longer_hears_from_the_next_line_told() {
    let rig = Rig::signed_in().await;
    rig.run(&["channel", "create", "general"]).await.ok();
    // Its own box, and reading the channels its lines are of: nothing of agents, so no event of its slot.
    let home = scratch("walls-hears");
    let invite = ["agent", "invite", "walls", "--scope", "inbox", "--scope", "channels:read"];
    let invited = invitation(&rig.run(&invite).await.ok());
    handed(&home, &rig.url, &["agent", "join"], &invited).await.ok();
    let mut walls = Following::start(&home, &rig.url, &["--as", "walls", "inbox", "--follow", "--json"]);
    rig.run(&["post", "general", "@walls", "hang", "the", "gate"]).await.ok();
    assert_eq!(walls.next_json().await["words"], "@walls hang the gate");

    // Told to hear its conversations alone, what names it from then is put in its box and not printed.
    let set = rig.run(&["agent", "hears", "walls", "message"]).await.ok();
    assert!(
        set.contains("walls is delivered only message lines of its inbox from the next line told"),
        "{set}"
    );
    let before = now(&rig);
    rig.run(&["post", "general", "@walls", "oil", "the", "hinge"]).await.ok();
    event_after(&rig, before, "inbox.told", |event| event.data["owner"] == "agent:walls").await;
    rig.run(&["to", "walls", "--subject", "plans", "the", "fence", "next"]).await.ok();
    let next = walls.next_json().await;
    assert_eq!((&next["kind"], &next["words"]), (&"message".into(), &"the fence next".into()), "{next}");
    // Its inbox keeps every line, and what it is delivered is said where it is listed.
    let listed = run_in(&home, &rig.url, &[], &["--as", "walls", "inbox"]).await.ok();
    assert!(listed.contains("oil the hinge"), "{listed}");
    let agents = rig.run(&["agent", "list"]).await.ok();
    assert!(agents.contains("delivered only message lines"), "{agents}");
    let asked = rig.run(&["agent", "hears", "walls"]).await.ok();
    assert!(asked.contains("walls is delivered only message lines of its inbox"), "{asked}");
    // The agent itself changes nothing of it.
    let refused = run_in(&home, &rig.url, &[], &["--as", "walls", "agent", "hears", "walls", "every"]).await;
    assert!(refused.code != 0, "{}", refused.out);

    // Hearing every kind again, the next line told is printed, after the one it was not delivered, which waits
    // unread and is delivered now.
    let every = rig.run(&["agent", "hears", "walls", "every"]).await.ok();
    assert!(every.contains("walls is delivered every kind of line of its inbox"), "{every}");
    rig.run(&["post", "general", "@walls", "paint", "it"]).await.ok();
    assert_eq!(walls.next_json().await["words"], "@walls oil the hinge");
    assert_eq!(walls.next_json().await["words"], "@walls paint it");

    #[cfg(unix)]
    {
        crate::daemon::signal(walls.child.id().unwrap(), "-TERM");
        let ended = soon("the inbox followed to end", walls.child.wait()).await.unwrap();
        assert_eq!(ended.code(), Some(0));
    }
    #[cfg(not(unix))]
    walls.child.kill().await.unwrap();
    let _ = std::fs::remove_dir_all(&home);
}
