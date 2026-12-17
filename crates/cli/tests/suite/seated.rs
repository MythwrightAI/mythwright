//! A seat given to an external agent, read and answered with the real program (card 1336): `agent role`, `agent
//! asked` and `agent answer`. The API's ways, and a review of a card, are played in its suite's `seatedout.rs`.

use serde_json::Value;

use crate::external::{handed, invitation};
use crate::{Rig, run_in, scratch};

/// Asks one agent of the role `reviewer` to look, as a seat a reviewer outside may take, and ends with its word.
const LOOKS: &str = r#"
var meta = { name: "looks", ends: ["looked"], does: ["agent.task"] };
function next(view) {
  var looked = (view.done || []).filter(function (one) { return one.key === "looked"; })[0];
  if (looked && (looked.status === "ended" || looked.status === "failed")) return { end: "looked" };
  return { do: [{ key: "looked", do: "agent.task", with: {
    role: "reviewer", external: true, prompt: "Look at the shop's prices.", options: ["approve", "send_back"],
    asking: "prices", waits: "4h",
  } }] };
}
"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_external_agent_reads_the_seat_waiting_for_it_and_answers_it_with_the_command_line() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let home = scratch("walls-seated");
    let invited =
        rig.run(&["agent", "invite", "walls", "--project", "shop", "--role", "reviewer"]).await.ok();
    handed(&home, &rig.url, &["agent", "join"], &invitation(&invited)).await.ok();
    assert!(rig.run(&["agent", "role", "walls"]).await.ok().contains("walls sits in the role reviewer"));
    let as_walls = |args: &'static [&'static str]| {
        let full: Vec<&str> = ["--as", "walls"].iter().chain(args).copied().collect();
        let (home, url) = (home.clone(), rig.url.clone());
        async move { run_in(&home, &url, &[], &full).await }
    };
    assert!(as_walls(&["agent", "seats"]).await.ok().contains("No seat waits for an answer"));

    let looks = rig.dir.join("looks.js");
    std::fs::write(&looks, LOOKS).unwrap();
    rig.run(&["blueprint", "load", looks.to_str().unwrap()]).await.ok();
    let journal = &rig.node.as_ref().unwrap().app.journal;
    let mut queued = journal.follow_every(Default::default(), "agent.turn.queued");
    rig.run(&["apply", "looks", "--project", "shop", "--key", "looks", "--no-wait"]).await.ok();
    let turn = crate::soon("its seat to be queued", queued.next()).await.unwrap();
    let turn = turn.data["turn"].as_str().unwrap().to_string();

    // What waits, whole, with how it is answered.
    let asked = as_walls(&["agent", "seats"]).await.ok();
    assert!(asked.contains(&format!("{turn}: choose approve or send_back, within the next")), "{asked}");
    assert!(asked.contains("Look at the shop's prices."), "{asked}");
    let listed: Value = serde_json::from_str(&as_walls(&["agent", "seats", "--json"]).await.ok()).unwrap();
    assert_eq!(listed["seats"][0]["turn"], turn.as_str(), "{listed}");
    // A choice the seat does not offer is refused, saying which it offers.
    let full = ["--as", "walls", "agent", "answer", turn.as_str(), "fine"];
    let refused = run_in(&home, &rig.url, &[], &full).await;
    assert!(refused.code != 0 && refused.err.contains("`approve` or `send_back`"), "{}", refused.err);

    let full = ["--as", "walls", "agent", "answer", turn.as_str(), "approve", "The", "prices", "add", "up."];
    let answered = run_in(&home, &rig.url, &[], &full).await.ok();
    assert!(answered.contains(&format!("{turn} is answered: approve")), "{answered}");
    assert!(as_walls(&["agent", "seats"]).await.ok().contains("No seat waits for an answer"));
    let turns = rig.run(&["agent", "turns", "walls", "--json"]).await.ok();
    assert!(turns.contains("The prices add up."), "{turns}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_external_agents_program_is_given_on_its_invitation_or_said_as_it_joins_and_shown_in_the_list() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    // Given by whoever invites it (card 1346), a word of theirs.
    rig.run(&["agent", "invite", "walls", "--project", "shop", "--program", "Writer"]).await.ok();
    let listed = rig.run(&["agent", "list"]).await.ok();
    let line = listed.lines().find(|line| line.starts_with("walls ")).unwrap_or_default();
    assert!(line.contains("works with Writer"), "{listed}");
    assert!(rig.run(&["agent", "program", "walls"]).await.ok().contains("walls works with Writer"));

    // Said by the agent as it joins, where its invitation said none.
    let home = scratch("stone-programmed");
    let invited = rig.run(&["agent", "invite", "stone", "--project", "shop"]).await.ok();
    let joined =
        handed(&home, &rig.url, &["agent", "join", "--program", "Critic", "--json"], &invitation(&invited))
            .await
            .ok();
    let joined: Value = serde_json::from_str(&joined).unwrap();
    assert_eq!(joined["program"], "Critic", "{joined}");
    assert!(rig.run(&["agent", "program", "stone"]).await.ok().contains("stone works with Critic"));

    // Changed, and taken away, by whoever may change agents.
    let changed = rig.run(&["agent", "program", "stone", "none"]).await.ok();
    assert!(changed.contains("stone says no program"), "{changed}");
    let changed = rig.run(&["agent", "program", "stone", "Pen", "And", "Ink"]).await.ok();
    assert!(changed.contains("stone works with Pen And Ink"), "{changed}");
}
