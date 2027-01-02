//! An agent that is held (to its project alone, or to what its maker opens) and is given a workspace by hand gets that
//! one and no later one (card 1809): a workspace made later takes it in with its maker, never because it is `whole`
//! somewhere. People, and agents that are not held, come in as the factory's `new_workspaces_open` says.

use std::collections::BTreeSet;

use kernel::{Principal, Source};
use people::membered::Whole;
use people::{Identity, Reach};

use crate::Rig;

/// The owner, and Grace, who is `named` in `lab`: `whole` nowhere, so no later workspace takes her in.
async fn two(rig: &Rig) -> (Principal, String) {
    let identity = &rig.identity;
    let owner = identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
    let owner = owner.account.principal();
    let code = identity.invite(&owner, None).await.unwrap();
    let grace =
        identity.register("grace@example.com", "Grace", "correct horse", Some(&code), true).await.unwrap();
    let grace = format!("user:{}", grace.account.id);
    identity.put_member("lab", &grace, Reach::Named, &owner).await.unwrap();
    (owner, grace)
}

/// A slot made as the crate that keeps the slots makes one: this suite opens people alone.
async fn slot(rig: &Rig, name: &str, whole: Whole) {
    let (membered, name) = (rig.identity.membered().clone(), name.to_string());
    rig.journal
        .write(move |writing| {
            let within = writing.transaction();
            within.execute("CREATE TABLE IF NOT EXISTS slots (name TEXT PRIMARY KEY)", [])?;
            within.execute("INSERT INTO slots (name) VALUES (?1)", [&name])?;
            membered.made_slot(writing, &name, Some("shop"), &whole, &Source::actor("system"))
        })
        .await
        .unwrap();
}

/// Held to `by`, who is `whole` nowhere as the agent is made.
fn following(by: &str) -> Whole {
    Whole::Where { workspaces: BTreeSet::new(), by: by.to_string() }
}

/// A workspace made by `maker`, as the crate that keeps the workspaces makes one: who is `whole` in it.
async fn made(rig: &Rig, identity: &Identity, workspace: &str, maker: &str) -> Vec<String> {
    let (membered, id, maker) =
        (identity.membered().clone(), workspace.to_string(), Source::actor(maker.to_string()));
    rig.journal.write(move |writing| membered.made_workspace(writing, &id, &maker)).await.unwrap();
    whole_in(identity, workspace)
}

fn whole_in(identity: &Identity, workspace: &str) -> Vec<String> {
    let kept = identity.membered().kept();
    let members = kept.workspaces.get(workspace).into_iter().flatten();
    members.filter(|(_, reach)| **reach == Reach::Whole).map(|(member, _)| member.clone()).collect()
}

fn has(members: &[String], member: &str) -> bool {
    members.iter().any(|one| one == member)
}

#[tokio::test]
async fn an_agent_of_its_project_alone_given_a_workspace_by_hand_gets_no_later_one() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let (owner, _) = two(&rig).await;
    slot(&rig, "fern", Whole::ProjectOnly).await;
    identity.put_member("lab", "agent:fern", Reach::Whole, &owner).await.unwrap();

    assert!(!has(&made(&rig, identity, "later", &owner.actor()).await, "agent:fern"));
    assert!(has(&whole_in(identity, "lab"), "agent:fern"), "what a person gave it stays given");

    // And so once the daemon is started again, which reads it all from the rows.
    let again = Identity::open(rig.journal.clone()).await.unwrap();
    assert!(!has(&whole_in(&again, "later"), "agent:fern"));
    assert!(!has(&made(&rig, &again, "last", &owner.actor()).await, "agent:fern"));
    assert!(has(&whole_in(&again, "lab"), "agent:fern"));
}

#[tokio::test]
async fn an_agent_held_to_its_maker_gets_a_later_workspace_only_with_them() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let (owner, grace) = two(&rig).await;
    slot(&rig, "given", following(&grace)).await;
    slot(&rig, "plain", following(&grace)).await;
    identity.put_member("lab", "agent:given", Reach::Whole, &owner).await.unwrap();

    let later = made(&rig, identity, "later", &owner.actor()).await;
    assert!(!has(&later, &grace), "she is whole nowhere, so she is not in it");
    assert!(!has(&later, "agent:given") && !has(&later, "agent:plain"), "nor is an agent of hers: {later:?}");
    assert!(has(&whole_in(identity, "lab"), "agent:given"), "what a person gave it stays given");

    // Whole somewhere, she comes into the next, and hers with her, given one by hand or not.
    identity.put_member("lab", &grace, Reach::Whole, &owner).await.unwrap();
    let next = made(&rig, identity, "next", &owner.actor()).await;
    for member in [grace.as_str(), "agent:given", "agent:plain"] {
        assert!(has(&next, member), "{member}: {next:?}");
    }
}

#[tokio::test]
async fn a_person_and_an_agent_that_is_not_held_come_into_a_later_workspace_as_before() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let (owner, grace) = two(&rig).await;
    slot(&rig, "free", Whole::Everywhere).await;
    identity.put_member("lab", &grace, Reach::Whole, &owner).await.unwrap();
    // One given a workspace by hand and not among the slots, as an agent of another place is.
    identity.put_member("lab", "agent:away", Reach::Whole, &owner).await.unwrap();

    let later = made(&rig, identity, "later", &owner.actor()).await;
    for member in [owner.actor().as_str(), grace.as_str(), "agent:free", "agent:away"] {
        assert!(has(&later, member), "{member}: {later:?}");
    }
}

#[tokio::test]
async fn where_new_workspaces_are_not_open_a_held_agent_is_in_none_its_maker_is_not_in() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let (owner, grace) = two(&rig).await;
    slot(&rig, "fern", Whole::ProjectOnly).await;
    slot(&rig, "given", following(&grace)).await;
    for member in ["agent:fern", "agent:given", &grace] {
        identity.put_member("lab", member, Reach::Whole, &owner).await.unwrap();
    }
    identity.set_new_workspaces_open(false, &owner).await.unwrap();

    assert_eq!(made(&rig, identity, "later", &owner.actor()).await, [owner.actor()], "its maker alone");
    let hers = made(&rig, identity, "hers", &grace).await;
    assert_eq!(hers, ["agent:given".to_string(), grace], "the one she makes, with what follows her");
}

#[tokio::test]
async fn a_held_agent_that_makes_a_workspace_is_whole_in_it() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let (_, grace) = two(&rig).await;
    slot(&rig, "fern", Whole::ProjectOnly).await;
    slot(&rig, "given", following(&grace)).await;
    slot(&rig, "helper", following("agent:given")).await;

    assert_eq!(made(&rig, identity, "ferns", "agent:fern").await, ["agent:fern"]);
    let made = made(&rig, identity, "givens", "agent:given").await;
    assert_eq!(made, ["agent:given", "agent:helper"], "and so is an agent it made");
}
